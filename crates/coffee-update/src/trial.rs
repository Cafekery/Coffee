//! Durable update transactions: both bundle names remain launchable at every interruption.

use super::stage::{self, Paths, Staged, io};
use super::trial_sys as sys;
use super::manifest::Manifest;
use super::{Config, State};
use coffee::json::Value;
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Clone, Debug)]
pub(crate) struct Pending {
    pub from: u64,
    pub to: u64,
    pub restart: bool,
    pub channel: String,
    pub app: PathBuf,
    pub next: PathBuf,
    pub dir: PathBuf,
    pub fd: i32,
    pub pid: u32,
    pub started: String,
    pub watcher: u32,
    pub watcher_started: String,
}

pub(crate) struct Startup {
    pub paths: Paths,
    pub pending: Option<Pending>,
    /// An update left for this launch to install by restart.
    pub deferred: Option<(Pending, Staged)>,
    pub state: State,
    pub exit: bool,
}

impl Startup {
    pub fn new(paths: Paths, state: State) -> Self { Self { paths, pending: None, deferred: None, state, exit: false } }
}

pub(crate) fn atomic(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let temporary = path.with_extension(format!("tmp-{}-{}", std::process::id(), stage::nonce()));
    let result = (|| {
        let mut file = io(OpenOptions::new().write(true).create_new(true).mode(0o600).open(&temporary))?;
        io(file.write_all(bytes))?;
        io(file.sync_all())?;
        io(fs::rename(&temporary, path))?;
        sync_parent(path)
    })();
    if result.is_err() { let _ = fs::remove_file(temporary); }
    result
}

fn sync_parent(path: &Path) -> Result<(), String> { io(File::open(path.parent().ok_or("path has no parent")?).and_then(|d| d.sync_all())) }

pub(crate) fn failed(root: &Path) -> Result<Vec<u64>, String> {
    let text = match fs::read_to_string(root.join("failed")) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e.to_string()),
    };
    text.lines().map(|s| s.parse().map_err(|_| "invalid failed-build record".into())).collect()
}

pub(crate) fn fail(root: &Path, build: u64) -> Result<(), String> {
    let mut builds = failed(root)?;
    if !builds.contains(&build) { builds.push(build); }
    atomic(&root.join("failed"), builds.iter().map(|n| format!("{n}\n")).collect::<String>().as_bytes())
}

pub(crate) fn process_start(pid: u32) -> Result<String, String> {
    let output = stage::tool(Command::new("/bin/ps").args(["-p", &pid.to_string(), "-o", "lstart="]).env("LC_ALL", "C"))?;
    let value = String::from_utf8(output.stdout).map_err(|_| "invalid process start time")?;
    if value.trim().is_empty() { return Err("process has ended".into()); }
    Ok(value.trim_end_matches('\n').into())
}

impl Pending {
    pub fn status(&self) -> PathBuf { self.dir.join("status") }
    pub fn fifo(&self) -> PathBuf { self.dir.join("healthy.fifo") }
    pub fn identity(&self) -> PathBuf { self.dir.join("identity") }
    pub fn mark(&self, status: &str) -> Result<(), String> { atomic(&self.status(), status.as_bytes()) }
    pub fn status_text(&self) -> String { fs::read_to_string(self.status()).unwrap_or_default().trim().into() }

    pub fn write(&self, root: &Path) -> Result<(), String> {
        let s = |v: String| Value::String(v);
        let fields = [
            ("from", self.from.to_string()), ("to", self.to.to_string()),
            ("mode", if self.restart { "restart" } else { "hot" }.into()),
            ("channel", self.channel.clone()),
            ("app", self.app.to_str().ok_or("app path is not UTF-8")?.into()),
            ("next", self.next.to_str().ok_or("staged path is not UTF-8")?.into()),
            ("dir", self.dir.to_str().ok_or("update path is not UTF-8")?.into()),
            ("fd", self.fd.to_string()), ("pid", self.pid.to_string()), ("started", self.started.clone()),
            ("watcher", self.watcher.to_string()), ("watcher-started", self.watcher_started.clone()),
        ];
        atomic(&root.join("pending.json"), Value::Object(fields.into_iter().map(|(k, v)| (k.into(), s(v))).collect()).to_string().as_bytes())
    }

