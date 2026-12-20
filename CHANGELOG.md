# Changelog

## 1.0.9

- License keys are much shorter now (`CX-XXXXX-...`): a compact payload with the expiry date and optional machine binding, plus a short checksum.
- The license manager is no longer part of the app; licenses are created with `node scripts/issue-license.mjs` (see README).
- The Pro section only shows the remaining time bar and the license entry.

## 1.0.8

- License keys are much shorter (compact binary payload) and can be bound to the recipient's machine id; the device id is shown in the Pro section and copies with one click.
- The license manager takes an expiry date, can revoke a license, and copies the revocation list.
- Revoked licenses are turned off automatically: the app fetches `revoked.json` from the repository every 15 minutes.

## 1.0.7

- Pro section: the redundant progress bar was removed, and the device id is now a button that copies it.
- All earlier Pro licenses were revoked by rotating the license signing keys. Licenses issued from now on need the new keys.

## 1.0.6

- The license manager only opens on authorized computers: it checks the machine id against an allowlist in `AUTHORIZED_MACHINES` and shows the device id in the panel. Add a computer's hash to the list to authorize it.
- The machine id is a hash of the operating system's machine identifier, so it does not change when the user name changes.

## 1.0.5

- Licenses can carry a 6-digit user ID, shown next to the Pro name.
- New license manager under Settings > Pro: create time-limited licenses, list the ones issued from this computer, and copy a key with one click. It only signs on a computer that holds the license manager key.
- The test sites on the main screen show their own icons.

## 1.0.4

- The excluded sites list shows each site's own icon, fetched from the site and cached.
- The main screen shows the test sites as logo chips, so you can pick which ones to open before connecting.
- A Discord community button (Settings > Advanced > Help) opens https://discord.gg/49hW7HU285.

## 1.0.3

- macOS and Linux packages are now built by CI and published next to the Windows installer, and `latest.json` covers every platform.

## 1.0.2

- Purple brand colors that match the logo.
- Pro: the free plan is 3 hours per day; license keys can carry an expiry date, and the Pro page shows your daily usage history.
- Beta update channel, and a manual "Check for updates" section in Settings.
- Diagnostic reports end with a concrete suggestion, and "Save" writes a zip package (report, logs, system info).
- Cryptexa remembers the setting that worked on each network.
- German, Chinese, Arabic and Persian interface, with a right-to-left layout for Arabic and Persian.

## 1.0.1

- The app now uses the Cryptexa logo, including the new app icon.
- Pro: the free plan includes 3 hours of connection per day; a license key unlocks unlimited use. Enter it under Settings > Pro.
- A new Updates section in Settings checks for updates by hand and shows the result.
- A PRO badge appears in the title bar while Pro is active.

## 1.0.0

- First release as Cryptexa: new name, new app icon, and GitHub-based automatic updates from this repository.
- Earlier entries below belong to the history of the project before the rebrand.

## 1.0.8

- Diagnostics now check whether secure connections are decrypted and inspected (common on school and workplace firewalls, and by some antivirus software) and name who issued the certificate, since Cryptexa cannot work on such networks.
- Diagnostics now detect a Wi-Fi sign-in page (school, hotel or café networks) and a wrong system clock, both of which make every site fail.
- Diagnostics run while Cryptexa is off now suggest connecting and running them again.
- Clearer DNS hints for school and workplace networks, and a README section on them.

## 1.0.7

- After a few successful connections, Cryptexa asks once whether you would like to star the project on GitHub. "Maybe later" asks again in a week, and "Don't show again" turns it off for good.

## 1.0.6

- Diagnostics now detect sites that are blocked by IP address and say clearly that Cryptexa cannot bypass this; Settings > Advanced > Help and the README list what Cryptexa can and cannot bypass.
- On macOS and Linux the local proxy tries all addresses of a site in parallel and, when a Cloudflare site's addresses are blocked, connects through another Cloudflare address.
- The "no setting worked" message now mentions IP blocking.

## 1.0.5

- Added a custom setting under Settings > Advanced, tried before the built-in settings: GoodbyeDPI flags on Windows, proxy options on macOS and Linux.
- Added Test all settings to Debug: it tries every setting, shows which ones work and how fast, and moves the fastest to the front.
- Added excluded sites on macOS and Linux: they always use your normal connection.
- The local proxy on macOS and Linux now also accepts SOCKS5 on the same port.
- Diagnostics on Windows now warn when Chrome, Edge, Brave, Opera, Yandex Browser or Firefox uses its own Secure DNS, which skips Cryptexa and can cause "Your connection is not private" errors.
- Added a troubleshooting entry and website FAQ for certificate errors caused by browser Secure DNS.

