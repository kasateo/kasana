//! What installing, updating and removing Kasana does. Everything stays with the current user: no
//! administrator rights, nothing in Program Files, no services.

use std::os::windows::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use anyhow::{Context as _, Result};
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows_sys::Win32::System::Threading::{
    OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE, PROCESS_TERMINATE,
    QueryFullProcessImageNameW, TerminateProcess, WaitForSingleObject,
};

use crate::lang::tr;
use crate::registry::{self, RUN_KEY, UNINSTALL_KEY};
use crate::{formats, payload};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const PROGRAM: &str = "kasana.exe";
pub const UNINSTALLER: &str = "uninstall.exe";
/// The names of the installed files, one a line, which the uninstaller deletes.
const LIST: &str = "files.txt";
/// How long an update waits for Kasana to finish on its own before it ends it.
const GRACE: Duration = Duration::from_secs(12);
const NO_WINDOW: u32 = 0x0800_0000;

#[derive(Clone)]
pub struct Options {
    pub dir: PathBuf,
    /// Whether Kasana is about to quit on its own, which an update waits for.
    pub update: bool,
    pub desktop: bool,
    pub start_menu: bool,
    /// Whether the registry is written. Off only in tests.
    pub register: bool,
}

/// What the window shows while the work runs on another thread.
#[derive(Default)]
pub struct Progress {
    pub fraction: f32,
    pub label: String,
    pub outcome: Option<Result<(), String>>,
}

pub type Shared = Arc<Mutex<Progress>>;

fn report(shared: &Shared, fraction: f32, label: &str) {
    if let Ok(mut progress) = shared.lock() {
        progress.fraction = fraction;
        label.clone_into(&mut progress.label);
    }
}

fn settle(shared: &Shared, outcome: Result<()>) {
    if let Ok(mut progress) = shared.lock() {
        progress.outcome = Some(outcome.map_err(|error| format!("{error:#}")));
    }
}

pub fn default_dir() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map_or_else(std::env::temp_dir, PathBuf::from)
        .join("Programs")
        .join("Kasana")
}

/// Where Kasana is installed now, if it is.
pub fn installed_dir() -> Option<PathBuf> {
    let dir = PathBuf::from(registry::read_string(UNINSTALL_KEY, "InstallLocation")?);
    dir.join(PROGRAM).is_file().then_some(dir)
}

pub fn has_payload() -> bool {
    std::env::current_exe().is_ok_and(|program| payload::carried(&program))
}

/// Whether both paths name one folder, however they are written.
fn same(one: &Path, other: &Path) -> bool {
    let plain = |path: &Path| std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    plain(one) == plain(other)
}

pub fn install(options: &Options, shared: &Shared) {
    settle(shared, put(options, shared));
}

fn still_running() -> &'static str {
    tr(
        "Kasana is still running, close it and try again",
        "Kasana ещё запущена, закрой её и повтори",
    )
}

fn put(options: &Options, shared: &Shared) -> Result<()> {
    let me = std::env::current_exe()?;
    let dir = &options.dir;
    let exe = dir.join(PROGRAM);

    report(shared, 0.02, tr("Closing Kasana", "Закрываю Kasana"));
    stop(
        &exe,
        if options.update {
            GRACE
        } else {
            Duration::ZERO
        },
    );

    report(shared, 0.06, tr("Unpacking", "Распаковываю"));
    std::fs::create_dir_all(dir).with_context(|| dir.display().to_string())?;
    // Everything is unpacked beside the old files first, so an install that fails part way leaves
    // the old version whole.
    let fresh = dir.join(".new");
    std::fs::remove_dir_all(&fresh).ok();
    let unpacked = payload::unpack(
        &me,
        |name| fresh.join(name),
        |share| {
            if let Ok(mut progress) = shared.lock() {
                progress.fraction = 0.06 + 0.78 * share;
            }
        },
    )
    .and_then(|names| {
        payload::bare(&me, &fresh.join(UNINSTALLER))?;
        Ok(names)
    });
    let names = match unpacked {
        Ok(names) => names,
        Err(error) => {
            std::fs::remove_dir_all(&fresh).ok();
            return Err(error);
        }
    };

    report(shared, 0.88, tr("Installing", "Устанавливаю"));
    let moved = swap(dir, &fresh, &names);
    std::fs::remove_dir_all(&fresh).ok();
    moved?;
    std::fs::write(dir.join(LIST), names.join("\n"))?;

    report(shared, 0.94, tr("Adding shortcuts", "Создаю ярлыки"));
    if options.start_menu {
        shortcut("Programs", &exe, true);
    }
    if options.desktop {
        shortcut("Desktop", &exe, true);
    }
    if options.register {
        register(dir, &exe)?;
    }
    report(shared, 1., tr("Done", "Готово"));
    Ok(())
}

