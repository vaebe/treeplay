#[cfg(windows)]
use super::layout::fit_video;
#[cfg(target_os = "macos")]
use super::layout::video_sizes;
use super::{HUD, Player, TEXT, Tree, button, icon};
use gpui::{prelude::*, *};

impl Player {
    #[cfg(target_os = "macos")]
    fn update_video(&self, window: &Window) {
        let (stage, fit, surface) = video_sizes(
            window.viewport_size(),
            self.sidebar_width(window),
            self.state.aspect,
        );
        let foreground =
            self.current.is_some() && !self.state.failed && !self.hud && self.error.is_none();
        self.video.resize(stage, fit, surface, foreground);
    }

    #[cfg(windows)]
    fn update_video(&mut self, window: &mut Window) {
        let next = self.next_frame.take();
        if self.clear_frame || next.is_some() {
            if let Some(old) = self.frame.take() {
                let _ = window.drop_image(old);
            }
            self.frame = next;
            self.clear_frame = false;
        }
    }

    pub(super) fn stage(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Stateful<Div> {
        self.update_video(window);
        let active = self.current.is_some();
        let mut stage = div()
            .id("screen")
            .relative()
            .flex_1()
            .min_w_0()
            .h_full()
            .overflow_hidden()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(10.))
            .when(!active || self.state.failed || cfg!(windows), |d| {
                d.bg(rgb(if active { 0x000000 } else { 0x101010 }))
            });
        if !active {
            stage = stage.child(img(self.logo.clone()).size(px(76.))).child(
                div()
                    .max_w(relative(0.8))
                    .truncate()
                    .text_size(px(22.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(
                        self.tree
                            .as_ref()
                            .map(Tree::root_name)
                            .unwrap_or_else(|| "TreePlay".into()),
                    ),
            );
            if self.tree.is_none() {
                stage = stage.child(
                    button("start")
                        .mt(px(12.))
                        .h(px(38.))
                        .bg(rgb(TEXT))
                        .px(px(18.))
                        .gap(px(9.))
                        .text_color(rgb(0x181818))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(icon("folder", 17., 0x181818))
                        .child("打开文件夹")
                        .on_click(cx.listener(|p, _, _, cx| p.choose(cx))),
                );
            } else {
                stage = stage.child(
                    button("reveal")
                        .px(px(12.))
                        .text_color(rgb(0xbdbdbd))
                        .child(if self.layout.visible {
                            "从右侧选择视频播放"
                        } else {
                            "展开文件树"
                        })
                        .on_click(cx.listener(|p, _, _, cx| {
                            if !p.layout.visible {
                                p.show_sidebar(cx)
                            }
                        })),
                );
            }
        } else if self.state.failed {
            stage = stage.child("无法播放，请检查文件或视频编码");
        } else {
            let canvas_view = div()
                .id("canvas")
                .absolute()
                .inset_0()
                .overflow_hidden()
                .on_click(cx.listener(|p, event: &ClickEvent, w, cx| {
                    // 画面和浮层共享坐标，点击控制栏不能再触发一次画面暂停。
                    if !p.hud || event.position().y < w.viewport_size().height - px(HUD) {
                        p.toggle(cx);
                    }
                }));
            #[cfg(windows)]
            let canvas_view = canvas_view.when_some(self.frame.clone(), |b, frame| {
                let aspect = self.state.aspect;
                b.child(
                    canvas(
                        |_, _, _| (),
                        move |bounds, _, w, _| {
                            let pixels = frame.size(0);
                            let ratio = if aspect > 0. {
                                aspect
                            } else {
                                pixels.width.0 as f32 / pixels.height.0 as f32
                            };
                            let fit =
                                Bounds::centered_at(bounds.center(), fit_video(bounds.size, ratio));
                            let _ = w.paint_image(fit, Corners::default(), frame, 0, false);
                        },
                    )
                    .size_full(),
                )
            });
            stage = stage.child(canvas_view);
            if self.hud {
                stage = stage.child(self.controls(cx))
            }
        }
        if (self.tree.is_none() || !self.layout.visible)
            && let Some(err) = self.error.clone()
        {
            stage = stage.child(err)
        }

        stage
    }
}
