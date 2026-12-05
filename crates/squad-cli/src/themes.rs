//! CLI theme creation keeps input errors distinct from storage errors.
use squad_protocol::ErrorCode;
use squad_tui::theme::data::{ROLES, builtin, valid_name};
use std::{
    io::Write,
    path::{Path, PathBuf},
};

pub enum CreationError {
    Input(crate::failure::PublicPhrase),
    Storage {
        path: PathBuf,
        source: std::io::Error,
    },
}
impl std::fmt::Debug for CreationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Input(phrase) => f.debug_tuple("Input").field(phrase).finish(),
            Self::Storage { .. } => f.write_str("Storage { private details withheld }"),
        }
    }
}

impl CreationError {
    pub fn code(&self) -> ErrorCode {
        match self {
            Self::Input(_) => ErrorCode::INVALID_COMMAND,
            Self::Storage { .. } => ErrorCode::DATA_DIR_NOT_WRITABLE,
        }
    }
    pub fn public_cause(&self) -> crate::failure::PublicCause {
        crate::failure::PublicCause::theme(ThemeFailure {
            phrase: match self {
                Self::Input(phrase) => *phrase,
                Self::Storage { .. } => crate::failure::PublicPhrase::ThemeStorage,
            },
            explicit_destination: if matches!(self, Self::Storage { .. }) {
                std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from)
            } else {
                None
            },
        })
    }
    pub fn message(&self) -> String {
        let mut text = self.public_cause().report();
        if matches!(self, Self::Input(_)) {
            text.push_str("\nReview choices (recommended): squad theme list.\nTry a new name: squad theme new <unused-name> --from dracula.\nKeep current theme: start squad without changing the theme files.");
        }
        text
    }
}
#[derive(Clone, Debug)]
pub struct ThemeFailure {
    phrase: crate::failure::PublicPhrase,
    explicit_destination: Option<PathBuf>,
}
impl ThemeFailure {
    pub fn report(&self) -> String {
        let mut text = crate::failure::PublicCause::fixed(self.phrase).report();
        if let Some(path) = &self.explicit_destination {
            text.push_str(&format!("\nExplicit XDG_CONFIG_HOME: {}", path.display()));
        }
        text
    }
}
fn storage(path: &Path, source: std::io::Error) -> CreationError {
    CreationError::Storage {
        path: path.to_owned(),
        source,
    }
}
pub fn create(name: &str, from: &str, dir: &Path) -> Result<PathBuf, CreationError> {
    if !valid_name(name)
        || ["auto", "dark", "light", "mono"].contains(&name)
        || builtin(name).is_some()
    {
        return Err(CreationError::Input(
            crate::failure::PublicPhrase::ThemeName,
        ));
    }
    let data = builtin(from).ok_or(CreationError::Input(
        crate::failure::PublicPhrase::ThemeSource,
    ))?;
    let hex = |color| {
        squad_tui::fx::palette::to_rgb(color)
            .map(|(r, g, b)| format!("#{r:02x}{g:02x}{b:02x}"))
            .ok_or(CreationError::Input(
                crate::failure::PublicPhrase::ThemeColour,
            ))
    };
    let mut text = format!(
        "# Edit any role below; omitted roles inherit the original.\ninherits = {from:?}\nlight = {}\n",
        data.light
    );
    for role in ROLES {
        text.push_str(&format!("{role} = {:?}\n", hex(data.color(role))?));
    }
    let members = data
        .members
        .into_iter()
        .map(|color| hex(color).map(|value| format!("{value:?}")))
        .collect::<Result<Vec<_>, _>>()?;
    text.push_str(&format!("members = [{}]\n", members.join(", ")));
    let parent = dir.join("themes");
    let path = parent.join(format!("{name}.toml"));
    std::fs::create_dir_all(&parent).map_err(|error| storage(&parent, error))?;
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .map_err(|error| {
            if error.kind() == std::io::ErrorKind::AlreadyExists {
                CreationError::Input(crate::failure::PublicPhrase::ThemeExists)
            } else {
                storage(&path, error)
            }
        })?;
    file.write_all(text.as_bytes())
        .map_err(|error| storage(&path, error))?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    #[test]
    fn cli_templates_match_shared_editor_templates() {
        for source in ["dark", "light", "mono", "dracula", "nord"] {
            let root = tempfile::tempdir().unwrap();
            let reference =
                squad_tui::theme::data::starter("new-theme", source, &root.path().join("editor"))
                    .unwrap();
            let created = super::create("new-theme", source, &root.path().join("cli")).unwrap();
            assert_eq!(
                std::fs::read(created).unwrap(),
                std::fs::read(reference).unwrap()
            );
        }
    }
}
