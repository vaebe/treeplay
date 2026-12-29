use super::{MUTED, PANEL, Player, TEXT, TOP, button, icon};
use gpui::{prelude::*, *};

impl Player {
    pub(super) fn titlebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let center = div()
            .id("title")
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .justify_center()
            .items_center()
            .gap(px(7.))
            .window_control_area(WindowControlArea::Drag)
            .on_mouse_down(MouseButton::Left, |e, w, _| {
                if e.click_count == 2 {
                    w.titlebar_double_click();
                } else {
                    unsafe extern "C" {
                        fn treeplay_drag_window();
                    }
                    unsafe { treeplay_drag_window() }
                }
            })
            .child(img(self.logo.clone()).size(px(23.)).flex_shrink_0())
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(self.title.clone()),
            )
            .when(self.current.is_some(), |b| {
                b.child(
                    div()
                        .flex_shrink_0()
                        .text_color(rgb(MUTED))
                        .child("–  TreePlay"),
                )
            });
        let right = div()
            .flex()
            .items_center()
            .justify_end()
            .pr(px(10.))
            .w(px(90.))
            .child(
                button("sidebar")
                    .w(px(34.))
                    .h(px(29.))
                    .when(self.layout.visible && self.tree.is_some(), |b| {
                        b.bg(rgb(0x303030))
                    })
                    .child(icon(
                        if self.tree.is_some() {
                            "sidebar"
                        } else {
                            "folder"
                        },
                        20.,
                        TEXT,
                    ))
                    .on_click(cx.listener(|p, _, _, cx| p.show_sidebar(cx))),
            );
        div()
            .w_full()
            .flex()
            .h(px(TOP))
            .bg(rgb(PANEL))
            .items_center()
            .flex_shrink_0()
            .border_b_1()
            .border_color(rgb(0x303030))
            .child(div().w(px(90.)))
            .child(center)
            .child(right)
    }
}
