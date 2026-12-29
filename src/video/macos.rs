use super::State;
use gpui::{Pixels, Size, Window};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::{ffi::c_void, path::Path, ptr::NonNull};

type Handle = *mut c_void;

unsafe extern "C" {
    fn treeplay_create(view: Handle) -> Handle;
    fn treeplay_destroy(video: Handle);
    fn treeplay_load(video: Handle, path: *const u8, len: usize, speed: f32);
    fn treeplay_state(video: Handle) -> State;
    fn treeplay_toggle(video: Handle);
    fn treeplay_seek(video: Handle, seconds: f64);
    fn treeplay_speed(video: Handle, speed: f32);
    fn treeplay_volume(video: Handle, volume: f32);
    fn treeplay_resize(video: Handle, width: f64, height: f64, foreground: bool);
    fn treeplay_has_frame(video: Handle) -> bool;
}

// 保持在 GPUI 主线程，接管 treeplay_create 返回的一份 ARC 强引用。
pub struct Video(NonNull<c_void>);

impl Video {
    pub fn new(window: Option<&Window>) -> gpui::Result<Self> {
        let view = match window {
            Some(window) => {
                let RawWindowHandle::AppKit(handle) = HasWindowHandle::window_handle(window)
                    .map_err(|e| std::io::Error::other(e.to_string()))?
                    .as_raw()
                else {
                    return Err(std::io::Error::other("无法获取窗口").into());
                };
                handle.ns_view.as_ptr()
            }
            None => std::ptr::null_mut(),
        };
        let handle = NonNull::new(unsafe { treeplay_create(view) })
            .ok_or_else(|| std::io::Error::other("请在主线程创建播放器"))?;
        Ok(Self(handle))
    }

    pub fn resize(&self, size: Size<Pixels>, foreground: bool) {
        unsafe {
            treeplay_resize(
                self.0.as_ptr(),
                size.width.into(),
                size.height.into(),
                foreground,
            )
        }
    }

    pub fn load(&mut self, path: Option<&Path>, speed: f32) {
        let bytes = path
            .map(|p| p.as_os_str().as_encoded_bytes())
            .unwrap_or_default();
        unsafe { treeplay_load(self.0.as_ptr(), bytes.as_ptr(), bytes.len(), speed) }
    }

    pub fn state(&mut self) -> State {
        unsafe { treeplay_state(self.0.as_ptr()) }
    }

    pub fn toggle(&mut self) {
        unsafe { treeplay_toggle(self.0.as_ptr()) }
    }

    pub fn seek(&mut self, seconds: f64) {
        unsafe { treeplay_seek(self.0.as_ptr(), seconds) }
    }

    pub fn speed(&mut self, speed: f32) {
        unsafe { treeplay_speed(self.0.as_ptr(), speed) }
    }

    pub fn volume(&mut self, volume: f32) {
        unsafe { treeplay_volume(self.0.as_ptr(), volume) }
    }

    pub fn has_frame(&mut self) -> bool {
        unsafe { treeplay_has_frame(self.0.as_ptr()) }
    }
}

impl Drop for Video {
    fn drop(&mut self) {
        unsafe { treeplay_destroy(self.0.as_ptr()) }
    }
}
