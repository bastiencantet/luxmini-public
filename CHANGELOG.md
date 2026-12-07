# Changelog

All notable changes to LuxMini are documented here. The format is based on
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project
adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.5.5] - 2026-12-07

- Offer to turn off the light and hide the menu bar icon after first setup,
  alongside the option to launch at login.
- Reapply the light setting on system wake even when idle brightness is disabled.
- Wake the auto-dim scheduler on demand and at minute boundaries.
- Record first-run milestones and technical failures for installations that
  opted in to detailed diagnostics.

## [0.5.4] - 2026-11-24

### Added

- Choose system sleep or display sleep as the idle-brightness trigger with native
  radio buttons. Existing installations retain system sleep; the beta override
  stays off by default.
- Offer launch at login after setup, selected for new installations and optional
  for existing installations. Remember the decision and respect later changes.

### Fixed

- Update the URL parser to 2.5.9 to address RUSTSEC-2026-0592.
- Activate the app when reopening Settings so the existing window receives
  keyboard focus and opens in the active workspace.
- Keep the idle override active across overlapping display and system sleep,
  then restore the current automation or previous manual brightness and effect.

### Tests

- Cover both light outputs, wake-event ordering, repeated notifications, rejected
  writes, and preference changes. Exercise the real AppKit controls and observers
  with isolated preferences and an in-memory light driver.

## [0.5.1] - 2026-11-18

### Fixed

- Keep candidate-profile LED tests fading until the user answers, using the same
  continuous confirmation as normal setup. Restore the previous bytes afterward
  and keep helper/write failures separate from negative visual answers.

### Added

- Include the app build version in anonymous candidate-profile validation reports.

## [0.5.0] - 2026-11-09

### Tests

- Cover all 256 brightness values across four device ranges, malformed mappings,
  rejected writes and rollbacks, exact Apple-state restoration and worker
  disconnect/shutdown ordering without accessing physical logo hardware.

### Changed

- Label rear-logo support as beta in the menu and Settings, with physical
  validation still pending. Document the shared-light product roadmap.

- Unify front-LED and rear-logo behavior behind `LightOutput` and a shared light
  controller. SMC transport recovery and CoreBrightness restoration live in
  drivers, while device wording/artwork lives in the presentation layer.
- Add `/light` as a device-neutral API path, retaining `/led` and `helper_ready`
  compatibility, with device metadata and a common `ready` field.
- Extend the memory-backed simulator to front LEDs with `--simulate-led`;
  both previews use the same controls, effects and controller contract tests.

### Added

- A standalone rear-logo simulator (`--simulate-logo`) with a native animated
  preview, brightness controls and real LuxMini effects. It uses memory only
  and bypasses hardware, preferences and network startup.

- Experimental rear-logo backend for MacBook Pro models with an actual
  `bklb-backlight` device. Reuses the LED controls, presets, effects, schedule,
  and local API without an SMC helper or administrator prompt. Captures and
  restores the original CoreBrightness mapping and mode on normal exit.
  Physical validation on compatible hardware is still pending.

- Fresh opt-in consent for pseudonymous installation, app-version, version-change
  and daily-active-installation statistics, with remembered refusal and erasure
  on withdrawal. Existing aggregate consent is not reused for linked data.

### Privacy

- Stop collecting support-reminder responses. Keep LED values, schedules,
  serial numbers, accounts and local API requests out of product statistics.


## [0.4.2] - 2026-11-08

### Fixed

- Remove the opaque white background from the app icon and preserve real alpha
  transparency across every icon size, with consistent macOS icon padding.
- Update TLS dependencies to address published security advisories.

### Tests

- Expand native Save hit-target checks and document isolated pointer-click,
  persistence, and invalid-input verification in English and French.

## [0.4.1] - 2026-09-23

### Added

- A native first-run setup that verifies the production profile, installs and
  handshakes with the privileged helper, and asks for a visual confirmation of
  a real LED fade before completing setup.
- Device-specific setup artwork for the current Mac mini, earlier Apple silicon
  Mac mini, and Mac Studio, with the pictured LED following the physical fade.
- A private field-test build with checks for the production profile, helper
  access, visual profile discovery, settings hit targets, and one forced helper
  restart.
- A bounded LED-access detector for pending and manually retested Macs. It tries
  at most three server-allowlisted LED profiles with numbered pulse patterns,
  restores the exact previous LED bytes after every attempt, and activates only
  a profile the user confirms visually.
- An Advanced settings section with a manual Detect LED Access action, including
  support for retesting an already known Mac when normal controls do not affect
  its front LED.

### Changed

- Redesigned Settings with native macOS controls, a conventional sidebar, and
  clearer General, Automation, Effects, Advanced, and About sections.
- Setup keeps the real LED and the matching device artwork fading until the user
  confirms the result, instead of requiring a timed retry.
- The helper protocol now verifies both the current protocol version and root
  privileges before LED controls become available.

### Fixed

- A crashed helper is detected and restarted once without another administrator
  prompt. Repeated or non-transport failures remain visible instead of creating
  a restart loop.
- Cancelling the administrator prompt no longer leaves setup in an ambiguous
  state; LuxMini explains the failure and offers a safe retry.
- Settings actions, including Save, now receive pointer clicks across their full
  visible bounds on current macOS releases.
- LED write failures no longer update the UI as if the requested hardware state
  had succeeded, and active effects stop after a failed write.

