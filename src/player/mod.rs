mod controls;
mod hud;
mod layout;
mod playback;
mod sidebar;
mod stage;
#[cfg(target_os = "macos")]
mod titlebar;

use crate::{Close, Open, SeekBackward, SeekForward, Toggle, icons::icon};
use gpui::{prelude::*, *};
use hud::Hud;
use layout::SidebarLayout;
pub(crate) use layout::default_size;
use std::{cell::Cell, collections::HashMap, path::Path, rc::Rc, sync::Arc};
use treeplay::{
    tree::Tree,
    video::{self, Video},
};

const TEXT: u32 = 0xf2f2f2;
const MUTED: u32 = 0xa1a1a4;
const PANEL: u32 = 0x181818;
const SPEEDS: [f32; 6] = [1., 1.25, 1.5, 1.75, 2., 0.75];
const SEEK_STEP: f64 = 5.;
// Windows 的系统标题栏在客户区外，只有 macOS 需要为自绘标题栏留空间。
const TOP: f32 = if cfg!(windows) { 0. } else { 45. };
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
    expanding: HashMap<Arc<Path>, Task<()>>,
    focus: FocusHandle,
    tree: Option<Tree>,
    layout: SidebarLayout,
    current: Option<Arc<Path>>,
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
    hud: Hud,
    hide_task: Option<Task<()>>,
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
            hud: Hud::Hidden,
            hide_task: None,
            logo: Arc::new(Image::from_bytes(
                ImageFormat::Png,
                include_bytes!("../../assets/TreePlay.png").to_vec(),
            )),
        }
    }

    pub(super) fn set_title(&mut self, title: SharedString) {
        self.title = title;
        self.title_changed = true;
    }

    fn show_sidebar(&mut self, cx: &mut Context<Self>) {
        if self.tree.is_none() {
            self.choose(cx);
            return;
        }
        self.layout.requested = !self.layout.requested;
        self.reset_hud();
        cx.notify();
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
                            if p.drag.is_none() {
                                p.set_hud(Hud::Hidden, cx);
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
        let app = div()
            .id("app")
            .track_focus(&self.focus)
            .size_full()
            .flex()
            .flex_col()
            .text_size(px(14.))
            .text_color(rgb(TEXT))
            .on_action(cx.listener(|p, _: &Open, _, cx| p.choose(cx)))
            .on_action(cx.listener(|p, _: &Toggle, _, cx| p.toggle(cx)))
            .on_action(cx.listener(|p, _: &SeekBackward, _, cx| p.seek_by(-SEEK_STEP, cx)))
            .on_action(cx.listener(|p, _: &SeekForward, _, cx| p.seek_by(SEEK_STEP, cx)))
            .on_action(|_: &Close, w, _| w.remove_window())
            .on_mouse_move(cx.listener(Self::pointer_moved))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::finish_drag))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::finish_drag));
        #[cfg(target_os = "macos")]
        let app = app.child(self.titlebar(cx));
        app.child(content)
    }
}
