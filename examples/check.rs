// 在和正式程序相同的目录运行，验证压缩包中确实包含解码 MP4 所需的插件。
use std::{
    path::Path,
    thread::sleep,
    time::{Duration, Instant},
};
use treeplay::video;

fn main() {
    unsafe { video::init_plugins() }
    if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--build-cache")) {
        video::Video::create(video::OutputMode::BuildCache).unwrap();
        return;
    }
    let mut player = video::Video::create(video::OutputMode::Buffered).unwrap();
    let sample = std::env::args_os().nth(1).expect("缺少样片路径");
    player.load(Some(Path::new(&sample)), 1.);
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(20) {
        sleep(Duration::from_millis(50));
        let state = player.state();
        assert!(!state.failed, "解码失败");
        if state.duration > 0. && state.time > 0. && player.frames.try_recv().is_ok() {
            assert!(!player.can_restart(), "播放中误判为已结束");
            println!("LibVLC OK: {state:?}");
            return;
        }
    }
    panic!("未收到可播放的视频帧");
}
