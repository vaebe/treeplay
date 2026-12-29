use super::TOP;
use gpui::{Pixels, Size, px, size};

pub(super) fn sidebar_width(width: f32) -> f32 {
    (width * 0.26).clamp(270., 390.).round()
}

// 默认视频区 864 × 486，展开后右侧额外留出 304 点给文件树。
pub(crate) fn default_size(sidebar_visible: bool) -> Size<Pixels> {
    let open_width = 1168.;
    let video_width = open_width - sidebar_width(open_width);
    let width = if sidebar_visible {
        open_width
    } else {
        video_width
    };
    size(px(width), px(TOP + video_width * 9. / 16.))
}

// GPUI 的 resize 请求可能延后执行。旧尺寸仍在使用时，视频和文件树必须沿用同一份旧布局。
pub(super) struct SidebarLayout {
    pub(super) visible: bool,
    pub(super) requested: bool,
    resizing: bool,
}

impl SidebarLayout {
    pub(super) fn open() -> Self {
        Self {
            visible: true,
            requested: true,
            resizing: false,
        }
    }

    pub(super) fn needs_update(&self) -> bool {
        self.resizing || self.visible != self.requested
    }

    pub(super) fn update(&mut self, viewport: Size<Pixels>, fixed: bool) -> Option<Size<Pixels>> {
        let at_default = |visible| {
            let expected = default_size(visible);
            let close = |a: Pixels, b: Pixels| f32::from(a - b).abs() < 1.;
            close(viewport.width, expected.width) && close(viewport.height, expected.height)
        };
        if self.resizing {
            if !fixed && at_default(self.visible) {
                return None;
            }
            // 上次请求已经落地。若期间再次点击，下面按最新意图决定是否切回。
            self.visible = !self.visible;
            self.resizing = false;
        }
        if self.visible != self.requested && !fixed && at_default(self.visible) {
            self.resizing = true;
            return Some(default_size(self.requested));
        }
        self.visible = self.requested;
        None
    }
}

// 两个平台都在布局时算出视频矩形，避免拖动时先拉伸旧帧、再让解码器补黑边。
pub(super) fn fit_video(stage: Size<Pixels>, aspect: f32) -> Size<Pixels> {
    if aspect <= 0. || !aspect.is_finite() {
        return stage;
    }
    if stage.width > stage.height * aspect {
        size(stage.height * aspect, stage.height)
    } else {
        size(stage.width, (stage.width / aspect).min(stage.height))
    }
}

// macOS 将完整视频表面缩放到可见区域。文件树只占用可见区域，不参与解码表面的尺寸计算。
#[cfg(any(target_os = "macos", test))]
pub(super) fn video_sizes(
    viewport: Size<Pixels>,
    side: f32,
    aspect: f32,
) -> (Size<Pixels>, Size<Pixels>, Size<Pixels>) {
    let height = viewport.height - px(TOP);
    let stage = size(viewport.width - px(side), height);
    let image = fit_video(stage, aspect);
    let surface = fit_video(size(viewport.width, height), aspect);
    (stage, image, surface)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_sidebar_toggle_preserves_video_area() {
        let open = default_size(true);
        let closed = default_size(false);
        assert_eq!(
            open.width - px(sidebar_width(open.width.into())),
            closed.width
        );
        assert_eq!(open.height, closed.height);
        assert_eq!(closed.width * 9., (closed.height - px(TOP)) * 16.);

        let mut layout = SidebarLayout::open();
        for show in [false, true] {
            let old = default_size(!show);
            let new = default_size(show);
            layout.requested = show;
            assert_eq!(layout.update(old, false), Some(new));
            assert_eq!(layout.visible, !show);
            assert_eq!(layout.update(old, false), None);
            assert_eq!(layout.visible, !show);
            assert_eq!(layout.update(new, false), None);
            assert_eq!(layout.visible, show);
        }
    }

    #[test]
    fn custom_and_maximized_windows_keep_their_size() {
        for (viewport, fixed) in [
            (size(px(967.), px(703.)), false),
            (default_size(true), true),
        ] {
            let mut layout = SidebarLayout::open();
            for show in [false, true] {
                layout.requested = show;
                assert_eq!(layout.update(viewport, fixed), None);
                assert_eq!(layout.visible, show);
            }
        }
    }

    #[test]
    fn second_click_while_resizing_restores_the_initial_layout() {
        let mut layout = SidebarLayout::open();
        layout.requested = false;
        assert_eq!(
            layout.update(default_size(true), false),
            Some(default_size(false))
        );
        layout.requested = true;
        assert_eq!(layout.update(default_size(true), false), None);
        assert_eq!(
            layout.update(default_size(false), false),
            Some(default_size(true))
        );
        assert!(!layout.visible);
        assert_eq!(layout.update(default_size(true), false), None);
        assert!(layout.visible);
    }

    #[test]
    fn toggling_sidebar_keeps_the_native_surface_stable() {
        let open = default_size(true);
        let closed = default_size(false);
        let aspect = 16. / 9.;
        let side = sidebar_width(open.width.into());
        assert_eq!(
            video_sizes(open, side, aspect),
            video_sizes(closed, 0., aspect)
        );
        let manual = size(px(1168.), px(635.));
        for aspect in [aspect, 4. / 3., 9. / 16.] {
            let (_, image, surface) = video_sizes(manual, side, aspect);
            let (_, full_image, full_surface) = video_sizes(manual, 0., aspect);
            assert_eq!(surface, full_surface);
            assert_eq!(full_image, full_surface);
            assert!(image.width <= surface.width && image.height <= surface.height);
        }
    }

    #[test]
    fn video_keeps_its_aspect_across_a_resize() {
        for i in 0..72 {
            let width = 908. + (i % 36_i32 - 18).abs() as f32 * 15.;
            let height = 475. + (i % 36_i32 - 18).abs() as f32 * 10. - TOP;
            for w in [width, width - sidebar_width(width)] {
                let stage = size(px(w), px(height));
                for ratio in [16. / 9., 4. / 3., 9. / 16.] {
                    let fit = fit_video(stage, ratio);
                    assert!((f32::from(fit.width) - f32::from(fit.height) * ratio).abs() < 0.001);
                    assert!(fit.width <= stage.width && fit.height <= stage.height);
                    assert!(fit.width == stage.width || fit.height == stage.height);
                }
                assert_eq!(fit_video(stage, 0.), stage);
            }
        }
    }
}
