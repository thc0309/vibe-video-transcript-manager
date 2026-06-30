# Packaging

Verified on macOS on 2026-06-30:

- `npm run tauri build`
- Output app bundle:
  `src-tauri/target/release/bundle/macos/Personal Video Knowledge Library.app`
- Output disk image:
  `src-tauri/target/release/bundle/dmg/Personal Video Knowledge Library_0.1.0_aarch64.dmg`

Current packaging behavior:

- Tauri app bundle is produced locally on macOS.
- Bundled resource resolution still supports FFmpeg, `whisper.cpp`, and model assets from the app resource directory or repo dev resources.
- Windows packaging is still a documented target and needs validation on a Windows machine or CI runner.
