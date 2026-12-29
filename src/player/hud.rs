use super::{HUD, Player, TOP};
use gpui::{Context, MouseMoveEvent, Pixels, Point, Timer, Window, px};
use std::time::{Duration, Instant};

const IDLE: Duration = Duration::from_millis(2300);

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Hud {
    Hidden,
    Pinned,
    Until(Instant),
}

impl Hud {
    pub(super) fn visible(self) -> bool {
        self != Self::Hidden
    }

    fn expire(&mut self, now: Instant) -> bool {
        if matches!(*self, Self::Until(deadline) if now >= deadline) {
            *self = Self::Hidden;
            return true;
        }
        false
    }

    fn for_pointer(
        position: Point<Pixels>,
        right: Pixels,
        bottom: Pixels,
        dragging: bool,
        now: Instant,
    ) -> Self {
        if dragging {
            Self::Pinned
        } else if position.x < px(0.)
            || position.x >= right
            || position.y < px(TOP)
            || position.y >= bottom
        {
            Self::Hidden
        } else if position.y >= bottom - px(HUD) {
            Self::Pinned
        } else {
            Self::Until(now + IDLE)
        }
    }
}

impl Player {
    pub(super) fn pointer_moved(
        &mut self,
        e: &MouseMoveEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.current.is_none() {
            return;
        }
        if self.drag.is_some() {
            self.drag_to(e.position.x, cx);
        }
        self.update_hud(e.position, window, cx);
    }

    pub(super) fn update_hud(
        &mut self,
        position: Point<Pixels>,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let size = window.viewport_size();
        let right = size.width - px(self.sidebar_width(window));
        let next = Hud::for_pointer(
            position,
            right,
            size.height,
            self.drag.is_some(),
            Instant::now(),
        );
        // 隐藏时 Mac 只做低频检查。鼠标唤起控制栏时立刻刷新进度。
        #[cfg(target_os = "macos")]
        let refresh = !self.hud.visible() && next.visible() && self.state.playing;
        self.set_hud(next, cx);
        #[cfg(target_os = "macos")]
        if refresh {
            self.sync_playback(cx);
        }
    }

    pub(super) fn show_seek_progress(&mut self, cx: &mut Context<Self>) {
        if self.hud != Hud::Pinned {
            self.set_hud(Hud::Until(Instant::now() + IDLE), cx);
        }
    }

    pub(super) fn reset_hud(&mut self) {
        self.hide_task = None;
        self.hud = Hud::Hidden;
    }

    pub(super) fn set_hud(&mut self, next: Hud, cx: &mut Context<Self>) {
        let previous = std::mem::replace(&mut self.hud, next);
        if previous.visible() != next.visible() {
            cx.notify();
        }
        let Hud::Until(mut deadline) = next else {
            self.hide_task = None;
            return;
        };
        // 移动鼠标只推迟截止时间。暂停后进度轮询会结束，隐藏任务独立休眠到截止时间。
        if matches!(previous, Hud::Until(_)) {
            return;
        }
        self.hide_task = Some(cx.spawn(async move |this, cx| {
            loop {
                Timer::after(deadline.saturating_duration_since(Instant::now())).await;
                let result = this.update(cx, |p, cx| {
                    if p.hud.expire(Instant::now()) {
                        cx.notify();
                    }
                    p.hud
                });
                let Ok(Hud::Until(until)) = result else { break };
                deadline = until;
            }
        }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::point;

    #[test]
    fn idle_timeout_follows_the_last_move() {
        let start = Instant::now();
        let moved = start + Duration::from_secs(2);
        let mut hud = Hud::for_pointer(point(px(20.), px(120.)), px(864.), px(531.), false, moved);
        assert!(hud.visible());
        assert!(!hud.expire(start + IDLE));
        assert!(hud.expire(moved + IDLE));
        assert!(!hud.visible());
    }

    #[test]
    fn hover_and_drag_pin_controls() {
        let now = Instant::now();
        let position =
            |x, y, drag| Hud::for_pointer(point(px(x), px(y)), px(864.), px(531.), drag, now);
        assert_eq!(position(864., 490., false), Hud::Hidden);
        assert_eq!(position(300., TOP - 1., false), Hud::Hidden);
        for mut hud in [position(300., 490., false), position(900., 200., true)] {
            assert!(!hud.expire(now + IDLE));
            assert!(hud.visible());
        }
    }
}
