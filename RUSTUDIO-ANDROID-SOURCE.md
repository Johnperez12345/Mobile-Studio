# Rustudio Android source

The complete upstream Rustudio Android source is maintained under
`rustudio-android/` so the existing NOVA dashboard and the Vercel
relay at `mcp-relay/` remain separate and intact.

- Upstream: https://github.com/GoyDevv/Rustudio-Android
- Upstream license: GPL-3.0-or-later (see `rustudio-android/LICENSE`)
- Android workspace: `rustudio-android/Cargo.toml`
- Android app crate: `rustudio-android/crates/rustudio-android`

Run **Sync Rustudio Android upstream** from the GitHub Actions tab to import
the complete source. Review the upstream diff and build before publishing an
APK. The Vercel project must keep its root directory set to `mcp-relay`.
