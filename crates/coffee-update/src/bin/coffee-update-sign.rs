//! Make release keys and signed manifests through the platform's frameworks.

#[path = "../codec.rs"] mod codec;
#[path = "../manifest.rs"] mod manifest;
#[path = "../sys.rs"] mod sys;
use coffee_update::{Config, Note, Release};
use std::collections::HashMap;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::Path;

const USAGE: &str = "usage: coffee-update-sign keygen <private-key-file>\n       coffee-update-sign public-key <private-key-file>\n       coffee-update-sign manifest --key <file> --app <name> --channel <name> --version <text> --build <N> [--minimum-macos <X.Y.Z>] [--hot <dylib>] --bundle <zip> [--needs-restart] [--notes <file>] --out <path>\nnotes: heading TEXT and item TEXT lines; blank lines are ignored, and an item needs a preceding heading.";

fn main() -> std::process::ExitCode {
    match run(std::env::args().skip(1).collect()) {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => { eprintln!("coffee-update-sign: {error}"); std::process::ExitCode::FAILURE }
    }
}

fn run(args: Vec<String>) -> Result<(), String> {
    match args.first().map(String::as_str) {
        Some("keygen") if args.len() == 2 => {
            let (private, public) = sys::keygen()?;
            let mut file = OpenOptions::new().write(true).create_new(true).mode(0o600).open(&args[1]).map_err(|e| format!("cannot create private key (never overwritten): {e}"))?;
            file.write_all(&private).and_then(|_| file.sync_all()).map_err(|e| e.to_string())?;
            println!("{}", codec::base64(&public));
            Ok(())
        }
        Some("public-key") if args.len() == 2 => {
            let private = private_key(Path::new(&args[1]))?;
            let (_, public) = sys::sign(&private, b"")?;
            println!("{}", codec::base64(&public));
            Ok(())
        }
        Some("manifest") => make(&args[1..]),
        _ => Err(USAGE.into()),
    }
}

fn private_key(path: &Path) -> Result<Vec<u8>, String> {
    let metadata = fs::metadata(path).map_err(|e| e.to_string())?;
    if metadata.permissions().mode() & 0o077 != 0 { return Err("private key must have mode 0600 (no group or other access)".into()); }
    fs::read(path).map_err(|e| e.to_string())
}

fn make(args: &[String]) -> Result<(), String> {
    let mut fields = HashMap::new();
    let mut restart = false;
    let mut i = 0;
    while i < args.len() {
        let flag = args[i].as_str();
        if flag == "--needs-restart" {
            if restart { return Err("repeated --needs-restart".into()); }
            restart = true; i += 1; continue;
        }
        if !["--key", "--app", "--channel", "--version", "--build", "--minimum-macos", "--hot", "--bundle", "--notes", "--out"].contains(&flag) { return Err(format!("unknown option {flag}\n{USAGE}")); }
        let value = args.get(i + 1).ok_or_else(|| format!("{flag} needs a value\n{USAGE}"))?;
        if fields.insert(flag, value.as_str()).is_some() { return Err(format!("repeated {flag}")); }
        i += 2;
    }
    let get = |key| fields.get(key).copied().ok_or_else(|| format!("missing {key}\n{USAGE}"));
    let private = private_key(Path::new(get("--key")?))?;
    let app = get("--app")?;
    let channel = get("--channel")?;
    let version = get("--version")?;
    let build = get("--build")?;
    for value in [app, channel, version, build] {
        if value.is_empty() || value.chars().any(char::is_control) { return Err("manifest values must be nonempty single lines".into()); }
    }
    let build_n: u64 = build.parse().map_err(|_| "invalid --build")?;
    if build_n == 0 { return Err("--build must be positive".into()); }
    let mut body = format!("app {app}\nchannel {channel}\nversion {version}\nbuild {build}\n");
    if let Some(minimum) = fields.get("--minimum-macos") { manifest::version(minimum)?; body += &format!("minimum-macos {minimum}\n"); }
    if let Some(hot) = fields.get("--hot") { body += &file("hot", Path::new(hot))?; }
    body += &file("bundle", Path::new(get("--bundle")?))?;
    body += if restart { "needs-restart yes\n" } else { "needs-restart no\n" };
    if let Some(path) = fields.get("--notes") {
        let notes = fs::read_to_string(path).map_err(|e| e.to_string())?;
        let mut parsed = Vec::new();
        for (i, line) in notes.lines().enumerate() {
            if line.trim().is_empty() { continue; }
            manifest::note(line, &mut parsed).map_err(|e| format!("notes line {}: {e}", i + 1))?;
            body += line; body.push('\n');
        }
    }
    let (signature, public) = sys::sign(&private, body.as_bytes())?;
    let text = format!("coffee-update 1\nsignature {}\n{body}", codec::base64(&signature));
    let public = codec::base64(&public);
    let config = Config { feed: "https://localhost/", app: Box::leak(app.to_string().into_boxed_str()), public_key: Box::leak(public.into_boxed_str()), build: 0 };
    let verified = manifest::parse(text.as_bytes(), config, channel, [u64::MAX; 3], &[])?.ok_or("newly signed build is not newer")?;
    if verified.release.build != build_n { return Err("signed build differs from the requested build".into()); }
    check_file(&verified.bundle, Path::new(get("--bundle")?))?;
    if let Some(hot) = &verified.hot { check_file(hot, Path::new(get("--hot")?))?; }
    fs::write(get("--out")?, text).map_err(|e| e.to_string())
}

fn file(key: &str, path: &Path) -> Result<String, String> {
    let name = path.file_name().and_then(|s| s.to_str()).ok_or("update file needs a UTF-8 filename")?;
    if !manifest::filename(name) { return Err("invalid update filename".into()); }
    let size = fs::metadata(path).map_err(|e| e.to_string())?.len();
    if size == 0 { return Err("update file must not be empty".into()); }
    let hash = coffee::crypto::sha256_file(path).map_err(|e| e.to_string())?;
    Ok(format!("{key} {name} {} {size}\n", codec::hex(&hash)))
}

fn check_file(file: &manifest::File, path: &Path) -> Result<(), String> {
    if file.size != fs::metadata(path).map_err(|e| e.to_string())?.len() || file.hash != coffee::crypto::sha256_file(path).map_err(|e| e.to_string())? {
        return Err("file changed while signing the manifest".into());
    }
    Ok(())
}
