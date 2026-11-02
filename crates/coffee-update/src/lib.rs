//! Signed updates for a Coffee app: checking, downloading and installing a newer build.
//!
//! The manifest's signature, app name, build number and file hashes are all checked before
//! anything is loaded or run, and a build that failed is not offered again.

use coffee::{Cx, Entity};
use std::time::Duration;
use std::cell::Cell;
use std::rc::Rc;
use std::path::PathBuf;

mod codec;
mod feed;
mod manifest;
mod stage;
mod trial;
mod trial_sys;
mod timer_sys;

/// Where an app's updates come from and which build is running.
#[derive(Clone, Copy)]
pub struct Config {
    /// The update feed URL.
    pub feed: &'static str,
    /// The app's name in the signed manifest; a manifest for another app is refused.
    pub app: &'static str,
    /// The raw 32-byte Ed25519 public key releases are signed with, base64.
    pub public_key: &'static str,
    /// This build's number. Only a higher one is ever installed.
    pub build: u64,
}

/// A newer build named by the signed manifest.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Release {
    /// The version shown to the user.
    pub version: String,
    /// The build number, higher than the running build's.
    pub build: u64,
    /// What changed in this release.
    pub notes: Vec<Note>,
    /// Whether installing it needs the app to restart.
    pub needs_restart: bool,
}

/// One heading of release notes and its items.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Note {
    /// The heading the items sit under.
    pub heading: String,
    /// The lines under the heading.
    pub items: Vec<String>,
}

/// Where checking, downloading and installing an update is.
#[derive(Clone, Debug, PartialEq)]
pub enum State {
    /// Nothing has been asked of the updater yet.
    Idle,
    /// Asking the feed for a signed manifest.
    Checking,
    /// This build is the newest one on its channel.
    UpToDate,
    /// A newer build is named by the manifest.
    Available(Release),
    /// Fetching the newer build; `progress` runs from 0.0 to 1.0.
    Downloading {
        /// The build being fetched.
        release: Release,
        /// How much of the download is done.
        progress: f32,
    },
    /// The build is downloaded and verified, ready to install.
    Ready(Release),
    /// The build is being installed.
    Installing(Release),
    /// The last action failed, with the reason.
    Failed(String),
    /// A new build never reported healthy, so the previous build `build` is running again.
    RolledBack {
        /// The build that is running again.
        build: u64,
    },
}

type TokenReady = Box<dyn FnOnce(Option<String>, &mut Cx)>;
type Authorize = Rc<dyn Fn(&mut Cx, TokenReady)>;
type Restart = Rc<dyn Fn(&mut Cx) -> bool>;
type Available = Rc<dyn Fn(&mut Cx)>;
type RequestReady = Box<dyn FnOnce(Result<coffee::http::Request, String>, Option<String>, &mut Cx)>;

/// Update state for one app, read by views from its entity.
pub struct Updater {
    config: Config,
    state: State,
    channel: String,
    authorize: Option<Authorize>,
    on_restart: Option<Restart>,
    on_available: Option<Available>,
    timer: Option<timer_sys::Timer>,
    timer_epoch: u64,
    epoch: Rc<Cell<u64>>,
    me: Option<Entity<Updater>>,
    paths: Option<stage::Paths>,
    initializing: bool,
    queued_check: Option<bool>,
    manifest: Option<manifest::Manifest>,
    signed: Option<Vec<u8>>,
    assets: Vec<(String, String)>,
    staged: Option<stage::Staged>,
    pending: Option<trial::Pending>,
    /// A copied update that installs by restart, at `install` or the next launch.
    deferred: Option<trial::Pending>,
    on_trial: bool,
    busy: bool,
    refused: bool,
    install_requested: bool,
    acted: bool,
    health_requested: bool,
    validating: bool,
    validated: bool,
    cleaning: bool,
}

