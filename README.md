# Mobile Studio

**A mobile-first Roblox experience editor for Android.**

Mobile Studio is a touch-focused Android build for creating, editing, testing, and managing Roblox places and models directly on a phone or tablet.

> Project status: Active development. Mobile controls, viewport interaction, touch-friendly tools, and the Android experience are being improved before the first public release.

## Features

- Android ARM64 APK build workflow
- Roblox place and model editing (.rbxl, .rbxlx, .rbxm, .rbxmx)
- Touch-friendly Move, Rotate, and Scale tools
- Two-finger camera pan and pinch-to-zoom
- Explorer, Properties, Output, Toolbox, and script editing
- Local Play testing with Luau, physics, characters, and GUIs
- Roblox account and cloud experience workflows

## Download

Public releases will be published on the [Mobile Studio Releases](https://github.com/Johnperez12345/Rustudio-AI-Edition/releases) page when the Android build and installation/update signing are ready.

Until then, follow the [Android APK build workflow](https://github.com/Johnperez12345/Rustudio-AI-Edition/actions/workflows/rustudio-android-apk.yml). Successful workflow builds are test artifacts, not stable public releases.

## Android release signing

The Android APK workflow supports a persistent release keystore configured through GitHub Actions repository secrets. Keep the keystore and its passwords backed up securely; future APK updates must use the same signing identity. Never commit signing keys or passwords to the repository.

## Build from source

The Android project is in rustudio-android/. The workspace is rustudio-android/Cargo.toml and the Android app crate is rustudio-android/crates/rustudio-android.

Run the **Mobile Studio Android APK** workflow from the repository Actions tab, or push a change to Android source to trigger a build.

## Upstream source and license

Mobile Studio is an independently maintained community build based on the open-source [Rustudio Android project](https://github.com/GoyDevv/Rustudio-Android). The underlying source declares GPL-3.0-or-later. See rustudio-android/LICENSE and retain applicable notices when redistributing modified builds.

This project is not affiliated with or endorsed by Roblox Corporation.

## Credits

**Project owner and maintainer:** [Official_Yukz](https://github.com/Johnperez12345)

**TikTok:** [@johngalias3](https://www.tiktok.com/@johngalias3)

## Contributing

Bug reports and improvements are welcome. Please include your Android device model, Android version, reproduction steps, and screenshots or a screen recording when useful.
