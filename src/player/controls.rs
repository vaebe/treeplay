use super::{Drag, HUD, Player, SPEEDS, TEXT, button, icon};
use gpui::{prelude::*, *};

fn clock(seconds: f64) -> String {
    let n = seconds.max(0.) as u64;
    if n >= 3600 {
        format!("{}:{:02}:{:02}", n / 3600, n / 60 % 60, n % 60)
    } else {
        format!("{:02}:{:02}", n / 60, n % 60)
    }
}

impl Player {
    fn set_volume(&mut self, volume: f32, cx: &mut Context<Self>) {
        if volume == self.volume {
            return;
        }
        self.volume = volume;
        if volume > 0. {
            self.last_volume = volume;
        }
        self.video.volume(volume);
        cx.notify();
    }

    pub(super) fn drag_to(&mut self, x: Pixels, cx: &mut Context<Self>) {
        let Some(kind) = self.drag else { return };
        let area = if kind == Drag::Seek {
            self.seek_area.get()
        } else {
            self.volume_area.get()
        };
        if area.size.width <= px(0.) {
            return;
        }
        let ratio = (f32::from(x - area.origin.x) / f32::from(area.size.width)).clamp(0., 1.);
        match kind {
            Drag::Volume => self.set_volume(ratio, cx),
            Drag::Seek => {
                self.preview = f64::from(ratio) * self.state.duration;
                cx.notify();
            }
        }
    }

    pub(super) fn finish_drag(
        &mut self,
        e: &MouseUpEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.drag.is_none() {
            return;
        }
        self.drag_to(e.position.x, cx);
        if self.drag.take() == Some(Drag::Seek) {
            self.video.seek(self.preview);
            self.sync_playback(cx);
        }
        self.update_hud(e.position, window, cx);
    }

    fn slider(&self, kind: Drag, ratio: f32, cx: &mut Context<Self>) -> impl IntoElement {
        let (id, area) = if kind == Drag::Seek {
            ("progress", self.seek_area.clone())
        } else {
            ("volume", self.volume_area.clone())
        };
        let bar = canvas(
            move |bounds, _, _| area.set(bounds),
            move |b, _, w, _| {
                let width = b.size.width * ratio.clamp(0., 1.);
                let y = b.center().y - px(2.);
                let rect = |length| Bounds::new(point(b.origin.x, y), size(length, px(4.)));
                w.paint_quad(fill(rect(b.size.width), rgb(0x666666)).corner_radii(px(2.)));
                if width > px(0.) {
                    w.paint_quad(fill(rect(width), rgb(0xf7f7f7)).corner_radii(px(2.)))
                }
                let handle = Bounds::centered_at(
                    point(b.origin.x + width, b.center().y),
                    size(px(11.), px(11.)),
                );
                w.paint_quad(fill(handle, rgb(TEXT)).corner_radii(px(6.)));
            },
        )
        .size_full();
        div()
            .id(id)
            .h(px(21.))
            .px(px(6.))
            .cursor_pointer()
            .when(kind == Drag::Volume, |b| b.w(px(86.)))
            .when(kind == Drag::Seek, |b| b.w_full())
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, e: &MouseDownEvent, _, cx| {
                    this.drag = Some(kind);
                    this.set_hud(super::Hud::Pinned, cx);
                    this.drag_to(e.position.x, cx)
                }),
            )
            .child(bar)
    }

    pub(super) fn controls(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.state;
        let t = if self.drag == Some(Drag::Seek) {
            self.preview
        } else {
            state.time
        };
        let ratio = if state.duration > 0. {
            (t / state.duration) as f32
        } else {
            0.
        };
        let play = button("toggle")
            .w(px(34.))
            .child(icon(
                if state.playing { "pause" } else { "play" },
                21.,
                TEXT,
            ))
            .on_click(cx.listener(|this, _, _, cx| this.toggle(cx)));
        let speed = button("speed")
            .w(px(55.))
            .h(px(27.))
            .text_size(px(12.))
            .font_weight(FontWeight::MEDIUM)
            .text_color(rgb(0xffffff))
            .child(format!("{}×", SPEEDS[self.speed]))
            .on_click(cx.listener(|this, _, _, cx| {
                this.speed = (this.speed + 1) % SPEEDS.len();
                this.video.speed(SPEEDS[this.speed]);
                cx.notify();
            }));
        let volume = div()
            .flex()
            .items_center()
            .gap(px(6.))
            .child(
                button("sound-button")
                    .w(px(30.))
                    .on_click(cx.listener(|p, _, _, cx| {
                        let volume = if p.volume == 0. { p.last_volume } else { 0. };
                        p.set_volume(volume, cx);
                    }))
                    .child(icon(
                        if self.volume == 0. { "mute" } else { "sound" },
                        18.,
                        TEXT,
                    )),
            )
            .child(self.slider(Drag::Volume, self.volume, cx));
        let stamp = |seconds| {
            div()
                .text_size(px(12.))
                .text_color(rgb(0xdadada))
                .flex_shrink_0()
                .child(clock(seconds))
        };
        let tools = div()
            .w_full()
            .flex()
            .items_center()
            .gap(px(9.))
            .h(px(38.))
            .child(play)
            .child(stamp(t))
            .child(div().text_color(rgb(0x999999)).child("/"))
            .child(stamp(state.duration))
            .child(div().flex_1())
            .child(speed)
            .child(volume);
        #[cfg(windows)]
        let tools = tools.when(!self.layout.visible, |b| b.child(self.sidebar_button(cx)));
        div()
            .id("hud")
            .absolute()
            .bottom_0()
            .left_0()
            .w_full()
            .h(px(HUD + 32.))
            .pt(px(32.))
            .px(px(16.))
            .bg(linear_gradient(
                180.,
                linear_color_stop(rgba(0x00000000), 0.),
                linear_color_stop(rgba(0x000000ef), 1.),
            ))
            .flex()
            .flex_col()
            .child(self.slider(Drag::Seek, ratio, cx))
            .child(tools)
    }
}

#[cfg(test)]
mod tests {
    use super::clock;

    #[test]
    fn time_labels() {
        assert_eq!(clock(0.), "00:00");
        assert_eq!(clock(3599.95), "59:59");
        assert_eq!(clock(3600.), "1:00:00");
    }
}