    pub fn read(root: &Path) -> Result<Option<Self>, String> {
        let bytes = match fs::read(root.join("pending.json")) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e.to_string()),
        };
        if bytes.len() > 64 * 1024 { return Err("pending update record is too large".into()); }
        let value = Value::parse(std::str::from_utf8(&bytes).map_err(|_| "invalid pending record")?)?;
        let get = |key| value.get(key).and_then(Value::as_str).ok_or_else(|| format!("pending record has no {key}"));
        let parse = |key| get(key)?.parse::<u64>().map_err(|_| "invalid pending build or process".to_string());
        let fd = get("fd")?.parse().map_err(|_| "invalid pending descriptor")?;
        let record = Self {
            from: parse("from")?, to: parse("to")?, restart: match get("mode")? { "hot" => false, "restart" => true, _ => return Err("invalid pending mode".into()) },
            channel: get("channel")?.into(), app: get("app")?.into(), next: get("next")?.into(), dir: get("dir")?.into(), fd,
            pid: u32::try_from(parse("pid")?).map_err(|_| "invalid pid")?, started: get("started")?.into(),
            watcher: u32::try_from(parse("watcher")?).map_err(|_| "invalid watcher pid")?, watcher_started: get("watcher-started")?.into(),
        };
        if record.from >= record.to || record.dir.parent() != Some(root) || !record.dir.file_name().is_some_and(|n| n.to_string_lossy().starts_with("stage-"))
            || !record.app.is_absolute() || record.app.file_name() != record.next.file_name()
            || record.next.parent().and_then(Path::parent) != record.app.parent()
            || !record.next.parent().and_then(Path::file_name).is_some_and(|n| n.to_string_lossy().starts_with(".coffee-update-"))
        { return Err("invalid pending update paths or builds".into()); }
        Ok(Some(record))
    }

    pub fn signal(&self, message: &str) -> Result<(), String> {
        let message = format!("{message}\n");
        if self.pid == std::process::id() && self.fd >= 0 { return sys::message(self.fd, &message); }
        let mut fifo = io(OpenOptions::new().read(true).write(true).custom_flags(4 | 0x1000000).open(self.fifo()))?;
        io(fifo.write_all(message.as_bytes()))
    }

    pub fn close(&mut self) {
        if self.pid == std::process::id() && self.fd >= 0 { sys::release(self.fd); self.fd = -1; }
    }

    pub fn watch(&mut self, root: &Path, resume: bool) -> Result<(), String> {
        self.pid = std::process::id();
        self.started = process_start(self.pid)?;
        let mode = if self.restart { if resume { "restart-trial" } else { "restart" } } else { "hot" };
        let executable = std::env::current_exe().ok().and_then(|p| Some(p.file_name()?.to_string_lossy().into_owned())).ok_or("cannot name the running executable")?;
        let args = vec![mode.into(), self.pid.to_string(), self.started.clone(), self.app.to_string_lossy().into(), self.next.to_string_lossy().into(),
            self.status().to_string_lossy().into(), root.join("failed").to_string_lossy().into(), self.to.to_string(), self.fifo().to_string_lossy().into(),
            self.identity().to_string_lossy().into(), "30".into(), OPENER.into(), root.join("pending.json").to_string_lossy().into(), executable];
        let (fd, watcher) = sys::watcher(&args)?;
        self.fd = fd;
        self.watcher = watcher;
        let result = process_start(watcher).and_then(|started| { self.watcher_started = started; self.write(root) });
        if result.is_err() { let _ = self.signal("failed"); self.close(); }
        result
    }
}

/// Copies the update beside the app and records it; `Pending::watch` starts its watcher.
pub(crate) fn prepare(paths: &Paths, staged: &Staged, from: u64, channel: &str) -> Result<Pending, String> {
    stage::recheck(paths, staged)?;
    let sibling = paths.app.parent().ok_or("installed app has no parent")?.join(format!(".coffee-update-{}-{}-{}", paths.id, std::process::id(), stage::nonce()));
    stage::private_dir(&sibling)?;
    let next = sibling.join(paths.app.file_name().ok_or("app has no name")?);
    if let Err(error) = stage::tool(Command::new("/usr/bin/ditto").arg(&staged.app).arg(&next)).and_then(|_| stage::bundle(paths, &next, staged.manifest.release.build)) {
        let _ = fs::remove_dir_all(&sibling);
        return Err(error);
    }
    stage::sync_tree(&next)?;
    sync_parent(&next)?;
    sync_parent(&sibling)?;
    stage::sync_tree(&staged.dir.join("files"))?;
    let record = Pending { from, to: staged.manifest.release.build, restart: staged.manifest.release.needs_restart,
        channel: channel.into(), app: paths.app.clone(), next, dir: staged.dir.clone(), fd: -1, pid: std::process::id(), started: process_start(std::process::id())?, watcher: 0, watcher_started: String::new() };
    sys::fifo(&record.fifo())?;
    record.mark("prepared")?;
    record.write(&paths.root)?;
    Ok(record)
}

