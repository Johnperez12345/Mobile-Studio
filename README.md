# Rustudio AI Edition

An Android-focused community edition/fork of [Rustudio Android](https://github.com/GoyDevv/Rustudio-Android), maintained in this repository.

> **Project status:** Active development. Android touch controls and viewport interaction are being improved. Builds are automated with GitHub Actions; please check the latest workflow result before installing a build.

## Highlights

- Android ARM64 APK build workflow
- Touch-friendly 3D transform gizmo hit areas
- Improved touch-drag threshold to reduce accidental camera movement
- Stabilized two-finger editor camera pan and pinch zoom
- More visible Move, Rotate, and Scale gizmo strokes on Android

## Download

1. Open the [Releases](https://github.com/Johnperez12345/Rustudio-AI-Edition/releases) page.
2. Download the latest APK asset attached to the newest release.
3. On Android, allow installation from the source you used to download the APK if prompted.
4. Install and launch the app.

**Important:** A successful GitHub Actions build is not the same as a published release. If no release is available yet, check [Actions](https://github.com/Johnperez12345/Rustudio-AI-Edition/actions/workflows/rustudio-android-apk.yml) for the latest successful APK build and its artifact. Actions artifacts may require a GitHub sign-in and are temporary; Releases are the preferred way to distribute APKs publicly.

## Build from source

The Android project is located in `rustudio-android/`.

- Workspace: `rustudio-android/Cargo.toml`
- Android app crate: `rustudio-android/crates/rustudio-android`
- Upstream project: [GoyDevv/Rustudio-Android](https://github.com/GoyDevv/Rustudio-Android)

To build an APK, open the repository's **Actions** tab and run the **Rustudio Android APK** workflow, or push a change that triggers that workflow. Review the workflow file and upstream build instructions for required dependencies and exact build steps.

## Source and license

The Android source is based on the upstream Rustudio Android project. The upstream source declares **GPL-3.0-or-later**; see the included `rustudio-android/LICENSE` and preserve applicable license notices when redistributing modified builds.

This repository's changes should be reviewed together with the upstream source and license before redistribution. If you distribute binaries, make the corresponding source code and required GPL materials available under the license terms.

## Credits

**Project owner and maintainer:** [Official_Yukz](https://github.com/Johnperez12345)

**TikTok:** [@johngalias3](https://www.tiktok.com/@johngalias3)

Thanks for checking out Rustudio AI Edition and supporting the project!

## Contributing

Bug reports and improvements are welcome. Please include:
- Android device model and Android version
- Steps to reproduce the issue
- Screenshots or a short screen recording when useful
- Relevant GitHub Actions run link for build failures

## Disclaimer

This is an independent community fork and is not presented as an official release by the upstream project. Use builds at your own discretion.
