use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use base64::Engine;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager};

use crate::controller::{Controller, Phase};

/// Free plan: connected time per day before Pro is needed.
pub const FREE_SECONDS: u64 = 3 * 60 * 60;

const TICK: Duration = Duration::from_secs(15);

/// Public key used to verify Pro license keys. The private key stays with the
/// project owner and is never shipped.
const LICENSE_PUBKEY: &str = "RWSzdLpw3V4pHwx1Kssn7AhyjPNYwptWnTBk3ZA2PFZrImpDPZEa0Csf";

/// Public key of the license manager inside the app. Its seed lives outside
/// the repository (`~/.tauri/cryptexa-admin.key`), so the manager only signs
/// licenses on the owner's machine.
const ADMIN_PUBKEY: &str = "o7E8spnoiD8lbU7PHg/0oZdmrT8iTkAjIUuMwZqDf9I=";

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Store {
    license: String,
    day: u64,
    seconds: u64,
    history: Vec<Day>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Day {
    pub day: u64,
    pub seconds: u64,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProStatus {
    pub pro: bool,
    pub name: Option<String>,
    pub id: Option<String>,
    pub expires: Option<u64>,
    pub used: u64,
    pub limit: u64,
    pub remaining: u64,
    pub history: Vec<Day>,
}

struct Ticker {
    at: Instant,
    connected: bool,
}

pub struct Pro {
    path: PathBuf,
    store: Mutex<Store>,
    ticker: Mutex<Option<Ticker>>,
    last_emitted: Mutex<(u64, bool)>,
    revoked: Mutex<std::collections::HashSet<String>>,
}

fn now_secs() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

impl Store {
    fn license_id(&self) -> Option<String> {
        parse_license(&self.license)?.id
    }
}

fn today() -> u64 {
    now_secs() / 86_400
}

#[derive(Deserialize)]
struct License {
    v: u8,
    name: String,
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    machine: Option<String>,
    #[serde(default)]
    exp: Option<u64>,
}

fn active(license: &License, now: u64) -> bool {
    license.v == 1
        && !license.name.trim().is_empty()
        && license.exp.is_none_or(|exp| exp > now)
        && license.machine.as_ref().is_none_or(|machine| machine.eq_ignore_ascii_case(&machine_id()))
}

const BINARY_VERSION: u8 = 2;

/// Compact payload: `[2][id 4][exp 4][machine?][name]`, so a license key stays
/// short. `exp` is 0 when the license never expires.
#[cfg(test)]
fn encode_license(id: &str, name: &str, machine: Option<&str>, exp: Option<u64>) -> Vec<u8> {
    let mut out = vec![BINARY_VERSION];
    out.extend_from_slice(&id.parse::<u32>().unwrap_or(0).to_be_bytes());
    out.extend_from_slice(&(exp.unwrap_or(0) as u32).to_be_bytes());
    match machine.filter(|machine| !machine.is_empty()) {
        Some(machine) => {
            out.push(1);
            out.extend_from_slice(machine.to_ascii_lowercase().as_bytes());
        }
        None => out.push(0),
    }
    out.extend_from_slice(name.as_bytes());
    out
}

fn decode_binary(payload: &[u8]) -> Option<License> {
    if payload.len() < 10 || payload[0] != BINARY_VERSION {
        return None;
    }
    let id = u32::from_be_bytes(payload[1..5].try_into().ok()?);
    let exp = u32::from_be_bytes(payload[5..9].try_into().ok()?);
    let mut rest = &payload[10..];
    let machine = if payload[9] == 1 {
        if rest.len() < 12 {
            return None;
        }
        let (machine, tail) = rest.split_at(12);
        rest = tail;
        Some(String::from_utf8(machine.to_vec()).ok()?)
    } else {
        None
    };
    let name = String::from_utf8(rest.to_vec()).ok()?;
    Some(License { v: 1, name, id: Some(id.to_string()), machine, exp: (exp != 0).then_some(exp as u64) })
}

fn parse_license(key: &str) -> Option<License> {
    let key = key.trim();
    if key.starts_with("CX-") {
        return parse_cx3_with(key, license_secret());
    }
    if key.starts_with("CX2.") {
        return parse_cx2(key, ADMIN_PUBKEY);
    }
    let (payload, sig) = key.split_once('.')?;
    let payload = base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(payload).ok()?;
    let sig = base64::engine::general_purpose::STANDARD.decode(sig).ok()?;
    let sig = String::from_utf8(sig).ok()?;
    let signature = minisign_verify::Signature::decode(&sig).ok()?;
    let public_key = minisign_verify::PublicKey::from_base64(LICENSE_PUBKEY).ok()?;
    public_key.verify(&payload, &signature, true).ok()?;
    serde_json::from_slice(&payload).ok()
}

/// `CX2.<payload>.<signature>`: a plain Ed25519 token made by the in-app
/// license manager.
fn parse_cx2(key: &str, admin_pub: &str) -> Option<License> {
    let rest = key.strip_prefix("CX2.")?;
    let (payload, sig) = rest.split_once('.')?;
    let payload = base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(payload).ok()?;
    let sig = base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(sig).ok()?;
    let public = base64::engine::general_purpose::STANDARD.decode(admin_pub).ok()?;
    ring::signature::UnparsedPublicKey::new(&ring::signature::ED25519, &public)
        .verify(&payload, &sig)
        .ok()?;
    decode_binary(&payload).or_else(|| serde_json::from_slice(&payload).ok())
}

const SHORT_VERSION: u8 = 3;
const SHORT_TAG: usize = 12;

/// Licenses count days from here, which keeps the expiry in two bytes.
const LICENSE_EPOCH: u64 = 1_577_836_800;

const BASE32: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

/// Shared secret of the short keys. It is baked in at build time from
/// `CRYPTEXA_LICENSE_SECRET` (or `~/.tauri/cryptexa-license-hmac.key`) and is
/// never committed. Without it every short key is rejected.
fn license_secret() -> &'static [u8] {
    option_env!("CRYPTEXA_LICENSE_SECRET").unwrap_or("").as_bytes()
}

fn mac(secret: &[u8], payload: &[u8]) -> [u8; SHORT_TAG] {
    let key = ring::hmac::Key::new(ring::hmac::HMAC_SHA256, secret);
    let tag = ring::hmac::sign(&key, payload);
    let mut out = [0u8; SHORT_TAG];
    out.copy_from_slice(&tag.as_ref()[..SHORT_TAG]);
    out
}

fn base32_decode(text: &str) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let mut buffer: u32 = 0;
    let mut bits = 0;
    for c in text.chars() {
        let c = c.to_ascii_uppercase();
        let c = match c {
            'O' => '0',
            'I' | 'L' => '1',
            other => other,
        };
        let value = BASE32.iter().position(|&b| b as char == c)? as u32;
        buffer = (buffer << 5) | value;
        bits += 5;
        if bits >= 8 {
            bits -= 8;
            out.push((buffer >> bits) as u8);
        }
    }
    Some(out)
}