impl Updater {
    /// Creates update state for `config` and returns its entity.
    pub fn new(config: Config, cx: &mut Cx) -> Entity<Updater> {
        let recovery = take_environment("COFFEE_UPDATE_RECOVERY").map(PathBuf::from);
        let hint = take_environment("COFFEE_UPDATE_PENDING").map(PathBuf::from);
        let early = hint.as_deref().and_then(std::path::Path::parent).and_then(|root| trial::Pending::read(root).ok().flatten())
            .filter(|p| p.to == config.build && (p.restart || p.pid == std::process::id()));
        let me = Self::create(config, move || stage::Paths::running().and_then(|paths| trial::startup(paths, config, recovery)), cx);
        if let Some(pending) = early { me.update(cx, |u, _| { u.pending = Some(pending); u.on_trial = true; }); }
        me
    }

    fn create(config: Config, initialize: impl FnOnce() -> Result<trial::Startup, String> + Send + 'static, cx: &mut Cx) -> Entity<Updater> {
        let me = cx.new(Self {
            config, state: State::Idle, channel: "stable".into(), authorize: None, on_restart: None, on_available: None, timer: None, timer_epoch: 0,
            epoch: Rc::new(Cell::new(0)), me: None, paths: None, initializing: true, queued_check: None,
            manifest: None, signed: None, assets: Vec::new(), staged: None, pending: None, deferred: None, on_trial: false,
            busy: false, refused: false, install_requested: false, acted: false, health_requested: false, validating: false, validated: false, cleaning: false,
        });
        me.update(cx, |u, _| u.me = Some(me));
        cx.on_quit(&me, |u, _| u.quitting());
        cx.on_hot_swap(&me, |u, _| u.swapping());
        cx.spawn(&me, initialize, |u, result, cx| {
            u.initializing = false;
            match result {
                Ok(startup) => {
                    u.paths = Some(startup.paths);
                    u.pending = startup.pending;
                    u.on_trial = u.pending.is_some();
                    u.state = startup.state;
                    if startup.exit { cx.quit(); return; }
                    if u.busy && let Some(p) = &u.pending { let _ = p.signal("hold"); }
                    if u.health_requested { u.healthy(cx); }
                    if let Some((pending, staged)) = startup.deferred {
                        u.staged = Some(staged);
                        u.deferred = Some(pending);
                        u.install(cx);
                    }
                    if let Some(manual) = u.queued_check.take() { u.begin_check(manual, cx); }
                }
                Err(error) => u.state = State::Failed(error),
            }
        });
        me
    }

    /// Where checking, downloading and installing an update is.
    pub fn state(&self) -> &State { &self.state }

    /// Whether the last failure was a downloaded update that didn't pass its checks, so it wasn't installed.
    pub fn refused(&self) -> bool {
        self.refused && matches!(self.state, State::Failed(_))
    }

    /// Sent as `X-Channel`; "stable" by default.
    pub fn set_channel(&mut self, channel: &str, cx: &mut Cx) {
        if self.channel == channel { return; }
        self.channel = channel.into();
        if self.on_trial || self.pending.is_some() || self.deferred.is_some() || matches!(self.state, State::Installing(_)) || self.cleaning && matches!(self.state, State::Ready(_)) { return; }
        self.epoch.set(self.epoch.get().wrapping_add(1));
        self.manifest = None;
        self.assets.clear();
        if let Some(staged) = self.staged.take() {
            cx.spawn_app(move || std::fs::remove_dir_all(staged.dir), |_, _| {});
        }
        self.state = State::Idle;
    }

    /// Asked for the bearer token before each request, on the main thread.
    pub fn authorize(&mut self, f: impl Fn(&mut Cx, Box<dyn FnOnce(Option<String>, &mut Cx)>) + 'static) {
        self.authorize = Some(Rc::new(f));
    }

    /// Checks the app can restart at the actual termination turn; false leaves the update ready.
    pub fn on_restart(&mut self, f: impl Fn(&mut Cx) -> bool + 'static) {
        self.on_restart = Some(Rc::new(f));
    }

    /// Calls `f` when a scheduled check (not a manual one) finds a newer release.
    pub fn on_available(&mut self, f: impl Fn(&mut Cx) + 'static) {
        self.on_available = Some(Rc::new(f));
    }

    /// Checks now and then once every `every`; `None` stops checking.
    pub fn check_every(&mut self, every: Option<Duration>, cx: &mut Cx) {
        self.timer_epoch = self.timer_epoch.wrapping_add(1);
        self.timer = None;
        if let Some(every) = every {
            self.begin_check(false, cx);
            if every.is_zero() { return; }
            self.schedule_check(every);
        }
    }

