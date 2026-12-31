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
            if std::env::args_os().nth(2).as_deref() == Some("--seek-speed".as_ref()) {
                check_seek_speed(&mut player, state.duration);
            }
            return;
        }
    }
    panic!("未收到可播放的视频帧");
}

// 可选的真实解码回归检查。使用带音轨的课程更容易复现跳转后时钟停住的问题。
fn check_seek_speed(player: &mut Video, duration: f64) {
    assert!(duration > 9., "跳转检查需要至少 9 秒的视频");
    let start = (duration - 2.).min(22.);
    for _ in 0..4 {
        player.speed(1.75);
        player.seek(start);
        wait_until_moving(player, start);

        let target = player.state().time - 5.;
        player.seek(target);
        player.speed(2.);
        let (time, clock) = wait_until_moving(player, target);
        while clock.elapsed() < Duration::from_millis(750) {
            wait_for_frame();
            player.has_frame();
        }
        let rate = (player.state().time - time) / clock.elapsed().as_secs_f64();
        assert!((1.8..=2.2).contains(&rate), "跳转后实测倍速 {rate:.3}×");
        println!("seek + speed OK {rate:.3}×");
    }
}

fn wait_until_moving(player: &mut Video, target: f64) -> (f64, Instant) {
    let start = Instant::now();
    loop {
        wait_for_frame();
        player.has_frame();
        let state = player.state();
        assert!(
            !state.failed && start.elapsed().as_secs() < 5,
            "跳转后未恢复播放 {state:?}"
        );
        if !state.pending && (0.25..1.75).contains(&(state.time - target)) {
            return (state.time, Instant::now());
        }
    }
}
