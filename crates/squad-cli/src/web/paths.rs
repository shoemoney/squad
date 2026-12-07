//! Path confinement: the browser may only name folders under an allowed root, and read
//! artifacts under `squad-prds/` and `squad-debates/`.
use std::path::{Component, Path, PathBuf};

/// A repository folder from the browser: absolute or relative to `base`, resolved through
/// every symlink, a folder, and inside one of `roots`.
pub fn confine_repo(raw: &str, base: &Path, roots: &[PathBuf]) -> Result<PathBuf, String> {
    let raw = raw.trim();
    if raw.is_empty() || raw.contains('\0') {
        return Err("The folder is empty.".to_owned());
    }
    let given = Path::new(raw);
    let joined = if given.is_absolute() {
        given.to_path_buf()
    } else {
        base.join(given)
    };
    let canon = joined
        .canonicalize()
        .map_err(|_| format!("{raw} does not exist or cannot be read."))?;
    if !canon.is_dir() {
        return Err(format!("{raw} is not a folder."));
    }
    if roots.iter().any(|root| canon.starts_with(root)) {
        Ok(canon)
    } else {
        Err(format!(
            "{} is outside the folders the web front end may read (add one with --web-allow-path).",
            canon.display()
        ))
    }
}

/// A file or folder inside `<base>/squad-prds` or `<base>/squad-debates`, named relative to
/// `base` (`squad-prds/idea/idea-ultimate.prd.md`). `..`, absolute paths and symlinks that
/// leave those two folders are refused.
pub fn confine_artifact(base: &Path, rel: &str) -> Result<PathBuf, String> {
    let rel = rel.trim();
    if rel.is_empty() || rel.contains('\0') {
        return Err("The path is empty.".to_owned());
    }
    let rel_path = Path::new(rel);
    if rel_path.is_absolute()
        || rel_path.components().any(|c| {
            matches!(
                c,
                Component::ParentDir | Component::Prefix(_) | Component::RootDir
            )
        })
    {
        return Err("That path is not allowed.".to_owned());
    }
    let canon = base
        .join(rel_path)
        .canonicalize()
        .map_err(|_| format!("{rel} does not exist."))?;
    let inside = ["squad-prds", "squad-debates"].iter().any(|dir| {
        base.join(dir)
            .canonicalize()
            .is_ok_and(|root| canon.starts_with(root))
    });
    if inside {
        Ok(canon)
    } else {
        Err("That path is outside squad-prds and squad-debates.".to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn repo_escapes_are_refused() {
        let root = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        let canon_root = root.path().canonicalize().unwrap();
        std::fs::create_dir(root.path().join("ok")).unwrap();
        std::os::unix::fs::symlink(outside.path(), root.path().join("link")).unwrap();
        let roots = vec![canon_root.clone()];
        assert!(confine_repo("ok", &canon_root, &roots).is_ok());
        assert!(confine_repo("../", &canon_root, &roots).is_err());
        assert!(confine_repo("link", &canon_root, &roots).is_err());
        assert!(confine_repo(outside.path().to_str().unwrap(), &canon_root, &roots).is_err());
        assert!(confine_repo("", &canon_root, &roots).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn artifact_escapes_are_refused() {
        let base = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(base.path().join("squad-prds/a")).unwrap();
        std::fs::write(base.path().join("squad-prds/a/x.md"), "x").unwrap();
        std::fs::write(base.path().join("secret.txt"), "s").unwrap();
        std::os::unix::fs::symlink(
            base.path().join("secret.txt"),
            base.path().join("squad-prds/a/s.md"),
        )
        .unwrap();
        assert!(confine_artifact(base.path(), "squad-prds/a/x.md").is_ok());
        assert!(confine_artifact(base.path(), "squad-prds/../secret.txt").is_err());
        assert!(confine_artifact(base.path(), "secret.txt").is_err());
        assert!(confine_artifact(base.path(), "squad-prds/a/s.md").is_err());
        assert!(confine_artifact(base.path(), "/etc/passwd").is_err());
    }
}