    fn schedule_check(&mut self, every: Duration) {
        let me = self.me.expect("updater entity");
        let serial = self.timer_epoch;
        self.timer = Some(timer_sys::Timer::new(every.as_secs_f64(), move || {
            coffee::on_main(move |cx| {
                if me.is_alive(cx) {
                    me.update(cx, |u, cx| {
                        if u.timer_epoch == serial {
                            u.timer = None;
                            u.begin_check(false, cx);
                            u.schedule_check(every);
                        }
                    });
                }
            });
        }));
    }

    /// Checks the feed now.
    pub fn check(&mut self, cx: &mut Cx) { self.begin_check(true, cx); }

    fn locked(&self) -> bool {
        self.cleaning || self.on_trial || self.pending.is_some() || matches!(self.state, State::Checking | State::Downloading { .. } | State::Ready(_) | State::Installing(_))
    }

    fn begin_check(&mut self, manual: bool, cx: &mut Cx) {
        if self.initializing { self.queued_check = Some(self.queued_check.unwrap_or(false) || manual); return; }
        if self.locked() { return; }
        self.refused = false;
        let Some(paths) = self.paths.clone() else { return; };
        let origin = match feed::Origin::parse(self.config.feed) {
            Ok(origin) => origin,
            Err(error) => { if manual { self.state = State::Failed(error); } return; }
        };
        let previous = self.state.clone();
        self.state = State::Checking;
        let epoch = self.epoch.get();
        let me = self.me.expect("updater entity");
        self.request(self.config.feed.into(), manifest::LIMIT, "application/json", cx, Box::new(move |request, token, cx| {
            let request = match request { Ok(r) => r, Err(e) => { cx.after(Duration::ZERO, &me, move |u, _| { if u.epoch.get() == epoch { u.check_failed(e, manual, previous); } }).detach(); return; } };
            request.send(cx, move |result, cx| {
                deliver(me, epoch, cx, move |u, cx| {
                    let result = result.map_err(|_| "could not reach the update feed".to_string()).and_then(|r| {
                        if !feed::status(r.status, &r.body, token.as_deref())? { return Ok(None); }
                        feed::assets(&r.body, &origin).map(Some)
                    });
                    match result {
                        Ok(Some(assets)) => {
                            if let Some(url) = assets.iter().find(|(n, _)| n == "update.manifest").map(|(_, u)| u.clone()) {
                                u.fetch_manifest(url, assets, paths, manual, previous, cx);
                            } else { u.up_to_date(manual, previous); }
                        }
                        Ok(None) => u.up_to_date(manual, previous),
                        Err(e) => u.check_failed(e, manual, previous),
                    }
                });
            }).detach();
        }));
    }

    fn check_failed(&mut self, error: String, manual: bool, previous: State) {
        self.state = if manual { State::Failed(error) } else { previous };
    }

    fn up_to_date(&mut self, manual: bool, previous: State) {
        self.state = if !manual && matches!(previous, State::RolledBack { .. }) { previous } else { State::UpToDate };
    }

    fn fetch_manifest(&mut self, url: String, assets: Vec<(String, String)>, paths: stage::Paths, manual: bool, previous: State, cx: &mut Cx) {
        let config = self.config;
        let channel = self.channel.clone();
        let epoch = self.epoch.get();
        let me = self.me.expect("updater entity");
        self.request(url, manifest::LIMIT, "application/octet-stream", cx, Box::new(move |request, _, cx| {
            let request = match request { Ok(r) => r, Err(e) => { cx.after(Duration::ZERO, &me, move |u, _| { if u.epoch.get() == epoch { u.check_failed(e, manual, previous); } }).detach(); return; } };
            request.send(cx, move |result, cx| {
                deliver(me, epoch, cx, move |u, cx| {
                    let bytes = match result {
                        Ok(r) if r.status == 200 => r.body,
                        _ => { u.check_failed("could not fetch the signed update manifest".into(), manual, previous); return; }
                    };
                    let signed = bytes.clone();
                    cx.spawn(&me, move || {
                        let failed = trial::failed(&paths.root)?;
                        manifest::parse(&bytes, config, &channel, manifest::version(&paths.macos)?, &failed)
                    }, move |u, result, _| {
                        if u.epoch.get() != epoch { return; }
                        match result {
                            Ok(Some(manifest)) => {
                                let present = |name: &str| assets.iter().any(|(n, _)| n == name);
                                if !present(&manifest.bundle.name) || (!manifest.release.needs_restart && manifest.hot.as_ref().is_some_and(|h| !present(&h.name))) {
                                    u.check_failed("feed is missing a signed update asset".into(), manual, previous);
                                } else {
                                    u.state = State::Available(manifest.release.clone());
                                    u.manifest = Some(manifest);
                                    u.signed = Some(signed);
                                    u.assets = assets;
                                    if !manual && let Some(f) = u.on_available.clone() {
                                        coffee::on_main(move |cx| f(cx));
                                    }
                                }
                            }
                            Ok(None) => u.up_to_date(manual, previous),
                            Err(e) => u.check_failed(e, manual, previous),
                        }
                    });
                });
            }).detach();
        }));
    }

