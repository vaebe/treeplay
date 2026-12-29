mod ffi;
mod frames;

use ffi::{Api, Handle};
use frames::{Frames, cleanup, lock, setup, unlock};
use gpui::RenderImage;
use std::{
    ffi::CString,
    path::Path,
    ptr,
    sync::Arc,
    time::{Duration, Instant},
};

fn plugins_dir() -> std::path::PathBuf {
    let exe = std::env::current_exe().expect("读取应用目录");
    let bin = exe.parent().unwrap();
    #[cfg(target_os = "macos")]
    if bin.ends_with("Contents/MacOS") {
        return bin.parent().unwrap().join("Resources/plugins");
    }
    bin.join("plugins")
}

/// 设置随应用打包的插件目录。
///
/// # Safety
/// 必须在单线程启动阶段调用，其他线程不能同时读写进程环境。
pub unsafe fn init_plugins() {
    unsafe { std::env::set_var("VLC_PLUGIN_PATH", plugins_dir()) }
}

#[derive(Default, Clone, Copy, PartialEq, Debug)]
pub struct State {
    pub time: f64,
    pub duration: f64,
    pub aspect: f32,
    pub playing: bool,
    pub failed: bool,
    pub pending: bool,
}

#[derive(PartialEq)]
pub enum OutputMode {
    #[cfg(target_os = "macos")]
    Native,
    // Windows 和打包时的无窗口解码检查共用内存输出。
    Buffered,
    BuildCache,
}

pub struct Video {
    #[cfg(target_os = "macos")]
    surface: Handle,
    api: Api,
    instance: Handle,
    player: Handle,
    // 回调拿到的是这个 Box 内部的稳定地址，先停播并释放播放器，再释放 Box。
    _sender: Box<Frames>,
    pub frames: async_channel::Receiver<Arc<RenderImage>>,
    volume: f32,
    speed: f32,
    failed: bool,
    paused: bool,
    seek: Option<(f64, Instant)>,
}

impl Video {
    #[cfg(target_os = "macos")]
    pub fn native(window: &gpui::Window) -> gpui::Result<Self> {
        use raw_window_handle::{HasWindowHandle, RawWindowHandle};
        let RawWindowHandle::AppKit(handle) = HasWindowHandle::window_handle(window)
            .map_err(|e| std::io::Error::other(e.to_string()))?
            .as_raw()
        else {
            return Err(std::io::Error::other("无法获取窗口").into());
        };
        let mut video = Self::create(OutputMode::Native)?;
        unsafe {
            let bind = video
                .api
                ._library
                .get::<unsafe extern "C" fn(Handle, Handle)>(
                    b"libvlc_media_player_set_nsobject\0",
                )?;
            video.surface = treeplay_surface(handle.ns_view.as_ptr());
            bind(video.player, video.surface);
        }
        Ok(video)
    }

    #[cfg(target_os = "macos")]
    pub fn resize(
        &self,
        stage: gpui::Size<gpui::Pixels>,
        fit: gpui::Size<gpui::Pixels>,
        surface: gpui::Size<gpui::Pixels>,
        foreground: bool,
    ) {
        unsafe {
            treeplay_resize(
                self.surface,
                stage.width.into(),
                stage.height.into(),
                fit.width.into(),
                fit.height.into(),
                surface.width.into(),
                surface.height.into(),
                foreground,
            )
        }
    }

    pub fn create(mode: OutputMode) -> gpui::Result<Self> {
        let api = Api::open()?;
        // 安装包自带与当前插件集配套的索引，启动时不再逐个加载动态库。
        let cached = plugins_dir().join("plugins.dat").is_file();
        let plugins = if mode == OutputMode::BuildCache {
            c"--reset-plugins-cache"
        } else if cached {
            c"--no-plugins-scan"
        } else {
            c"--no-plugins-cache"
        };
        let args = [
            c"--ignore-config",
            c"--no-video-title-show",
            c"--no-osd",
            c"--no-snapshot-preview",
            plugins,
            c"--no-sub-autodetect-file",
        ];
        let argv = args.map(|arg| arg.as_ptr());
        unsafe {
            let instance = (api.new)(argv.len() as i32, argv.as_ptr());
            if instance.is_null() {
                return Err(std::io::Error::other("LibVLC 初始化失败").into());
            }
            let player = (api.media_player_new)(instance);
            if player.is_null() {
                (api.release)(instance);
                return Err(std::io::Error::other("播放器创建失败").into());
            }
            let (tx, frames) = async_channel::bounded(1);
            let mut sender = Box::new(tx);
            if mode == OutputMode::Buffered {
                (api.video_set_callbacks)(
                    player,
                    lock,
                    unlock,
                    None,
                    ptr::from_mut(&mut *sender).cast(),
                );
                (api.video_set_format_callbacks)(player, setup, cleanup);
            }
            Ok(Self {
                #[cfg(target_os = "macos")]
                surface: ptr::null_mut(),
                api,
                instance,
                player,
                _sender: sender,
                frames,
                volume: 0.7,
                speed: 1.,
                failed: false,
                paused: false,
                seek: None,
            })
        }
    }

