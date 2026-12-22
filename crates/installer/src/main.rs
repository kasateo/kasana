//! The Kasana installer: one small window, for the current user only. The same program without the
//! files it carries stands beside Kasana as `uninstall.exe`.
//!
//! - `--update --dir=<folder>` is how Kasana updates itself: it shows the progress and starts the
//!   new version.
//! - `--silent` installs without a window, and with `--uninstall` it removes.
//! - `--pack <kasana.exe> <folder of licences> <setup.exe>` makes an installer out of this program.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(windows)]
mod assets;
#[cfg(windows)]
mod engine;
#[cfg(windows)]
mod formats;
#[cfg(windows)]
mod lang;
#[cfg(windows)]
mod payload;
#[cfg(windows)]
mod registry;
#[cfg(windows)]
mod window;

#[cfg(not(windows))]
fn main() {
    eprintln!("the installer is for Windows");
}

#[cfg(windows)]
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let flag = |name: &str| args.iter().any(|arg| arg == name);
    if args.first().is_some_and(|arg| arg == "--pack") {
        std::process::exit(finish(pack(&args[1..])));
    }
    if flag("--silent") {
        std::process::exit(finish(silent(&args)));
    }
    window::open(args);
}

#[cfg(windows)]
fn finish(outcome: anyhow::Result<()>) -> i32 {
    match outcome {
        Ok(()) => 0,
        Err(error) => {
            eprintln!("{error:#}");
            std::fs::write(
                std::env::temp_dir().join("kasana-setup.log"),
                format!("{error:#}"),
            )
            .ok();
            1
        }
    }
}

#[cfg(windows)]
fn pack(args: &[String]) -> anyhow::Result<()> {
    use std::path::{Path, PathBuf};

    fn gather(root: &Path, at: &Path, files: &mut Vec<(String, PathBuf)>) -> std::io::Result<()> {
        for entry in std::fs::read_dir(at)? {
            let path = entry?.path();
            if path.is_dir() {
                gather(root, &path, files)?;
            } else if let Ok(name) = path.strip_prefix(root) {
                files.push((name.to_string_lossy().replace('\\', "/"), path));
            }
        }
        Ok(())
    }

    let [program, licences, out] = args else {
        anyhow::bail!("usage: --pack <kasana.exe> <folder of licences> <setup.exe>");
    };
    let mut files = vec![(engine::PROGRAM.to_owned(), PathBuf::from(program))];
    gather(Path::new(licences), Path::new(licences), &mut files)?;
    files[1..].sort();
    payload::pack(&std::env::current_exe()?, &files, Path::new(out))
}

#[cfg(windows)]
fn silent(args: &[String]) -> anyhow::Result<()> {
    let shared = engine::Shared::default();
    if args.iter().any(|arg| arg == "--uninstall") {
        engine::uninstall(args.iter().any(|arg| arg == "--purge"), &shared);
    } else {
        engine::install(&options(args), &shared);
    }
    let outcome = shared
        .lock()
        .ok()
        .and_then(|progress| progress.outcome.clone());
    outcome
        .unwrap_or_else(|| Err("nothing happened".to_owned()))
        .map_err(anyhow::Error::msg)
}

/// What the arguments ask for. `--no-register` and `--no-shortcuts` keep a trial install out of the
/// profile it runs in.
#[cfg(windows)]
fn options(args: &[String]) -> engine::Options {
    let flag = |name: &str| args.iter().any(|arg| arg == name);
    let update = flag("--update");
    let dir = args
        .iter()
        .find_map(|arg| arg.strip_prefix("--dir="))
        .map(std::path::PathBuf::from)
        .or_else(engine::installed_dir)
        .unwrap_or_else(engine::default_dir);
    // an update leaves the shortcuts alone, so one that was deleted stays deleted
    let shortcuts = !update && !flag("--no-shortcuts");
    engine::Options {
        dir,
        update,
        desktop: shortcuts,
        start_menu: shortcuts,
        register: !flag("--no-register"),
    }
}