pub(crate) fn cleanup(root: &Path, pending: Option<&Pending>) -> Result<(), String> {
    for entry in io(fs::read_dir(root))? {
        let entry = io(entry)?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = entry.path();
        if pending.is_some_and(|p| p.dir == path) { continue; }
        if name.starts_with("stage-") {
            if io(entry.file_type())?.is_dir() { io(fs::remove_dir_all(path))?; } else { io(fs::remove_file(path))?; }
        } else if name.starts_with("pending.tmp-") || name.starts_with("failed.tmp-") { io(fs::remove_file(path))?; }
    }
    Ok(())
}

pub(crate) fn clear(root: &Path, pending: &Pending) -> Result<(), String> {
    if let Some(parent) = pending.next.parent() && parent.exists() && !sys::runs_from(std::process::id(), parent) {
        io(fs::remove_dir_all(parent))?;
        sync_parent(parent)?;
    }
    match fs::remove_file(root.join("pending.json")) {
        Ok(()) => sync_parent(&root.join("pending.json"))?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {},
        Err(e) => return Err(e.to_string()),
    }
    if pending.dir.exists() { io(fs::remove_dir_all(&pending.dir))?; }
    Ok(())
}

pub(crate) fn startup(mut paths: Paths, config: Config, recovery: Option<PathBuf>) -> Result<Startup, String> {
    let Some(mut pending) = Pending::read(&paths.root)? else {
        cleanup_siblings(&paths, None)?;
        cleanup(&paths.root, None)?;
        return Ok(Startup::new(paths, State::Idle));
    };
    if let Some(hint) = recovery && hint != paths.root.join("pending.json") { return Err("invalid recovery record location".into()); }
    cleanup_siblings(&paths, Some(&pending))?;
    cleanup(&paths.root, Some(&pending))?;
    let status = pending.status_text();
    if config.build > pending.to && paths.app == pending.app || status == "deferred" && (config.build != pending.from || paths.app != pending.app) {
        clear(&paths.root, &pending)?;
        return Ok(Startup::new(paths, State::Idle));
    }
    let installed = stage::plist(&pending.app, "CFBundleVersion")?.parse::<u64>().map_err(|_| "invalid installed build")?;
    let backup = stage::plist(&pending.next, "CFBundleVersion").ok().and_then(|s| s.parse::<u64>().ok());
    if config.build == pending.from {
        if status == "deferred" {
            pending.restart = true;
            return match rebuild(&paths, &pending, config) {
                Ok(staged) => {
                    let state = State::Ready(staged.manifest.release.clone());
                    Ok(Startup { deferred: Some((pending, staged)), ..Startup::new(paths, state) })
                }
                Err(error) => { clear(&paths.root, &pending)?; Ok(Startup::new(paths, State::Failed(error))) }
            };
        }
        if (status == "prepared" || status == "quit") && installed == pending.from || status == "disk-failed" {
            let state = if status == "disk-failed" { State::Failed("The update ran, but replacing the app on disk failed; the old app is intact.".into()) } else { State::Idle };
            clear(&paths.root, &pending)?;
            return Ok(Startup::new(paths, state));
        }
        fail(&paths.root, pending.to)?;
        pending.mark("rolled-back")?;
        if installed == pending.to {
            if backup != Some(pending.from) { return Err("cannot recover update: old bundle is missing".into()); }
            sys::exchange(&pending.app, &pending.next)?;
            sync_parent(&pending.app)?;
            sync_parent(&pending.next)?;
        } else if installed != pending.from { return Err("installed app has an unexpected build during recovery".into()); }
        paths.app = pending.app.clone();
        clear(&paths.root, &pending)?;
        return Ok(Startup::new(paths, State::RolledBack { build: config.build }));
    }
    if config.build != pending.to { return Err("pending update belongs to another build".into()); }
    if status == "healthy" && installed == pending.to {
        clear(&paths.root, &pending)?;
        paths.app = pending.app.clone();
        return Ok(Startup::new(paths, State::Idle));
    }
    if status == "rolled-back" || failed(&paths.root)?.contains(&config.build) {
        let old = if installed == pending.from { &pending.app } else if backup == Some(pending.from) { &pending.next }
            else { return Err("cannot resume rollback: old bundle is missing".into()); };
        stage::tool(Command::new(OPENER).args(["-n", "--env"]).arg(format!("COFFEE_UPDATE_RECOVERY={}", paths.root.join("pending.json").display())).arg(old))?;
        return Ok(Startup { exit: true, ..Startup::new(paths, State::Failed("This build was rolled back; the old build is finishing recovery.".into())) });
    }
    paths.app = pending.app.clone();
    atomic(&pending.identity(), format!("{}\n{}\n", std::process::id(), process_start(std::process::id())?).as_bytes())?;
    let watcher_alive = pending.watcher != 0 && process_start(pending.watcher).ok().as_deref() == Some(pending.watcher_started.as_str());
    if !watcher_alive {
        pending.watch(&paths.root, true)?;
        pending.signal("arm")?;
    }
    Ok(Startup { pending: Some(pending), ..Startup::new(paths, State::Idle) })
}

