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
}

fn now_secs() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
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
    exp: Option<u64>,
}

fn active(license: &License, now: u64) -> bool {
    license.v == 1 && !license.name.trim().is_empty() && license.exp.is_none_or(|exp| exp > now)
}

fn parse_license(key: &str) -> Option<License> {
    let key = key.trim();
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
    serde_json::from_slice(&payload).ok()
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
        Ok(Self { path, store: Mutex::new(store), ticker: Mutex::new(None), last_emitted: Mutex::new((0, false)) })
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

    pub fn limited(&self) -> bool {
        let status = self.status();
        !status.pro && status.remaining == 0
    }

    pub fn activate(&self, key: &str) -> Result<ProStatus, String> {
        let key = key.trim();
        if key.is_empty() || decode_license(key).is_none() {
            return Err("invalid_license".into());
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

/// Runs while the app is open: counts connected time, stops the connection/// when the daily free time is used up, and informs the window of changes.
pub fn watch(app: AppHandle, controller: Arc<Controller>) {
    tauri::async_runtime::spawn(async move {
        loop {
            let connected = controller.status().phase == Phase::On;
            if let Some(pro) = app.try_state::<Pro>() {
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

/// A license created by the in-app manager, also kept in a local ledger so
/// the panel can list them later.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Issued {
    pub id: String,
    pub name: String,
    pub key: String,
    pub days: u64,
    pub created: u64,
    pub expires: Option<u64>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdminStatus {
    pub can_sign: bool,
    pub machine: String,
    pub issued: Vec<Issued>,
}

/// Computers allowed to open the license manager, by full machine hash. Add a
/// line for every computer that should be able to issue licenses.
const AUTHORIZED_MACHINES: &[&str] = &["f0a179dad8956174475dfff1aaa55620588f3205027c6daf6a0cd966779c498a"];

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

/// Short, stable id of this computer, shown in the manager.
pub fn machine_id() -> String {
    machine_hash().map(|hash| hash[..12].to_string()).unwrap_or_default()
}

fn machine_allowed() -> bool {
    machine_hash().is_some_and(|hash| AUTHORIZED_MACHINES.contains(&hash.as_str()))
}

pub fn can_sign() -> bool {
    admin_key_path().is_file() && machine_allowed()
}

pub fn admin_key_path() -> PathBuf {
    let home = std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
        .unwrap_or_default();
    home.join(".tauri").join("cryptexa-admin.key")
}

fn admin_seed() -> Option<[u8; 32]> {
    let text = fs::read_to_string(admin_key_path()).ok()?;
    let bytes = base64::engine::general_purpose::STANDARD.decode(text.trim()).ok()?;
    bytes.try_into().ok()
}

fn random_id() -> String {
    let mut bytes = [0u8; 4];
    let rng = ring::rand::SystemRandom::new();
    let filled = ring::rand::SecureRandom::fill(&rng, &mut bytes).is_ok();
    let n = if filled { u32::from_le_bytes(bytes) } else { now_secs() as u32 };
    (n % 900_000 + 100_000).to_string()
}

pub fn ledger(path: &std::path::Path) -> Vec<Issued> {
    fs::read(path).ok().and_then(|bytes| serde_json::from_slice(&bytes).ok()).unwrap_or_default()
}

/// Creates a time-limited license and records it in the ledger.
pub fn issue(path: &std::path::Path, name: &str, days: u64) -> Result<Issued, String> {
    let name = name.trim();
    if name.is_empty() || name.len() > 60 {
        return Err("invalid_name".into());
    }
    let days = days.clamp(1, 3650);
    let seed = admin_seed().ok_or("no_key")?;
    let pair = ring::signature::Ed25519KeyPair::from_seed_unchecked(&seed).map_err(|_| "no_key")?;
    let id = random_id();
    let expires = now_secs() + days * 86_400;
    let payload = serde_json::json!({ "v": 1, "id": id, "name": name, "exp": expires }).to_string();
    let signature = pair.sign(payload.as_bytes());
    let key = format!(
        "CX2.{}.{}",
        base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(payload.as_bytes()),
        base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(signature.as_ref())
    );
    let entry = Issued { id, name: name.to_string(), key, days, created: now_secs(), expires: Some(expires) };
    let mut entries = ledger(path);
    entries.push(entry.clone());
    if let Some(dir) = path.parent() {
        let _ = fs::create_dir_all(dir);
    }
    fs::write(path, serde_json::to_vec_pretty(&entries).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    Ok(entry)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Issued with `node scripts/issue-license.mjs "Test User"`.
    const LICENSE: &str = "eyJ2IjoxLCJuYW1lIjoiVGVzdCBVc2VyIn0.dW50cnVzdGVkIGNvbW1lbnQ6IHNpZ25hdHVyZSBmcm9tIHRhdXJpIHNlY3JldCBrZXkKUlVTemRMcHczVjRwSDJscC9FS25hYzRCVE94K1FzaG05eXBWMzdRSXdWUXNIK2VHamV5Z3JqN0JDUGdmQ2lDWENiejl4NW1iNWZwZGQySk41Q3pySStWbGJVVXZCYTBxM0FNPQp0cnVzdGVkIGNvbW1lbnQ6IHRpbWVzdGFtcDoxNzk3ODAwMTg5CWZpbGU6bGljZW5zZS5qc29uCmNMOVNIZ01zYk5WcDRVOTdQVndQVVArK2U4TGJqTEtqY3FsM0JEL0trOHpJbWlrRllwNXpGbm9wYlFYNmo5ay9oOHA5b3hzem90WmdyS05WK2JWd0NnPT0K";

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
        let limited = License { v: 1, name: "A".into(), id: None, exp: Some(1_000) };
        assert!(active(&limited, 999));
        assert!(!active(&limited, 1_000));
        let forever = License { v: 1, name: "A".into(), id: None, exp: None };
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
    fn ids_are_six_digits() {
        for _ in 0..20 {
            let id = random_id();
            assert_eq!(id.len(), 6);
            assert!(id.chars().all(|c| c.is_ascii_digit()));
        }
    }

    #[test]
    fn machine_id_is_a_short_hash() {
        let id = machine_id();
        println!("machine id: {id}");
        assert!(id.is_empty() || (id.len() == 12 && id.chars().all(|c| c.is_ascii_hexdigit())));
    }

    #[test]
    fn authorized_machines_are_full_hashes() {
        for machine in AUTHORIZED_MACHINES {
            assert_eq!(machine.len(), 64);
            assert!(machine.chars().all(|c| c.is_ascii_hexdigit()));
        }
    }

    #[test]
    fn rejects_garbage() {
        assert_eq!(decode_license(""), None);
        assert_eq!(decode_license("CX1-abc"), None);
        assert_eq!(decode_license("aaa.bbb"), None);
    }
}