/// Moves the unpacked files over the installed ones, the program last. The old program is only
/// deleted once the new one stands in its place.
fn swap(dir: &Path, fresh: &Path, names: &[String]) -> Result<()> {
    let others = names
        .iter()
        .map(String::as_str)
        .filter(|name| *name != PROGRAM);
    for name in others.chain([UNINSTALLER]) {
        let to = dir.join(name);
        if let Some(folder) = to.parent() {
            std::fs::create_dir_all(folder)?;
        }
        std::fs::rename(fresh.join(name), &to).with_context(|| to.display().to_string())?;
    }
    let exe = dir.join(PROGRAM);
    let old = dir.join(".old.exe");
    std::fs::remove_file(&old).ok();
    let had = exe.exists();
    if had {
        std::fs::rename(&exe, &old).with_context(still_running)?;
    }
    if let Err(error) = std::fs::rename(fresh.join(PROGRAM), &exe) {
        if had {
            std::fs::rename(&old, &exe).ok();
        }
        return Err(error).context(exe.display().to_string());
    }
    std::fs::remove_file(&old).ok();
    Ok(())
}

fn register(dir: &Path, exe: &Path) -> Result<()> {
    let uninstaller = dir.join(UNINSTALLER);
    let size = |path: &Path| std::fs::metadata(path).map_or(0, |meta| meta.len());
    let key = registry::Writer::open(UNINSTALL_KEY)?;
    key.string("DisplayName", "Kasana")?;
    key.string("DisplayVersion", VERSION)?;
    key.string("Publisher", "kasateo")?;
    key.string("URLInfoAbout", "https://kasana.kasateo.lol")?;
    key.string("InstallLocation", &dir.display().to_string())?;
    key.string("DisplayIcon", &exe.display().to_string())?;
    let remove = format!("\"{}\" --uninstall", uninstaller.display());
    key.string("UninstallString", &remove)?;
    key.string("QuietUninstallString", &format!("{remove} --silent"))?;
    key.dword("NoModify", 1)?;
    key.dword("NoRepair", 1)?;
    let taken = (size(exe) + size(&uninstaller)) / 1024;
    key.dword("EstimatedSize", u32::try_from(taken).unwrap_or(u32::MAX))?;
    formats::register(exe)
}

/// Removes Kasana. `purge` deletes its settings and everything it saved as well.
pub fn uninstall(purge: bool, shared: &Shared) {
    settle(shared, remove(purge, shared));
}

fn remove(purge: bool, shared: &Shared) -> Result<()> {
    // Only the folder Kasana was installed into is ever cleaned: started from anywhere else, this
    // finds it in the registry.
    let running = std::env::current_exe()?;
    let beside = running
        .file_name()
        .is_some_and(|name| name.eq_ignore_ascii_case(UNINSTALLER));
    let dir = match beside {
        true => running.parent().context("no folder")?.to_path_buf(),
        false => installed_dir().context(tr("Kasana is not installed", "Kasana не установлена"))?,
    };
    let exe = dir.join(PROGRAM);

    report(shared, 0.1, tr("Closing Kasana", "Закрываю Kasana"));
    stop(&exe, Duration::ZERO);

    report(shared, 0.35, tr("Removing files", "Удаляю файлы"));
    if exe.exists() {
        std::fs::remove_file(&exe).with_context(still_running)?;
    }
    let list = std::fs::read_to_string(dir.join(LIST)).unwrap_or_default();
    for name in list.lines().filter(|name| payload::inside(name)) {
        let path = dir.join(name);
        std::fs::remove_file(&path).ok();
        // a folder goes once nothing is left in it
        for folder in path.ancestors().skip(1).take_while(|folder| *folder != dir) {
            if std::fs::remove_dir(folder).is_err() {
                break;
            }
        }
    }
    for name in [LIST, ".old.exe"] {
        std::fs::remove_file(dir.join(name)).ok();
    }

    report(shared, 0.65, tr("Removing shortcuts", "Удаляю ярлыки"));
    // The entries go only when they are about this very copy.
    let recorded = registry::read_string(UNINSTALL_KEY, "InstallLocation");
    if recorded.is_some_and(|recorded| same(Path::new(&recorded), &dir)) {
        registry::delete_tree(UNINSTALL_KEY);
    }
    let path = exe.display().to_string().to_lowercase();
    if registry::read_string(RUN_KEY, "Kasana")
        .is_some_and(|command| command.to_lowercase().contains(&path))
    {
        registry::delete_value(RUN_KEY, "Kasana");
    }
    formats::forget(&exe);
    shortcut("Programs", &exe, false);
    shortcut("Desktop", &exe, false);

    if purge {
        for base in ["APPDATA", "LOCALAPPDATA"] {
            if let Some(base) = std::env::var_os(base).filter(|base| !base.is_empty()) {
                std::fs::remove_dir_all(PathBuf::from(base).join("kasana")).ok();
            }
        }
    }
    // This very file cannot delete itself while it runs, so a helper does once it has ended, and
    // takes the folder along when nothing else is left in it.
    let script = "Wait-Process -Id ([int]$env:K_PID) -ErrorAction SilentlyContinue; \
        Start-Sleep -Milliseconds 400; \
        Remove-Item -LiteralPath $env:K_ME -Force -ErrorAction SilentlyContinue; \
        if ((Test-Path -LiteralPath $env:K_DIR) -and \
        -not (Get-ChildItem -LiteralPath $env:K_DIR -Force)) \
        { Remove-Item -LiteralPath $env:K_DIR -Force }";
    powershell(script)
        .env("K_PID", std::process::id().to_string())
        .env("K_ME", dir.join(UNINSTALLER))
        .env("K_DIR", &dir)
        .current_dir(std::env::temp_dir())
        .spawn()
        .ok();
    report(shared, 1., tr("Done", "Готово"));
    Ok(())
}

