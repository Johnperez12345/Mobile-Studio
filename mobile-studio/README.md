# Mobile Studio for Android

<p align="center">
  <img src="assets/icons/mobile-studio.png" width="128" alt="Mobile Studio app icon">
</p>

<p align="center"><strong>A touch-focused Roblox creation and editing environment for Android.</strong></p>

Mobile Studio is the Android community build of the open-source Rustudio Android codebase. It is being customized around phone and tablet workflows, with larger touch targets, mobile camera gestures, and an editor layout designed for touch input.

## Features

- **3D Editor:** Move, Rotate, and Scale tools, viewport navigation, selection, undo/redo, and project editing.
- **Touch Controls:** Touch-look camera, virtual joystick, pinch zoom, two-finger pan, and touch-friendly gizmos.
- **Explorer and Properties:** Inspect the object tree and edit selected object properties.
- **Scripts:** Edit Luau scripts with the built-in script editor.
- **Toolbox:** Browse and insert supported assets and plugins.
- **Play Testing:** Run places locally with Luau, physics, characters, and GUI support.
- **Files:** Open and save Roblox places and models, plus supported project folders.
- **Roblox Cloud:** Sign in to access supported cloud places, assets, and collaboration features.

## Android build

The Android application crate is crates/rustudio-android. The project uses Rust and xbuild to package the native Android application.

```bash
rustup target add aarch64-linux-android
cargo install xbuild
CARGO_PROFILE_RELEASE_LTO=thin x build -p rustudio-android --platform android --arch arm64 --format apk --release
```

The repository's **Mobile Studio Android APK** GitHub Actions workflow builds the ARM64 APK and verifies its installable package.

## Project identity and upstream attribution

The Android application is branded **Mobile Studio**. The underlying source is based on [Rustudio Android](https://github.com/GoyDevv/Rustudio-Android), and its applicable source notices and GPL-3.0-or-later license are retained. Internal crate names and Android package identifiers remain unchanged to preserve build compatibility and existing app installation/update identity.

Mobile Studio is not affiliated with or endorsed by Roblox Corporation.

## Maintainer

**Official_Yukz** — [GitHub](https://github.com/Johnperez12345) · [TikTok](https://www.tiktok.com/@johngalias3)
