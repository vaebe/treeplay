// 使用与应用相同的播放器，验证能解码出视频帧并推进播放时间。
use std::{
    path::Path,
    time::{Duration, Instant},
};
use treeplay::video::Video;

fn wait_for_frame() {
    #[cfg(windows)]
    std::thread::sleep(Duration::from_millis(20));
    #[cfg(target_os = "macos")]
    {
        // 无窗口检查也需要主线程处理 AVFoundation 的异步回调。
        use std::ffi::c_void;
        #[link(name = "CoreFoundation", kind = "framework")]
        unsafe extern "C" {
            static kCFRunLoopDefaultMode: *const c_void;
            fn CFRunLoopRunInMode(mode: *const c_void, seconds: f64, once: u8) -> i32;
        }
        unsafe {
            CFRunLoopRunInMode(kCFRunLoopDefaultMode, 0.02, 0);
        }
    }
}

fn main() {
    let sample = std::env::args_os().nth(1).expect("缺少样片路径");
    let mut player = Video::new(None).unwrap();
    player.volume(0.);
    player.load(Some(Path::new(&sample)), 1.);
    let start = Instant::now();
    let mut decoded = false;
    while start.elapsed() < Duration::from_secs(20) {
        wait_for_frame();
        let state = player.state();
        assert!(!state.failed, "解码失败");
        decoded |= player.has_frame();
        if decoded && state.duration > 0. && state.time > 0. && state.playing {
            assert!(!player.can_restart(), "播放中误判为已结束");
            println!("MP4 OK {state:?}");
            return;
        }
    }
    panic!("未收到可播放的视频帧");
}