fn hex6(machine: &str) -> Option<[u8; 6]> {
    if machine.len() != 12 || !machine.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let mut out = [0u8; 6];
    for (index, byte) in out.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&machine[index * 2..index * 2 + 2], 16).ok()?;
    }
    Some(out)
}

/// Short key payload: `[3][id 3][expiry days 2][flags][machine 6?]`.
fn license_from_short(payload: &[u8]) -> Option<License> {
    if payload.len() < 7 || payload[0] != SHORT_VERSION {
        return None;
    }
    let id = u32::from_be_bytes([0, payload[1], payload[2], payload[3]]);
    let days = u16::from_be_bytes([payload[4], payload[5]]);
    let exp = (days != 0).then(|| LICENSE_EPOCH + days as u64 * 86_400);
    let rest = &payload[7..];
    let machine = if payload[6] & 1 == 1 {
        if rest.len() != 6 {
            return None;
        }
        Some(rest.iter().map(|b| format!("{b:02x}")).collect::<String>())
    } else {
        if !rest.is_empty() {
            return None;
        }
        None
    };
    Some(License { v: 1, name: "Pro".into(), id: Some(id.to_string()), machine, exp })
}

fn tags_match(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |diff, (x, y)| diff | (x ^ y)) == 0
}

/// `CX-XXXXX-...`: compact license key made of the payload plus a short
/// keyed checksum. It is the only format the app issues now; it stays
/// self-contained so it can be checked offline.
fn parse_cx3_with(key: &str, secret: &[u8]) -> Option<License> {
    if secret.is_empty() {
        return None;
    }
    let text: String = key.trim().strip_prefix("CX-")?.chars().filter(|c| *c != '-' && !c.is_whitespace()).collect();
    let bytes = base32_decode(&text)?;
    if bytes.len() <= SHORT_TAG {
        return None;
    }
    let (payload, tag) = bytes.split_at(bytes.len() - SHORT_TAG);
    if !tags_match(&mac(secret, payload), tag) {
        return None;
    }
    license_from_short(payload)
}

