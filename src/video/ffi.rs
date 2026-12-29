//! 动态加载随应用分发的 LibVLC 3。Api 持有所有函数指针依赖的动态库。
use libloading::Library;
use std::ffi::{c_char, c_int, c_uint, c_void};

pub(super) const IDLE: c_int = 0;
pub(super) const OPENING: c_int = 1;
pub(super) const BUFFERING: c_int = 2;
pub(super) const PLAYING: c_int = 3;
pub(super) const STOPPED: c_int = 5;
pub(super) const ENDED: c_int = 6;
pub(super) const ERROR: c_int = 7;

pub(super) type Handle = *mut c_void;
type Setup =
    unsafe extern "C" fn(*mut Handle, *mut c_char, *mut u32, *mut u32, *mut u32, *mut u32) -> u32;
type Lock = unsafe extern "C" fn(Handle, *mut Handle) -> Handle;
type Unlock = unsafe extern "C" fn(Handle, Handle, *const Handle);
type Cleanup = unsafe extern "C" fn(Handle);

macro_rules! vlc_api {
    ($($name:ident ($($arg:ty),*) $(-> $ret:ty)?;)+) => {
        pub(super) struct Api {
            $(pub(super) $name: unsafe extern "C" fn($($arg),*) $(-> $ret)?,)+
            pub(super) _library: Library,
        }
        impl Api {
            pub(super) fn open() -> gpui::Result<Self> {
                let exe = std::env::current_exe()?;
                let dir = exe.parent().unwrap();
                #[cfg(target_os = "macos")]
                let path = dir.join("lib/libvlc.dylib");
                #[cfg(windows)]
                let path = dir.join("libvlc.dll");
                // 只加载应用自带库，函数指针的生命周期由 Api 持有的库保证。
                unsafe {
                    let lib = Library::new(path)?;
                    Ok(Self {
                        $($name: *lib.get(concat!("libvlc_", stringify!($name), "\0").as_bytes())?,)+
                        _library: lib,
                    })
                }
            }
        }
    }
}

vlc_api! {
    new(c_int, *const *const c_char) -> Handle;
    release(Handle);
    media_new_path(Handle, *const c_char) -> Handle;
    media_release(Handle);
    media_player_new(Handle) -> Handle;
    media_player_release(Handle);
    media_player_set_media(Handle, Handle);
    media_player_play(Handle) -> c_int;
    media_player_stop(Handle);
    media_player_set_pause(Handle, c_int);
    media_player_get_state(Handle) -> c_int;
    video_get_size(Handle, c_uint, *mut u32, *mut u32) -> c_int;
    media_player_get_length(Handle) -> i64;
    media_player_get_time(Handle) -> i64;
    media_player_set_time(Handle, i64);
    media_player_set_rate(Handle, f32) -> c_int;
    audio_set_volume(Handle, c_int) -> c_int;
    video_set_callbacks(Handle, Lock, Unlock, Option<unsafe extern "C" fn(Handle, Handle)>, Handle);
    video_set_format_callbacks(Handle, Setup, Cleanup);
}
