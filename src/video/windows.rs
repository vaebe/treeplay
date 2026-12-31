use super::{State, pixels};
use gpui::RenderImage;
use std::{
    path::Path,
    sync::Arc,
    time::{Duration, Instant},
};
use viso_media::{VideoEvent, VideoPlayer, VideoSource};

struct PendingSeek {
    target: Duration,
    started: Instant,
    speed: Option<f32>,
}

pub struct Video {
    player: Option<VideoPlayer>,
    state: State,
    volume: f32,
    paused_by_user: bool,
    seeking: Option<PendingSeek>,
    large_frame: Vec<u8>,
}

impl Video {
    pub fn new(_window: Option<&gpui::Window>) -> gpui::Result<Self> {
        Ok(Self {
            player: None,
            state: State::default(),
            volume: 0.7,
            paused_by_user: false,
            seeking: None,
            large_frame: Vec::new(),
        })
    }

    pub fn load(&mut self, path: Option<&Path>, speed: f32) {
        self.player = None;
        self.large_frame = Vec::new();
        self.state = State::default();
        self.paused_by_user = false;
        self.seeking = None;
        let Some(path) = path else { return };
        let Ok(mut player) = VideoPlayer::open(&VideoSource::File(path.to_owned())) else {
            self.state.failed = true;
            return;
        };
        player.set_volume(self.volume);
        player.set_rate(speed);
        player.play();
        self.player = Some(player);
        self.state.pending = true;
    }

    pub fn state(&mut self) -> State {
        let Some(player) = self.player.as_mut() else {
            return self.state;
        };
        while let Some(event) = player.poll() {
            match event {
                VideoEvent::Ready(info) if info.width > 0 && info.height > 0 => {
                    self.state.duration = info.duration.unwrap_or_default().as_secs_f64();
                    self.state.aspect = info.width as f32 / info.height as f32;
                }
                VideoEvent::Ready(_) | VideoEvent::Failed(_) => {
                    self.player = None;
                    self.state = State {
                        failed: true,
                        ..State::default()
                    };
                    return self.state;
                }
                VideoEvent::Ended => self.state.ended = true,
                VideoEvent::Waiting(_) => {}
            }
        }
        self.state.playing = player.is_playing();
        self.state.time = if self.state.ended {
            self.state.duration
        } else {
            player.position().as_secs_f64()
        };
        // 片尾或重复定位到同一帧时可能没有新画面，沿用原来的等待上限。
        if self
            .seeking
            .as_ref()
            .is_some_and(|seek| seek.started.elapsed() >= Duration::from_secs(2))
        {
            self.finish_seek();
        }
        self.state.pending = self.state.aspect == 0. || self.seeking.is_some();
        self.state
    }

    fn finish_seek(&mut self) {
        if let Some(speed) = self.seeking.take().and_then(|seek| seek.speed) {
            self.speed(speed);
        }
    }

    pub fn toggle(&mut self) {
        let playing = self.state().playing;
        if let Some(player) = &mut self.player {
            self.paused_by_user = playing;
            if playing {
                player.pause();
            } else {
                self.state.ended = false;
                player.play();
            }
        }
    }

    pub fn seek(&mut self, seconds: f64) {
        if !seconds.is_finite() || self.state().duration <= 0. {
            return;
        }
        if let Some(player) = &mut self.player {
            let target = seconds.clamp(0., self.state.duration);
            let position = Duration::from_secs_f64(target);
            player.seek(position);
            // 暂停时快进到片尾再后退，保留用户的暂停状态。
            if self.state.ended && !self.paused_by_user && target < self.state.duration {
                player.play();
            }
            self.state.ended = false;
            self.seeking = Some(PendingSeek {
                target: position,
                started: Instant::now(),
                speed: self.seeking.take().and_then(|seek| seek.speed),
            });
        }
    }

    pub fn speed(&mut self, speed: f32) {
        // 跳转和调速都是异步请求，连续操作只保留最后一次调速。
        if let Some(seek) = &mut self.seeking {
            seek.speed = Some(speed);
        } else if let Some(player) = &mut self.player {
            player.set_rate(speed);
        }
    }

    pub fn volume(&mut self, volume: f32) {
        self.volume = volume;
        if let Some(player) = &mut self.player {
            player.set_volume(volume);
        }
    }

    pub fn frame(&mut self) -> Option<Arc<RenderImage>> {
        let frame = self.player.as_mut()?.frame()?;
        let source = (frame.width, frame.height);
        let target = pixels::scaled_size(frame.width, frame.height);
        let mut bytes = Vec::new();
        let buffer = if target == source {
            &mut bytes
        } else {
            &mut self.large_frame
        };
        if !frame.copy_rgba(buffer) {
            return None;
        }
        // viso-media 不暴露定位完成事件。用帧时间排除跳转前排队的旧画面。
        if self
            .seeking
            .as_ref()
            .is_some_and(|seek| frame.time.abs_diff(seek.target) <= Duration::from_millis(250))
        {
            self.finish_seek();
        }
        if target == source {
            pixels::convert_in_place(&mut bytes);
        } else {
            bytes = pixels::downsample_bgra(&self.large_frame, source, target);
        }
        let image = image::RgbaImage::from_raw(target.0, target.1, bytes)?;
        Some(Arc::new(RenderImage::new(vec![image::Frame::new(image)])))
    }

    pub fn has_frame(&mut self) -> bool {
        self.frame().is_some()
    }
}