    fn request(&self, url: String, limit: u64, accept: &'static str, cx: &mut Cx, ready: RequestReady) {
        let config = self.config;
        let channel = self.channel.clone();
        let macos = self.paths.as_ref().map(|p| p.macos.clone()).unwrap_or_default();
        let epoch = self.epoch.clone();
        let expected = epoch.get();
        let reply: TokenReady = Box::new(move |token: Option<String>, cx: &mut Cx| {
            if epoch.get() != expected { return; }
            let mut request = coffee::http::Request::get(&url).same_origin().max_bytes(limit).timeout(Duration::from_secs(120))
                .header("Accept", accept).header("X-App-Build", &config.build.to_string()).header("X-macOS-Version", &macos).header("X-Channel", &channel);
            if let Some(token) = &token {
                if token.chars().any(char::is_control) {
                    ready(Err("update authorization is not a valid header".into()), None, cx); return;
                }
                request = request.header("Authorization", &format!("Bearer {token}"));
            }
            ready(Ok(request), token, cx);
        });
        if let Some(authorize) = &self.authorize { authorize(cx, reply); } else { reply(None, cx); }
    }

    /// Downloads the available update.
    pub fn download(&mut self, cx: &mut Cx) {
        if !matches!(self.state, State::Available(_)) { return; }
        self.refused = false;
        let Some(manifest) = self.manifest.clone() else { return; };
        let Some(paths) = self.paths.clone() else { return; };
        let mut files = vec![manifest.bundle.clone()];
        if !manifest.release.needs_restart && let Some(hot) = &manifest.hot { files.push(hot.clone()); }
        let total = match files.iter().try_fold(0u64, |n, f| n.checked_add(f.size)) {
            Some(n) => n, None => { self.state = State::Failed("update sizes overflow".into()); return; }
        };
        self.state = State::Downloading { release: manifest.release.clone(), progress: 0.0 };
        let epoch = self.epoch.get();
        let signed = self.signed.clone().expect("signed manifest");
        cx.spawn(&self.me.expect("updater entity"), move || {
            let workspace = paths.workspace()?;
            trial::atomic(&workspace.path().join("update.manifest"), &signed)?;
            Ok(workspace)
        }, move |u, result, cx| {
            if epoch != u.epoch.get() { return; }
            match result {
                Ok(workspace) => u.download_next(workspace, manifest, files, 0, total, cx),
                Err(e) => u.state = State::Failed(e),
            }
        });
    }

