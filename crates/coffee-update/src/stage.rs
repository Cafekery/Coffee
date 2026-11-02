//! Files and platform tools; callers run all of this on a background queue.

use super::manifest::{self, File, Manifest};
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs::{self, DirBuilder};
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

#[derive(Clone, Debug)]
pub(crate) struct Paths {
    pub root: PathBuf,
    pub app: PathBuf,
    pub id: String,
    pub team: Option<String>,
    pub macos: String,
}

#[derive(Clone, Debug)]
pub(crate) struct Staged {
    pub dir: PathBuf,
    pub app: PathBuf,
    pub manifest: Manifest,
}

/// A download folder, removed in the background when dropped before the update is ready.
pub(crate) struct Workspace(Option<PathBuf>);

impl Workspace {
    pub fn path(&self) -> &Path { self.0.as_deref().expect("workspace is kept") }

    /// Takes the path out, so nothing is removed.
    pub fn keep(mut self) -> PathBuf { self.0.take().expect("workspace is kept") }
}

impl Drop for Workspace {
    fn drop(&mut self) {
        if let Some(dir) = self.0.take() {
            coffee::sys::dispatch(coffee::sys::background_queue(), move || { let _ = fs::remove_dir_all(dir); });
        }
    }
}

pub(crate) fn io<T>(r: std::io::Result<T>) -> Result<T, String> { r.map_err(|e| e.to_string()) }

pub(crate) fn tool(command: &mut Command) -> Result<Output, String> {
    let output = io(command.output())?;
    if !output.status.success() {
        return Err(format!("{} failed: {}", command.get_program().to_string_lossy(), String::from_utf8_lossy(&output.stderr).trim()));
    }
    Ok(output)
}

pub(crate) fn plist(app: &Path, key: &str) -> Result<String, String> {
    let output = tool(Command::new("/usr/bin/plutil").args(["-extract", key, "raw", "-o", "-"]).arg(app.join("Contents/Info.plist")))?;
    Ok(String::from_utf8(output.stdout).map_err(|_| "invalid bundle property")?.trim().into())
}

pub(crate) fn team(path: &Path) -> Result<Option<String>, String> {
    let output = tool(Command::new("/usr/bin/codesign").args(["-d", "--verbose=4"]).arg(path))?;
    let text = String::from_utf8_lossy(&output.stderr);
    Ok(text.lines().find_map(|s| s.strip_prefix("TeamIdentifier=")).filter(|s| *s != "not set" && !s.is_empty()).map(str::to_string))
}

pub(crate) fn private_dir(path: &Path) -> Result<(), String> {
    io(DirBuilder::new().recursive(true).mode(0o700).create(path))?;
    let meta = io(fs::symlink_metadata(path))?;
    if !meta.is_dir() || meta.file_type().is_symlink() { return Err("Updates must be a private directory, not a symlink".into()); }
    io(fs::set_permissions(path, fs::Permissions::from_mode(0o700)))
}

impl Paths {
    pub fn running() -> Result<Self, String> {
        let exe = io(std::env::current_exe())?;
        let app = exe.ancestors().find(|p| p.extension().is_some_and(|x| x == "app")).ok_or("Updates require an .app with a bundle identifier; this is a bare binary")?.to_path_buf();
        let app = io(fs::canonicalize(app))?;
        let id = plist(&app, "CFBundleIdentifier")?;
        if id.is_empty() || !id.bytes().all(|b| b.is_ascii_alphanumeric() || b".-".contains(&b)) { return Err("Updates require a valid bundle identifier".into()); }
        let home = std::env::var_os("HOME").ok_or("Updates require a home directory")?;
        let root = PathBuf::from(home).join("Library/Application Support").join(&id).join("Updates");
        private_dir(&root)?;
        let macos = String::from_utf8(tool(Command::new("/usr/bin/sw_vers").arg("-productVersion"))?.stdout).map_err(|_| "invalid macOS version")?.trim().to_string();
        manifest::version(&macos)?;
        let team = team(&app).unwrap_or_default();
        Ok(Self { root, app, id, team, macos })
    }

    pub fn workspace(&self) -> Result<Workspace, String> {
        let dir = self.root.join(format!("stage-{}-{}", std::process::id(), nonce()));
        let workspace = Workspace(Some(dir.clone()));
        io(DirBuilder::new().mode(0o700).create(&dir))?;
        io(DirBuilder::new().mode(0o700).create(dir.join("files")))?;
        Ok(workspace)
    }
}

pub(crate) fn nonce() -> u128 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos())
}

pub(crate) fn hash(path: &Path, file: &File) -> Result<(), String> {
    if io(fs::metadata(path))?.len() != file.size { return Err("update download has the wrong size".into()); }
    let digest = io(coffee::crypto::sha256_file(path))?;
    if digest != file.hash { return Err(format!("update download has the wrong SHA-256 (expected {}, got {})", super::codec::hex(&file.hash), super::codec::hex(&digest))); }
    Ok(())
}

/// Checks the signature at `path` is intact and chains to a trusted signing authority for `team`. The TeamIdentifier
/// text alone proves nothing: a self-signed certificate can claim any.
pub(crate) fn codesign(path: &Path, team: Option<&str>) -> Result<(), String> {
    let mut command = Command::new("/usr/bin/codesign");
    command.args(["--verify", "--deep", "--strict"]);
    match team {
        Some(team) if team.len() == 10 && team.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit()) => {
            command.arg("-R").arg(format!("=anchor apple generic and certificate leaf[subject.OU] = \"{team}\""));
        }
        Some(_) => return Err("the running app's Team ID is not valid, so its updates can't be checked".into()),
        None => return Err("the running app isn't signed by a Developer ID team, so its updates can't be checked".into()),
    }
    tool(command.arg(path)).map(drop)
}

