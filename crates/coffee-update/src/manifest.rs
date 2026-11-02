//! Verify the exact signed bytes before interpreting any manifest fields.

use super::codec::{unbase64, unhex};
use super::{Config, Note, Release};
use std::collections::HashSet;

pub(crate) const LIMIT: u64 = 1024 * 1024;

#[derive(Clone, Debug)]
pub(crate) struct File {
    pub name: String,
    pub hash: [u8; 32],
    pub size: u64,
}

#[derive(Clone, Debug)]
pub(crate) struct Manifest {
    pub release: Release,
    pub hot: Option<File>,
    pub bundle: File,
}

pub(crate) fn filename(name: &str) -> bool {
    !name.is_empty() && name != "." && name != ".." && name.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
}

pub(crate) fn version(text: &str) -> Result<[u64; 3], String> {
    let mut result = [0; 3];
    let parts: Vec<_> = text.split('.').collect();
    if parts.is_empty() || parts.len() > 3 { return Err("invalid macOS version".into()); }
    for (i, part) in parts.iter().enumerate() { result[i] = integer(part)?; }
    Ok(result)
}

fn integer(text: &str) -> Result<u64, String> {
    if text.is_empty() || !text.bytes().all(|c| c.is_ascii_digit()) { return Err("expected an unsigned integer".into()); }
    text.parse().map_err(|_| "integer out of range".into())
}

fn file(text: &str) -> Result<File, String> {
    let parts: Vec<_> = text.split(' ').collect();
    if parts.len() != 3 || !filename(parts[0]) { return Err("invalid update filename or file fields".into()); }
    let size = integer(parts[2])?;
    if size == 0 { return Err("update file size must be positive".into()); }
    Ok(File { name: parts[0].into(), hash: unhex(parts[1])?, size })
}

pub(crate) fn parse(bytes: &[u8], config: Config, channel: &str, macos: [u64; 3], failed: &[u64]) -> Result<Option<Manifest>, String> {
    if bytes.len() as u64 > LIMIT { return Err("update manifest exceeds 1 MiB".into()); }
    let text = std::str::from_utf8(bytes).map_err(|_| "update manifest is not UTF-8")?;
    let (first, rest) = text.split_once('\n').ok_or("missing manifest header")?;
    if first != "coffee-update 1" { return Err("unsupported update manifest".into()); }
    let (signature, body) = rest.split_once('\n').ok_or("missing signed body")?;
    let signature = unbase64::<64>(signature.strip_prefix("signature ").ok_or("missing signature")?)?;
    let key = unbase64::<32>(config.public_key)?;
    if !coffee::crypto::verify_ed25519(&key, body.as_bytes(), &signature) { return Err("invalid update signature".into()); }
    parse_body(body, config, channel, macos, failed)
}

fn parse_body(body: &str, config: Config, channel: &str, macos: [u64; 3], failed: &[u64]) -> Result<Option<Manifest>, String> {
    let mut seen = HashSet::new();
    let (mut app, mut track, mut label, mut build, mut bundle, mut hot, mut restart) = (None, None, None, None, None, None, None);
    let mut notes: Vec<Note> = Vec::new();
    for line in body.lines() {
        let (key, value) = line.split_once(' ').ok_or("manifest line needs a key and value")?;
        if value.is_empty() || value.chars().any(char::is_control) { return Err("invalid manifest value".into()); }
        if key != "heading" && key != "item" && !seen.insert(key) { return Err("repeated manifest key".into()); }
        match key {
            "app" => app = Some(value),
            "channel" => track = Some(value),
            "version" => label = Some(value.to_string()),
            "build" => build = Some(integer(value)?),
            "minimum-macos" => if version(value)? > macos { return Err("update requires a newer macOS version".into()); },
            "bundle" => bundle = Some(file(value)?),
            "hot" => hot = Some(file(value)?),
            "needs-restart" => restart = Some(match value { "yes" => true, "no" => false, _ => return Err("needs-restart must be yes or no".into()) }),
            "heading" | "item" => note(line, &mut notes)?,
            _ => return Err("unknown manifest key".into()),
        }
    }
    if app.ok_or("missing app")? != config.app { return Err("update is for another app".into()); }
    if track.ok_or("missing channel")? != channel { return Err("update is for another channel".into()); }
    let version = label.ok_or("missing version")?;
    let build = build.ok_or("missing build")?;
    let bundle = bundle.ok_or("missing bundle")?;
    let needs_restart = restart.ok_or("missing needs-restart")? || hot.is_none();
    if hot.as_ref().is_some_and(|h| h.name == bundle.name) { return Err("hot and bundle filenames must differ".into()); }
    if build <= config.build || failed.contains(&build) { return Ok(None); }
    Ok(Some(Manifest { release: Release { version, build, notes, needs_restart }, hot, bundle }))
}

pub(crate) fn note(line: &str, notes: &mut Vec<Note>) -> Result<(), String> {
    let (key, value) = line.split_once(' ').ok_or("expected heading TEXT or item TEXT")?;
    if value.is_empty() || value.chars().any(char::is_control) { return Err("invalid note value".into()); }
    match key {
        "heading" => notes.push(Note { heading: value.into(), items: Vec::new() }),
        "item" => notes.last_mut().ok_or("item has no heading")?.items.push(value.into()),
        _ => return Err("expected heading TEXT or item TEXT".into()),
    }
    Ok(())
}
