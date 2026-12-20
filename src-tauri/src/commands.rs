use std::sync::Arc;

use serde::Serialize;
use tauri::{AppHandle, Manager, State};

use crate::catalog;
use crate::controller::{Controller, Status};
use crate::pro;
use crate::settings::{Preferences, Settings};
use crate::updater;

type Ctl<'a> = State<'a, Arc<Controller>>;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TargetInfo {
    id: &'static str,
    name: &'static str,
    domain: &'static str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    status: Status,
    settings: Settings,
    targets: Vec<TargetInfo>,
    platform: &'static str,
    version: &'static str,
    update: Option<updater::Available>,
    pro: Option<pro::ProStatus>,
}

#[tauri::command]
pub fn open_repository() -> Result<(), String> {
    crate::apps::open_repository()
}

#[tauri::command]
pub fn report_issue() -> Result<(), String> {
    crate::apps::open_url(&format!("{}/issues/new", crate::apps::REPOSITORY))
}

#[tauri::command]
pub fn open_community() -> Result<(), String> {
    crate::apps::open_url(crate::apps::COMMUNITY)
}

/// The icon of a site, as a data URL. Fetched once from the site itself and
/// then served from the app cache.
#[tauri::command]
pub async fn site_icon(domain: String, app: AppHandle) -> Option<String> {
    let domain = crate::catalog::normalize_domain(&domain)?;
    let dir = app.path().app_cache_dir().ok()?.join("icons");
    let cached = dir.join(format!("{domain}.icon"));
    if let Ok(bytes) = std::fs::read(&cached) {
        return crate::icons::data_url(&bytes);
    }
    let bytes = crate::icons::fetch(&domain).await?;
    let _ = std::fs::create_dir_all(&dir);
    let _ = std::fs::write(&cached, &bytes);
    crate::icons::data_url(&bytes)
}

#[tauri::command]
pub fn diagnostics(controller: Ctl<'_>) -> String {
    controller.diagnostics()
}

