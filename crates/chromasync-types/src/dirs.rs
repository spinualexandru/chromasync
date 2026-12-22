//! Per-user directories shared by config, template, target, and pack discovery.

use std::path::PathBuf;

use directories::{BaseDirs, ProjectDirs};

/// Directory holding `config.toml`, `templates/`, `targets/`, and `packs/`.
///
/// - Linux: `$XDG_CONFIG_HOME/chromasync`, or `~/.config/chromasync`.
/// - Windows: `%XDG_CONFIG_HOME%\chromasync` when that variable holds an
///   absolute path, otherwise `%APPDATA%\chromasync\chromasync\config`.
pub fn user_config_dir() -> Option<PathBuf> {
    windows_xdg_dir("XDG_CONFIG_HOME")
        .or_else(|| project_dirs().map(|dirs| dirs.config_dir().to_path_buf()))
}

/// Directory holding machine-local data, such as distributed `packs/`.
///
/// - Linux: `$XDG_DATA_HOME/chromasync`, or `~/.local/share/chromasync`.
/// - Windows: `%XDG_DATA_HOME%\chromasync` when that variable holds an
///   absolute path, otherwise `%LOCALAPPDATA%\chromasync\chromasync\data`.
pub fn user_data_dir() -> Option<PathBuf> {
    windows_xdg_dir("XDG_DATA_HOME")
        .or_else(|| project_dirs().map(|dirs| dirs.data_local_dir().to_path_buf()))
}

/// The user's home directory, which a leading `~` in config paths refers to.
pub fn home_dir() -> Option<PathBuf> {
    BaseDirs::new().map(|dirs| dirs.home_dir().to_path_buf())
}

fn project_dirs() -> Option<ProjectDirs> {
    ProjectDirs::from("io", "chromasync", "chromasync")
}

/// Windows resolves its known folders through the shell API, which no
/// environment variable can redirect. Honoring the XDG variables there gives
/// users and tests the same way to relocate these directories as on Linux.
/// Elsewhere `directories` already applies the platform's own rules.
fn windows_xdg_dir(variable: &str) -> Option<PathBuf> {
    if !cfg!(windows) {
        return None;
    }

    std::env::var_os(variable)
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .map(|path| path.join("chromasync"))
}
