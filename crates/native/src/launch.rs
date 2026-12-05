//! Starting programs and opening pages.
//!
//! URL and path opening are `vn_platform::open`, which owns the scheme allow-list and
//! the refusal of the characters that would become dangerous if a future opener went
//! through a shell. What stays here is starting an application: an argv, an optional
//! working directory, a detached child and its process id.

use std::path::Path;
use std::process::Command;

use crate::error::{Error, Result};

/// Start a program without waiting for it to finish.
///
/// The child is detached: the launcher returns immediately with its process id, and
/// a reaper thread collects it so a long-running app does not leave a zombie behind.
///
/// # Errors
/// Returns [`Error::Spawn`] when `argv` is empty or the program cannot be started.
pub fn spawn(argv: &[String], working_directory: Option<&Path>) -> Result<u32> {
    let Some(program) = argv.first().filter(|p| !p.trim().is_empty()) else {
        return Err(Error::Spawn {
            program: String::new(),
            reason: "no program was given".to_owned(),
        });
    };

    let mut command = Command::new(program);
    command.args(&argv[1..]);
    if let Some(directory) = working_directory {
        command.current_dir(directory);
    }

    let child = command.spawn().map_err(|error| Error::Spawn {
        program: program.clone(),
        reason: error.to_string(),
    })?;

    let id = child.id();
    reaper(child);
    Ok(id)
}

/// Open a URL in whatever the system uses for that.
///
/// # Errors
/// Returns [`Error::Spawn`] when the URL is not one the launcher will open, or when
/// the system's opener cannot be started.
pub fn open_url(url: &str) -> Result<()> {
    vn_platform::open::open_url(url).map_err(|error| Error::Spawn {
        program: url.to_owned(),
        reason: error.to_string(),
    })
}

/// Open a directory in the system's file manager.
///
/// Unlike a URL this is a path the launcher owns, so the only check that matters is
/// that it exists — opening nothing at all is the failure worth preventing.
///
/// # Errors
/// Returns [`Error::Spawn`] when the path does not exist or the file manager cannot
/// be started.
pub fn open_path(path: &Path) -> Result<()> {
    vn_platform::open::open_path(path).map_err(|error| Error::Spawn {
        program: path.display().to_string(),
        reason: error.to_string(),
    })
}

/// Collect a detached child so it does not linger as a zombie.
fn reaper(mut child: std::process::Child) {
    std::thread::spawn(move || {
        if let Err(error) = child.wait() {
            log::debug!("could not collect a child process: {error}");
        }
    });
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    #[test]
    fn spawning_nothing_is_an_error_not_a_panic() {
        assert!(spawn(&[], None).is_err());
        assert!(spawn(&["   ".to_owned()], None).is_err());
    }

    #[test]
    fn opening_a_bad_url_is_refused_before_any_process_starts() {
        assert!(open_url("javascript:alert(1)").is_err());
    }
}
