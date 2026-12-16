 <p align="center">
  <img width="128" height="128" alt="SpaceLens Icon" src="https://github.com/user-attachments/assets/bd5aa9a0-2930-4928-9164-401ea070ee23" />
</p>

<h1 align="center">SpaceLens</h1>

<p align="center">
  A lightweight, cross-platform disk space analyzer designed to make storage management simple, intuitive, and visually engaging.
</p>

<p align="center">
  <a href="https://github.com/calebketterer/SpaceLens/releases/latest">
    <img src="https://img.shields.io/github/v/release/calebketterer/SpaceLens?style=for-the-badge&label=Latest%20Release&color=5268B5" alt="Latest Release" />
  </a>
  <a href="https://github.com/calebketterer/SpaceLens/releases">
    <img src="https://img.shields.io/github/downloads/calebketterer/SpaceLens/total?style=for-the-badge&color=5268B5" alt="Total Downloads" />
  </a>
  <a href="https://github.com/calebketterer/SpaceLens/releases/latest">
    <img src="https://img.shields.io/badge/Platforms-macOS%20%7C%20Windows-5268B5?style=for-the-badge" alt="Supported Platforms" />
  </a>
</p>

<p align="center">
  <a href="https://github.com/calebketterer/SpaceLens/releases/latest">
    <img src="https://img.shields.io/badge/Download-macOS-24292F?style=for-the-badge&logo=apple&logoColor=white" alt="Download for macOS" />
  </a>
  <a href="https://github.com/calebketterer/SpaceLens/releases/latest">
    <img src="https://img.shields.io/badge/Download-Windows-0078D4?style=for-the-badge&logo=windows&logoColor=white" alt="Download for Windows" />
  </a>
</p>

<p align="center">
  Forever Free · Local Processing · No Account Required · Zero Ads · Private by Design
</p>

---

## Overview

SpaceLens provides an interactive view of how storage is distributed across your device, helping you discover large files, explore complex directory structures, identify changes in disk usage, and recover valuable storage space.

Inspired by DaisyDisk, SpaceLens is an independently developed application that combines a Rust-powered filesystem backend with a responsive, optical glass-inspired interface. Its emphasis is on visual clarity, efficient local processing, and a consistent experience across desktop operating systems.

## Preview

<p align="center">
  <img width="49%" alt="SpaceLens interactive directory visualization" src="https://github.com/user-attachments/assets/134b8a8c-f9aa-47dd-be49-93568e447f6d" />
  <img width="49%" alt="SpaceLens whole-drive visualization" src="https://github.com/user-attachments/assets/72d15954-774b-4bd9-8725-d0eb4e606d3c" />
</p>

<p align="center">
  <em>Interactive directory exploration (left) and whole-drive storage visualization (right).</em>
</p>

<p align="center">
  <img width="49%" alt="SpaceLens Largest Items analysis" src="https://github.com/user-attachments/assets/a6ba03d6-3db4-43f3-a1ce-7c083910b080" />
  <img width="49%" alt="SpaceLens Storage History visualization" src="https://github.com/user-attachments/assets/2c1f1493-bc26-4d1f-bbaa-eb3447e58c29" />
</p>

<p align="center">
  <em>Largest Items analysis (left) and interactive Storage History (right).</em>
</p>

## Download

SpaceLens is available as a standalone desktop application for macOS and Windows.

| Platform | Architecture | Installer | Availability |
| :--- | :--- | :--- | :--- |
| macOS | Apple Silicon (ARM64) | `.dmg` | Available |
| macOS | Intel (x64) | `.dmg` | Available |
| Windows | x64 | `.exe` | Available |
| Linux | x64 | Planned | In Development |

