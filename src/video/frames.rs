use super::ffi::Handle;
use gpui::RenderImage;
use std::{
    ffi::{c_char, c_uint},
    ptr,
    sync::Arc,
};

// 解码线程只保留最新一帧。主线程在 GPUI 中绘制它，进度条覆盖画面且不改变画面大小。
pub(super) type Frames = async_channel::Sender<Arc<RenderImage>>;
struct Output {
    frames: Frames,
    width: u32,
    height: u32,
    pitch: usize,
    length: usize,
}

fn scaled_size(w: u32, h: u32) -> (u32, u32) {
    let factor = (1920.0 / f64::from(w.max(h))).min(1.);
    let scale = |n| (f64::from(n) * factor).round().max(1.) as u32;
    (scale(w), scale(h))
}

pub(super) unsafe extern "C" fn setup(
    opaque: *mut Handle,
    chroma: *mut c_char,
    w: *mut u32,
    h: *mut u32,
    pitches: *mut u32,
    lines: *mut u32,
) -> c_uint {
    // opaque 初值指向 Video._sender，每个输出上下文保留独立引用，直到 cleanup。
    unsafe {
        if *w == 0 || *h == 0 {
            return 0;
        }
        let frames = (&*(*opaque as *const Frames)).clone();
        (*w, *h) = scaled_size(*w, *h);
        *pitches = (*w * 4).next_multiple_of(32);
        *lines = (*h).next_multiple_of(32);
        ptr::copy_nonoverlapping(b"RV32".as_ptr(), chroma.cast(), 4);
        *opaque = Box::into_raw(Box::new(Output {
            frames,
            width: *w,
            height: *h,
            pitch: *pitches as usize,
            length: (*pitches * *lines) as usize,
        }))
        .cast();
    }
    1
}

pub(super) unsafe extern "C" fn cleanup(opaque: Handle) {
    unsafe { drop(Box::from_raw(opaque.cast::<Output>())) }
}

pub(super) unsafe extern "C" fn lock(opaque: Handle, planes: *mut Handle) -> Handle {
    // VLC 要求首地址和行跨度都按 32 字节对齐。每次 lock 与一次 unlock 配对。
    unsafe {
        let output = &*opaque.cast::<Output>();
        let mut bytes = Box::new(vec![0u8; output.length + 31]);
        let base = bytes.as_mut_ptr();
        *planes = base.add(base.align_offset(32)).cast();
        Box::into_raw(bytes).cast()
    }
}

pub(super) unsafe extern "C" fn unlock(opaque: Handle, picture: Handle, planes: *const Handle) {
    // RV32 在两个小端平台上均为 BGRX。GPUI 需要连续的 BGRA。
    let (output, mut bytes, offset) = unsafe {
        let bytes = *Box::from_raw(picture.cast::<Vec<u8>>());
        let offset = (*planes as usize) - (bytes.as_ptr() as usize);
        (&*opaque.cast::<Output>(), bytes, offset)
    };
    let row = output.width as usize * 4;
    if offset != 0 || row != output.pitch {
        for y in 0..output.height as usize {
            let start = offset + y * output.pitch;
            bytes.copy_within(start..start + row, y * row);
        }
    }
    bytes.truncate(row * output.height as usize);
    for pixel in bytes.as_chunks_mut::<4>().0 {
        pixel[3] = 255;
    }
    if let Some(buffer) = image::RgbaImage::from_raw(output.width, output.height, bytes) {
        let frame = Arc::new(RenderImage::new(vec![image::Frame::new(buffer)]));
        let _ = output.frames.force_send(frame);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dimensions_preserve_aspect_ratio() {
        assert_eq!(scaled_size(3840, 2160), (1920, 1080));
        assert_eq!(scaled_size(1080, 1920), (1080, 1920));
        assert_eq!(scaled_size(641, 359), (641, 359));
    }
}
