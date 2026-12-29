use super::{Drag, Player, SPEEDS};
use gpui::{Context, Timer};
use std::{
    path::Path,
    sync::Arc,
    time::{Duration, Instant},
};
use treeplay::video::State;

impl Player {
    pub(super) fn stop_playback(&mut self) {
        self.progress = None;
        self.video.load(None, 1.);
        self.state = State::default();
        self.clear_video();
        self.current = None;
        self.set_title("TreePlay".into());
        self.drag = None;
    }

    fn clear_video(&mut self) {
        #[cfg(windows)]
        {
            self.next_frame = None;
            self.clear_frame = true;
        }
    }

    pub(super) fn play(&mut self, path: Arc<Path>, cx: &mut Context<Self>) {
        self.drag = None;
        self.clear_video();
        self.video.load(Some(&path), SPEEDS[self.speed]);
        self.set_title(
            path.file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned()
                .into(),
        );
        self.current = Some(path);
        self.sync_playback(cx);
    }

    pub(super) fn toggle(&mut self, cx: &mut Context<Self>) {
        if self.current.is_some() && !self.state.failed {
            self.video.toggle();
            self.sync_playback(cx);
        }
    }

    pub(super) fn seek_by(&mut self, seconds: f64, cx: &mut Context<Self>) {
        if self.current.is_none() || self.drag == Some(Drag::Seek) {
            return;
        }
        // 控制栏隐藏时界面时间可能落后，连按时也要以播放器最新的定位为准。
        if let Some(target) = seek_target(self.video.state(), seconds) {
            self.video.seek(target);
            self.show_seek_progress(cx);
            self.sync_playback(cx);
        }
    }

    // 每次操作都从新状态开始，替换 Task 会取消上一次的等待。
    pub(super) fn sync_playback(&mut self, cx: &mut Context<Self>) {
        self.state = self.video.state();
        cx.notify();
        let mut delay = self.poll_interval();
        self.progress = Some(cx.spawn(async move |this, cx| {
            let mut settled = None;
            loop {
                Timer::after(delay).await;
                let Ok(Some(next)) = this.update(cx, |player, cx| {
                    player.refresh_playback(cx);
                    // 暂停或结束后给解码器一点时间交付最后一帧。
                    if player.state.playing || player.state.pending {
                        settled = None;
                    } else if settled.get_or_insert_with(Instant::now).elapsed()
                        >= Duration::from_millis(350)
                    {
                        return None;
                    }
                    Some(player.poll_interval())
                }) else {
                    break;
                };
                delay = next;
            }
        }));
    }

    fn refresh_playback(&mut self, cx: &mut Context<Self>) {
        let previous = self.state;
        self.state = self.video.state();
        #[cfg(windows)]
        if let Some(frame) = self.video.frame() {
            self.next_frame = Some(frame);
            cx.notify();
            return;
        }
        if needs_redraw(previous, self.state, self.hud.visible()) {
            cx.notify();
        }
    }

    #[cfg(windows)]
    fn poll_interval(&self) -> Duration {
        // Windows 由 GPUI 取帧，控制栏隐藏后仍要刷新画面。
        Duration::from_millis(16)
    }

    #[cfg(target_os = "macos")]
    fn poll_interval(&self) -> Duration {
        native_interval(self.state, self.hud.visible())
    }
}

fn seek_target(state: State, seconds: f64) -> Option<f64> {
    if state.failed || !state.duration.is_finite() || state.duration <= 0. {
        return None;
    }
    let target = (state.time + seconds).clamp(0., state.duration);
    (target.is_finite() && target != state.time).then_some(target)
}

fn needs_redraw(old: State, new: State, controls: bool) -> bool {
    old.playing != new.playing
        || old.failed != new.failed
        || old.aspect != new.aspect
        || (controls && (old.time != new.time || old.duration != new.duration))
}

#[cfg(any(target_os = "macos", test))]
fn native_interval(state: State, controls: bool) -> Duration {
    // AVPlayerLayer 独立显示画面。以最高倍速预留一次慢轮询的时间，避免延迟显示结束状态。
    let near_end = state.duration - state.time <= 2.;
    if controls || state.pending || !state.playing || near_end {
        Duration::from_millis(100)
    } else {
        Duration::from_secs(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::player::SEEK_STEP;

    #[test]
    fn arrow_seeks_accumulate_while_paused_and_waiting_for_a_frame() {
        let mut state = State {
            time: 2.5,
            duration: 14.,
            pending: true,
            ..Default::default()
        };
        for expected in [7.5, 12.5, 14.] {
            state.time = seek_target(state, SEEK_STEP).unwrap();
            assert_eq!(state.time, expected);
        }
        assert_eq!(seek_target(state, SEEK_STEP), None);
        for expected in [9., 4., 0.] {
            state.time = seek_target(state, -SEEK_STEP).unwrap();
            assert_eq!(state.time, expected);
        }
        assert_eq!(seek_target(state, -SEEK_STEP), None);
    }

    #[test]
    fn arrow_seeks_ignore_unavailable_video() {
        assert_eq!(seek_target(State::default(), SEEK_STEP), None);
        let failed = State {
            duration: 20.,
            failed: true,
            ..Default::default()
        };
        assert_eq!(seek_target(failed, SEEK_STEP), None);
    }

    #[test]
    fn only_stable_hidden_playback_uses_the_slow_timer() {
        let playing = State {
            duration: 30.,
            playing: true,
            ..Default::default()
        };
        let fast = Duration::from_millis(100);
        assert_eq!(native_interval(playing, false), Duration::from_secs(1));
        assert_eq!(native_interval(playing, true), fast);
        for state in [
            State {
                pending: true,
                ..playing
            },
            State {
                playing: false,
                ..playing
            },
            State {
                duration: 0.,
                ..playing
            },
            State {
                time: 28.,
                ..playing
            },
        ] {
            assert_eq!(native_interval(state, false), fast);
        }
    }

    #[test]
    fn hidden_controls_ignore_progress_but_keep_status_changes() {
        let playing = State {
            playing: true,
            ..Default::default()
        };
        let later = State {
            time: 1.,
            ..playing
        };
        assert!(!needs_redraw(playing, later, false));
        assert!(needs_redraw(playing, later, true));
        assert!(!needs_redraw(playing, playing, true));
        for next in [
            State {
                playing: false,
                ..later
            },
            State {
                failed: true,
                ..later
            },
            State {
                aspect: 1.,
                ..later
            },
        ] {
            assert!(needs_redraw(playing, next, false));
        }
    }
}
