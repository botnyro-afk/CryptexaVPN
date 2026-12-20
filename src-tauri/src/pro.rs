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
const LICENSE_PUBKEY: &str = "RWRTcJJB0qVzhFi5bPRNXWbt4uajIMlDEAdbcQSQ6WjiTCO/IY/e1bf6";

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
    exp: Option<u64>,
}

fn active(license: &License, now: u64) -> bool {
    license.v == 1 && !license.name.trim().is_empty() && license.exp.is_none_or(|exp| exp > now)
}

fn parse_license(key: &str) -> Option<License> {
    let (payload, sig) = key.trim().split_once('.')?;
    let payload = base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(payload).ok()?;
    let sig = base64::engine::general_purpose::STANDARD.decode(sig).ok()?;
    let sig = String::from_utf8(sig).ok()?;
    let signature = minisign_verify::Signature::decode(&sig).ok()?;
    let public_key = minisign_verify::PublicKey::from_base64(LICENSE_PUBKEY).ok()?;
    public_key.verify(&payload, &signature, true).ok()?;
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
        let expires = license.as_ref().and_then(|license| license.exp);
        let pro = name.is_some();
        let used = if store.day == today() { store.seconds } else { 0 };
        ProStatus {
            pro,
            name,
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

/// Runs while the app is open: counts connected time, stops the connection
/// when the daily free time is used up, and informs the window of changes.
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

#[cfg(test)]
mod tests {
    use super::*;

    // Issued with `node scripts/issue-license.mjs "Test User"`.
    const LICENSE: &str = "eyJ2IjoxLCJuYW1lIjoiVGVzdCBVc2VyIn0.dW50cnVzdGVkIGNvbW1lbnQ6IHNpZ25hdHVyZSBmcm9tIHRhdXJpIHNlY3JldCBrZXkKUlVSVGNKSkIwcVZ6aEYrc050a05vYWw4Sy9waUNxdjVuanBPRThWTGNBTDZRa0dwOWJHR002Ui8rT2JEdE1WdHdITHhrREU1QW5weEp0UFdSaW9KbjZDejhrejROZHdsRkFRPQp0cnVzdGVkIGNvbW1lbnQ6IHRpbWVzdGFtcDoxNzk3Nzc5OTc4CWZpbGU6bGljZW5zZS5qc29uCm8zdVpjb0xOejRPVjZSUitFUmU5N0ZtN3BwUW4wYjNxOWNVUmhZM3NCTjRqcllSTHFib2pPNkNDWlJ5dEFoM1MxeWc0bGFBVVFOQjI0Z0tKWjgwZkRnPT0K";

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
        let limited = License { v: 1, name: "A".into(), exp: Some(1_000) };
        assert!(active(&limited, 999));
        assert!(!active(&limited, 1_000));
        let forever = License { v: 1, name: "A".into(), exp: None };
        assert!(active(&forever, u64::MAX));
    }

    #[test]
    fn rejects_garbage() {
        assert_eq!(decode_license(""), None);
        assert_eq!(decode_license("CX1-abc"), None);
        assert_eq!(decode_license("aaa.bbb"), None);
    }
}
