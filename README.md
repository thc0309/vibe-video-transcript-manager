# Personal Video Knowledge Library

Local-first desktop app for importing personal videos, managing a searchable video library, and preparing local transcription workflows with FFmpeg and whisper.cpp.

The app is built with Tauri 2, Rust, React, TypeScript, Vite, Tailwind CSS, and SQLite.

## Prerequisites

Install these before running the project:

- Node.js and npm
- Rust via rustup
- Microsoft Edge WebView2 Runtime
- Windows Visual Studio Build Tools with C++ desktop build tools and Windows SDK
- CMake for macOS `whisper.cpp` CLI builds

Bundled runtime tools are prepared by `npm install`:

- FFmpeg
- whisper.cpp
- Whisper `ggml-large-v3.bin` model

The app Settings screen still supports user-selected tool/model paths as an
override for development or custom builds.

## Install Dependencies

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

## Run The Desktop App

Open a Visual Studio developer shell, or initialize the Visual Studio build environment first:

```powershell
cmd /c '"C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\Common7\Tools\VsDevCmd.bat" -arch=x64 && npm.cmd run tauri dev'
```

The Tauri desktop window should open automatically. The Vite dev server also runs at:

```text
http://localhost:1420/
```

## Run The Web UI Only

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
