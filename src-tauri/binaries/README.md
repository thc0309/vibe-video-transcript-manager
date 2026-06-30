# Bundled Native Tools

`npm install` runs `scripts/prepare-bundled-assets.mjs`, which prepares native
tools for the current platform:

- FFmpeg is copied from the `ffmpeg-static` npm package.
- Windows `whisper.cpp` is downloaded from the pinned upstream release.
- Windows `whisper.cpp` runtime DLLs are copied beside the bundled CLI.
- macOS `whisper.cpp` is built from the pinned upstream source release because
  upstream does not publish a macOS `whisper-cli` release binary.

Tauri expects external binaries to include the target triple:

- `ffmpeg-aarch64-apple-darwin`
- `ffmpeg-x86_64-apple-darwin`
- `ffmpeg-x86_64-pc-windows-msvc.exe`
- `whisper-whisper-cli-aarch64-apple-darwin`
- `whisper-whisper-cli-x86_64-apple-darwin`
- `whisper-whisper-cli-x86_64-pc-windows-msvc.exe`

Build macOS on macOS and Windows on Windows or CI. The bundled app resolves these
tools as packaged resources and the settings screen defaults to bundled mode.

Useful environment variables:

- `VVT_SKIP_ASSET_DOWNLOAD=1`: skip all asset preparation.
- `VVT_SKIP_MODEL_DOWNLOAD=1`: prepare tools but skip the large model.
- `VVT_ASSET_CACHE_DIR=/path/to/cache`: use a shared download/build cache.