Visit the **[latest release](https://github.com/calebketterer/SpaceLens/releases/latest)** to download the appropriate installer for your device.

Previous versions and development builds are available on the [Releases](https://github.com/calebketterer/SpaceLens/releases) page.

### macOS Installation

1. Download the appropriate `.dmg` installer:
   - `aarch64.dmg` for Apple Silicon Macs.
   - `x64.dmg` for Intel Macs.
2. Open the downloaded disk image.
3. Drag SpaceLens into your Applications folder.
4. Launch SpaceLens and select a drive or folder to scan.

> [!NOTE]
> SpaceLens is currently distributed without Apple notarization. If macOS prevents the application from opening, you may need to approve it under **System Settings → Privacy & Security**.
>
> Granting Full Disk Access may also improve scanning coverage of protected directories.

### Windows Installation

1. Download the `x64-setup.exe` installer.
2. Run the installer and follow the installation prompts.
3. Launch SpaceLens from the Start menu or desktop shortcut, if created.
4. Select a drive or folder to begin scanning.

> [!NOTE]
> Windows may display a Microsoft Defender SmartScreen warning for an unsigned installer. Only install SpaceLens from its official GitHub repository or website.

## Features

### Interactive Storage Visualization

- Radial visualization of files, folders, and directory hierarchies.
- Whole-drive and individual folder scanning.
- Color-coded storage distribution with animated navigation.
- Interactive segment highlighting and directory exploration.
- Drive capacity, available storage, and detailed usage statistics.
- Native filesystem navigation and breadcrumb controls.

### Largest Items

- Identify applications, files, and folders consuming significant storage space.
- Filter and sort items by size and category.
- Multi-selection and drag-and-drop collection.
- Quickly locate items within the filesystem.
- Identify storage-heavy directories without manually navigating entire directory trees.

### Storage History

- Interactive timelines of recorded and reconstructed storage usage.
- Historical storage growth and reduction analysis.
- Hourly resolution for reconstructed storage timelines.
- Notable Changes highlighting significant file and folder activity.
- Customizable historical reconstruction start dates.
- Persistent historical records with optimized local caching.
- Improved handling of inaccessible and protected directories to reduce misleading historical changes.

### Storage Management

- Integrated drag-and-drop file collector.
- Native Trash and Recycle Bin integration.
- Cancellable confirmation countdown before file removal.
- Background removal with dedicated progress indicators.
- Recovered storage feedback following successful removal.
- Filesystem protections designed to prevent unintended removal of critical system files.

### Scanning & Performance

- Rust-powered filesystem traversal.
- Live scanning progress and cancellation.
- Dock and taskbar progress indicators on supported platforms.
- Persistent scan caching and the ability to revisit previous scans.
- Detailed processing stages and exportable scan diagnostics.
- Optional automatic storage history reconstruction.
- Permission-aware scanning and improved handling of inaccessible directories.

### Appearance & Customization

- Optical glass-inspired interface with layered visual elements.
- Smooth transitions between application views.
- Customizable transition effects and randomized glitch animations.
- Dedicated settings for scanning, storage history, appearance, and local data management.
- Responsive interface designed for both compact and expanded windows.

### Release Management

- Automatic notifications when newer stable versions become available.
- Integrated release viewer with version history and formatted changelogs.
- Installed version identification and direct access to release downloads.
- Manual control over application updates.

## Privacy

SpaceLens is designed around local processing and user control.

| | |
| :--- | :--- |
| **Local Analysis** | All filesystem scanning and storage analysis occur directly on your device. |
| **Local Storage** | Scan caches, historical records, and preferences are stored locally. |
| **No Account Required** | No registration or authentication is required to use the application. |
| **Offline Functionality** | Core scanning, visualization, history, and storage management features operate without an internet connection. |
| **Release Information** | Internet access is used to retrieve publicly available release information from GitHub. |

SpaceLens does not upload your files, directory structures, scan results, or storage history to an external service.

## Development

SpaceLens is an ongoing personal software project focused on efficient filesystem analysis, native desktop integration, and interactive data visualization.

### Technology Stack

<p>
  <img src="https://img.shields.io/badge/Rust-000000?style=flat-square&logo=rust&logoColor=white" alt="Rust" />
  <img src="https://img.shields.io/badge/Tauri-FFC131?style=flat-square&logo=tauri&logoColor=black" alt="Tauri" />
  <img src="https://img.shields.io/badge/TypeScript-3178C6?style=flat-square&logo=typescript&logoColor=white" alt="TypeScript" />
  <img src="https://img.shields.io/badge/Vite-646CFF?style=flat-square&logo=vite&logoColor=white" alt="Vite" />
  <img src="https://img.shields.io/badge/HTML5-E34F26?style=flat-square&logo=html5&logoColor=white" alt="HTML5" />
  <img src="https://img.shields.io/badge/CSS3-1572B6?style=flat-square&logo=css3&logoColor=white" alt="CSS3" />
  <img src="https://img.shields.io/badge/GitHub_Actions-2088FF?style=flat-square&logo=githubactions&logoColor=white" alt="GitHub Actions" />
</p>

| Component | Technology |
| :--- | :--- |
| Desktop Application | Tauri |
| Filesystem Backend | Rust |
| Frontend | TypeScript, HTML, CSS |
| Frontend Tooling | Vite |
| Build & Release Automation | GitHub Actions |
| Dependency Management | npm, Cargo |

### Prerequisites

- Node.js 22 or a compatible newer LTS version.
- Rust stable toolchain.
- Git.
- Platform-specific Tauri development dependencies.

Additional platform requirements include:

| Platform | Requirements |
| :--- | :--- |
| macOS | Xcode Command Line Tools |
| Windows | Microsoft C++ Build Tools and WebView2 |
| Linux | WebKitGTK 4.1 and supporting system libraries |

See the official [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) documentation for detailed installation instructions.

### Running Locally

Clone the repository:

```bash
git clone https://github.com/calebketterer/SpaceLens.git
cd SpaceLens
```

Install dependencies and launch the development application:

```bash
npm install
npm run app
```

### Building

To compile and package SpaceLens as a standalone application for your current operating system:

```bash
npm run package
```

Application bundles are typically generated under:

```text
src-tauri/target/release/bundle/
```

### Development Commands

SpaceLens includes several cross-platform development commands to simplify testing, packaging, and release management.

| Command | Description |
| :--- | :--- |
| `npm install` | Install JavaScript dependencies. |
| `npm run app` | Launch the desktop development application. |
| `npm run build` | Compile the frontend for production. |
| `npm run package` | Validate and package the native application. |
| `npm run test` | Run automated regression tests. |
| `npm run restore` | Restore missing tracked files without reverting modified files. |
| `npm run version:sync -- <version>` | Synchronize version metadata across application components. |
| `npm run deploy` | Validate and trigger automated release builds. |

### Automated Releases

SpaceLens uses GitHub Actions to automate native compilation, installer packaging, and release generation.

The deployment process includes:

1. Application validation and version consistency checks.
2. Git commit and version tag verification.
3. Parallel native builds for Windows x64, macOS ARM64, and macOS x64.
4. Automatic installer collection and draft release generation.
5. Manual review and publication of the completed release.

Linux builds will be reintroduced following additional platform testing.

The deployment command is intended for maintainers with write access to the repository.

## Current Limitations

SpaceLens is actively developed and remains a pre-1.0 application. Although stable releases are available, some functionality remains platform-dependent.

- Linux support is under development and is not currently distributed.
- Intel macOS installers are available but have received limited runtime testing.
- Application installers are not currently notarized or code-signed.
- Logical file sizes may differ from actual allocated disk space.
- System-protected files and directories may remain inaccessible.
- Whole-drive scan progress is estimated using available filesystem information.
- Large directory trees may require additional memory and processing time.
- Scan cancellation cannot immediately interrupt a blocked filesystem operation.
- File removal cannot necessarily be interrupted once a native removal operation has begun.
- Reconstructed storage history is an estimate based on available filesystem metadata rather than a complete record of past filesystem activity.

## Roadmap

### Platform Support

- [x] Native macOS application.
- [x] Native Windows application.
- [x] Apple Silicon installer distribution.
- [x] Intel macOS installer distribution.
- [x] Windows x64 installer distribution.
- [x] Automated cross-platform release generation.
- [ ] Linux runtime testing and installer distribution.

### Application Development

- [x] Interactive radial storage visualization.
- [x] Largest Items analysis.
- [x] Interactive Storage History.
- [x] Native file removal integration.
- [x] Persistent scan caching.
- [x] Integrated release notifications and version history.
- [ ] Continued scanning speed and memory optimization.
- [ ] Further improvements to historical storage analysis.
- [ ] Improved visualization of exceptionally large directory structures.
- [ ] Additional appearance and customization options.
- [ ] Expanded automated testing and platform validation.

## Feedback & Contributions

SpaceLens is independently developed, and feedback is welcome.

If you encounter a bug, experience performance issues, or have a suggestion for improving the application, please open an issue on GitHub.

When reporting an issue, including your operating system, SpaceLens version, and relevant scan diagnostics can help identify the cause.

- [Report an Issue](https://github.com/calebketterer/SpaceLens/issues)
- [View Releases & Changelogs](https://github.com/calebketterer/SpaceLens/releases)
- [Developer Website](https://calebketterer.github.io/)

---

<p align="center">
  <img width="48" height="48" alt="SpaceLens" src="https://github.com/user-attachments/assets/bd5aa9a0-2930-4928-9164-401ea070ee23" />
</p>

<p align="center">
  <strong>SpaceLens</strong>
  <br />
  A clearer perspective on your storage.
</p>

<p align="center">
  Independently developed by <a href="https://github.com/calebketterer">Caleb Ketterer</a>.
</p>