fn decode_license(key: &str) -> Option<String> {
    let license = parse_license(key)?;
    if !active(&license, now_secs()) {
        return None;
    }
    Some(license.name.trim().to_string())
}

impl Pro {
    pub fn new(app: &AppHandle) -> tauri::Result<Self> {
        let path = app.path().app_config_dir()?.join("pro.json");
        let mut store = fs::read(&path)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Store>(&bytes).ok())
            .unwrap_or_default();
        if store.day != today() {
            store.day = today();
            store.seconds = 0;
        }
        Ok(Self { path, store: Mutex::new(store), ticker: Mutex::new(None), last_emitted: Mutex::new((0, false)), revoked: Mutex::new(std::collections::HashSet::new()) })
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Store> {
        self.store.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn save(&self) {
        let store = self.lock();
        let Some(dir) = self.path.parent() else {
            return;
        };
        let _ = fs::create_dir_all(dir);
        if let Ok(json) = serde_json::to_vec_pretty(&*store) {
            let tmp = self.path.with_extension("json.tmp");
            if fs::write(&tmp, json).is_ok() {
                let _ = fs::rename(&tmp, &self.path);
            }
        }
    }

    pub fn status(&self) -> ProStatus {
        let store = self.lock();
        let license = parse_license(&store.license).filter(|license| active(license, now_secs()));
        let name = license.as_ref().map(|license| license.name.trim().to_string());
        let id = license.as_ref().and_then(|license| license.id.clone());
        let expires = license.as_ref().and_then(|license| license.exp);
        let pro = name.is_some();
        let used = if store.day == today() { store.seconds } else { 0 };
        ProStatus {
            pro,
            name,
            id,
            expires,
            used,
            limit: FREE_SECONDS,
            remaining: if pro { FREE_SECONDS } else { FREE_SECONDS.saturating_sub(used) },
            history: store.history.clone(),
        }
    }

    fn is_revoked(&self, id: &str) -> bool {
        self.revoked.lock().unwrap_or_else(|e| e.into_inner()).contains(id)
    }

    fn set_revoked(&self, list: std::collections::HashSet<String>) {
        *self.revoked.lock().unwrap_or_else(|e| e.into_inner()) = list;
    }

    /// Turns off the stored license when its id appears on the revocation
    /// list. Returns true when it was turned off.
    fn drop_if_revoked(&self) -> bool {
        let Some(id) = self.lock().license_id() else {
            return false;
        };
        if !self.is_revoked(&id) {
            return false;
        }
        self.lock().license.clear();
        self.save();
        true
    }

    pub fn limited(&self) -> bool {
        let status = self.status();
        !status.pro && status.remaining == 0
    }

    pub fn activate(&self, key: &str) -> Result<ProStatus, String> {
        let key = key.trim();
        let license = parse_license(key).filter(|license| active(license, now_secs())).ok_or("invalid_license")?;
        if license.id.as_ref().is_some_and(|id| self.is_revoked(id)) {
            return Err("revoked".into());
        }
        {
            let mut store = self.lock();
            store.license = key.to_string();
        }
        self.save();
        Ok(self.status())
    }

    /// Accounts the time since the previous tick when the connection was on,
    /// resets the counter on a new day, and returns the current status.
    fn tick(&self, connected: bool) -> ProStatus {
        let delta = {
            let mut ticker = self.ticker.lock().unwrap_or_else(|e| e.into_inner());
            let delta = match &*ticker {
                Some(prev) if prev.connected => prev.at.elapsed().as_secs(),
                _ => 0,
            };
            *ticker = Some(Ticker { at: Instant::now(), connected });
            delta
        };
        let mut changed = false;
        {
            let mut store = self.lock();
            let day = today();
            if store.day != day {
                store.day = day;
                store.seconds = 0;
                changed = true;
            }
            if delta > 0 {
                store.seconds = store.seconds.saturating_add(delta);
                let seconds = store.seconds;
                match store.history.iter().position(|entry| entry.day == day) {
                    Some(index) => store.history[index].seconds = seconds,
                    None => store.history.push(Day { day, seconds }),
                }
                store.history.retain(|entry| day.saturating_sub(entry.day) < 30);
                changed = true;
            }
        }
        if changed {
            self.save();
        }
        self.status()
    }
}

/// Runs while the app is open: counts connected time, stops the connection
/// when the daily free time is used up, refreshes the revocation list, and
/// informs the window of changes.
pub fn watch(app: AppHandle, controller: Arc<Controller>) {
    tauri::async_runtime::spawn(async move {
        let mut ticks: u64 = 0;
        loop {
            if ticks % 60 == 0 {
                if let Some(list) = fetch_revoked().await {
                    if let Some(pro) = app.try_state::<Pro>() {
                        pro.set_revoked(list);
                    }
                }
            }
            ticks = ticks.wrapping_add(1);
            let connected = controller.status().phase == Phase::On;
            if let Some(pro) = app.try_state::<Pro>() {
                if pro.drop_if_revoked() {
                    crate::log::write("license was revoked, Pro turned off");
                    let _ = app.emit("pro", &pro.status());
                }
                let status = pro.tick(connected);
                let blocked = !status.pro && status.remaining == 0;
                let should_emit = {
                    let mut last = pro.last_emitted.lock().unwrap_or_else(|e| e.into_inner());
                    if (status.used, status.pro) != *last {
                        *last = (status.used, status.pro);
                        true
                    } else {
                        false
                    }
                };
                if should_emit {
                    let _ = app.emit("pro", &status);
                }
                if blocked && connected {
                    crate::log::write("daily free time is used up, disconnecting");
                    controller.disconnect_by_user().await;
                    crate::notify::show(&app, crate::i18n::labels(&controller.settings().language).limit_reached);
                }
            }
            tokio::time::sleep(TICK).await;
        }
    });
}

/// Public revocation list in the repository. Fetching it keeps the app
/// serverless: a revoked license stops working within minutes of the list
/// being updated, without reporting anything about the user.
async fn fetch_revoked() -> Option<std::collections::HashSet<String>> {
    let response = reqwest::Client::new()
        .get("https://api.github.com/repos/botnyro-afk/CryptexaVPN/contents/revoked.json")
        .header("User-Agent", "Cryptexa")
        .header("Accept", "application/vnd.github.raw")
        .send()
        .await
        .ok()?;
    if !response.status().is_success() {
        return None;
    }
    let list: Vec<String> = response.json().await.ok()?;
    Some(list.into_iter().collect())
}

#[cfg(windows)]
fn machine_guid() -> Option<String> {
    use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ};

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(std::iter::once(0)).collect()
    }

    let subkey = wide("SOFTWARE\\Microsoft\\Cryptography");
    let value = wide("MachineGuid");
    let mut buffer = [0u16; 128];
    let mut size = std::mem::size_of_val(&buffer) as u32;
    let code = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            subkey.as_ptr(),
            value.as_ptr(),
            RRF_RT_REG_SZ,
            std::ptr::null_mut(),
            buffer.as_mut_ptr().cast(),
            &mut size,
        )
    };
    if code != 0 {
        return None;
    }
    let len = buffer.iter().position(|&c| c == 0).unwrap_or(buffer.len());
    Some(String::from_utf16_lossy(&buffer[..len]))
}

