//! Path confinement: the browser may only name folders under an allowed root, and read
//! artifacts under `squad-prds/` and `squad-debates/`.
use std::{
    io::ErrorKind,
    path::{Component, Path, PathBuf},
};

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
    // Missing and outside read the same, so a refusal says nothing about the rest of the disk.
    let refused = || {
        format!(
            "{raw} does not exist or is not a folder the web front end may read (add one with --web-allow-path)."
        )
    };
    let canon = joined.canonicalize().map_err(|_| refused())?;
    if !roots.iter().any(|root| canon.starts_with(root)) {
        return Err(refused());
    }
    if !canon.is_dir() {
        return Err(format!("{raw} is not a folder."));
    }
    Ok(canon)
}

/// Why an artifact path gave nothing.
#[derive(Debug, PartialEq)]
pub enum NoArtifact {
    /// Nothing is there, inside a folder the page may read.
    Missing(String),
    /// Not for the page to read. The words never say whether a target outside exists.
    Refused(String),
}

const ARTIFACT_DIRS: [&str; 2] = ["squad-prds", "squad-debates"];
/// The longest path the system itself takes.
const MAX_ARTIFACT_PATH: usize = 4096;
const OUTSIDE: &str = "That path is outside squad-prds and squad-debates.";

/// A file or folder inside `<base>/squad-prds` or `<base>/squad-debates`, named relative to
/// `base` (`squad-prds/idea/idea-ultimate.prd.md`). `..`, absolute paths, symlinks that leave
/// those folders, and a folder of that name that is itself a link are refused.
pub fn confine_artifact(base: &Path, rel: &str) -> Result<PathBuf, NoArtifact> {
    use NoArtifact::{Missing, Refused};
    let rel = rel.trim();
    if rel.is_empty() || rel.contains('\0') {
        return Err(Refused("The path is empty.".to_owned()));
    }
    // A missing path is searched part by part below, so its length has to be bounded.
    if rel.len() > MAX_ARTIFACT_PATH {
        return Err(Refused("That path is too long.".to_owned()));
    }
    let mut parts = Path::new(rel)
        .components()
        .skip_while(|c| *c == Component::CurDir);
    let dir = match parts.next() {
        Some(Component::Normal(first)) => ARTIFACT_DIRS.into_iter().find(|d| first == *d),
        _ => None,
    };
    let rest: PathBuf = parts.collect();
    if rest
        .components()
        .any(|c| !matches!(c, Component::Normal(_)))
    {
        return Err(Refused("That path is not allowed.".to_owned()));
    }
    // Any other name is refused before the file system is asked about it.
    let Some(dir) = dir else {
        return Err(Refused(OUTSIDE.to_owned()));
    };
    let missing = || Missing(format!("{rel} does not exist."));
    let root = base.canonicalize().map_err(|_| missing())?.join(dir);
    match std::fs::symlink_metadata(&root) {
        Ok(meta) if meta.is_dir() => {}
        Err(e) if e.kind() == ErrorKind::NotFound => return Err(missing()),
        _ => {
            return Err(Refused(format!(
                "{dir} is a link or not a folder, and the web page only reads a real folder of that name. Start Squad in the folder that really holds it (recommended), or remove the link."
            )));
        }
    }
    let full = if rest.as_os_str().is_empty() {
        root.clone()
    } else {
        root.join(rest)
    };
    let error = match full.canonicalize() {
        Ok(canon) if canon.starts_with(&root) => return Ok(canon),
        Ok(_) => return Err(Refused(OUTSIDE.to_owned())),
        Err(error) => error,
    };
    // Any other error is not a missing file, and needs no search.
    if error.kind() != ErrorKind::NotFound {
        return Err(Refused(OUTSIDE.to_owned()));
    }
    // "Missing" only when the part that is there stays inside.
    let there = full
        .ancestors()
        .find(|p| std::fs::symlink_metadata(p).is_ok());
    let inside = there.is_some_and(|p| p.canonicalize().is_ok_and(|c| c.starts_with(&root)));
    if inside {
        Err(missing())
    } else {
        Err(Refused(OUTSIDE.to_owned()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn a_huge_path_is_refused_without_looking_up_every_part() {
        let base = tempfile::tempdir().unwrap();
        std::fs::create_dir(base.path().join("squad-prds")).unwrap();
        let huge = format!("squad-prds/{}", "a/".repeat(256 * 1024));
        let start = std::time::Instant::now();
        let answer = confine_artifact(base.path(), &huge);
        assert!(
            matches!(&answer, Err(NoArtifact::Refused(why)) if why.contains("too long")),
            "{answer:?}"
        );
        assert!(start.elapsed().as_secs() < 2, "{:?}", start.elapsed());
    }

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
    fn a_refused_folder_says_nothing_about_what_is_outside() {
        let root = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        let canon_root = root.path().canonicalize().unwrap();
        std::fs::write(outside.path().join("file"), "x").unwrap();
        std::os::unix::fs::symlink(outside.path(), root.path().join("link")).unwrap();
        let roots = vec![canon_root.clone()];
        let said = |raw: &str| confine_repo(raw, &canon_root, &roots).unwrap_err();
        let outside = outside.path().to_str().unwrap();
        for raw in [
            outside.to_owned(),
            format!("{outside}/file"),
            format!("{outside}/nothing"),
            "link".to_owned(),
        ] {
            assert_eq!(said(&raw), said("nothing").replacen("nothing", &raw, 1));
        }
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

    #[cfg(unix)]
    #[test]
    fn a_linked_artifact_folder_is_refused_with_the_same_words_either_way() {
        let base = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        std::fs::write(outside.path().join("there.md"), "x").unwrap();
        std::os::unix::fs::symlink(outside.path(), base.path().join("squad-prds")).unwrap();
        std::fs::write(base.path().join("squad-debates"), "a file").unwrap();
        let said = |rel: &str| match confine_artifact(base.path(), rel) {
            Err(NoArtifact::Refused(why)) => why,
            other => panic!("{rel}: {other:?}"),
        };
        for dir in ["squad-prds", "./squad-prds", "squad-debates"] {
            assert_eq!(
                said(&format!("{dir}/there.md")),
                said(&format!("{dir}/nothing.md"))
            );
            assert!(said(dir).contains("a link or not a folder"));
        }
    }

    #[cfg(unix)]
    #[test]
    fn missing_inside_is_not_the_same_as_refused() {
        let base = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(base.path().join("squad-prds/a")).unwrap();
        std::fs::write(base.path().join("squad-prds/a/x.md"), "x").unwrap();
        std::fs::write(base.path().join("secret.txt"), "s").unwrap();
        std::fs::write(outside.path().join("there.md"), "x").unwrap();
        std::os::unix::fs::symlink(outside.path(), base.path().join("squad-prds/out")).unwrap();
        std::os::unix::fs::symlink("/nowhere/at/all", base.path().join("squad-prds/gone")).unwrap();
        let ask = |rel: &str| confine_artifact(base.path(), rel);
        assert!(ask("./squad-prds/a/x.md").is_ok());
        for rel in [
            "squad-prds/a/none.md",
            "squad-prds/none/x.md",
            "squad-debates/x",
        ] {
            assert!(matches!(ask(rel), Err(NoArtifact::Missing(_))), "{rel}");
        }
        let refused = Err(NoArtifact::Refused(OUTSIDE.to_owned()));
        for rel in [
            "secret.txt",
            "missing.txt",
            "squad-prds/out/there.md",
            "squad-prds/out/nothing.md",
            "squad-prds/gone",
        ] {
            assert_eq!(ask(rel), refused, "{rel}");
        }
    }
}
