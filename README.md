# SpaceLens 0.2.0
Local cross-platform disk analyzer. Original implementation; no DaisyDisk binaries or assets included.

## Run
Node 22, Rust stable and platform Tauri prerequisites are required for development. On macOS use Xcode Command Line Tools. Run `npm install`, then `npm run tauri dev`. Run `npm run build` for frontend checks and `npm run tauri build` for native packaging. Icons are included. GitHub Actions builds on macOS, Windows and Linux; installers are workflow artifacts. Linux requires WebKitGTK 4.1 and a desktop file chooser portal.

## Changes
Fixed undeclared paths variable by replacing chart renderer. Simplified source picker and results, five radial levels, matching colors, history, breadcrumbs, native folder picker, scan counters and cooperative cancellation. Skips Windows reparse points and selected system mount paths. Uses logical file sizes, not physical allocation. No deletion, elevation, cloud scanning, capacity indicators or hard-link deduplication yet. Large trees remain in memory; cancellation cannot interrupt a blocked filesystem operation. Native builds and runtime behavior have not been verified in this environment.

## v0.3.0
Compact drive chooser, native window resizing, disk capacity via fs2, animated folder transitions, new optical glass theme and original icon. Capacity is OS-reported available space; scanned logical sizes may differ. The scan indicator is indeterminate, not a percentage. Native builds require validation on each OS.

### 0.4.0
Compact source window, blue-first rainbow with sibling hue variation, glass gradients, angular expansion for visible descendant navigation, no indeterminate scan bar. Root chart sweep uses OS used capacity; logical folder sizes are normalized to that sweep, not physical allocation measurements. Back/up uses a rotational crossfade when no target sector exists. Native build and rendering require verification.

## v0.5.0
Scanning remains in the compact source window; the selected row shows a spinner and live counts. No percentage is claimed. Folder navigation uses staggered per-sector glitch transitions with a reduced-motion fallback. Blue/violet/slate gradients darken and become more transparent with depth. The centered draggable strip supplements the native title bar (native decorations remain platform-dependent). Native runtime and visual performance are not verified.

## v0.17.0
Retains v0.16 palette; slows ring transitions, anchors scan spinner, and invalidates pending trash countdowns on Stop or Escape. Stop only cancels before the native trash request starts. New Orbital Lens icon.

## Distribution
Run `npm install` and `npm run tauri build` on each target OS (or use the included GitHub Actions workflow). Bundles are under `src-tauri/target/release/bundle/`. Distribute macOS DMG, Windows NSIS EXE or MSI, and Linux AppImage or DEB/RPM where generated. Publish separate architecture-specific builds. Source ZIP is optional, not a standalone installer. Signing/notarization and native smoke tests are recommended before public release. See https://v2.tauri.app/start/prerequisites/ and https://v2.tauri.app/distribute/.

## v0.18.0
- Stroke-free sectors and opacity-based hover highlighting.
- Dense sectors batched by color and ring; open the parent or use its list to inspect individual tiny files. Rendering remains limited to five rings.

### Scan progress in the Dock / taskbar (0.19.1)

macOS temporarily displays the lens with a progress ring and percentage. Whole-drive percentages are estimates based on allocated bytes and OS used space, capped at 99 until the scan finishes. Folder scans and platforms without reliable allocated-byte totals use an indeterminate indicator. Windows and supported Linux desktops use Tauri's native progress API. The indicator clears on success, cancellation, or error. The macOS icon is restored to the bundled default. Native behavior requires testing on each target OS; Linux support depends on the desktop environment.