pub(crate) fn exchange(pending: &Pending) -> Result<(), String> {
    sys::exchange(&pending.app, &pending.next)?;
    sync_parent(&pending.app)?;
    sync_parent(&pending.next)
}

const OPENER: &str = "/usr/bin/open";

/// The pending update's manifest, its signature and build checked again.
fn signed(paths: &Paths, pending: &Pending, config: Config) -> Result<Manifest, String> {
    let bytes = io(fs::read(pending.dir.join("update.manifest")))?;
    let manifest = super::manifest::parse(&bytes, Config { build: pending.from, ..config }, &pending.channel, super::manifest::version(&paths.macos)?, &[])?.ok_or("pending update is not newer")?;
    if manifest.release.build != pending.to { return Err("pending update differs from its signed manifest".into()); }
    Ok(manifest)
}

/// A deferred update as it was staged, once both it and the copy beside the app still verify.
fn rebuild(paths: &Paths, pending: &Pending, config: Config) -> Result<Staged, String> {
    let mut manifest = signed(paths, pending, config)?;
    manifest.release.needs_restart = true;
    let staged = Staged { dir: pending.dir.clone(), app: stage::unpacked(&pending.dir)?, manifest };
    stage::recheck(paths, &staged)?;
    stage::bundle(paths, &pending.next, pending.to)?;
    Ok(staged)
}

pub(crate) fn verify_pending(paths: &Paths, pending: &Pending, config: Config) -> Result<(), String> {
    let manifest = signed(paths, pending, config)?;
    if manifest.release.needs_restart && !pending.restart { return Err("trial differs from its signed manifest".into()); }
    stage::hash(&pending.dir.join("files").join(&manifest.bundle.name), &manifest.bundle)?;
    if !pending.restart {
        stage::older(paths, pending.to)?;
        if let Some(hot) = manifest.hot { stage::hash(&pending.dir.join("files").join(&hot.name), &hot)?; }
    }
    stage::codesign(if pending.restart { &pending.app } else { &pending.next }, paths.team.as_deref())
}

fn cleanup_siblings(paths: &Paths, pending: Option<&Pending>) -> Result<(), String> {
    let parent = paths.app.parent().ok_or("app has no parent")?;
    let prefix = format!(".coffee-update-{}-", paths.id);
    for entry in io(fs::read_dir(parent))? {
        let entry = io(entry)?;
        if entry.file_name().to_string_lossy().starts_with(&prefix) && pending.is_none_or(|p| p.next.parent() != Some(entry.path().as_path()))
            && !sys::runs_from(std::process::id(), &entry.path())
        {
            if io(entry.file_type())?.is_dir() { io(fs::remove_dir_all(entry.path()))?; } else { io(fs::remove_file(entry.path()))?; }
        }
    }
    Ok(())
}