/// The one app an update's zip unpacked to.
pub(crate) fn unpacked(dir: &Path) -> Result<PathBuf, String> {
    let mut apps = Vec::new();
    for entry in io(fs::read_dir(dir.join("unpacked")))? {
        let entry = io(entry)?;
        if entry.path().extension().is_some_and(|x| x == "app") {
            if !io(entry.file_type())?.is_dir() { return Err("top-level .app is not a directory".into()); }
            apps.push(entry.path());
        }
    }
    if apps.len() != 1 { return Err("update zip must contain exactly one top-level .app".into()); }
    Ok(apps.remove(0))
}

/// Checks `app` is this app at exactly the signed `build`, signed by its team.
pub(crate) fn bundle(paths: &Paths, app: &Path, build: u64) -> Result<(), String> {
    if plist(app, "CFBundleIdentifier")? != paths.id { return Err("update bundle has another identifier".into()); }
    if plist(app, "CFBundleVersion")? != build.to_string() { return Err("update bundle has another build number".into()); }
    codesign(app, paths.team.as_deref())
}

/// Refuses to replace an app that isn't older than `build`. The running build is, but a newer app
/// may have been put in its place on disk since.
pub(crate) fn older(paths: &Paths, build: u64) -> Result<(), String> {
    if plist(&paths.app, "CFBundleVersion")?.parse::<u64>().is_ok_and(|n| n >= build) { return Err("this build or a newer one is already installed".into()); }
    Ok(())
}

/// What the system reads only from the bundle at launch, so a dylib can't bring it: Info.plist
/// without its versions, the entitlements, and the icons' hashes.
type Fixed = (String, Vec<u8>, BTreeMap<OsString, [u8; 32]>);

fn fixed(app: &Path) -> Result<Fixed, String> {
    let output = tool(Command::new("/usr/bin/plutil").args(["-convert", "xml1", "-o", "-"]).arg(app.join("Contents/Info.plist")))?;
    let text = String::from_utf8(output.stdout).map_err(|_| "invalid bundle properties")?;
    let mut lines = text.lines();
    let mut info = String::new();
    while let Some(line) = lines.next() {
        if line == "\t<key>CFBundleVersion</key>" || line == "\t<key>CFBundleShortVersionString</key>" || line == "\t<key>CoffeeVersion</key>" { lines.next(); } else { info.push_str(line); info.push('\n'); }
    }
    let entitlements = tool(Command::new("/usr/bin/codesign").args(["-d", "--entitlements", "-", "--xml"]).arg(app))?.stdout;
    let mut icons = BTreeMap::new();
    let resources = app.join("Contents/Resources");
    if resources.exists() {
        for entry in io(fs::read_dir(resources))? {
            let entry = io(entry)?;
            if entry.file_name() == "Assets.car" || entry.path().extension().is_some_and(|x| x == "icns") {
                icons.insert(entry.file_name(), io(coffee::crypto::sha256_file(&entry.path()))?);
            }
        }
    }
    Ok((info, entitlements, icons))
}

pub(crate) fn verify(paths: &Paths, workspace: Workspace, mut manifest: Manifest) -> Result<Staged, String> {
    let dir = workspace.path();
    hash(&dir.join("files").join(&manifest.bundle.name), &manifest.bundle)?;
    if !manifest.release.needs_restart && let Some(hot) = &manifest.hot {
        hash(&dir.join("files").join(&hot.name), hot)?;
        codesign(&dir.join("files").join(&hot.name), paths.team.as_deref())?;
    }
    let target = dir.join("unpacked");
    io(fs::create_dir(&target))?;
    tool(Command::new("/usr/bin/ditto").args(["-x", "-k"]).arg(dir.join("files").join(&manifest.bundle.name)).arg(&target))?;
    let app = unpacked(dir)?;
    bundle(paths, &app, manifest.release.build)?;
    if !manifest.release.needs_restart {
        let same = fixed(&app).and_then(|new| Ok(new == fixed(&paths.app)?));
        manifest.release.needs_restart = same != Ok(true);
    }
    Ok(Staged { dir: workspace.keep(), app, manifest })
}

pub(crate) fn recheck(paths: &Paths, staged: &Staged) -> Result<(), String> {
    older(paths, staged.manifest.release.build)?;
    hash(&staged.dir.join("files").join(&staged.manifest.bundle.name), &staged.manifest.bundle)?;
    if !staged.manifest.release.needs_restart && let Some(hot) = &staged.manifest.hot {
        hash(&staged.dir.join("files").join(&hot.name), hot)?;
        codesign(&staged.dir.join("files").join(&hot.name), paths.team.as_deref())?;
    }
    bundle(paths, &staged.app, staged.manifest.release.build)
}

pub(crate) fn sync_tree(path: &Path) -> Result<(), String> {
    let kind = io(fs::symlink_metadata(path))?.file_type();
    if kind.is_symlink() { return Ok(()); }
    if kind.is_dir() {
        for entry in io(fs::read_dir(path))? { sync_tree(&io(entry)?.path())?; }
    }
    io(fs::File::open(path).and_then(|file| file.sync_all()))
}
