<p align="center">
  <img src="src-tauri/icons/128x128.png" width="96" alt="Cryptexa logo" />
</p>

<h1 align="center">Cryptexa</h1>

<p align="center">
  One-click DPI bypass for Windows, macOS and Linux.<br />
  Opens Discord and other sites blocked by your internet provider, without a VPN.
</p>

<p align="center">
  <a href="https://botnyro-afk.github.io/CryptexaVPN/"><strong>Website</strong></a> ·
  <a href="../../releases/latest"><strong>Download</strong></a> ·
  <a href="CHANGELOG.md">Changelog</a> ·
  <a href="../../issues">Issues</a>
</p>

<p align="center">
  <a href="../../releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/botnyro-afk/CryptexaVPN?label=release" /></a>
  <img alt="Platforms" src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-informational" />
  <a href="../../releases"><img alt="Downloads" src="https://img.shields.io/github/downloads/botnyro-afk/CryptexaVPN/total?label=downloads" /></a>
  <a href="../../stargazers"><img alt="Stars" src="https://img.shields.io/github/stars/botnyro-afk/CryptexaVPN?style=flat" /></a>
  <a href="LICENSE"><img alt="License" src="https://img.shields.io/github/license/botnyro-afk/CryptexaVPN" /></a>
</p>

---

## Overview

Many internet providers block websites with Deep Packet Inspection (DPI). The filter reads the name of the site in the first packet your computer sends and cuts the connection when it matches a blocklist.

Cryptexa changes how that first packet is sent so the filter can no longer read it, while your traffic still goes directly to the real server. There is no remote server, no account and no speed loss.

You press one button. Cryptexa tries its built-in settings one by one, checks that the sites you chose really open, and keeps the first one that works. Next time it starts with that setting.

## Features