#[cfg(not(windows))]
fn machine_guid() -> Option<String> {
    std::fs::read_to_string("/etc/machine-id").ok().map(|text| text.trim().to_string())
}

fn machine_hash() -> Option<String> {
    let guid = machine_guid()?;
    let digest = ring::digest::digest(&ring::digest::SHA256, guid.as_bytes());
    Some(digest.as_ref().iter().map(|b| format!("{b:02x}")).collect())
}

/// Short, stable id of this computer, used to bind a license to it.
pub fn machine_id() -> String {
    machine_hash().map(|hash| hash[..12].to_string()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    // Issued with `node scripts/issue-license.mjs "Test User"`.
    const LICENSE: &str = "eyJ2IjoxLCJuYW1lIjoiVGVzdCBVc2VyIn0.dW50cnVzdGVkIGNvbW1lbnQ6IHNpZ25hdHVyZSBmcm9tIHRhdXJpIHNlY3JldCBrZXkKUlVTemRMcHczVjRwSDJscC9FS25hYzRCVE94K1FzaG05eXBWMzdRSXdWUXNIK2VHamV5Z3JqN0JDUGdmQ2lDWENiejl4NW1iNWZwZGQySk41Q3pySStWbGJVVXZCYTBxM0FNPQp0cnVzdGVkIGNvbW1lbnQ6IHRpbWVzdGFtcDoxNzk3ODAwMTg5CWZpbGU6bGljZW5zZS5qc29uCmNMOVNIZ01zYk5WcDRVOTdQVndQVVArK2U4TGJqTEtqY3FsM0JEL0trOHpJbWlrRllwNXpGbm9wYlFYNmo5ay9oOHA5b3hzem90WmdyS05WK2JWd0NnPT0K";

    #[test]
    fn binary_payload_round_trips() {
        let payload = encode_license("145645", "Neon", Some("f0a179dad895"), Some(1_800_000_000));
        let license = decode_binary(&payload).unwrap();
        assert_eq!(license.v, 1);
        assert_eq!(license.name, "Neon");
        assert_eq!(license.id.as_deref(), Some("145645"));
        assert_eq!(license.machine.as_deref(), Some("f0a179dad895"));
        assert_eq!(license.exp, Some(1_800_000_000));
        assert!(decode_binary(b"garbage").is_none());
    }

    #[test]
    fn machine_binding_is_checked() {
        let bound = License { v: 1, name: "A".into(), id: None, machine: Some(machine_id()), exp: None };
        assert!(active(&bound, 0));
        let other = License { v: 1, name: "A".into(), id: None, machine: Some("ffffffffffff".into()), exp: None };
        if machine_id() != "ffffffffffff" {
            assert!(!active(&other, 0));
        }
    }

    #[test]
    fn accepts_a_valid_license() {
        assert_eq!(decode_license(LICENSE).as_deref(), Some("Test User"));
    }

    #[test]
    fn rejects_a_tampered_license() {
        let (payload, sig) = LICENSE.split_once('.').unwrap();
        let mut bytes = base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(payload).unwrap();
        let index = bytes.len() - 3;
        bytes[index] ^= 0x01;
        let tampered = format!("{}.{}", base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes), sig);
        assert_eq!(decode_license(&tampered), None);
    }

    #[test]
    fn expiry_is_enforced() {
        let limited = License { v: 1, name: "A".into(), id: None, machine: None, exp: Some(1_000) };
        assert!(active(&limited, 999));
        assert!(!active(&limited, 1_000));
        let forever = License { v: 1, name: "A".into(), id: None, machine: None, exp: None };
        assert!(active(&forever, u64::MAX));
    }

    #[test]
    fn accepts_manager_tokens() {
        let pair = ring::signature::Ed25519KeyPair::from_seed_unchecked(&[7u8; 32]).unwrap();
        let public = base64::engine::general_purpose::STANDARD.encode(ring::signature::KeyPair::public_key(&pair).as_ref());
        let payload = serde_json::json!({ "v": 1, "id": "145645", "name": "Neon" }).to_string();
        let sig = pair.sign(payload.as_bytes());
        let key = format!(
            "CX2.{}.{}",
            base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(payload.as_bytes()),
            base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(sig.as_ref())
        );
        let license = parse_cx2(&key, &public).unwrap();
        assert_eq!(license.name, "Neon");
        assert_eq!(license.id.as_deref(), Some("145645"));

        let other = serde_json::json!({ "v": 1, "id": "145645", "name": "Other" }).to_string();
        let tampered = format!(
            "CX2.{}.{}",
            base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(other.as_bytes()),
            base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(sig.as_ref())
        );
        assert!(parse_cx2(&tampered, &public).is_none());
    }

    #[test]
    fn machine_id_is_a_short_hash() {
        let id = machine_id();
        println!("machine id: {id}");
        assert!(id.is_empty() || (id.len() == 12 && id.chars().all(|c| c.is_ascii_hexdigit())));
    }

    const SHORT_SECRET: &[u8] = b"test-short-key-secret";

    fn base32_encode(bytes: &[u8]) -> String {
        let mut out = String::new();
        let mut buffer: u32 = 0;
        let mut bits = 0;
        for &byte in bytes {
            buffer = (buffer << 8) | byte as u32;
            bits += 8;
            while bits >= 5 {
                bits -= 5;
                out.push(BASE32[((buffer >> bits) & 31) as usize] as char);
            }
        }
        if bits > 0 {
            out.push(BASE32[((buffer << (5 - bits)) & 31) as usize] as char);
        }
        out
    }

    fn short_key(id: &str, machine: Option<&str>, exp: Option<u64>, secret: &[u8]) -> String {
        let mut payload = vec![SHORT_VERSION];
        let n: u32 = id.parse().unwrap();
        payload.extend_from_slice(&n.to_be_bytes()[1..]);
        let days = exp.map(|e| ((e - LICENSE_EPOCH) / 86_400) as u16).unwrap_or(0);
        payload.extend_from_slice(&days.to_be_bytes());
        match machine {
            Some(machine) => {
                payload.push(1);
                payload.extend_from_slice(&hex6(machine).unwrap());
            }
            None => payload.push(0),
        }
        let tag = mac(secret, &payload);
        payload.extend_from_slice(&tag);
        let text = base32_encode(&payload);
        let groups: Vec<&str> =
            text.as_bytes().chunks(5).map(|chunk| std::str::from_utf8(chunk).unwrap()).collect();
        format!("CX-{}", groups.join("-"))
    }

    #[test]
    fn short_keys_round_trip() {
        let key = short_key("145645", Some("f0a179dad895"), Some(1_800_000_000), SHORT_SECRET);
        assert!(key.len() < 60, "{key}");
        let license = parse_cx3_with(&key, SHORT_SECRET).unwrap();
        assert_eq!(license.id.as_deref(), Some("145645"));
        assert_eq!(license.machine.as_deref(), Some("f0a179dad895"));
        assert_eq!(license.exp, Some(LICENSE_EPOCH + (1_800_000_000 - LICENSE_EPOCH) / 86_400 * 86_400));
        assert!(parse_cx3_with(&key, b"another-secret").is_none());
        assert!(parse_cx3_with("CX-00000", SHORT_SECRET).is_none());
        assert!(parse_cx3_with(&key, b"").is_none());
    }

    #[test]
    fn short_keys_reject_tampering() {
        let key = short_key("145645", None, None, SHORT_SECRET);
        let mut chars: Vec<char> = key.chars().collect();
        let index = chars.iter().rposition(|c| *c != '-').unwrap();
        chars[index] = if chars[index] == '0' { '1' } else { '0' };
        let tampered: String = chars.into_iter().collect();
        assert!(parse_cx3_with(&tampered, SHORT_SECRET).is_none());
    }

    #[test]
    fn short_keys_match_the_issue_script() {
        // node scripts/issue-license.mjs --id 145645 --machine f0a179dad895
        const KEY: &str = "CX-0C13H-V8000-0Z18B-SVBC9-BGPB6-KC853-JF09H-S52XP";
        let license = parse_cx3_with(KEY, SHORT_SECRET).unwrap();
        assert_eq!(license.id.as_deref(), Some("145645"));
        assert_eq!(license.machine.as_deref(), Some("f0a179dad895"));
        assert_eq!(license.exp, None);
    }

    #[test]
    fn rejects_garbage() {
        assert_eq!(decode_license(""), None);
        assert_eq!(decode_license("CX1-abc"), None);
        assert_eq!(decode_license("aaa.bbb"), None);
    }
}
