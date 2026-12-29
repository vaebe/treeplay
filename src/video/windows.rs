use super::State;
use gpui::RenderImage;
use std::{
    path::Path,
    sync::Arc,
    time::{Duration, Instant},
};
use viso_media::{VideoEvent, VideoPlayer, VideoSource};

pub struct Video {
    player: Option<VideoPlayer>,
    state: State,
    volume: f32,
    seeking: Option<Instant>,
    large_frame: Vec<u8>,
}

impl Video {
    pub fn new(_window: Option<&gpui::Window>) -> gpui::Result<Self> {
        Ok(Self {
            player: None,
            state: State::default(),
            volume: 0.7,
            seeking: None,
            large_frame: Vec::new(),
        })
    }

    pub fn load(&mut self, path: Option<&Path>, speed: f32) {
        self.player = None;
        self.large_frame = Vec::new();
        self.state = State::default();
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
        // 暂停时定位也要等到新帧，避免停止轮询后停留在旧画面。
        self.state.pending = self.state.aspect == 0.
            || self
                .seeking
                .is_some_and(|t| t.elapsed() < Duration::from_secs(2));
        self.state
    }

    pub fn toggle(&mut self) {
        let playing = self.state().playing;
        if let Some(player) = &mut self.player {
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
            player.seek(Duration::from_secs_f64(target));
            if self.state.ended && target < self.state.duration {
                player.play();
            }
            self.state.ended = false;
            self.seeking = Some(Instant::now());
        }
    }

    pub fn speed(&mut self, speed: f32) {
        if let Some(player) = &mut self.player {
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
        // 限制上传到 GPUI 的纹理大小。大帧复用读回缓冲区，普通帧直接交给 GPUI。
        let (width, height) = scaled_size(frame.width, frame.height);
        let mut image = if (width, height) != (frame.width, frame.height) {
            if !frame.copy_rgba(&mut self.large_frame) {
                return None;
            }
            let source = image::ImageBuffer::<image::Rgba<u8>, _>::from_raw(
                frame.width,
                frame.height,
                self.large_frame.as_slice(),
            )?;
            image::imageops::resize(&source, width, height, image::imageops::FilterType::Nearest)
        } else {
            let mut pixels = Vec::new();
            if !frame.copy_rgba(&mut pixels) {
                return None;
            }
            image::RgbaImage::from_raw(frame.width, frame.height, pixels)?
        };
        self.seeking = None;
        // GPUI 使用 BGRA，系统解码器输出的第四个字节可能未设置。
        for pixel in image.as_chunks_mut::<4>().0 {
            pixel.swap(0, 2);
            pixel[3] = 255;
        }
        Some(Arc::new(RenderImage::new(vec![image::Frame::new(image)])))
    }

    pub fn has_frame(&mut self) -> bool {
        self.frame().is_some()
    }
}

fn scaled_size(w: u32, h: u32) -> (u32, u32) {
    let factor = (1920.0 / f64::from(w.max(h))).min(1.);
    let scale = |n| (f64::from(n) * factor).round().max(1.) as u32;
    (scale(w), scale(h))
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