    fn download_next(&mut self, workspace: stage::Workspace, manifest: manifest::Manifest, mut files: Vec<manifest::File>, completed: u64, total: u64, cx: &mut Cx) {
        let epoch = self.epoch.get();
        let me = self.me.expect("updater entity");
        if files.is_empty() {
            let paths = self.paths.clone().expect("updater paths");
            cx.spawn(&me, move || stage::verify(&paths, workspace, manifest), move |u, result, cx| {
                if epoch != u.epoch.get() {
                    if let Ok(staged) = result { cx.spawn_app(move || std::fs::remove_dir_all(staged.dir), |_, _| {}); }
                    return;
                }
                match result {
                    Ok(staged) => { u.state = State::Ready(staged.manifest.release.clone()); u.staged = Some(staged); }
                    Err(e) => { u.refused = true; u.state = State::Failed(e); }
                }
            });
            return;
        }
        let file = files.remove(0);
        let Some(url) = self.assets.iter().find(|(n, _)| *n == file.name).map(|(_, u)| u.clone()) else {
            self.state = State::Failed("feed is missing a signed update asset".into()); return;
        };
        let size = file.size;
        let destination = workspace.path().join("files").join(&file.name);
        self.request(url, size, "application/octet-stream", cx, Box::new(move |request, _, cx| {
            let request = match request { Ok(r) => r, Err(e) => { cx.after(Duration::ZERO, &me, move |u, _| { if u.epoch.get() == epoch { u.state = State::Failed(e); } }).detach(); return; } };
            request.download(&destination.clone(), cx, move |amount, cx| {
                deliver(me, epoch, cx, move |u, _| {
                    if let State::Downloading { progress, .. } = &mut u.state {
                        *progress = ((completed as f64 + amount as f64 * size as f64) / total as f64).clamp(0.0, 1.0) as f32;
                    }
                });
            }, move |result, cx| {
                deliver(me, epoch, cx, move |u, cx| {
                    if !result.is_ok_and(|r| r.status == 200) { u.state = State::Failed("could not download the update asset".into()); return; }
                    cx.spawn(&me, move || stage::hash(&destination, &file), move |u, result, cx| {
                        if epoch != u.epoch.get() { return; }
                        match result {
                            Ok(()) => u.download_next(workspace, manifest, files, completed + size, total, cx),
                            Err(e) => { u.refused = true; u.state = State::Failed(e); }
                        }
                    });
                });
            }).detach();
        }));
    }

    /// Installs the downloaded update at the next moment the app isn't busy.
    pub fn install(&mut self, cx: &mut Cx) {
        if !matches!(self.state, State::Ready(_)) || self.on_trial { return; }
        self.install_requested = true;
        self.advance_install(cx);
    }

    /// Leaves the downloaded update to be installed by restarting, the next time the app launches.
    pub fn install_at_next_launch(&mut self, cx: &mut Cx) {
        if !matches!(self.state, State::Ready(_)) || self.on_trial || self.pending.is_some() || self.deferred.is_some() || self.cleaning { return; }
        self.require_restart();
        let paths = self.paths.clone().expect("updater paths");
        let staged = self.staged.clone().expect("staged update");
        let from = self.config.build;
        let channel = self.channel.clone();
        self.defer(move || {
            let pending = trial::prepare(&paths, &staged, from, &channel)?;
            pending.mark("deferred")?;
            Ok(pending)
        }, cx);
    }

    fn require_restart(&mut self) {
        let release = &mut self.staged.as_mut().expect("staged update").manifest.release;
        release.needs_restart = true;
        self.state = State::Ready(release.clone());
    }

    /// Defers the update once `work` has written it down. An `install` meanwhile waits for that.
    fn defer(&mut self, work: impl FnOnce() -> Result<trial::Pending, String> + Send + 'static, cx: &mut Cx) {
        self.install_requested = false;
        self.cleaning = true;
        cx.spawn(&self.me.expect("updater entity"), work, |u, result, cx| {
            u.cleaning = false;
            match result {
                Ok(pending) => { u.deferred = Some(pending); u.advance_install(cx); }
                Err(e) => { u.deferred = None; u.install_requested = false; u.state = State::Failed(e); }
            }
        });
    }

