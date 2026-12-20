use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_updater::{Update, UpdaterExt};

use crate::controller::Controller;

const INTERVAL: Duration = Duration::from_secs(30 * 60);
const MIN_GAP: Duration = Duration::from_secs(2 * 60);

/// The beta channel publishes the same manifest under another name next to
/// `latest.json`, so both channels live in the latest GitHub release.
const BETA_ENDPOINT: &str = "https://github.com/botnyro-afk/CryptexaVPN/releases/latest/download/beta.json";

fn beta(app: &AppHandle) -> bool {
    app.try_state::<std::sync::Arc<Controller>>().is_some_and(|controller| controller.settings().beta)
}

fn build(app: &AppHandle) -> Result<tauri_plugin_updater::Updater, String> {
    if beta(app) {
        let url = reqwest::Url::parse(BETA_ENDPOINT).map_err(|e| e.to_string())?;
        app.updater_builder()
            .endpoints(vec![url])
            .map_err(|e| e.to_string())?
            .build()
            .map_err(|e| e.to_string())
    } else {
        app.updater().map_err(|e| e.to_string())
    }
}

#[derive(Default)]
pub struct Pending(Mutex<Option<Update>>);

#[derive(Clone, Serialize)]
pub struct Available {
    pub version: String,
    pub notes: Option<String>,
}

fn info(update: &Update) -> Available {
    Available {
        version: update.version.clone(),
        notes: update.body.clone().filter(|b| !b.trim().is_empty()),
    }
}

pub fn watch(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        loop {
            check(&app).await;
            tokio::time::sleep(INTERVAL).await;
        }
    });
}

pub fn check_soon(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move { check(&app).await });
}

/// Manual check from the settings screen. Ignores the background rate limit so
/// the user always gets an answer, and reports the result back to the caller.
pub async fn check_now(app: &AppHandle) -> Result<Option<Available>, String> {
    let updater = build(app)?;
    let update = updater.check().await.map_err(|e| e.to_string())?;
    let Some(update) = update else {
        return Ok(None);
    };
    let info = info(&update);
    crate::log::write(format!("update {} available (checked by hand)", info.version));
    if let Some(pending) = app.try_state::<Pending>() {
        *pending.0.lock().unwrap_or_else(|e| e.into_inner()) = Some(update);
    }
    let _ = app.emit("update", &info);
    Ok(Some(info))
}

async fn check(app: &AppHandle) {
    {
        static LAST: Mutex<Option<Instant>> = Mutex::new(None);
        let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
        if last.is_some_and(|at| at.elapsed() < MIN_GAP) {
            return;
        }
        *last = Some(Instant::now());
    }
    let Ok(updater) = build(app) else {
        return;
    };
    let Ok(Some(update)) = updater.check().await else {
        return;
    };
    let info = info(&update);
    crate::log::write(format!("update {} available", info.version));
    if let Some(pending) = app.try_state::<Pending>() {
        *pending.0.lock().unwrap_or_else(|e| e.into_inner()) = Some(update);
    }
    let _ = app.emit("update", &info);
}

pub fn available(app: &AppHandle) -> Option<Available> {
    let pending = app.try_state::<Pending>()?;
    let guard = pending.0.lock().unwrap_or_else(|e| e.into_inner());
    guard.as_ref().map(info)
}

fn restore(app: &AppHandle, update: Update) {
    if let Some(pending) = app.try_state::<Pending>() {
        *pending.0.lock().unwrap_or_else(|e| e.into_inner()) = Some(update);
    }
}

pub async fn install(app: AppHandle) -> Result<(), String> {
    let update = app
        .try_state::<Pending>()
        .and_then(|p| p.0.lock().unwrap_or_else(|e| e.into_inner()).take())
        .ok_or("no update available")?;

    let mut downloaded: u64 = 0;
    let mut last_percent: Option<u8> = None;
    let bytes = match update
        .download(
            |chunk, total| {
                downloaded = downloaded.saturating_add(chunk as u64);
                if let Some(total) = total.filter(|&t| t > 0) {
                    let percent = ((downloaded.saturating_mul(100)) / total).min(100) as u8;
                    if last_percent != Some(percent) {
                        last_percent = Some(percent);
                        let _ = app.emit("update-progress", percent);
                    }
                }
            },
            || {
                let _ = app.emit("update-progress", 100u8);
            },
        )
        .await
    {
        Ok(bytes) => bytes,
        Err(error) => {
            restore(&app, update);
            return Err(error.to_string());
        }
    };

    if let Some(controller) = app.try_state::<Arc<Controller>>() {
        controller.disconnect().await;
    }
    let _ = tokio::task::spawn_blocking(crate::engine::Engine::unload).await;
    if let Err(error) = update.install(bytes) {
        restore(&app, update);
        return Err(error.to_string());
    }
    app.restart();
}
