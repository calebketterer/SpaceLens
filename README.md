# SpaceLens

SpaceLens is a lightweight, cross-platform disk space analyzer designed to make exploring and managing your storage simple, intuitive, and visually engaging.

Inspired by DaisyDisk, SpaceLens is an independently developed application built using Angular, TypeScript, Rust, and Tauri. All application code, graphics, and assets are independently implemented.

## Download

[![Download for macOS](https://img.shields.io/badge/Download-macOS-blue?style=for-the-badge&logo=apple)](https://github.com/calebketterer/SpaceLens/releases/download/v0.19.6/SpaceLens-v0.19.6.dmg)

**Current version:** v0.19.6 (Beta)

- **macOS:** Available (Apple Silicon)
- **Windows:** In development
- **Linux:** In development

[View all releases](https://github.com/calebketterer/SpaceLens/releases)

### Installation

1. Download the latest `.dmg` file.
2. Open the downloaded file.
3. Drag SpaceLens into your Applications folder.
4. Launch SpaceLens and select a drive or folder to scan.

SpaceLens is currently distributed without Apple notarization. If macOS prevents the application from opening, you may need to manually approve it under **System Settings → Privacy & Security**.

## Features

- Interactive radial visualization of files and folders.
- Whole-drive and individual folder scanning.
- Color-coded directory hierarchies with smooth, animated navigation.
- Drive capacity and storage usage indicators.
- Live scan progress and cancellation.
- Dock and taskbar scan progress indicators on supported platforms.
- Scan history and the ability to revisit previous scans.
- Integrated file collector with drag-and-drop functionality.
- File removal with a cancellable confirmation countdown.
- Native file and folder navigation.
- Lightweight, compact interface with an optical glass-inspired design.

All scanning and analysis are performed locally. SpaceLens does not require an internet connection or an account to operate.

## Development

SpaceLens is an ongoing personal software project intended to provide a lightweight and visually intuitive alternative to existing disk space analyzers across macOS, Windows, and Linux.

### Technologies

- Angular
- TypeScript
- HTML and CSS
- Rust
- Tauri

### Prerequisites

- Node.js 22
- Rust (stable)
- Platform-specific Tauri prerequisites
- Xcode Command Line Tools (macOS)
- WebKitGTK 4.1 and a desktop file chooser portal (Linux)

See the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for additional platform-specific requirements.

### Running Locally

Clone the repository:

```bash
git clone https://github.com/calebketterer/SpaceLens.git
cd SpaceLens
```

Install dependencies and launch the development application:

```bash
npm install
npm run build
npm run tauri dev
```

### Building

To compile and package SpaceLens as a standalone application:

```bash
npm run tauri build
```

Compiled application bundles can be found under:

```text
src-tauri/target/release/bundle/
```

SpaceLens also includes a GitHub Actions workflow for building application bundles across macOS, Windows, and Linux.

## Current Limitations

SpaceLens is still in beta, and some functionality remains platform-dependent.

- Windows and Linux builds require additional testing.
- Logical file sizes may differ from actual allocated disk space.
- System-protected files and directories may be inaccessible.
- Whole-drive scan progress is estimated using available filesystem information.
- Large directory trees may require additional memory.
- Scan cancellation cannot immediately interrupt a blocked filesystem operation.
- File removal can only be cancelled before the native removal operation begins.

## Planned Improvements

- Full macOS, Windows, and Linux support.
- Universal macOS builds for Intel and Apple Silicon.
- Continued improvements to scanning speed and memory efficiency.
- Improved visualization of large and complex directory structures.
- Additional appearance and customization options.
- Automated cross-platform release distribution.

## Feedback

SpaceLens is actively being developed. Bug reports, suggestions, and general feedback are welcome through the [Issues](https://github.com/calebketterer/SpaceLens/issues) page.

For previous versions and release notes, see [Releases](https://github.com/calebketterer/SpaceLens/releases).