    pub fn load(&mut self, path: Option<&Path>, speed: f32) {
        self.seek = None;
        self.failed = false;
        self.paused = false;
        self.speed = speed;
        unsafe {
            (self.api.media_player_stop)(self.player);
            (self.api.media_player_set_media)(self.player, ptr::null_mut());
            let _ = self.frames.try_recv();
            let Some(path) = path else { return };
            let Ok(name) = CString::new(path.to_string_lossy().as_bytes()) else {
                self.failed = true;
                return;
            };
            let media = (self.api.media_new_path)(self.instance, name.as_ptr());
            if media.is_null() {
                self.failed = true;
                return;
            }
            (self.api.media_player_set_media)(self.player, media);
            (self.api.media_release)(media);
            self.start();
        }
    }

    fn start(&mut self) {
        self.paused = false;
        self.failed = unsafe { (self.api.media_player_play)(self.player) < 0 };
        self.speed(self.speed);
        self.volume(self.volume);
    }

    // 直接查询播放器，避免在刷新进度前点击已播完的文件时读到旧状态。
    pub fn can_restart(&self) -> bool {
        let status = unsafe { (self.api.media_player_get_state)(self.player) };
        self.failed || matches!(status, ffi::STOPPED | ffi::ENDED | ffi::ERROR)
    }

    pub fn toggle(&mut self) {
        if self.can_restart() {
            unsafe { (self.api.media_player_stop)(self.player) };
            self.start();
        } else {
            self.paused = !self.paused;
            unsafe { (self.api.media_player_set_pause)(self.player, self.paused.into()) };
        }
    }

    pub fn seek(&mut self, seconds: f64) {
        if unsafe { (self.api.media_player_get_state)(self.player) } == ffi::ENDED {
            unsafe { (self.api.media_player_stop)(self.player) };
            self.start();
        }
        unsafe { (self.api.media_player_set_time)(self.player, (seconds * 1000.) as i64) };
        self.seek = Some((seconds, Instant::now()));
    }

    pub fn volume(&mut self, volume: f32) {
        self.volume = volume;
        unsafe { (self.api.audio_set_volume)(self.player, (volume * 100.).round() as i32) };
    }

    pub fn speed(&mut self, speed: f32) {
        self.speed = speed;
        unsafe { (self.api.media_player_set_rate)(self.player, speed) };
    }

    pub fn state(&mut self) -> State {
        let p = self.player;
        let (status, duration, mut time) = unsafe {
            (
                (self.api.media_player_get_state)(p),
                (self.api.media_player_get_length)(p).max(0) as f64 / 1000.,
                (self.api.media_player_get_time)(p).max(0) as f64 / 1000.,
            )
        };
        // 用视频可见尺寸计算比例，排除解码器为对齐添加的扫描行。
        let (mut width, mut height) = (0, 0);
        let aspect = if unsafe { (self.api.video_get_size)(p, 0, &mut width, &mut height) } == 0
            && width > 0
            && height > 0
        {
            width as f32 / height as f32
        } else {
            0.
        };
        let failed = self.failed || status == ffi::ERROR;
        if status == ffi::ENDED {
            time = duration;
        }
        if let Some((goal, started)) = self.seek {
            if (time - goal).abs() < 0.24
                || started.elapsed() > Duration::from_millis(900)
                || failed
            {
                self.seek = None
            } else {
                time = goal
            }
        }
        State {
            time,
            duration,
            aspect,
            failed,
            playing: !failed
                && !self.paused
                && matches!(status, ffi::OPENING | ffi::BUFFERING | ffi::PLAYING),
            pending: !failed
                && (matches!(status, ffi::IDLE | ffi::OPENING | ffi::BUFFERING)
                    || self.seek.is_some()),
        }
    }
}

#[cfg(target_os = "macos")]
unsafe extern "C" {
    fn treeplay_surface(view: Handle) -> Handle;
    fn treeplay_remove(view: Handle);
    fn treeplay_resize(
        view: Handle,
        width: f64,
        height: f64,
        video_width: f64,
        video_height: f64,
        surface_width: f64,
        surface_height: f64,
        foreground: bool,
    );
}

impl Drop for Video {
    fn drop(&mut self) {
        unsafe {
            (self.api.media_player_stop)(self.player);
            (self.api.media_player_release)(self.player);
            (self.api.release)(self.instance);
            #[cfg(target_os = "macos")]
            if !self.surface.is_null() {
                treeplay_remove(self.surface);
            }
        }
    }
}
