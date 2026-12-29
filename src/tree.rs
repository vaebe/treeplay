use std::{
    cmp::Ordering,
    collections::HashSet,
    fs, io,
    path::{Path, PathBuf},
    sync::Arc,
};

pub struct Row {
    pub path: Arc<Path>,
    pub name: Arc<str>,
    pub depth: usize,
    pub folder: bool,
    pub open: bool,
}

pub struct Tree {
    root_name: Arc<str>,
    pub rows: Vec<Row>,
    expanded: HashSet<Arc<Path>>,
}

// 比较连续数字时先比较位数，避免把第 10 集排在第 2 集前面。
fn natural(a: &str, b: &str) -> Ordering {
    let (mut x, mut y) = (a.as_bytes(), b.as_bytes());
    while !x.is_empty() && !y.is_empty() {
        let order = if x[0].is_ascii_digit() && y[0].is_ascii_digit() {
            let n = x.iter().take_while(|v| v.is_ascii_digit()).count();
            let m = y.iter().take_while(|v| v.is_ascii_digit()).count();
            let p = &x[..n];
            let q = &y[..m];
            let p = &p[p.iter().take_while(|v| **v == b'0').count()..];
            let q = &q[q.iter().take_while(|v| **v == b'0').count()..];
            (x, y) = (&x[n..], &y[m..]);
            p.len().cmp(&q.len()).then(p.cmp(q))
        } else {
            let result = x[0].to_ascii_lowercase().cmp(&y[0].to_ascii_lowercase());
            (x, y) = (&x[1..], &y[1..]);
            result
        };
        if order != Ordering::Equal {
            return order;
        }
    }
    x.len().cmp(&y.len()).then(a.cmp(b))
}

// 只把这一支的路径和先前展开的子目录交给后台线程。
pub struct Branch {
    pub path: Arc<Path>,
    depth: usize,
    expanded: HashSet<Arc<Path>>,
}

impl Tree {
    pub fn root_name(&self) -> Arc<str> {
        self.root_name.clone()
    }

    pub fn new(root: PathBuf) -> io::Result<Self> {
        let expanded = HashSet::new();
        let rows = read_rows(&root, 0, &expanded)?;
        let name = root.file_name().unwrap_or(root.as_os_str());
        Ok(Self {
            root_name: name.to_string_lossy().into(),
            rows,
            expanded,
        })
    }

    // 同一分支在列表中连续排列。折叠只移除可见行，保留子目录的展开状态。
    pub fn collapse(&mut self, index: usize) {
        let row = &mut self.rows[index];
        row.open = false;
        self.expanded.remove(row.path.as_ref());
        let depth = row.depth;
        let start = index + 1;
        let count = self.rows[start..]
            .iter()
            .take_while(|r| r.depth > depth)
            .count();
        self.rows.drain(start..start + count);
    }

    pub fn branch(&self, index: usize) -> Branch {
        let row = &self.rows[index];
        let expanded = self
            .expanded
            .iter()
            .filter(|p| p.starts_with(&row.path))
            .cloned()
            .collect();
        Branch {
            path: row.path.clone(),
            depth: row.depth + 1,
            expanded,
        }
    }

    // 其他分支的读盘任务可能先完成，原来的行号此时已失效。
    pub fn insert(&mut self, path: &Path, children: Vec<Row>) {
        let Some(index) = self
            .rows
            .iter()
            .position(|row| row.path.as_ref() == path && row.folder && !row.open)
        else {
            return;
        };
        self.expanded.insert(self.rows[index].path.clone());
        self.rows[index].open = true;
        let start = index + 1;
        self.rows.splice(start..start, children);
    }

    #[cfg(test)]
    fn toggle(&mut self, path: &Path) -> io::Result<()> {
        let index = self
            .rows
            .iter()
            .position(|row| row.path.as_ref() == path)
            .unwrap();
        if self.rows[index].open {
            self.collapse(index);
        } else {
            let rows = self.branch(index).read()?;
            self.insert(path, rows);
        }
        Ok(())
    }
}

impl Branch {
    pub fn read(&self) -> io::Result<Vec<Row>> {
        read_rows(&self.path, self.depth, &self.expanded)
    }
}

fn is_video(path: &Path) -> bool {
    const EXTENSIONS: [&str; 9] = [
        "mp4", "m4v", "mov", "mkv", "webm", "avi", "wmv", "ts", "m2ts",
    ];
    path.extension()
        .is_some_and(|ext| EXTENSIONS.iter().any(|name| ext.eq_ignore_ascii_case(name)))
}

fn read_rows(dir: &Path, depth: usize, expanded: &HashSet<Arc<Path>>) -> io::Result<Vec<Row>> {
    let mut rows = Vec::new();
    append(dir, depth, expanded, &mut rows)?;
    Ok(rows)
}