#[tauri::command]
pub async fn open_discord(controller: Ctl<'_>) -> Result<(), String> {
    let port = controller.proxy_port().await.ok_or("not_connected")?;
    tokio::task::spawn_blocking(move || crate::apps::relaunch_discord(port))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn install_update(app: AppHandle) -> Result<(), String> {
    updater::install(app).await
}

#[tauri::command]
pub fn pro_status(app: AppHandle) -> Option<pro::ProStatus> {
    app.try_state::<pro::Pro>().map(|pro| pro.status())
}

#[tauri::command]
pub fn activate_license(key: String, app: AppHandle) -> Result<pro::ProStatus, String> {
    let pro = app.try_state::<pro::Pro>().ok_or("pro state missing")?;
    pro.activate(&key)
}

#[tauri::command]
pub fn admin_status(app: AppHandle) -> pro::AdminStatus {
    let path = app.path().app_config_dir().map(|dir| dir.join("licenses.json")).unwrap_or_default();
    pro::AdminStatus { can_sign: pro::can_sign(), machine: pro::machine_id(), issued: pro::ledger(&path) }
}

#[tauri::command]
pub fn admin_create_license(name: String, machine: String, expires: Option<u64>, app: AppHandle) -> Result<pro::Issued, String> {
    let path = app.path().app_config_dir().map_err(|e| e.to_string())?.join("licenses.json");
    pro::issue(&path, &name, &machine, expires)
}

#[tauri::command]
pub fn admin_revoke(id: String, app: AppHandle) -> Result<Vec<String>, String> {
    let path = app.path().app_config_dir().map_err(|e| e.to_string())?.join("licenses.json");
    pro::revoke(&path, &id)
}

#[tauri::command]
pub async fn check_update(app: AppHandle) -> Result<Option<updater::Available>, String> {
    updater::check_now(&app).await
}

/// Total number of installer downloads across GitHub releases, cached for
/// 30 minutes. Returns None when GitHub cannot be reached.
#[tauri::command]
pub async fn download_count() -> Option<u64> {
    use std::sync::Mutex;
    use std::time::{Duration, Instant};

    const CACHE_FOR: Duration = Duration::from_secs(30 * 60);
    static CACHE: Mutex<Option<(Instant, u64)>> = Mutex::new(None);
    {
        let cache = CACHE.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((at, count)) = *cache {
            if at.elapsed() < CACHE_FOR {
                return Some(count);
            }
        }
    }
    let response = reqwest::Client::new()
        .get("https://api.github.com/repos/botnyro-afk/CryptexaVPN/releases?per_page=100")
        .header("User-Agent", "Cryptexa")
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .ok()?;
    if !response.status().is_success() {
        return None;
    }
    let releases: serde_json::Value = response.json().await.ok()?;
    // Only count real installers: latest.json and the signatures are fetched
    // by every update check and would inflate the number.
    let installer = |name: &str| {
        name.ends_with(".exe") || name.ends_with(".dmg") || name.ends_with(".deb") || name.ends_with(".AppImage")
    };
    let total: u64 = releases
        .as_array()?
        .iter()
        .map(|release| {
            release["assets"]
                .as_array()
                .map_or(0, |assets| {
                    assets
                        .iter()
                        .filter(|asset| asset["name"].as_str().is_some_and(installer))
                        .map(|asset| asset["download_count"].as_u64().unwrap_or(0))
                        .sum::<u64>()
                })
        })
        .sum();
    *CACHE.lock().unwrap_or_else(|e| e.into_inner()) = Some((Instant::now(), total));
    Some(total)
}

#[tauri::command]
pub fn init(language: String, app: AppHandle, controller: Ctl<'_>) -> Snapshot {
    controller.detect_language(&language);
    Snapshot {
        status: controller.status(),
        settings: controller.settings(),
        targets: catalog::TARGETS
            .iter()
            .map(|t| TargetInfo { id: t.id, name: t.name, domain: t.domains.first().copied().unwrap_or_default() })
            .collect(),
        platform: std::env::consts::OS,
        version: env!("CARGO_PKG_VERSION"),
        update: updater::available(&app),
        pro: app.try_state::<pro::Pro>().map(|pro| pro.status()),
    }
}

#[tauri::command]
pub fn connect(controller: Ctl<'_>) {
    let controller = controller.inner().clone();
    tauri::async_runtime::spawn(async move { controller.connect().await });
}

#[tauri::command]
pub fn disconnect(controller: Ctl<'_>) {
    let controller = controller.inner().clone();
    tauri::async_runtime::spawn(async move { controller.disconnect_by_user().await });
}

#[tauri::command]
pub async fn ping(controller: Ctl<'_>) -> Result<Option<u32>, String> {
    Ok(controller.ping().await)
}

#[tauri::command]
pub fn set_debug(enabled: bool, controller: Ctl<'_>) -> Settings {
    controller.set_debug(enabled)
}

#[tauri::command]
pub async fn run_diagnostics(controller: Ctl<'_>) -> Result<crate::diag::Report, String> {
    Ok(controller.run_diagnostics().await)
}

#[tauri::command]
pub fn get_logs() -> Vec<String> {
    crate::log::recent()
}

#[tauri::command]
pub fn clear_logs() {
    crate::log::clear();
}

#[tauri::command]
pub fn save_report(text: String, app: AppHandle) -> Result<String, String> {
    use std::io::Write;

    fn add(zip: &mut zip::ZipWriter<std::fs::File>, name: &str, body: &str) -> Result<(), String> {
        zip.start_file(name, zip::write::SimpleFileOptions::default()).map_err(|e| e.to_string())?;
        zip.write_all(body.as_bytes()).map_err(|e| e.to_string())
    }

    let dir = app
        .path()
        .download_dir()
        .or_else(|_| app.path().desktop_dir())
        .or_else(|_| app.path().home_dir())
        .map_err(|e| e.to_string())?;
    let stamp: String = crate::log::timestamp().chars().filter(|c| c.is_ascii_digit()).collect();
    let path = dir.join(format!("Cryptexa-diagnostics-{stamp}.zip"));
    let file = std::fs::File::create(&path).map_err(|e| e.to_string())?;
    let mut zip = zip::ZipWriter::new(file);
    add(&mut zip, "report.txt", &text)?;
    add(&mut zip, "log.txt", &crate::log::recent().join("\n"))?;
    add(&mut zip, "info.txt", &format!("Cryptexa {}\n{}\n", env!("CARGO_PKG_VERSION"), std::env::consts::OS))?;
    zip.finish().map_err(|e| e.to_string())?;
    Ok(path.to_string_lossy().into_owned())
}

#[tauri::command]
pub fn set_after_vpn(enabled: bool, controller: Ctl<'_>) -> Settings {
    controller.set_after_vpn(enabled)
}

#[tauri::command]
pub fn set_notifications(enabled: bool, controller: Ctl<'_>) -> Settings {
    controller.set_notifications(enabled)
}

#[tauri::command]
pub fn set_beta(enabled: bool, controller: Ctl<'_>) -> Settings {
    controller.set_beta(enabled)
}

#[tauri::command]
pub fn save_preferences(preferences: Preferences, controller: Ctl<'_>) -> Settings {
    controller.save_preferences(preferences)
}

#[tauri::command]
pub fn set_language(language: String, controller: Ctl<'_>) -> Settings {
    controller.set_language(&language)
}

#[tauri::command]
pub async fn set_autostart(enabled: bool, controller: Ctl<'_>) -> Result<Settings, String> {
    controller.set_autostart(enabled).await
}

#[tauri::command]
pub async fn quit(app: AppHandle, controller: Ctl<'_>) -> Result<(), String> {
    controller.disconnect().await;
    app.exit(0);
    Ok(())
}

#[tauri::command]
pub async fn test_all(controller: Ctl<'_>) -> Result<Vec<crate::controller::Trial>, String> {
    controller.test_all().await
}
