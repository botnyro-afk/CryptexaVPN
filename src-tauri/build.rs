fn main() {
    // The short license keys are checked with a shared secret. It is never
    // committed: CI passes CRYPTEXA_LICENSE_SECRET, and local builds read
    // ~/.tauri/cryptexa-license-hmac.key when the variable is missing.
    let secret = std::env::var("CRYPTEXA_LICENSE_SECRET").ok().or_else(|| {
        let home = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME"))?;
        let path = std::path::Path::new(&home).join(".tauri").join("cryptexa-license-hmac.key");
        std::fs::read_to_string(path).ok().map(|text| text.trim().to_string())
    });
    match secret {
        Some(secret) if !secret.is_empty() => println!("cargo:rustc-env=CRYPTEXA_LICENSE_SECRET={secret}"),
        _ if std::env::var("PROFILE").as_deref() == Ok("release") => panic!(
            "license secret missing: set CRYPTEXA_LICENSE_SECRET or create ~/.tauri/cryptexa-license-hmac.key"
        ),
        _ => println!("cargo:warning=license secret missing: short license keys will be rejected"),
    }
    println!("cargo:rerun-if-env-changed=CRYPTEXA_LICENSE_SECRET");
    let level = match std::env::var("PROFILE").as_deref() {
        Ok("release") => "requireAdministrator",
        _ => "asInvoker",
    };
    let manifest = include_str!("windows/app.manifest").replace("{{level}}", level);
    let windows = tauri_build::WindowsAttributes::new().app_manifest(manifest);
    tauri_build::try_build(tauri_build::Attributes::new().windows_attributes(windows))
        .expect("failed to run tauri build script");
}
