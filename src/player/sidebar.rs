use super::{MUTED, PANEL, Player, TEXT, button, icon};
use gpui::{prelude::*, *};
use treeplay::tree::Tree;

struct FullName(String);
impl Render for FullName {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .max_w(px(258.))
            .bg(rgb(0x383838))
            .text_color(rgb(TEXT))
            .border_1()
            .border_color(rgb(0x565656))
            .rounded(px(6.))
            .px(px(10.))
            .py(px(6.))
            .text_size(px(13.))
            .line_height(px(19.))
            .child(self.0.clone())
    }
}

// 按实际字形宽度留出省略号，避免在汉字中间切断。
fn fit_name(name: &str, available: f32, size: f32, window: &Window) -> (String, bool) {
    let clean = name.replace(['\n', '\r', '\t'], " ");
    let run = window.text_style().to_run(clean.len());
    let line = window
        .text_system()
        .layout_line(&clean, px(size), &[run], None);
    if line.width <= px(available) {
        return (clean, false);
    }
    let end = line
        .index_for_x(px((available - 16.).max(0.)))
        .unwrap_or(clean.len());
    (format!("{}…", &clean[..end]), true)
}

impl Player {
    pub(super) fn choose(&mut self, cx: &mut Context<Self>) {
        let result = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("打开文件夹".into()),
        });
        self.open_task = Some(cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(mut choices))) = result.await else {
                return;
            };
            let Some(path) = choices.pop() else { return };
            let tree = cx
                .background_executor()
                .spawn(async move { Tree::new(path) })
                .await;
            let _ = this.update(cx, |p, cx| {
                p.set_tree(tree);
                cx.notify();
            });
        }));
    }

    pub(super) fn set_tree(&mut self, tree: std::io::Result<Tree>) {
        match tree {
            Ok(tree) => {
                self.expanding.clear();
                self.stop_playback();
                self.tree = Some(tree);
                self.layout.requested = true;
                self.reset_hud();
                self.error = None;
                self.scroll = UniformListScrollHandle::new();
            }
            Err(_) => self.error = Some("无法读取文件夹，请检查访问权限".into()),
        }
    }

    fn select(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(tree) = &mut self.tree else { return };
        let Some(row) = tree.rows.get(index) else {
            return;
        };
        if self.current.as_deref() == Some(row.path.as_ref()) && !self.video.can_restart() {
            return;
        }
        self.error = None;
        if !row.folder {
            let path = row.path.to_path_buf();
            self.play(path, cx);
            return;
        }

        if row.open {
            self.expanding
                .retain(|path, _| !path.starts_with(&row.path));
            tree.collapse(index);
        } else if self.expanding.remove(row.path.as_ref()).is_none() {
            // 同一行再次点击即取消。切换根目录时，旧的读盘任务也随之释放。
            let branch = tree.branch(index);
            let path = branch.path.clone();
            let read = cx.background_executor().spawn(async move { branch.read() });
            let task = cx.spawn(async move |this, cx| {
                let result = read.await;
                let _ = this.update(cx, |p, cx| {
                    p.expanding.remove(&path);
                    let Some(tree) = &mut p.tree else { return };
                    match result {
                        Ok(rows) => tree.insert(&path, rows),
                        Err(_) => p.error = Some("无法读取该目录".into()),
                    }
                    cx.notify();
                });
            });
            self.expanding.insert(row.path.to_path_buf(), task);
        }
        cx.notify();
    }

    #[cfg(windows)]
    pub(super) fn sidebar_button(&self, cx: &mut Context<Self>) -> impl IntoElement {
        button("sidebar")
            .w(px(30.))
            .h(px(28.))
            .flex_shrink_0()
            .child(icon("sidebar", 18., TEXT))
            .on_click(cx.listener(|p, _, _, cx| p.show_sidebar(cx)))
    }

    pub(super) fn sidebar(
        &self,
        tree: &Tree,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let width = self.sidebar_width(window);
        let name = tree.root_name();
        let reserved = if cfg!(windows) { 180. } else { 141. };
        let (short, cut) = fit_name(&name, width - reserved, 16., window);
        let header = div()
            .flex()
            .items_center()
            .h(px(58.))
            .flex_shrink_0()
            .px(px(14.))
            .gap(px(9.))
            .border_b_1()
            .border_color(rgb(0x303030))
            .child(
                div()
                    .id("root")
                    .text_size(px(16.))
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(short)
                    .when(cut, |b| {
                        b.tooltip(move |_, cx| cx.new(|_| FullName(name.clone())).into())
                    }),
            )
            .child(
                button("open")
                    .h(px(28.))
                    .px(px(9.))
                    .gap(px(5.))
                    .flex_shrink_0()
                    .bg(rgb(0x181818))
                    .text_size(px(12.))
                    .text_color(rgb(0xe0e0e0))
                    .child(icon("folder", 14., 0xd1d1d1))
                    .child("打开文件夹")
                    .on_click(cx.listener(|this, _, _, cx| this.choose(cx))),
            );
        #[cfg(windows)]
        let header = header.child(self.sidebar_button(cx));
        let rows = uniform_list(
            "files",
            tree.rows.len(),
            cx.processor(move |this, range: std::ops::Range<usize>, window, cx| {
                let Some(tree) = this.tree.as_ref() else {
                    return Vec::new();
                };
                range
                    .filter_map(|i| {
                        let row = tree.rows.get(i)?;
                        let active = this.current.as_deref() == Some(row.path.as_ref());
                        let indent = (row.depth.min(8) * 19) as f32;
                        let (short, cut) = fit_name(
                            &row.name,
                            width - indent - if row.folder { 86. } else { 68. },
                            14.,
                            window,
                        );
                        let label = div()
                            .id(row.path.clone())
                            .flex()
                            .items_center()
                            .gap(px(7.))
                            .h(px(36.))
                            .rounded(px(7.))
                            .ml(px(indent))
                            .flex_1()
                            .min_w_0()
                            .pl(px(10.))
                            .pr(px(8.))
                            .text_color(rgb(if active {
                                0xffffff
                            } else if row.folder {
                                TEXT
                            } else {
                                0xc9c9ca
                            }))
                            .when(active, |b| {
                                b.bg(rgb(0x373739)).font_weight(FontWeight::SEMIBOLD)
                            })
                            .when(!active, |b| b.hover(|b| b.bg(rgb(0x292929))))
                            .when(row.folder, |b| {
                                b.font_weight(FontWeight::MEDIUM)
                                    .child(icon(if row.open { "down" } else { "next" }, 11., MUTED))
                                    .child(icon(
                                        if row.open { "expanded" } else { "library" },
                                        18.,
                                        0xdededf,
                                    ))
                            })
                            .when(!row.folder, |b| {
                                b.child(icon(
                                    if !active {
                                        "film"
                                    } else if this.state.playing {
                                        "playing"
                                    } else {
                                        "pause"
                                    },
                                    16.,
                                    if active { 0xf3f3f3 } else { MUTED },
                                ))
                            })
                            .child(div().flex_1().min_w_0().truncate().child(short))
                            .when(cut, |b| {
                                let name = row.name.clone();
                                b.tooltip(move |_, cx| cx.new(|_| FullName(name.clone())).into())
                            })
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _, _, cx| this.select(i, cx)));
                        Some(
                            div()
                                .relative()
                                .flex()
                                .items_center()
                                .h(px(37.))
                                .px(px(9.))
                                .children((0..row.depth.min(8)).map(|d| {
                                    div()
                                        .absolute()
                                        .left(px(23. + 19. * d as f32))
                                        .h_full()
                                        .w(px(1.))
                                        .bg(rgb(0x333333))
                                }))
                                .child(label),
                        )
                    })
                    .collect::<Vec<_>>()
            }),
        )
        .track_scroll(self.scroll.clone())
        .flex_1()
        .min_h_0();
        div()
            .w(px(width))
            .h_full()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .bg(rgb(PANEL))
            .border_l_1()
            .border_color(rgb(0x303030))
            .child(header)
            .child(div().h(px(8.)).flex_shrink_0())
            .when(tree.rows.is_empty(), |b| {
                b.child(
                    div()
                        .px(px(16.))
                        .pt(px(6.))
                        .text_color(rgb(MUTED))
                        .child("没有找到视频或子文件夹"),
                )
            })
            .child(rows)
            .when_some(self.error.clone(), |b, msg| {
                b.child(div().p_3().text_color(rgb(0xffb697)).child(msg))
            })
    }
}