## [0.4.0] - 2026-08-30

### Added

- Optional anonymous product diagnostics, disabled by default, for aggregate
  first-launch, profile-resolution, helper-install, LED-activation, retention,
  and support-prompt outcomes. No installation identifier is created or sent.
- Device-profile caches are now bound to the exact Mac hardware model. Legacy
  unbound caches are ignored and fetched again to prevent cross-Mac reuse.
- A privacy-preserving support prompt that appears only after seven days and
  twenty meaningful menu sessions, offers a permanent opt-out, and can remind
  at most once more after ninety days. A permanent Support LuxMini action is
  also available from the menu and Settings.

### Changed

- Release builds now use Apple Developer ID, hardened runtime, trusted
  timestamps, and Apple notarization so they pass Gatekeeper without an
  `Open Anyway` workaround.

## [0.3.3] - 2026-08-27

### Added

- Recognition and isolated candidate profiles for the 2026 Mac Studio
  identifiers (`Mac17,14` M5 Max and `Mac17,15` M5 Ultra). They use the same
  explicit LED fade confirmation as other pending hardware and remain disabled
  globally until physical validation.

## [0.3.2] - 2026-08-26

### Added

- Safe hardware-validation onboarding for pending Mac models. LuxMini explains
  the test, fades the front LED, restores full brightness, and asks the user to
  confirm what they saw.
- Recognition and isolated candidate profiles for the 2026 Mac mini identifiers
  (`Mac18,5` M6 and `Mac17,16` M5 Pro). A successful visual test enables the
  exact profile locally and sends only the model and Yes/No outcome; it never
  promotes support globally without owner review.

## [0.3.1] - 2026-08-20

### Added
- **Automatic device-profile delivery**: LuxMini fetches only the profile matching
  the current Mac from the profiles API, validates it, and caches it locally.
- **Local control API** *(opt-in, localhost-only)*: a tiny dependency-free HTTP
  server so local tools — Home Assistant, Apple Shortcuts, AppleScript, shell
  scripts — can read and drive the LED with no cloud or account. `GET /led`,
  `POST /led` (`on` / `brightness` / `effect`), `GET /healthz`. Off by default;
  enable via the `api.enabled` preference, with an optional bearer token
  (`api.token`). Binds `127.0.0.1` only.

### Fixed
- Disabling the local API now releases the listener immediately instead of
  requiring an app restart. Requests have bounded I/O, header and body handling,
  and the CLI now reports non-success HTTP responses as errors.

## [0.3.0]

### Added
- **Auto-dim**: automatically turn the front LED off or dim it at sunset or at a
  time you set — location-based, set-and-forget.
- **Settings window** with **French / English** localization, an option to hide
  the menu-bar icon, and auto-dim location controls.
- **Mac Studio support** (M1 through M4) alongside the Mac mini.
- **Runtime device profiles**: the per-model SMC addressing is loaded at runtime,
  so a new Mac model can be supported by shipping a profile rather than a new
  build.
- `led-helper`: `READ` / `LIST` commands and verification of the SMC result byte.
- Project hygiene for going public: GitHub Actions CI (fmt, clippy `-D warnings`,
  test, release build, MSRV 1.82 job, `cargo-deny`), `rust-toolchain.toml`,
  `deny.toml`, Dependabot, `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, and crate
  metadata (`license`, `repository`, `rust-version`).

### Changed
- Released the source under the **Functional Source License** (`FSL-1.1-Apache-2.0`):
  source-available to read, build, modify, and use for any non-competing purpose;
  each release converts to Apache 2.0 two years after it ships.
- Effects (blink / pulse / SOS / strobe) moved into their own **“Fun stuff”**
  submenu to keep the main menu focused.
- Hardened the codebase for the public release: enforced panic-freedom via
  clippy (`unwrap_used`, `expect_used`, `panic`, `unreachable`, `indexing_slicing`
  denied), rewrote the last raw indexing/slicing sites in `led-helper` as bounded
  iterator forms, and externalized the per-model SMC key out of the source.

## [0.2.2]

### Added
- Menu-bar app to turn **off**, **dim** (brightness slider), or run effects on
  the Mac's front LED, via a minimal setuid-root IOKit helper.
- Effects submenu (blink / pulse / SOS / strobe), launch-at-login, and Sparkle
  auto-updates.

[Unreleased]: https://github.com/bastiencantet/mac-led-tray/compare/v0.4.2...HEAD
[0.4.2]: https://github.com/bastiencantet/mac-led-tray/compare/v0.4.1...v0.4.2
[0.4.1]: https://github.com/bastiencantet/mac-led-tray/compare/v0.4.0...v0.4.1
[0.4.0]: https://github.com/bastiencantet/mac-led-tray/compare/v0.3.3...v0.4.0
[0.3.3]: https://github.com/bastiencantet/mac-led-tray/compare/v0.3.2...v0.3.3
[0.3.2]: https://github.com/bastiencantet/mac-led-tray/compare/v0.3.1...v0.3.2
[0.3.1]: https://github.com/bastiencantet/mac-led-tray/compare/v0.3.0...v0.3.1
[0.3.0]: https://github.com/bastiencantet/mac-led-tray/compare/v0.2.2...v0.3.0
[0.2.2]: https://github.com/bastiencantet/mac-led-tray/releases/tag/v0.2.2
