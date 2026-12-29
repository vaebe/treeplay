// GPUI 使用不透明的 BGRA。尺寸不变时就地转换，大图只读取需要显示的像素。
fn bgra([r, g, b, _]: [u8; 4]) -> [u8; 4] {
    [b, g, r, 255]
}

pub(super) fn convert_in_place(bytes: &mut [u8]) {
    for pixel in bytes.as_chunks_mut::<4>().0 {
        *pixel = bgra(*pixel);
    }
}

pub(super) fn scaled_size(w: u32, h: u32) -> (u32, u32) {
    let factor = (1920.0 / f64::from(w.max(h))).min(1.);
    let scale = |n| (f64::from(n) * factor).round().max(1.) as u32;
    (scale(w), scale(h))
}

// 与最近邻缩放相同，按目标像素中心取样。列索引跨行复用，避免中间浮点图像。
fn samples(source: u32, target: u32) -> impl Iterator<Item = usize> {
    let ratio = source as f32 / target as f32;
    (0..target).map(move |i| (((i as f32 + 0.5) * ratio) as u32).min(source - 1) as usize)
}

pub(super) fn downsample_bgra(
    bytes: &[u8],
    (w, h): (u32, u32),
    (width, height): (u32, u32),
) -> Vec<u8> {
    let pixels = bytes.as_chunks::<4>().0;
    let columns: Vec<_> = samples(w, width).collect();
    let mut output = Vec::with_capacity(width as usize * height as usize * 4);
    for y in samples(h, height) {
        let row = &pixels[y * w as usize..(y + 1) * w as usize];
        for &x in &columns {
            output.extend_from_slice(&bgra(row[x]));
        }
    }
    output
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

    #[test]
    fn swaps_red_and_blue_and_forces_opaque_alpha() {
        let mut bytes = [10, 20, 30, 0, 1, 2, 3, 127];
        convert_in_place(&mut bytes);
        assert_eq!(bytes, [30, 20, 10, 255, 3, 2, 1, 255]);
    }

    #[test]
    fn samples_pixel_centers_across_both_axes() {
        let pixels: Vec<u8> = (0..20).flat_map(|i| [i, 0, 42, 10]).collect();
        assert_eq!(
            downsample_bgra(&pixels, (5, 4), (3, 2)),
            [
                42, 0, 5, 255, 42, 0, 7, 255, 42, 0, 9, 255, 42, 0, 15, 255, 42, 0, 17, 255, 42, 0,
                19, 255,
            ]
        );
    }
}
