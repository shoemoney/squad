//! Saved PRDs: `./squad-prds/<idea>/<idea>-<member>.prd.md`, never overwriting an earlier run.
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub struct OutputDir {
    pub path: PathBuf,
    /// Folder name, also the prefix of every file in it (`<idea>`, `<idea>-2`, ...).
    pub name: String,
}

impl OutputDir {
    /// Claim a fresh folder under `base/squad-prds`: the slug, else `slug-2`, `slug-3`, ...
    pub fn create(base: &Path, slug: &str) -> std::io::Result<Self> {
        let root = base.join("squad-prds");
        std::fs::create_dir_all(&root)?;
        let mut n = 1u32;
        loop {
            let name = if n == 1 {
                slug.to_owned()
            } else {
                format!("{slug}-{n}")
            };
            let path = root.join(&name);
            match std::fs::create_dir(&path) {
                Ok(()) => return Ok(Self { path, name }),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => n += 1,
                Err(e) => return Err(e),
            }
        }
    }
    /// `<idea>-<member>.prd.md`, or `<idea>-<member>-via-<fallback>.prd.md` when a fallback model wrote it.
    pub fn member_file(&self, nick: &str, via: Option<&str>) -> PathBuf {
        match via {
            Some(via) => self
                .path
                .join(format!("{}-{nick}-via-{via}.prd.md", self.name)),
            None => self.path.join(format!("{}-{nick}.prd.md", self.name)),
        }
    }
    pub fn ultimate_file(&self) -> PathBuf {
        self.path.join(format!("{}-ultimate.prd.md", self.name))
    }
    pub fn save(&self, path: &Path, text: &str) -> std::io::Result<()> {
        let mut body = text.trim_end().to_owned();
        body.push('\n');
        std::fs::write(path, body)
    }
}
