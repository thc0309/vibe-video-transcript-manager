# Personal Video Knowledge Library

Local-first desktop app for importing personal videos, managing a searchable video library, and preparing local transcription workflows with FFmpeg and whisper.cpp.

The app is built with Tauri 2, Rust, React, TypeScript, Vite, Tailwind CSS, and SQLite.

## Prerequisites

Install these before running the project:

- Node.js and npm
- Rust via rustup
- CMake
- macOS: Xcode Command Line Tools
- Windows: Microsoft Edge WebView2 Runtime
- Windows: Visual Studio Build Tools with C++ desktop build tools and Windows SDK

Bundled runtime tools are prepared by `npm install`:

- FFmpeg
- whisper.cpp
- Whisper `ggml-large-v3.bin` model

The app Settings screen still supports user-selected tool/model paths as an
override for development or custom builds.

## Run On macOS

Install system prerequisites:

```bash
xcode-select --install
brew install node rustup cmake
rustup-init
```

Restart the terminal after `rustup-init`, then verify:

```bash
node --version
npm --version
rustc --version
cargo --version
cmake --version
```

Install project dependencies from the project root:

```bash
npm install
```

`npm install` prepares bundled FFmpeg, builds `whisper.cpp`, and downloads the
default `ggml-large-v3.bin` model. To skip the large model during local setup:

```bash
VVT_SKIP_MODEL_DOWNLOAD=1 npm install
```

Run the native Tauri app:

```bash
npm run tauri -- dev
```

The macOS app window should open automatically. The Vite dev server also runs at:

```text
http://localhost:1420/
```

Run only the web UI:

```bash
npm run dev
```

Useful macOS verification commands:

```bash
npm test
npm run lint
npm run build
cd src-tauri && cargo test
```

Build a bundled macOS app after assets are prepared:

```bash
npm run tauri:build:bundled
```

On Windows, the same command builds the release app folder instead of an MSI/NSIS
installer because the bundled `large-v3` model is larger than Windows installer
tool limits.

## Run On Windows

### Install Dependencies

From the project root:

```powershell
npm.cmd install
```

Use `npm.cmd` on Windows if PowerShell blocks `npm.ps1` because of execution policy.

For dependency-only installs without downloading or building bundled assets:

```powershell
$env:VVT_SKIP_ASSET_DOWNLOAD = "1"; npm.cmd install
```

To prepare tools but skip the large model:

```powershell
$env:VVT_SKIP_MODEL_DOWNLOAD = "1"; npm.cmd run assets:prepare
```

### Run The Desktop App

Open a Visual Studio developer shell, or initialize the Visual Studio build environment first:

```powershell
cmd /c '"C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\Common7\Tools\VsDevCmd.bat" -arch=x64 && npm.cmd run tauri dev'
```

The Tauri desktop window should open automatically. The Vite dev server also runs at:

```text
http://localhost:1420/
```

### Run The Web UI Only

This runs only the React/Vite frontend in a browser, without the desktop-only Tauri commands:

```powershell
npm.cmd run dev
```

Open the URL shown by Vite, usually:

```text
http://localhost:1420/
```

## First-Time App Setup

In the desktop app:

1. Open `Settings`.
2. Choose a library folder.
3. Keep FFmpeg, `whisper.cpp`, and Model set to `Bundled`, or choose custom paths.
4. Save settings.

The library folder is initialized with:

```text
database.sqlite
videos/
exports/
models/
models/whisper/
temp/
logs/
```

## Common Commands

Run frontend tests:

```powershell
npm.cmd run test
```

Run lint:

```powershell
npm.cmd run lint
```

Build the frontend:

```powershell
npm.cmd run build
```

Run Rust tests:

```powershell
cd src-tauri
cmd /c '"C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\Common7\Tools\VsDevCmd.bat" -arch=x64 && cargo test'
```

## Notes

- Imported videos, model binaries, temp audio, logs, and user library data should not be committed.
- API keys should not be committed. Current settings work uses a local stub until the final secret-storage strategy is chosen.
- If Tauri build fails with missing linker/compiler errors, run commands from a Visual Studio developer shell or call `VsDevCmd.bat` as shown above.
