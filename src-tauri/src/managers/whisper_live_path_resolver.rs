use std::path::PathBuf;
use tracing::{debug, info};

pub fn resolve_whisper_live_path(user_settings_path: &str) -> Option<PathBuf> {
    // 1. Check user settings first
    if !user_settings_path.is_empty() {
        let path = PathBuf::from(user_settings_path);
        if is_valid_whisper_live_path(&path) {
            info!("Found WhisperLive in user settings: {:?}", path);
            return Some(path);
        }
        debug!("Invalid WhisperLive path in user settings: {:?}", path);
    }

    // Resolve system paths using the dirs crate
    let home_dir = dirs::home_dir()?;

    let mut fallback_paths = Vec::new();

    // 2. $XDG_OPT_HOME/WhisperLive
    if let Ok(xdg_opt) = std::env::var("XDG_OPT_HOME") {
        fallback_paths.push(PathBuf::from(xdg_opt).join("WhisperLive"));
    }

    // 3. $HOME/.opt/WhisperLive
    fallback_paths.push(home_dir.join(".opt").join("WhisperLive"));

    // 4. $XDG_BIN_HOME/WhisperLive
    if let Ok(xdg_bin) = std::env::var("XDG_BIN_HOME") {
        fallback_paths.push(PathBuf::from(xdg_bin).join("WhisperLive"));
    }

    // 5. $HOME/.local/bin/WhisperLive
    fallback_paths.push(home_dir.join(".local").join("bin").join("WhisperLive"));

    // 6. $HOME/.bin/WhisperLive
    fallback_paths.push(home_dir.join(".bin").join("WhisperLive"));

    // 7. $XDG_DATA_HOME/WhisperLive
    if let Ok(xdg_data) = std::env::var("XDG_DATA_HOME") {
        fallback_paths.push(PathBuf::from(xdg_data).join("WhisperLive"));
    } else if let Some(data_dir) = dirs::data_dir() {
        // Fallback to dirs::data_dir() equivalent to ~/.local/share on Linux
        fallback_paths.push(data_dir.join("WhisperLive"));
    }

    // 8. $HOME/.local/share/WhisperLive
    fallback_paths.push(home_dir.join(".local").join("share").join("WhisperLive"));

    // 9. /opt/WhisperLive (Unix system-wide)
    #[cfg(unix)]
    fallback_paths.push(PathBuf::from("/opt/WhisperLive"));

    for path in fallback_paths {
        if is_valid_whisper_live_path(&path) {
            info!("Found WhisperLive via fallback path: {:?}", path);
            return Some(path);
        } else {
            debug!("WhisperLive not found in: {:?}", path);
        }
    }

    None
}

fn is_valid_whisper_live_path(path: &PathBuf) -> bool {
    // A valid WhisperLive path should be a directory containing the `server_wrapper.py`
    path.is_dir() && path.join("server_wrapper.py").is_file()
}