    fn advance_install(&mut self, cx: &mut Cx) {
        if self.busy || !self.install_requested || self.acted || self.cleaning { return; }
        if self.pending.is_some() && !self.validated {
            if self.validating { return; }
            self.validating = true;
            let paths = self.paths.clone().expect("updater paths");
            let staged = self.staged.clone().expect("staged update");
            cx.spawn(&self.me.expect("updater entity"), move || stage::recheck(&paths, &staged), |u, result, cx| {
                u.validating = false;
                match result {
                    Ok(()) if !u.busy => { u.validated = true; u.advance_install(cx); }
                    Ok(()) => {},
                    Err(e) => { u.refused = true; u.install_failed(e, cx); }
                }
            });
            return;
        }
        if let Some(pending) = &self.pending {
            self.validated = false;
            if pending.restart {
                let me = self.me.expect("updater entity");
                cx.quit_if(move |cx| restart_allowed(me, cx));
                return;
            }
            if let Err(e) = pending.mark("trial") { self.install_failed(e, cx); return; }
            let staged = self.staged.as_ref().expect("staged update");
            let dylib = staged.dir.join("files").join(&staged.manifest.hot.as_ref().expect("hot file").name);
            let me = self.me.expect("updater entity");
            self.acted = true;
            self.state = State::Installing(staged.manifest.release.clone());
            cx.install_hot_update_or(dylib.to_string_lossy().into_owned(), move |reason, cx| {
                cx.after(Duration::ZERO, &me, move |u, cx| u.load_failed(&reason, cx)).detach();
            });
            return;
        }
        if matches!(self.state, State::Installing(_)) { return; }
        let Some(staged) = self.staged.clone() else { return; };
        let paths = self.paths.clone().expect("updater paths");
        let from = self.config.build;
        let channel = self.channel.clone();
        self.state = State::Installing(staged.manifest.release.clone());
        let deferred = self.deferred.take();
        cx.spawn(&self.me.expect("updater entity"), move || {
            let mut pending = match deferred {
                Some(pending) => { pending.mark("prepared")?; pending }
                None => trial::prepare(&paths, &staged, from, &channel)?,
            };
            pending.watch(&paths.root, false)?;
            Ok(pending)
        }, |u, result, cx| {
            match result {
                Ok(pending) => {
                    u.pending = Some(pending);
                    if let Some(staged) = &u.staged { u.state = State::Ready(staged.manifest.release.clone()); }
                    u.advance_install(cx);
                }
                Err(e) => { u.install_requested = false; u.state = State::Failed(e); }
            }
        });
    }

    /// The swap is about to run: the new build has 30 seconds from here to report healthy.
    fn swapping(&mut self) {
        let Some(pending) = self.pending.as_ref().filter(|p| self.acted && !p.restart) else { return; };
        let _ = pending.signal("arm");
        // SAFETY: macOS serializes environment mutation; the main-thread handoff writes
        // this one-shot hint before the new generation's setup and removes it there.
        unsafe { std::env::set_var("COFFEE_UPDATE_PENDING", self.paths.as_ref().expect("updater paths").root.join("pending.json")); }
    }

    /// The new build couldn't be loaded and the app is untouched, so it installs by restart instead.
    fn load_failed(&mut self, reason: &str, cx: &mut Cx) {
        self.acted = false;
        let Some(mut pending) = self.pending.take() else { return; };
        eprintln!("coffee-update: build {} can't be loaded into the running app, so it installs by restart: {reason}", pending.to);
        let _ = pending.signal("quit");
        pending.close();
        pending.restart = true;
        self.require_restart();
        self.deferred = Some(pending.clone());
        let root = self.paths.as_ref().expect("updater paths").root.clone();
        self.defer(move || match pending.mark("deferred").and_then(|_| pending.write(&root)) {
            Ok(()) => Ok(pending),
            Err(e) => { let _ = trial::clear(&root, &pending); Err(e) }
        }, cx);
    }

    fn install_failed(&mut self, reason: String, cx: &mut Cx) {
        self.install_requested = false;
        self.acted = false;
        let Some(mut pending) = self.pending.take() else { self.state = State::Failed(reason); return; };
        let _ = pending.signal("failed");
        pending.close();
        let root = self.paths.as_ref().expect("updater paths").root.clone();
        self.state = State::Failed(reason);
        self.cleaning = true;
        cx.spawn(&self.me.expect("updater entity"), move || {
            trial::fail(&root, pending.to)?;
            trial::clear(&root, &pending)
        }, |u, result, _| { u.cleaning = false; if let Err(e) = result { u.state = State::Failed(e); } });
    }

    /// While busy, no update is swapped in and the app isn't restarted for one.
    pub fn set_busy(&mut self, busy: bool, cx: &mut Cx) {
        if self.busy != busy {
            self.busy = busy;
            if busy { self.validated = false; }
            if let Some(p) = &self.pending && self.on_trial { let _ = p.signal(if busy { "hold" } else { "resume" }); }
        }
        cx.hold_hot_updates(busy);
        if !busy {
            if self.health_requested { self.healthy(cx); }
            self.advance_install(cx);
        }
    }

