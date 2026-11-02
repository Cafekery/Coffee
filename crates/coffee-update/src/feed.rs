//! Feed decisions and URL origin checks, separate from transport and files.

use coffee::json::Value;
use std::collections::HashSet;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Origin { scheme: String, host: String, port: u16 }

impl Origin {
    pub fn parse(url: &str) -> Result<Self, String> {
        if url.chars().any(|c| c.is_control() || c.is_whitespace() || c == '\\') { return Err("invalid update URL".into()); }
        let (scheme, rest) = url.split_once("://").ok_or("update URL must be absolute HTTPS")?;
        let scheme = scheme.to_ascii_lowercase();
        if scheme != "https" && scheme != "http" { return Err("update URL must use HTTPS".into()); }
        let authority = rest.split(['/', '?', '#']).next().ok_or("missing update host")?;
        let (host, port) = if let Some(ip) = authority.strip_prefix('[') {
            let (ip, tail) = ip.split_once(']').ok_or("invalid update host")?;
            if ip.parse::<std::net::Ipv6Addr>().is_err() { return Err("invalid update host".into()); }
            (format!("[{ip}]"), if tail.is_empty() { None } else { Some(tail.strip_prefix(':').ok_or("invalid update port")?) })
        } else {
            let (host, port) = authority.split_once(':').map_or((authority, None), |(h, p)| (h, Some(p)));
            if host.is_empty() || !host.bytes().all(|b| b.is_ascii_alphanumeric() || b".-".contains(&b)) { return Err("invalid update host".into()); }
            (host.to_ascii_lowercase(), port)
        };
        let port = match port {
            Some(p) if !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()) => p.parse::<u16>().map_err(|_| "invalid update port")?,
            Some(_) => return Err("invalid update port".into()),
            None => if scheme == "https" { 443 } else { 80 },
        };
        if scheme == "http" && host != "localhost" && host != "127.0.0.1" { return Err("HTTP updates are allowed only on localhost or 127.0.0.1".into()); }
        Ok(Self { scheme, host, port })
    }

    pub fn asset(&self, url: &str) -> Result<(), String> {
        if Self::parse(url)? != *self { return Err("update asset is on another origin".into()); }
        Ok(())
    }
}

pub(crate) fn assets(bytes: &[u8], origin: &Origin) -> Result<Vec<(String, String)>, String> {
    if bytes.len() as u64 > super::manifest::LIMIT { return Err("update feed exceeds 1 MiB".into()); }
    let json = Value::parse(std::str::from_utf8(bytes).map_err(|_| "update feed is not UTF-8")?)?;
    let assets = json.get("assets").and_then(Value::as_array).ok_or("update feed has no assets array")?;
    let mut result = Vec::new();
    let mut seen = HashSet::new();
    for asset in assets {
        let name = asset.get("name").and_then(Value::as_str).ok_or("feed asset has no name")?;
        let url = asset.get("url").and_then(Value::as_str).ok_or("feed asset has no URL")?;
        origin.asset(url)?;
        if !seen.insert(name) { return Err("feed has repeated asset names".into()); }
        result.push((name.into(), url.into()));
    }
    Ok(result)
}

pub(crate) fn status(status: u16, body: &[u8], token: Option<&str>) -> Result<bool, String> {
    match status {
        200 => Ok(true),
        404 => Ok(false),
        _ => {
            let message = std::str::from_utf8(body).ok().and_then(|s| Value::parse(s).ok()).and_then(|v| v.get("message").and_then(Value::as_str).map(str::to_string));
            let message = message.unwrap_or_else(|| format!("update server returned HTTP {status}"));
            Err(if let Some(token) = token.filter(|t| !t.is_empty()) { message.replace(token, "[redacted]") } else { message })
        }
    }
}