fn powershell(script: &str) -> Command {
    let mut command = Command::new("powershell");
    command
        .args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden"])
        .args(["-Command", script])
        .creation_flags(NO_WINDOW);
    command
}

/// Creates or deletes `Kasana.lnk` in a special folder, `Programs` being the Start menu. A missing
/// shortcut is not worth failing an install for.
fn shortcut(folder: &str, exe: &Path, create: bool) {
    let script = match create {
        true => {
            "$l=Join-Path ([Environment]::GetFolderPath($env:K_FOLDER)) 'Kasana.lnk'; \
             $s=(New-Object -ComObject WScript.Shell).CreateShortcut($l); \
             $s.TargetPath=$env:K_EXE; $s.WorkingDirectory=Split-Path $env:K_EXE; \
             $s.IconLocation=$env:K_EXE; $s.Description='Kasana'; $s.Save()"
        }
        false => {
            "$l=Join-Path ([Environment]::GetFolderPath($env:K_FOLDER)) 'Kasana.lnk'; \
             if ((Test-Path -LiteralPath $l) -and \
             ((New-Object -ComObject WScript.Shell).CreateShortcut($l).TargetPath -eq $env:K_EXE)) \
             { Remove-Item -LiteralPath $l -Force }"
        }
    };
    powershell(script)
        .env("K_FOLDER", folder)
        .env("K_EXE", exe)
        .status()
        .ok();
}

/// Waits up to `grace` for the copies of Kasana started from exactly this file to end, then ends
/// the ones that did not. Any other program is left alone.
fn stop(exe: &Path, grace: Duration) {
    let until = Instant::now() + grace;
    for process in running(exe) {
        let left = until.saturating_duration_since(Instant::now());
        // SAFETY: `running` hands out open handles, each closed here once.
        unsafe {
            if WaitForSingleObject(process, left.as_millis() as u32) != 0 {
                TerminateProcess(process, 0);
                WaitForSingleObject(process, 4000);
            }
            CloseHandle(process);
        }
    }
}

/// The processes started from exactly this file, each as an open handle.
fn running(exe: &Path) -> Vec<HANDLE> {
    let target = exe.display().to_string().to_lowercase();
    let mut found = Vec::new();
    // SAFETY: every handle is checked before use, and the buffers outlive the calls they go to.
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snapshot.is_null() || snapshot as isize == -1 {
            return found;
        }
        let mut entry: PROCESSENTRY32W = std::mem::zeroed();
        entry.dwSize = size_of::<PROCESSENTRY32W>() as u32;
        let mut more = Process32FirstW(snapshot, &raw mut entry) != 0;
        while more {
            let long = entry.szExeFile.iter().position(|unit| *unit == 0);
            let name = String::from_utf16_lossy(&entry.szExeFile[..long.unwrap_or(0)]);
            if name.eq_ignore_ascii_case(PROGRAM) {
                let access =
                    PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_TERMINATE | PROCESS_SYNCHRONIZE;
                let process = OpenProcess(access, 0, entry.th32ProcessID);
                if !process.is_null() {
                    let mut buffer = [0u16; 1024];
                    let mut long = buffer.len() as u32;
                    let named =
                        QueryFullProcessImageNameW(process, 0, buffer.as_mut_ptr(), &raw mut long);
                    let path = String::from_utf16_lossy(&buffer[..long as usize]);
                    match named != 0 && path.to_lowercase() == target {
                        true => found.push(process),
                        false => {
                            CloseHandle(process);
                        }
                    }
                }
            }
            more = Process32NextW(snapshot, &raw mut entry) != 0;
        }
        CloseHandle(snapshot);
    }
    found
}