    /// The app calls this once it is really working. A new build that never does is rolled back.
    pub fn healthy(&mut self, cx: &mut Cx) {
        self.health_requested = true;
        if self.initializing || self.busy || !self.on_trial { return; }
        if !self.validated {
            if self.validating { return; }
            self.validating = true;
            let pending = self.pending.clone().expect("trial record");
            let paths = self.paths.clone().expect("updater paths");
            let config = self.config;
            cx.spawn(&self.me.expect("updater entity"), move || trial::verify_pending(&paths, &pending, config), |u, result, cx| {
                u.validating = false;
                match result {
                    Ok(()) if !u.busy => { u.validated = true; u.healthy(cx); }
                    Ok(()) => {},
                    Err(e) => u.state = State::Failed(e),
                }
            });
            return;
        }
        self.validated = false;
        let Some(mut pending) = self.pending.take() else { return; };
        let result = pending.mark("healthy").and_then(|_| pending.signal("healthy")).and_then(|_| {
            if !pending.restart { trial::exchange(&pending)?; }
            Ok(())
        });
        pending.close();
        self.on_trial = false;
        match result {
            Ok(()) => {
                let root = self.paths.as_ref().expect("updater paths").root.clone();
                self.cleaning = true;
                cx.spawn(&self.me.expect("updater entity"), move || trial::clear(&root, &pending), |u, result, _| {
                    u.cleaning = false;
                    if let Err(e) = result { u.state = State::Failed(e); }
                });
            }
            Err(error) => {
                let _ = pending.mark("disk-failed");
                self.state = State::Failed(format!("Could not replace the app on disk; the old app is intact: {error}"));
                self.pending = Some(pending);
            }
        }
    }

    fn quitting(&mut self) {
        if let Some(pending) = &self.deferred { let _ = pending.mark("deferred"); }
        if let Some(mut pending) = self.pending.take() {
            if self.install_requested && pending.restart && !self.busy && !self.on_trial {
                let paths = self.paths.clone().expect("updater paths");
                let staged = self.staged.clone().expect("staged update");
                let (send, receive) = std::sync::mpsc::sync_channel(1);
                coffee::sys::dispatch(coffee::sys::background_queue(), move || { let _ = send.send(stage::recheck(&paths, &staged)); });
                let verified = receive.recv_timeout(Duration::from_secs(15)).unwrap_or_else(|e| Err(match e {
                    std::sync::mpsc::RecvTimeoutError::Timeout => "background install verification took too long".into(),
                    std::sync::mpsc::RecvTimeoutError::Disconnected => "background install verification ended early".into(),
                }));
                match verified.and_then(|_| pending.mark("trial")).and_then(|_| trial::exchange(&pending)).and_then(|_| pending.signal("arm")) {
                    Ok(()) => {},
                    Err(_) => { let _ = pending.mark("disk-failed"); let _ = pending.signal("failed"); }
                }
            } else if pending.restart && !self.on_trial {
                let left = pending.signal("quit").is_ok();
                let _ = pending.mark(if left { "deferred" } else { "quit" });
            } else {
                let _ = pending.mark("quit");
                let _ = pending.signal("quit");
            }
            pending.close();
        }
    }
}

fn restart_allowed(me: Entity<Updater>, cx: &mut Cx) -> bool {
    if !me.is_alive(cx) { return false; }
    let updater = me.read(cx);
    if updater.busy || !updater.install_requested || updater.on_trial
        || !updater.pending.as_ref().is_some_and(|p| p.restart) { return false; }
    let check = updater.on_restart.clone();
    check.is_none_or(|check| check(cx))
}

fn deliver(me: Entity<Updater>, epoch: u64, cx: &mut Cx, f: impl FnOnce(&mut Updater, &mut Cx)) {
    if me.is_alive(cx) && me.read(cx).epoch.get() == epoch { me.update(cx, f); }
}

fn take_environment(name: &str) -> Option<std::ffi::OsString> {
    let value = std::env::var_os(name);
    // SAFETY: macOS serializes environment mutation; this runs on the app's main thread before
    // starting any updater work or child, so recovery hints cannot escape into later children.
    unsafe { std::env::remove_var(name); }
    value
}
