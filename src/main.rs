#![cfg_attr(windows, windows_subsystem = "windows")]

mod icons;
mod player;

use gpui::*;
use player::{Player, default_size};
use treeplay::video::Video;

actions!(
    treeplay,
    [Quit, Open, Toggle, SeekBackward, SeekForward, Close]
);

fn main() {
    Application::new().with_assets(icons::Icons).run(|cx| {
        cx.on_action(|_: &Quit, cx| cx.quit());
        cx.bind_keys([
            KeyBinding::new("cmd-q", Quit, None),
            KeyBinding::new(if cfg!(windows) { "ctrl-w" } else { "cmd-w" }, Close, None),
            KeyBinding::new(if cfg!(windows) { "ctrl-o" } else { "cmd-o" }, Open, None),
            KeyBinding::new("space", Toggle, None),
            KeyBinding::new("left", SeekBackward, None),
            KeyBinding::new("right", SeekForward, None),
        ]);
        #[cfg(target_os = "macos")]
        cx.set_menus(vec![
            Menu {
                name: "TreePlay".into(),
                items: vec![MenuItem::action("退出 TreePlay", Quit)],
            },
            Menu {
                name: "文件".into(),
                items: vec![
                    MenuItem::action("打开文件夹…", Open),
                    MenuItem::action("关闭窗口", Close),
                ],
            },
        ]);
        cx.on_window_closed(|cx| {
            if cx.windows().is_empty() {
                cx.quit()
            }
        })
        .detach();
        let mut bounds = Bounds::centered(None, default_size(true), cx);
        // 半点坐标会让 AppKit 取整时多出一行或一列。
        bounds.origin = point(bounds.origin.x.round(), bounds.origin.y.round());
        let options = WindowOptions {
            #[cfg(target_os = "macos")]
            window_background: WindowBackgroundAppearance::Transparent,
            titlebar: Some(TitlebarOptions {
                title: Some("TreePlay".into()),
                appears_transparent: cfg!(target_os = "macos"),
                traffic_light_position: Some(point(px(16.), px(16.))),
            }),
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            window_min_size: Some(size(px(745.), px(390.))),
            ..Default::default()
        };

        cx.open_window(options, |window, cx| {
            let video = Video::new(Some(window)).expect("无法初始化系统播放器");
            cx.new(|cx| Player::new(window, cx, video))
        })
        .unwrap();
        cx.activate(true);
    });
}
