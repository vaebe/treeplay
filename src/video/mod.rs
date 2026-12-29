//! 两端都以秒为单位向界面报告播放状态。
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub use macos::Video;
#[cfg(any(windows, test))]
mod pixels;
#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::Video;

#[repr(C)]
#[derive(Default, Clone, Copy, PartialEq, Debug)]
pub struct State {
    pub time: f64,
    pub duration: f64,
    pub aspect: f32,
    pub playing: bool,
    pub failed: bool,
    pub pending: bool,
    pub ended: bool,
}

impl Video {
    pub fn can_restart(&mut self) -> bool {
        let state = self.state();
        state.failed || state.ended
    }
}