- **One button.** Finds a working setting for your network automatically.
- **Self-healing.** Checks the connection every 45 seconds and switches to another setting if your provider changes its filter. Reconnects after sleep, network changes, and when a VPN that broke the connection is turned off.
- **Connection at a glance.** Time connected, the setting in use, and the ping to your first test site.
- **Diagnostics.** Debug mode shows a live log and checks your network, DNS, every test site and the engine step by step, then explains each problem in plain words.
- **Notifications** when Cryptexa connects, disconnects, loses the connection or reconnects on its own. They can be turned off.
- **Runs in the background.** Closing the window keeps Cryptexa in the system tray on Windows and in the menu bar on macOS.
- **Start with system.** Optionally starts at login and connects on its own.
- **Works for every site.** Not limited to a list. Test sites only check which setting works on your network, and you can add any domain.
- **DNS protection.** Name lookups avoid your provider's DNS, so poisoned answers cannot redirect you to a block page.
- **Automatic updates.** Checks for new versions every 30 minutes and on opening the window, announces them in the app, and installs them with one click. Every update is signed and verified before it is installed. See [Automatic updates](#automatic-updates).
- **Installer.** Start menu and desktop shortcuts on Windows, a standard app bundle on macOS, a clean uninstaller, and `.deb`/AppImage on Linux.
- **Seven languages** in the interface: English, Türkçe, Русский, Deutsch, 简体中文, العربية and فارسی, chosen automatically from your system language.
- **Works with other apps.** Other programs can hand a blocked site to Cryptexa (see [Command line](#command-line)).
- **Free with an optional Pro.** The free plan includes 3 hours of connection per day. A Pro license key, entered under Settings > Pro, removes the limit.
- **Light and dark theme.** Follows your system by default, or pick one under Settings > Theme.

## Supported

| | |
| --- | --- |
| **Windows** | Windows 10 and 11, 64-bit |
| **macOS** | macOS 11 Big Sur or later, Apple Silicon and Intel |
| **Linux** | 64-bit Debian, Ubuntu, Kali and other distributions (.deb or AppImage) |
| **Sites** | Every site. Discord, YouTube, Roblox and Wattpad are built-in test sites, and you can add your own |
| **Regions** | Auto, Türkiye, Russia, Iran, Pakistan, Egypt, Vietnam, Other |
| **Languages** | English, Türkçe, Русский, Deutsch, 简体中文, العربية, فارسی |

Cryptexa has been tested on Turkish providers, including Superonline. Other providers and countries are supported through the general setting list. If it does not work on your network, please [open an issue](../../issues) and mention your country and provider.

## Install

Download the latest version from the [website](https://botnyro-afk.github.io/CryptexaVPN/) or from [Releases](../../releases/latest).

### Windows

1. Download `Cryptexa_x.y.z_x64-setup.exe` and run it.
2. If Windows SmartScreen shows "Windows protected your PC", click **More info** and then **Run anyway**. This appears because the app is not code-signed yet.
3. Open Cryptexa from the Start menu or the desktop shortcut. It asks for administrator permission once at launch, which the network driver needs.

### macOS

1. Download `Cryptexa_x.y.z_universal.dmg`, open it and drag Cryptexa into Applications.
2. The first time you open it, macOS says the developer cannot be verified. Open **System Settings > Privacy & Security** and click **Open Anyway**. This appears because the app is not notarized yet.
3. Connect with the power button. macOS may ask for your password once so Cryptexa can set the system proxy.

### Linux

1. Download `Cryptexa_x.y.z_amd64.deb` (Debian, Ubuntu, Kali) or `Cryptexa_x.y.z_amd64.AppImage` (any distribution).
2. Install the .deb from a terminal in the download folder: `sudo apt install ./Cryptexa_*_amd64.deb`. For the AppImage, run `chmod +x Cryptexa_*.AppImage` and open it.
3. Connect with the power button. On GNOME and KDE, Cryptexa sets the system proxy for you. On other desktops such as Xfce, Firefox picks it up through the GNOME proxy settings, and Cryptexa shows the proxy address (`127.0.0.1:18080`) for apps that need it. Use **Open Discord with Cryptexa** for Discord.

## Automatic updates

Cryptexa updates itself from the GitHub Releases of this repository. The updater endpoint is set in `src-tauri/tauri.conf.json`:

```
https://github.com/botnyro-afk/CryptexaVPN/releases/latest/download/latest.json
```

How it works:

- The app checks the latest `latest.json` in its own time (every 30 minutes and whenever the window opens) and shows the new version with its changelog inside the app.
- `latest.json` lists one signed artifact per platform, so each system downloads the right file: the NSIS setup on Windows, the `.app` update on macOS, and the AppImage on Linux. The `.deb` package is updated by installing the new `.deb`.
- Every artifact is signed with your updater key. The app verifies the signature against the public key in `tauri.conf.json` before installing, and refuses anything else.

Releasing a new version:

1. Bump the version in all three files at once: `npm run version:set -- 1.1.0` (updates `package.json`, `src-tauri/tauri.conf.json` and `src-tauri/Cargo.toml`).
2. Add the notes for the version to `CHANGELOG.md`.
3. Run the **Build** workflow from the Actions tab (`workflow_dispatch`). It tests on all three systems, builds Windows, macOS and Linux bundles, signs them, uploads them to a draft release and publishes it.

The workflow needs one repository secret: `TAURI_SIGNING_PRIVATE_KEY` (the updater private key; its password is currently empty). The matching public key is in `src-tauri/tauri.conf.json` under `plugins.updater.pubkey`. If you generate a new key with `npm run tauri signer generate`, replace the public key there as well, or existing installs will not accept your updates.

## Pro licenses

The free plan allows 3 hours of connection per day; the counter resets at midnight UTC and is stored in `pro.json` next to the settings. Pro is unlocked with a license key under Settings > Pro.

- The public key that verifies licenses is `LICENSE_PUBKEY` in `src-tauri/src/pro.rs`. Only the matching private key can issue licenses.
- Create the key pair once and keep the private key secret:
  `npm run tauri signer generate -- -w %USERPROFILE%\.tauri\cryptexa-license.key --ci`
- Issue a license for a customer:
  `node scripts/issue-license.mjs "Customer Name" --days 365`
- License keys can also be created from inside the app (Settings > Pro > License manager) on an authorized computer. The manager is bound to the computer's machine id (a hash of the OS machine identifier, allowlisted in `AUTHORIZED_MACHINES` in `src-tauri/src/pro.rs`) and needs the signing seed at `~/.tauri/cryptexa-admin.key`.

Keys are checked offline, so like any local check they can be bypassed by patching the binary. They are a convenience gate, not hard DRM.

## Linux notes

On Linux, Cryptexa uses the same built-in engine as on macOS: a local proxy on `127.0.0.1:18080` that splits the first TLS packet. It needs no root rights and no kernel module.

Apps that follow the system proxy pick it up when they start. Restart a browser after connecting if it was already open. The main screen shows the proxy address while connected, so any app with proxy settings can use it as an HTTP and HTTPS proxy.

- **Tray icon.** GNOME needs the AppIndicator extension; Xfce, KDE and most other desktops show it out of the box.
- **Start with system** adds `~/.config/autostart/cryptexa.desktop`.
- **Uninstall.** Remove the package with your package manager, or delete the AppImage. Settings and logs live in `~/.config/com.cryptexa.desktop` and `~/.local/share/com.cryptexa.desktop`.
- **Updates.** The AppImage updates itself like the Windows and macOS versions. For the .deb, install the new one over the old one.

## macOS notes

**Keystroke permission prompt.** macOS may show a dialog saying Cryptexa wants to receive keystrokes from any application. Click **Deny**. Cryptexa never reads your keyboard and does not need this permission; the prompt comes from the desktop framework the app is built on. Denying it affects nothing.

**Open Cryptexa before Discord.** On macOS, Cryptexa works through the system proxy, so apps pick it up when they start. Connect first, then open Discord. If Discord was already open, use **Open Discord with Cryptexa** or restart Discord. Turning on **Start with system** makes this automatic after a restart.

## Settings

- **Region** decides which settings are tried first. Auto tries all of them and works everywhere; change it only if connecting takes long.
- **Test sites** (Advanced) are the sites opened to confirm a setting works. They do not limit what gets unblocked.
- **Only test sites** (Advanced) applies the bypass only to the test sites and related domains. Off by default.
- **Custom setting** (Advanced) is tried before the built-in ones. On Windows it takes GoodbyeDPI flags (for example `-5 --set-ttl 5`); on macOS and Linux proxy options such as `tlsrec=sni+1 split=2 disorder=1 chunk=40 delay=5`.
- **Excluded sites** (macOS and Linux) always use your normal connection, for banking or work sites that break when their traffic is changed.
- **Local proxy** (macOS and Linux) listens on `127.0.0.1:18080` for HTTP and SOCKS5.
- **Debug** shows a live log and runs diagnostics: network, DNS (your provider's answer compared with secure DNS), every test site step by step (DNS, TCP, HTTPS) directly and through Cryptexa, and the engine. **Test all settings** tries every setting while disconnected and shows which ones work and how fast.
- **After VPN** reconnects on its own when a VPN or network change breaks the connection.
- **Notifications**, **Language** (English, Turkish, Russian, German, Chinese, Arabic, Persian) and **Theme** are self-explanatory.

Each diagnostic problem comes with a short explanation, such as "connection reset: most likely DPI blocking". The report can be copied or saved, with your local IP address masked.

## How it works

| | Windows | macOS and Linux |
| --- | --- | --- |
| Engine | [GoodbyeDPI](https://github.com/ValdikSS/GoodbyeDPI) with the WinDivert driver | Built-in engine written in Rust |
| Scope | All apps, transparently | Apps that use the system proxy, including browsers and Discord |
| DNS | Selectable resolver (Yandex, Cloudflare, Quad9, AdGuard or System DNS) | DNS over HTTPS (Cloudflare, Google, Quad9, AdGuard or custom) |
| Permissions | Administrator, once at launch | macOS: your password, once, to set the system proxy. Linux: none |

The macOS and Linux engine runs a local proxy on `127.0.0.1:18080`. It splits the first TLS packet (the ClientHello) into several TCP segments or TLS records, so the site name never appears in one piece, and it can send the first segment out of order. The same engine is covered by tests on both platforms in CI.

## What Cryptexa can and cannot bypass

Cryptexa works on your own computer and connects straight to the site. It does not send your traffic through any server, so it can only beat blocks that look at the content of your connection.

| Block | What it does | Cryptexa |
| --- | --- | --- |
| DPI / SNI filtering | Reads the site name in the connection and cuts it | Bypassed: the connection is split and reordered so the filter cannot read it |
| DNS blocking | Your provider's DNS returns a fake address | Bypassed: Cryptexa uses its own DNS (secure DNS on macOS and Linux) |
| Plain HTTP filtering | Reads the Host header of `http://` sites | Bypassed |
| QUIC / HTTP/3 blocking | Drops UDP traffic to sites | Handled: browsers fall back to normal HTTPS, which Cryptexa covers |
| Partial IP blocking on Cloudflare | Only some Cloudflare addresses of a site are blocked | Helps on macOS and Linux: Cryptexa tries other Cloudflare addresses |
| Full IP blocking | Every address of the site is unreachable | **Not possible.** Only a VPN or a proxy server abroad helps |
| Whitelists and shutdowns | Only approved sites work, or the internet is cut | **Not possible** |
| Strict stateful DPI with active probing | Reassembles split packets and tests the server | Partly: try **Test all settings** and a **Custom setting**; often a VPN is needed |

In practice Cryptexa works well in countries that rely on DPI and DNS blocking, such as Turkey and Russia. In China, Iran and Turkmenistan most large services are blocked by IP address, so Cryptexa alone is not enough there. Run diagnostics tells you when a site is blocked by IP.

## Privacy

Cryptexa has no accounts, analytics or telemetry. It only connects to:

- the sites you selected, to check that they open and to measure ping,
- a DNS resolver to look up site addresses: on Windows, Yandex DNS (`77.88.8.8:1253`) by default or your chosen resolver; on macOS and Linux, Cloudflare, Google, Quad9, AdGuard or your custom DNS over HTTPS server,
- GitHub, to check for new versions and to show how many people downloaded Cryptexa.

Cryptexa is not a VPN. It does not hide your IP address or encrypt your traffic beyond what the sites themselves already do. Your provider can still see which servers you connect to; Cryptexa only stops its filter from blocking them. On Windows, DNS lookups are sent to the resolver unencrypted.

## Troubleshooting

**"No setting worked on this network."** Check your internet connection, then try again. Choosing your region in Settings can help. If one of your test sites is down, turn it off and connect again. If it still fails, open an issue with your country and provider.

**Windows: Kaspersky is installed and nothing works.** Kaspersky blocks the WinDivert network driver. Uninstalling it completely is required; disabling is not enough.

**"Your connection is not private" on a site that should open.** Your browser uses its own Secure DNS, which skips Cryptexa. Turn it off: Chrome/Edge/Brave **Settings > Privacy and security > Security > Use secure DNS**; Firefox **Settings > Privacy & Security > DNS over HTTPS > Off**.

**School or workplace networks.** These firewalls are stricter than a provider. Run diagnostics and look for: decrypted HTTPS inspection (Cryptexa cannot work there), all secure DNS servers blocked (choose **System DNS** in Settings > Advanced), blocked by IP address (Cryptexa cannot help), a sign-in page (log in to the Wi-Fi first), or a wrong system clock.

**Discord voice channels.** Voice uses UDP. It goes through the same driver on Windows; on macOS the system proxy only carries TCP, so voice is not handled there. If text works and voice does not, open an issue with your provider.

**Log files.** `%LOCALAPPDATA%\com.cryptexa.desktop\logs` on Windows, `~/Library/Logs/com.cryptexa.desktop` on macOS, `~/.local/share/com.cryptexa.desktop/logs` on Linux.

**Another DPI tool is running.** Close GoodbyeDPI, zapret or similar tools before connecting. Cryptexa stops an old GoodbyeDPI service automatically on Windows.

## Antivirus warnings

A few antivirus engines may flag the Windows installer. On VirusTotal, version 1.0.0 was flagged by 1 of 68 engines (SecureAge, a machine-learning scanner, which also tags the file with "peexe overlay"). Major engines such as Microsoft Defender, Kaspersky, BitDefender, ESET and Avast reported it as clean.

This is a false positive. Machine-learning scanners judge files by how they look rather than by known threats, and the Cryptexa installer has several traits they weigh as risky:

- It is a new file with no reputation yet, and every release produces a new one.
- It is an installer that unpacks other programs, including a network driver, and asks for administrator rights.
- The updater signature is appended to the executable, which scanners report as an "overlay".
- It is not code-signed yet.

The full source code is in this repository, and the bundled third-party binaries are listed with their checksums in [third_party](third_party/README.md), so you can verify everything yourself. Code signing is planned and should remove most of these warnings. You can also help by reporting the false positive to the vendor (on VirusTotal, open the detection and use its "Report false positive" link).

## Command line

| Argument | What it does |
| --- | --- |
| `--tray` | Starts hidden in the tray and connects. Used by Start with system. |
| `--add-site <domain>` | Adds the domain to your test sites and connects (or reconnects if already connected). If Cryptexa is already running, the running copy handles it. |

```
Cryptexa.exe --add-site example.com
```

## Build from source

Requirements: Node.js 22 or later, Rust stable, and the [Tauri prerequisites](https://tauri.app/start/prerequisites/) for your operating system.

```
npm install
npm run tauri dev
```

Run the tests:

```
cargo test --manifest-path src-tauri/Cargo.toml
```

Debug builds on Windows do not request administrator rights, so the engine only starts in a release build or from an elevated terminal. Release installers are built by GitHub Actions.

### Project layout

```
src/                     User interface (TypeScript, no framework)
src-tauri/src/
  controller.rs          Connect, disconnect and self-healing logic
  catalog.rs             Regions, setting lists and test sites
  probe.rs               Checks whether the selected sites open
  network.rs             Sleep and network change detection, ping
  log.rs                 Log file with levels and live log
  diag.rs                Debug mode diagnostics (network, DNS, sites, engine)
  notify.rs              Desktop notifications
  tray.rs                Tray icon and menu
  autostart.rs           Start with system (Task Scheduler, LaunchAgent)
  updater.rs             Signed automatic updates
  pro.rs                 Pro licenses and the daily free limit
  settings.rs            Preferences stored on disk
  engine/driver.rs       Windows engine (GoodbyeDPI)
  engine/proxy/          Cross-platform proxy engine (TLS split, DNS over HTTPS)
  engine/sysproxy.rs     macOS system proxy
  engine/linuxproxy.rs   Linux system proxy (GNOME, KDE)
src-tauri/resources/     Bundled GoodbyeDPI and WinDivert binaries for Windows
third_party/             Licenses and checksums of bundled components
docs/                    Website (GitHub Pages), live demo and social preview
langs/                   Website translations, one JSON file per language
scripts/build-site.mjs   Builds the website pages from langs/
scripts/set-version.mjs  Sets the version in package.json, tauri.conf.json and Cargo.toml
scripts/issue-license.mjs  Signs a Pro license key with the license private key
```

## Translations

The website is available in English, Türkçe, Русский, Deutsch, 简体中文, العربية, فارسی, Tiếng Việt and اردو, and anyone can add a language or fix a translation:

- **Small fix:** open the file for your language in [`langs/`](langs/), click the pencil icon, change the text and open a pull request.
- **New language:** copy [`langs/en.json`](langs/en.json) to a file named after your language code (for example `es.json`), translate the texts and open a pull request.
- **Bigger changes:** fork the repository, change the language files, the site template in [`scripts/build-site.mjs`](scripts/build-site.mjs) or the app texts, preview with `npm run site`, and open a pull request.

[`langs/README.md`](langs/README.md) explains every field. The app itself is translated in [`src/i18n.ts`](src/i18n.ts) and [`src-tauri/src/i18n.rs`](src-tauri/src/i18n.rs); new app languages are welcome too.

## Disclaimer

Cryptexa is a general-purpose networking tool made for education, research and personal use. It changes how your own computer sends its packets. It does not host, provide or distribute any content, and it does not route your traffic through any third-party server.

You are responsible for how you use Cryptexa and for following the laws and regulations that apply where you live. The authors do not encourage any use that breaks local law.

Cryptexa is provided "as is", without warranty of any kind, as described in the GNU General Public License v3.0. The authors are not liable for any damage or legal consequence arising from its use.

## License

Cryptexa is released under the [GNU General Public License v3.0](LICENSE).

Bundled third-party components keep their own licenses. See [third_party](third_party/README.md) for details and checksums.

Cryptexa is an independent project and is not affiliated with GoodbyeDPI or its authors. Thanks to [GoodbyeDPI](https://github.com/ValdikSS/GoodbyeDPI) and [WinDivert](https://github.com/basil00/WinDivert), which power the Windows engine.
