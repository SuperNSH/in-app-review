# Changelog

## [0.6.1] - 2026-12-30

- Require NSH 0.12.0.

## [0.6.0] - 2026-12-28

### Added

- Windows: the Microsoft Store rating dialog in packaged (MSIX) apps.
- `InAppReview::native()` in Rust.
- `openStoreListing` in TSX works with the default backend.
- A `fake-review-manager` Cargo feature for tests on Android.

### Fixed

- Android: the review flow works. It finds Google's classes and starts from the app's activity.
- iOS and macOS: the review request runs on the main thread, and on iOS in the active window.
- All parts of an app share one review flow and one quota.

### Changed

- Breaking: Android apps add Google's library themselves: `nsh-native-deps android add com.google.android.play:review:2.0.2`.

### Not tested

- No real store rating has been sent with this release. The store decides whether its dialog appears, and does not say if it did.

## [0.5.0] - 2026-12-27

- Require NSH 0.11.1.

## [0.4.0] - 2026-12-24

- Require NSH 0.11.0.

## [0.3.0] - 2026-12-18

- Require NSH 0.10.0.

## [0.2.0] - 2026-12-09

- Require NSH 0.9.
- CI run [48341533609](https://github.com/SuperNSH/in-app-review/actions/runs/48341533609) passed every Linux, Windows, Android and web job; with GitHub's macOS runners unavailable, the macOS and iOS jobs' commands passed locally on 2026-12-09.

## [0.1.0] - 2026-11-24

- First release on crates.io.
