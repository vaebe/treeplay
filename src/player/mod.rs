mod controls;
mod layout;
mod sidebar;
mod stage;
mod titlebar;

use crate::{Close, Open, Toggle, icons::icon};
use gpui::{prelude::*, *};
use layout::SidebarLayout;
pub(crate) use layout::default_size;
use std::{
    cell::Cell,
    collections::HashMap,
    path::PathBuf,
    rc::Rc,
    sync::Arc,
    time::{Duration, Instant},
};
use treeplay::{
    tree::Tree,
    video::{self, Video},
};

const TEXT: u32 = 0xf2f2f2;
const MUTED: u32 = 0xa1a1a4;
const PANEL: u32 = 0x181818;
const SPEEDS: [f32; 6] = [1., 1.25, 1.5, 1.75, 2., 0.75];
const IDLE: Duration = Duration::from_millis(2300);
const TOP: f32 = 45.;
const HUD: f32 = 80.;

#[derive(PartialEq, Copy, Clone)]
enum Drag {
    Seek,
    Volume,
}

type Area = Rc<Cell<Bounds<Pixels>>>;

pub(crate) struct Player {
    video: Video,
    state: video::State,
    #[cfg(windows)]
    frame: Option<Arc<RenderImage>>,
    #[cfg(windows)]
    next_frame: Option<Arc<RenderImage>>,
    #[cfg(windows)]
    clear_frame: bool,
    progress: Option<Task<()>>,
    open_task: Option<Task<()>>,
    expanding: HashMap<PathBuf, Task<()>>,
    focus: FocusHandle,
    tree: Option<Tree>,
    layout: SidebarLayout,
    current: Option<PathBuf>,
    title: SharedString,
    title_changed: bool,
    error: Option<String>,
    volume: f32,
    last_volume: f32,
    speed: usize,
    seek_area: Area,
    volume_area: Area,
    drag: Option<Drag>,
    preview: f64,
    scroll: UniformListScrollHandle,
    hud: bool,
    pointer: Option<(Instant, bool)>,
    logo: Arc<Image>,
}

fn button(id: &'static str) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .h(px(32.))
        .rounded(px(6.))
        .cursor_pointer()
        .hover(move |b| b.bg(rgb(if id == "start" { 0xdadada } else { 0x363636 })))
}

impl Player {
    pub(crate) fn new(window: &mut Window, cx: &mut Context<Self>, video: Video) -> Self {
        let focus = cx.focus_handle();
        focus.focus(window);
        // 解码器发来新帧才唤醒界面。接收端不持有播放器，窗口关闭后自动结束。
        #[cfg(windows)]
        {
            let frames = video.frames.clone();
            cx.spawn(async move |this, cx| {
                while let Ok(frame) = frames.recv().await {
                    if this
                        .update(cx, |p, cx| {
                            p.next_frame = Some(frame);
                            cx.notify();
                        })
                        .is_err()
                    {
                        break;
                    }
                }
            })
            .detach();
        }
        Self {
            state: Default::default(),
            #[cfg(windows)]
            frame: None,
            #[cfg(windows)]
            next_frame: None,
            #[cfg(windows)]
            clear_frame: false,
            progress: None,
            open_task: None,
            expanding: HashMap::new(),
            video,
            focus,
            tree: None,
            layout: SidebarLayout::open(),
            current: None,
            title: "TreePlay".into(),
            title_changed: false,
            error: None,
            volume: 0.7,
            last_volume: 0.7,
            speed: 0,
            seek_area: Default::default(),
            volume_area: Default::default(),
            drag: None,
            preview: 0.,
            scroll: UniformListScrollHandle::new(),
            hud: false,
            pointer: None,
            logo: Arc::new(Image::from_bytes(
                ImageFormat::Png,
                include_bytes!("../../assets/TreePlay.png").to_vec(),
            )),
        }
    }

    fn clear_video(&mut self) {
        #[cfg(windows)]
        {
            self.next_frame = None;
            self.clear_frame = true;
        }
    }

