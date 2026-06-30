# Bundled Whisper Model

`npm install` runs `scripts/prepare-bundled-assets.mjs`, which downloads the
default model here:

- `ggml-large-v3.bin`

The model file is intentionally ignored by git. It is large and should be supplied
by postinstall or the release build environment, then bundled into the installer as:

- `models/whisper/ggml-large-v3.bin`

Set `VVT_SKIP_MODEL_DOWNLOAD=1` to skip this large download during local setup.