fn append(
    dir: &Path,
    depth: usize,
    expanded: &HashSet<Arc<Path>>,
    rows: &mut Vec<Row>,
) -> io::Result<()> {
    let mut children = vec![];
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let filename = entry.file_name();
        let name = filename.to_string_lossy();
        if name.starts_with('.') {
            continue;
        }
        let kind = entry.file_type()?;
        let path = entry.path();
        let folder = kind.is_dir();
        if !folder && !(kind.is_file() && is_video(&path)) {
            continue;
        }
        children.push(Row {
            name: name.into(),
            depth,
            folder,
            open: folder && expanded.contains(path.as_path()),
            path: path.into(),
        });
    }
    children.sort_by(|a, b| {
        b.folder
            .cmp(&a.folder)
            .then_with(|| natural(&a.name, &b.name))
    });
    // 首次打开目录时直接返回排序后的行，不再分配第二份列表。
    if rows.is_empty() && expanded.is_empty() {
        *rows = children;
        return Ok(());
    }
    for row in children {
        let child = row.open.then(|| row.path.clone());
        rows.push(row);
        if let Some(path) = child {
            append(&path, depth + 1, expanded, rows)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn supported_files_only() {
        for f in [
            "中文.MP4",
            "1.MkV",
            "2.mov",
            "clip.AVI",
            "clip.webm",
            "x.m4v",
            "x.ts",
            "x.m2ts",
            "x.wmv",
        ] {
            assert!(is_video(Path::new(f)))
        }
        for f in ["movie.mp4.pdf", "mp4", "1.png", "1.mp3", "file.txt"] {
            assert!(!is_video(Path::new(f)))
        }
    }
    #[test]
    fn nested_tree() -> io::Result<()> {
        let root = std::env::temp_dir().join(format!("treeplay-test-{}", std::process::id()));
        fs::create_dir(&root)?;
        let first = root.join("第一章");
        let inner = first.join("第一节");
        let second = root.join("第二章");
        fs::create_dir_all(&inner)?;
        fs::create_dir(&second)?;
        for file in ["1.mp4", "10.mp4", "2.MP4", "讲义.pdf", ".缓存.mp4"] {
            fs::write(inner.join(file), [])?
        }
        fs::write(second.join("1.mp4"), [])?;
        fs::write(root.join("介绍.mp4"), [])?;
        #[cfg(unix)]
        std::os::unix::fs::symlink(&root, inner.join("loop"))?;
        let mut tree = Tree::new(root.clone())?;
        assert_eq!(
            tree.root_name().as_ref(),
            root.file_name().unwrap().to_str().unwrap()
        );
        assert_eq!(tree.rows.len(), 3);
        for path in [&first, &inner, &second] {
            tree.toggle(path)?;
        }
        assert_eq!(
            tree.rows
                .iter()
                .map(|r| r.name.as_ref())
                .collect::<Vec<_>>(),
            [
                "第一章",
                "第一节",
                "1.mp4",
                "2.MP4",
                "10.mp4",
                "第二章",
                "1.mp4",
                "介绍.mp4"
            ]
        );
        assert_eq!(tree.rows[2].depth, 2);
        assert_ne!(tree.rows[2].path, tree.rows[6].path);
        tree.toggle(&first)?;
        assert_eq!(tree.rows[2].path.as_ref(), second.join("1.mp4"));
        tree.toggle(&first)?;
        assert_eq!(tree.rows[2].path.as_ref(), inner.join("1.mp4"));
        fs::remove_dir_all(root)
    }

    #[test]
    fn concurrent_branches_and_failed_reads() -> io::Result<()> {
        let root = std::env::temp_dir().join(format!("treeplay-branches-{}", std::process::id()));
        fs::create_dir(&root)?;
        let a = root.join("A");
        let b = root.join("B");
        for path in [&a, &b] {
            fs::create_dir(path)?;
            fs::write(path.join("1.mp4"), [])?;
        }
        let mut tree = Tree::new(root.clone())?;
        let first = tree.branch(0);
        let second = tree.branch(1);
        tree.insert(&a, first.read()?);
        tree.insert(&b, second.read()?);
        assert_eq!(tree.rows[3].path.as_ref(), b.join("1.mp4"));
        tree.insert(&b, second.read()?);
        assert_eq!(tree.rows.len(), 4);

        // B 在外部被移走时，A 仍然可以单独展开和折叠。
        fs::rename(&b, root.join("moved"))?;
        tree.toggle(&a)?;
        tree.toggle(&a)?;
        tree.toggle(&b)?;
        assert!(tree.toggle(&b).is_err());
        assert!(!tree.rows[2].open);
        assert_eq!(tree.rows[1].path.as_ref(), a.join("1.mp4"));
        fs::remove_dir_all(root)
    }

    #[test]
    fn collapsed_parent_ignores_late_children() -> io::Result<()> {
        let root = std::env::temp_dir().join(format!("treeplay-late-{}", std::process::id()));
        let parent = root.join("A");
        let child = parent.join("B");
        fs::create_dir_all(&child)?;
        fs::write(child.join("2.mp4"), [])?;
        let mut tree = Tree::new(root.clone())?;
        tree.toggle(&parent)?;
        let loaded = tree.branch(1).read()?;
        tree.toggle(&parent)?;
        tree.insert(&child, loaded);
        assert_eq!(tree.rows.len(), 1);
        tree.toggle(&parent)?;
        assert_eq!(tree.rows.len(), 2);
        assert!(!tree.rows[1].open);
        fs::remove_dir_all(root)
    }
}
