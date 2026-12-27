# Decisions

## Open

None.

## Decided

1. **NSH version: 0.10.1.** The crate started on 0.4.0, the version biometrics pinned, moved to 0.5.0 with the SuperNSH set on 2026-11-11, to the 0.5.1 bug-fix release on 2026-11-17, to 0.6.0 on 2026-11-18, to 0.7.1 on 2026-11-25, to 0.8.0 on 2026-12-02, to 0.8.1 on 2026-12-05, to 0.9.0 on 2026-12-09, to 0.10.0 on 2026-12-18, and to 0.10.1 on 2026-12-18. The crate's API is checked against the released 0.11.1 crate, not against nsh's `main` branch.
2. **Library choice.** StoreKit `SKStoreReviewController` on Apple (iOS and macOS, via objc2-store-kit); Google Play In-App Review API over JNI on Android (jni + ndk-context, following the nsh-biometrics bridge); the host's `openUrl` everywhere else. Nothing else is pulled in.
3. **Platforms in scope for the first release.** iOS, Android, macOS via the Apple bridge; Windows store fallback; Linux no-store fallback; web store-listing only.
4. **Unified root layout.** The crate, `tsx/`, tests and examples live at the repository root, like the rest of the SuperNSH set. The native module and its TSX stay in one package, so the `nsh add --path` probe exercises the published shape.
5. **The Play library is the app's to add.** NSH resolves no Maven dependencies, and the Play Core terms allow redistributing the library only as part of an app, so the crate does not vendor it. `nsh-native-deps android add` does it in one command, and CI proves the result on an emulator.
6. **Where the prompts run.** `launchReviewFlow` and `RequestRateAndReviewAppAsync` run on the UI thread, over the activity or window NSH reports through `nsh-platform-android` and `nsh-platform-windows`. Every wait is bounded: 30 seconds for the services, ten minutes for an open dialog.
7. **Windows identity.** A process without package identity has no Store dialog, so it answers `false` and points to the store listing. A dialog the user closes is `Cancelled`, because Windows is the one store that says so.
8. **Reference repos.** All four cloned cleanly (no relocations needed) into `.refs/` as read-only build material: `in_app_review` from https://github.com/britannio/in_app_review, `react-native-in-app-review` from https://github.com/MinaSamir11/react-native-in-app-review, `nsh` from https://github.com/longbridge/nsh, and `biometrics` from https://github.com/SuperNSH/biometrics.