## 1.0.4

- Added region presets for Iran, Pakistan, Egypt and Vietnam alongside Turkey and Russia, with region-aware profile ordering on Windows, macOS and Linux.
- Added Windows GoodbyeDPI profiles using `--fake-from-hex`, `--fake-gen`, `--fake-resend` and `--frag-by-sni` for stricter DPI networks.
- Added multi-record TLS splitting (`tlsrec=a,b`) and multi-segment chunking (`chunk=N`) around the SNI in the macOS/Linux Rust proxy.
- Added an optional custom DoH server URL on macOS/Linux, IPv6 (`AAAA`) DoH fallback, and selectable Windows DNS resolvers (Yandex, Cloudflare, Quad9, AdGuard or System DNS) under Settings > Advanced.
- Expanded diagnostics block-page IP detection (including Iran `10.10.34.34`–`36` and DNS sinkholes) and wired diagnostics to test the selected DNS / custom DoH server.

## 1.0.3

- Updates now download while Cryptexa is still connected, show download progress, and keep the retry banner if downloading fails.
- macOS and Linux now clean up the system proxy on termination signals and panics, and README explains how to reset it after a force-kill.
- macOS and Linux DNS-over-HTTPS now uses RFC 8484 wire format with Cloudflare, Google, Quad9, and AdGuard, remembers the last working resolver, and warns in diagnostics if all DoH servers fail.
- Plain HTTP requests on macOS and Linux now go through DPI desync, and the local proxy enforces a 5-minute idle timeout and a 512-connection limit.
- Linux now highlights the manual proxy address when no supported desktop proxy setting is available.
- Fixed a connect/disconnect race condition, Russia QUIC-blocking profiles on Windows, dark-mode Connected badge contrast, Debug button wrapping in Russian/Turkish, Windows crash recovery, and per-process temp files.
- Added Russian to the Windows installer and a CI version-parity check.

## 1.0.2

- Other apps can hand a blocked site to Cryptexa with `--add-site <domain>`: the site is added to your list and Cryptexa connects, or reconnects if it was already on. kestrel uses this for its "Open in Cryptexa" button.

## 1.0.1

- Shows the ping to your first test site on the main screen while connected, updated every 5 seconds.
- The log uses the same setting numbers as the main screen.

## 1.0.0

- New Debug section in Settings. Debug mode shows a live log on the main screen.
- Run diagnostics checks your network, DNS, every test site and the engine, and explains each problem in plain words: DNS blocking, connection resets, timeouts, certificate errors, a VPN or another proxy in the way, Kaspersky, or another DPI tool.
- The DNS check compares your provider's DNS with secure DNS and flags fake or blocked answers.
- The site check measures DNS, TCP and HTTPS step by step, directly and through Cryptexa, so you can tell a DPI block from a site that is down.
- Copy the diagnostics report or save it as a file. Your local address is masked.
- The log now records every setting tried, how long it took and why a test site failed.

## 0.1.19

- Updates show up without restarting Cryptexa: it checks every 30 minutes and every time you open the window.
- New After VPN setting: when a VPN or a network change breaks the connection, Cryptexa reconnects on its own once the VPN is turned off or the network changes again. On by default.

## 0.1.18

- Linux support with .deb and AppImage packages.
- On Linux, Cryptexa sets the GNOME and KDE system proxy and shows the proxy address for other apps.

## 0.1.17

- Notifications when Cryptexa connects, disconnects or cannot connect.
- Turn notifications on or off under Settings > Notifications.

## 0.1.16

- Shows how long you have been connected.
- Notifies you when the connection stops working and when Cryptexa reconnects.

## 0.1.15

- Release notes now appear in the update banner.

## 0.1.14

- Choose between system, light and dark theme in Settings.

## 0.1.13

- Reconnects right after the computer wakes from sleep or the network changes.
- Connection checks are skipped while offline, so a lost Wi-Fi no longer triggers a needless search.
- New Help section under Settings > Advanced: copy diagnostics and report a problem.
- Cryptexa now keeps a log file to make bug reports easier to investigate.
- Release notes are shown in the update banner.
- Dark theme that follows the system setting.
- Screen reader improvements.

## 0.1.12

- Ice blue power button when disconnected.

## 0.1.11

- White theme and accordion settings with descriptions.

## 0.1.10

- Only test sites mode.

## 0.1.9

- Stops the WinDivert driver before installing and updating.
