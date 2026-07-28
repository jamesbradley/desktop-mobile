# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).


## [@wdio/dioxus-bridge@1.0.0-next.4] - 2026-07-28

[Full Changelog](https://github.com/webdriverio/desktop-mobile/compare/wdio-dioxus-bridge@v1.0.0-next.3...wdio-dioxus-bridge@v1.0.0-next.4)

### Changed
- **deps**: update package versions across multiple packages (PR [#516](https://github.com/webdriverio/desktop-mobile/pull/516) · closes [#517](https://github.com/webdriverio/desktop-mobile/issues/517))
- **deps**: bump the cargo-dependencies group across 3 directories with 2 updates (PR [#515](https://github.com/webdriverio/desktop-mobile/pull/515))
- **deps**: bump the production-dependencies group across 1 directory with 10 updates (PR [#500](https://github.com/webdriverio/desktop-mobile/pull/500))
- **deps**: bump the cargo-dependencies group across 5 directories with 8 updates (PR [#483](https://github.com/webdriverio/desktop-mobile/pull/483))

## [@wdio/dioxus-service@1.0.0-next.4] - 2026-07-28

[Full Changelog](https://github.com/webdriverio/desktop-mobile/compare/wdio-dioxus-service@v1.0.0-next.3...wdio-dioxus-service@v1.0.0-next.4)

### Added
- **browser-mode**: wire devServer auto-start into the four launchers ([#417](https://github.com/webdriverio/desktop-mobile/issues/417)) (PR [#505](https://github.com/webdriverio/desktop-mobile/pull/505))
- **dioxus**: implement W3C Actions API in the embedded driver (PR [#488](https://github.com/webdriverio/desktop-mobile/pull/488) · closes [#427](https://github.com/webdriverio/desktop-mobile/issues/427), [#472](https://github.com/webdriverio/desktop-mobile/issues/472), [#416](https://github.com/webdriverio/desktop-mobile/issues/416))

### Changed
- **deps**: update package versions across multiple packages (PR [#516](https://github.com/webdriverio/desktop-mobile/pull/516) · closes [#517](https://github.com/webdriverio/desktop-mobile/issues/517))
- **dioxus**: browser-mode test parity (integration + E2E + fixture) (PR [#489](https://github.com/webdriverio/desktop-mobile/pull/489) · closes [#472](https://github.com/webdriverio/desktop-mobile/issues/472))
- wire browser-mode E2E + package tests into CI (PR [#419](https://github.com/webdriverio/desktop-mobile/pull/419) · closes [#420](https://github.com/webdriverio/desktop-mobile/issues/420))

### Fixed
- **browser-mode**: clear errors for non-chrome browserName and unreachable dev server (PR [#490](https://github.com/webdriverio/desktop-mobile/pull/490) · closes [#416](https://github.com/webdriverio/desktop-mobile/issues/416))

## [wdio-dioxus-driver@1.0.0-next.4] - 2026-07-28

### Changed
- **deps**: bump the cargo-dependencies group across 3 directories with 2 updates (\#515)
- **deps**: bump the cargo-dependencies group across 5 directories with 8 updates (\#483)

## [wdio-dioxus-embedded-driver@1.0.0-next.4] - 2026-07-28

### Added
- **dioxus**: implement W3C Actions API in the embedded driver (\#488, \#427, \#472, \#416)

### Changed
- **deps**: bump the cargo-dependencies group across 3 directories with 2 updates (\#515)
- **deps**: bump the cargo-dependencies group across 5 directories with 8 updates (\#483)

### Fixed
- **actions**: tick duration = max(pause) across sources, not sum (\#497, \#496)
- **dioxus**: synthesize auxclick + position-guard contextmenu in Actions (\#495, \#494)

## [@wdio/tauri-plugin@1.3.0] - 2026-07-28

[Full Changelog](https://github.com/webdriverio/desktop-mobile/compare/wdio-tauri-plugin@v1.2.0...wdio-tauri-plugin@v1.3.0)

### Changed
- **deps**: update package versions across multiple packages (PR [#516](https://github.com/webdriverio/desktop-mobile/pull/516) · closes [#517](https://github.com/webdriverio/desktop-mobile/issues/517))
- **deps**: bump the cargo-dependencies group across 3 directories with 2 updates (PR [#515](https://github.com/webdriverio/desktop-mobile/pull/515))
- **deps**: bump the production-dependencies group across 1 directory with 10 updates (PR [#500](https://github.com/webdriverio/desktop-mobile/pull/500))

## [@wdio/tauri-service@1.3.0] - 2026-07-28

[Full Changelog](https://github.com/webdriverio/desktop-mobile/compare/wdio-tauri-service@v1.2.0...wdio-tauri-service@v1.3.0)

### Added
- **browser-mode**: wire devServer auto-start into the four launchers ([#417](https://github.com/webdriverio/desktop-mobile/issues/417)) (PR [#505](https://github.com/webdriverio/desktop-mobile/pull/505))

### Changed
- **deps**: update package versions across multiple packages (PR [#516](https://github.com/webdriverio/desktop-mobile/pull/516) · closes [#517](https://github.com/webdriverio/desktop-mobile/issues/517))
- **deps**: bump the production-dependencies group across 1 directory with 10 updates (PR [#500](https://github.com/webdriverio/desktop-mobile/pull/500))

### Fixed
- **tauri**: diagnose + harden macOS 26.4 embedded standalone regression ([#540](https://github.com/webdriverio/desktop-mobile/issues/540)) (PR [#546](https://github.com/webdriverio/desktop-mobile/pull/546))
- **browser-mode**: clear errors for non-chrome browserName and unreachable dev server (PR [#490](https://github.com/webdriverio/desktop-mobile/pull/490) · closes [#416](https://github.com/webdriverio/desktop-mobile/issues/416))

## [tauri-plugin-wdio-webdriver@1.3.0] - 2026-07-28

### Added
- **tauri**: process Actions tick-by-tick across sources (\#491) (\#492)

### Changed
- **deps**: bump the cargo-dependencies group across 3 directories with 2 updates (\#515)

### Fixed
- **tauri**: correct malformed fixture CSP (root cause) + harden macOS DirectEval against WebKit code-4 (\#540) (\#552)
- **tauri**: drive macOS DirectEval fire-and-forget to survive WebKit 26.4 (\#549)
- **tauri**: diagnose + harden macOS 26.4 embedded standalone regression (\#540) (\#546)
- **actions**: tick duration = max(pause) across sources, not sum (\#497, \#496)

## wdio_flutter@0.2.0 - 2026-07-28

_First release of wdio_flutter._

### Changed
- Update version to 0.2.0

## [@wdio/electrobun-service@0.2.0] - 2026-07-28

[Full Changelog](https://github.com/webdriverio/desktop-mobile/compare/wdio-electrobun-service@v0.1.0...wdio-electrobun-service@v0.2.0)

### Added
- **browser-mode**: wire devServer auto-start into the four launchers ([#417](https://github.com/webdriverio/desktop-mobile/issues/417)) (PR [#505](https://github.com/webdriverio/desktop-mobile/pull/505))

### Changed
- **deps**: update package versions across multiple packages (PR [#516](https://github.com/webdriverio/desktop-mobile/pull/516) · closes [#517](https://github.com/webdriverio/desktop-mobile/issues/517))

## [@wdio/electron-service@10.2.0] - 2026-07-28

[Full Changelog](https://github.com/webdriverio/desktop-mobile/compare/wdio-electron-service@v10.1.0...wdio-electron-service@v10.2.0)

### Added
- **browser-mode**: wire devServer auto-start into the four launchers ([#417](https://github.com/webdriverio/desktop-mobile/issues/417)) (PR [#505](https://github.com/webdriverio/desktop-mobile/pull/505))
- **electron-service**: migrate to shared \@wdio/native-cdp-bridge; retire \@wdio/electron-cdp-bridge (PR [#481](https://github.com/webdriverio/desktop-mobile/pull/481))

### Changed
- **deps**: update package versions across multiple packages (PR [#516](https://github.com/webdriverio/desktop-mobile/pull/516) · closes [#517](https://github.com/webdriverio/desktop-mobile/issues/517))
- **deps**: bump the production-dependencies group across 1 directory with 10 updates (PR [#500](https://github.com/webdriverio/desktop-mobile/pull/500))

### Fixed
- **browser-mode**: clear errors for non-chrome browserName and unreachable dev server (PR [#490](https://github.com/webdriverio/desktop-mobile/pull/490) · closes [#416](https://github.com/webdriverio/desktop-mobile/issues/416))
- **electron-service**: MockUpdateScheduler unhandled rejection on failed queued batch (PR [#475](https://github.com/webdriverio/desktop-mobile/pull/475) · closes [#467](https://github.com/webdriverio/desktop-mobile/issues/467))

## [@wdio/native-cdp-bridge@1.1.0] - 2026-07-28

[Full Changelog](https://github.com/webdriverio/desktop-mobile/compare/wdio-native-cdp-bridge@v1.0.0...wdio-native-cdp-bridge@v1.1.0)

### Added
- **browser-mode**: wire devServer auto-start into the four launchers ([#417](https://github.com/webdriverio/desktop-mobile/issues/417)) (PR [#505](https://github.com/webdriverio/desktop-mobile/pull/505))

### Changed
- **deps**: update package versions across multiple packages (PR [#516](https://github.com/webdriverio/desktop-mobile/pull/516) · closes [#517](https://github.com/webdriverio/desktop-mobile/issues/517))

## [@wdio/native-core@1.1.0] - 2026-07-28

[Full Changelog](https://github.com/webdriverio/desktop-mobile/compare/wdio-native-core@v1.0.0...wdio-native-core@v1.1.0)

### Added
- **browser-mode**: wire devServer auto-start into the four launchers ([#417](https://github.com/webdriverio/desktop-mobile/issues/417)) (PR [#505](https://github.com/webdriverio/desktop-mobile/pull/505))
- **native-core**: DevServerProcess + startManagedDevServer for browser mode ([#417](https://github.com/webdriverio/desktop-mobile/issues/417)) (PR [#503](https://github.com/webdriverio/desktop-mobile/pull/503))

### Changed
- **deps**: update package versions across multiple packages (PR [#516](https://github.com/webdriverio/desktop-mobile/pull/516) · closes [#517](https://github.com/webdriverio/desktop-mobile/issues/517))

### Fixed
- **browser-mode**: clear errors for non-chrome browserName and unreachable dev server (PR [#490](https://github.com/webdriverio/desktop-mobile/pull/490) · closes [#416](https://github.com/webdriverio/desktop-mobile/issues/416))

## [@wdio/native-spy@1.2.0] - 2026-07-28

[Full Changelog](https://github.com/webdriverio/desktop-mobile/compare/wdio-native-spy@v1.1.0...wdio-native-spy@v1.2.0)

### Added
- **browser-mode**: wire devServer auto-start into the four launchers ([#417](https://github.com/webdriverio/desktop-mobile/issues/417)) (PR [#505](https://github.com/webdriverio/desktop-mobile/pull/505))

### Changed
- **deps**: update package versions across multiple packages (PR [#516](https://github.com/webdriverio/desktop-mobile/pull/516) · closes [#517](https://github.com/webdriverio/desktop-mobile/issues/517))
- run repo scripts on bare node instead of tsx (PR [#347](https://github.com/webdriverio/desktop-mobile/pull/347) · closes [#345](https://github.com/webdriverio/desktop-mobile/issues/345))

## [@wdio/native-types@2.5.0] - 2026-07-28

[Full Changelog](https://github.com/webdriverio/desktop-mobile/compare/wdio-native-types@v2.4.0...wdio-native-types@v2.5.0)

### Added
- **browser-mode**: wire devServer auto-start into the four launchers ([#417](https://github.com/webdriverio/desktop-mobile/issues/417)) (PR [#505](https://github.com/webdriverio/desktop-mobile/pull/505))
- **native-core**: DevServerProcess + startManagedDevServer for browser mode ([#417](https://github.com/webdriverio/desktop-mobile/issues/417)) (PR [#503](https://github.com/webdriverio/desktop-mobile/pull/503))

### Changed
- **deps**: update package versions across multiple packages (PR [#516](https://github.com/webdriverio/desktop-mobile/pull/516) · closes [#517](https://github.com/webdriverio/desktop-mobile/issues/517))

## [@wdio/native-utils@2.6.0] - 2026-07-28

[Full Changelog](https://github.com/webdriverio/desktop-mobile/compare/wdio-native-utils@v2.5.0...wdio-native-utils@v2.6.0)

### Added
- **browser-mode**: wire devServer auto-start into the four launchers ([#417](https://github.com/webdriverio/desktop-mobile/issues/417)) (PR [#505](https://github.com/webdriverio/desktop-mobile/pull/505))

### Changed
- **deps**: update package versions across multiple packages (PR [#516](https://github.com/webdriverio/desktop-mobile/pull/516) · closes [#517](https://github.com/webdriverio/desktop-mobile/issues/517))
- **deps**: bump the production-dependencies group across 1 directory with 10 updates (PR [#500](https://github.com/webdriverio/desktop-mobile/pull/500))

### Fixed
- **native-utils**: don't false-flag Windows binaries as non-executable (PR [#514](https://github.com/webdriverio/desktop-mobile/pull/514) · closes [#513](https://github.com/webdriverio/desktop-mobile/issues/513))