    fn play(&mut self, path: PathBuf, cx: &mut Context<Self>) {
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

    fn toggle(&mut self, cx: &mut Context<Self>) {
        if self.current.is_some() && !self.state.failed {
            self.video.toggle();
            self.sync_playback(cx);
        }
    }

    fn show_sidebar(&mut self, cx: &mut Context<Self>) {
        if self.tree.is_none() {
            self.choose(cx);
            return;
        }
        self.layout.requested = !self.layout.requested;
        self.pointer = None;
        self.hud = false;
        cx.notify();
    }

    fn pointer_moved(&mut self, e: &MouseMoveEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.current.is_none() {
            return;
        }
        let size = window.viewport_size();
        let width = self.sidebar_width(window);
        let inside = e.position.y >= px(TOP)
            && e.position.y < size.height
            && e.position.x >= px(0.)
            && e.position.x < size.width - px(width);
        self.pointer = inside.then(|| (Instant::now(), e.position.y >= size.height - px(HUD)));
        if self.drag.is_some() {
            self.drag_to(e.position.x, cx)
        }
        let show = inside || self.drag.is_some();
        if self.hud != show {
            self.hud = show;
            cx.notify()
        }
    }

    fn hide_idle(&mut self) -> bool {
        if self.hud
            && self.drag.is_none()
            && self
                .pointer
                .is_none_or(|(last, over)| !over && last.elapsed() >= IDLE)
        {
            self.hud = false;
            return true;
        }
        false
    }

    // 进度条隐藏时仅在播放状态或画面比例改变时重绘。暂停和定位稳定后停止轮询。
    fn sync_playback(&mut self, cx: &mut Context<Self>) {
        self.state = self.video.state();
        cx.notify();
        self.progress = Some(cx.spawn(async move |this, cx| {
            let mut settled = None;
            loop {
                Timer::after(Duration::from_millis(100)).await;
                let again = this.update(cx, |p, cx| {
                    let mut redraw = p.hide_idle();
                    let state = p.video.state();
                    redraw |= state != p.state
                        && (p.hud
                            || state.playing != p.state.playing
                            || state.aspect != p.state.aspect
                            || state.failed != p.state.failed);
                    p.state = state;
                    if redraw {
                        cx.notify()
                    }
                    if p.state.playing || p.state.pending {
                        settled = None;
                        true
                    } else {
                        settled.get_or_insert_with(Instant::now).elapsed()
                            < Duration::from_millis(350)
                    }
                });
                if !matches!(again, Ok(true)) {
                    break;
                }
            }
        }));
    }

    fn sidebar_width(&self, window: &Window) -> f32 {
        if self.tree.is_some() && self.layout.visible {
            layout::sidebar_width(window.viewport_size().width.into())
        } else {
            0.
        }
    }
}

impl Render for Player {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.layout.needs_update()
            && let Some(target) = self.layout.update(
                window.viewport_size(),
                window.is_fullscreen() || window.is_maximized(),
            )
        {
            window.resize(target);
        }

        if self.title_changed {
            window.set_window_title(&self.title);
            self.title_changed = false;
        }
        let stage = self.stage(window, cx);
        let player = cx.entity().downgrade();
        let exit = canvas(
            |_, _, _| (),
            move |_, _, w, _| {
                w.on_mouse_event(move |_: &MouseExitEvent, phase, _, cx| {
                    if phase.bubble() {
                        let _ = player.update(cx, |p, cx| {
                            p.pointer = None;
                            if p.hide_idle() {
                                cx.notify()
                            }
                        });
                    }
                });
            },
        )
        .absolute();
        let content = div()
            .flex()
            .w_full()
            .min_h_0()
            .flex_1()
            .child(stage)
            .child(exit)
            .when_some(
                self.tree.as_ref().filter(|_| self.layout.visible),
                |b, tree| b.child(self.sidebar(tree, window, cx)),
            );
        div()
            .id("app")
            .track_focus(&self.focus)
            .size_full()
            .flex()
            .flex_col()
            .text_size(px(14.))
            .text_color(rgb(TEXT))
            .on_action(cx.listener(|p, _: &Open, _, cx| p.choose(cx)))
            .on_action(cx.listener(|p, _: &Toggle, _, cx| p.toggle(cx)))
            .on_action(|_: &Close, w, _| w.remove_window())
            .on_mouse_move(cx.listener(Self::pointer_moved))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::finish_drag))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::finish_drag))
            .child(self.titlebar(cx))
            .child(content)
    }
}
