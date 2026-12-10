# Mobile Studio — Android UX Redesign Blueprint

## Product direction

Mobile Studio is an Android-first Roblox creation environment with its own visual identity and interaction model. The goal is not to reproduce the desktop Rustudio layout at a smaller scale. The desktop editor engine and compatible workflows may remain where useful, but the Android presentation should be designed around a phone held in one hand.

## License and provenance

- The Android source currently declares GPL-3.0-or-later in `rustudio-android/Cargo.toml` and retains an upstream license notice in `rustudio-android/LICENSE`.
- The Android README identifies the project as a community build based on Rustudio Android.
- Preserve applicable copyright notices, license texts, source availability, and attribution obligations when distributing modified builds.
- Do not represent the fork as wholly independent code. New Mobile Studio UI, icons, illustrations, and documentation should be original and clearly distinguish the product from upstream branding.
- Review bundled fonts, icons, plugins, SDKs, and other third-party assets separately before release. This document is an engineering plan, not legal advice or a certification of compliance.

## Proposed Android information architecture

### 1. Home workspace

A distinct Mobile Studio home screen with:
- A compact branded header and profile/status area.
- Primary actions: New Project, Open File, Open Roblox, and Recent Projects.
- Recent projects presented as readable cards with clear last-opened information.
- A persistent, thumb-reachable bottom navigation for Home, Projects, Create, Assets, and Settings.
- Empty, loading, offline, and signed-out states designed intentionally.

### 2. Project editor

Replace the desktop-style ribbon-first experience on narrow Android screens with:
- A clean top app bar for project name, save state, undo, and overflow actions.
- A large viewport as the main canvas.
- A bottom tool dock for Select, Move, Rotate, Scale, Play, and contextual tools.
- A collapsible project drawer for Explorer, Properties, Output, and Assets; only one utility panel should occupy the narrow-screen workspace at a time.
- A one-tap return to the viewport and visible unsaved-change state.

### 3. Script workspace

- A dedicated full-screen script editor route rather than squeezing the desktop ribbon around the keyboard.
- A keyboard-aware editor layout with a compact action strip above the keyboard.
- Clear file tabs, save status, search, and error navigation.
- Keep existing editing capabilities and text input behavior intact.

### 4. Navigation and responsive behavior

- Phone portrait: single-column navigation, bottom tool dock, slide-up or slide-in utility panels.
- Phone landscape and tablets: optional side rail and resizable split panels.
- Respect system bars, display cutouts, keyboard insets, and orientation changes.
- Provide accessible touch targets, readable type scaling, and high-contrast focus/selection states.

### 5. Visual system

Create an original Mobile Studio design system:
- Original color tokens, typography scale, spacing, elevation, corner radii, and component states.
- Original app icon and in-app iconography; do not reuse upstream logos or distinctive artwork.
- Consistent dark and light themes.
- Avoid mimicking Rustudio's distinctive desktop ribbon and panel composition on phones.

## Implementation strategy

1. Audit current Android entry points, Start Page, editor frame composition, panel routing, theme tokens, assets, and license notices.
2. Introduce Android-only navigation and shell components behind platform checks; keep desktop UI behavior unchanged.
3. Rework the Start Page into the Mobile Studio Home workspace while reusing existing project, cloud, and file-opening actions.
4. Add the phone editor shell and route existing editor tools/panels through it without deleting working functionality.
5. Rework script editing for keyboard-aware full-screen use.
6. Add screenshot-based UI checks for phone portrait, phone landscape, and tablet sizes; run formatting, tests, and signed Android build.
7. Publish only after the APK is installed and smoke-tested on a real Android device.

## Non-goals

- Do not remove working Roblox cloud, file, plugin, script, viewport, or play-test functionality as a shortcut.
- Do not change package identity or signing configuration during the UI redesign unless a separate migration is explicitly planned.
- Do not claim copyright risk is eliminated merely because the app name, colors, or layout changed.
