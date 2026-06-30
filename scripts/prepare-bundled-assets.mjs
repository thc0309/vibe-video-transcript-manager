import { createHash } from "node:crypto";
import { createRequire } from "node:module";
import { createReadStream, createWriteStream } from "node:fs";
import { chmod, copyFile, mkdir, readdir, rm, stat } from "node:fs/promises";
import { get } from "node:https";
import { basename, dirname, extname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { spawnSync } from "node:child_process";

import AdmZip from "adm-zip";

const require = createRequire(import.meta.url);
const projectRoot = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const cacheDir = process.env.VVT_ASSET_CACHE_DIR
  ? resolve(process.env.VVT_ASSET_CACHE_DIR)
  : join(projectRoot, ".asset-cache");
const binariesDir = join(projectRoot, "src-tauri", "binaries");
const modelDir = join(projectRoot, "src-tauri", "resources", "models", "whisper");
const whisperCliBaseName = "whisper-whisper-cli";

const whisperVersion = "v1.9.1";
const model = {
  fileName: "ggml-large-v3.bin",
  url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-large-v3.bin",
  sha256: "64d182b440b98d5203c4f9bd541544d84c605196c4f7b845dfa11fb23594d1e2",
};
const windowsWhisper = {
  url: `https://github.com/ggml-org/whisper.cpp/releases/download/${whisperVersion}/whisper-bin-x64.zip`,
  sha256: "7d8be46ecd31828e1eb7a2ecdd0d6b314feafd82163038ab6092594b0a063539",
};
const sourceArchive = {
  url: `https://github.com/ggml-org/whisper.cpp/archive/refs/tags/${whisperVersion}.zip`,
};

async function main() {
  if (process.env.VVT_SKIP_ASSET_DOWNLOAD === "1") {
    console.log("Skipping bundled asset preparation because VVT_SKIP_ASSET_DOWNLOAD=1");
    return;
  }

  const triple = targetTriple();

  await mkdir(binariesDir, { recursive: true });
  await mkdir(modelDir, { recursive: true });
  await mkdir(cacheDir, { recursive: true });

  await prepareFfmpeg(triple);
  await prepareWhisper(triple);

  if (process.env.VVT_SKIP_MODEL_DOWNLOAD === "1") {
    console.log("Skipping Whisper model download because VVT_SKIP_MODEL_DOWNLOAD=1");
  } else {
    await prepareModel();
  }
}

function targetTriple() {
  if (process.platform === "darwin" && process.arch === "arm64") {
    return "aarch64-apple-darwin";
  }

  if (process.platform === "darwin" && process.arch === "x64") {
    return "x86_64-apple-darwin";
  }

  if (process.platform === "win32" && process.arch === "x64") {
    return "x86_64-pc-windows-msvc";
  }

  throw new Error(`Unsupported bundled asset platform: ${process.platform}/${process.arch}`);
}

function executableName(baseName, triple) {
  return process.platform === "win32"
    ? `${baseName}-${triple}.exe`
    : `${baseName}-${triple}`;
}

async function prepareFfmpeg(triple) {
  const destination = join(binariesDir, executableName("ffmpeg", triple));

  if (await exists(destination)) {
    console.log(`FFmpeg already exists: ${destination}`);
    return;
  }

  const ffmpegPath = require("ffmpeg-static");

  if (!ffmpegPath || !(await exists(ffmpegPath))) {
    throw new Error("ffmpeg-static did not provide a local FFmpeg binary");
  }

  await copyFile(ffmpegPath, destination);
  await chmodExecutable(destination);
  console.log(`Prepared FFmpeg: ${destination}`);
}

async function prepareWhisper(triple) {
  const destination = join(binariesDir, executableName(whisperCliBaseName, triple));

  if (await exists(destination) && process.platform !== "win32") {
    console.log(`whisper.cpp already exists: ${destination}`);
    return;
  }

  if (process.platform === "win32") {
    await prepareWindowsWhisper(destination);
    return;
  }

  if (process.platform === "darwin") {
    await prepareMacWhisper(destination);
    return;
  }

  throw new Error(`No whisper.cpp preparation strategy for ${process.platform}`);
}

async function prepareWindowsWhisper(destination) {
  const archivePath = join(cacheDir, basename(windowsWhisper.url));
  await downloadFile(windowsWhisper.url, archivePath, windowsWhisper.sha256);

  const extractDir = join(cacheDir, "whisper-bin-x64");
  await rm(extractDir, { recursive: true, force: true });
  await mkdir(extractDir, { recursive: true });
  new AdmZip(archivePath).extractAllTo(extractDir, true);

  const candidate = await findFirstFile(extractDir, ["whisper-cli.exe"]);

  if (!candidate) {
    throw new Error("Could not find whisper.cpp executable in Windows release archive");
  }

  await copyFile(candidate, destination);
  await copyWindowsWhisperRuntimeFiles(dirname(candidate));
  console.log(`Prepared whisper.cpp: ${destination}`);
}

async function copyWindowsWhisperRuntimeFiles(releaseDir) {
  const entries = await readdir(releaseDir, { withFileTypes: true });

  for (const entry of entries) {
    if (!entry.isFile() || extname(entry.name).toLowerCase() !== ".dll") {
      continue;
    }

    await copyFile(join(releaseDir, entry.name), join(binariesDir, entry.name));
  }
}

async function prepareMacWhisper(destination) {
  const cmakeCheck = spawnSync("cmake", ["--version"], { stdio: "ignore" });

  if (cmakeCheck.status !== 0) {
    throw new Error(
      "cmake is required to build whisper.cpp on macOS because upstream releases do not ship a macOS CLI binary.",
    );
  }

  const archivePath = join(cacheDir, basename(sourceArchive.url));
  const sourceDir = join(cacheDir, `whisper.cpp-${whisperVersion.slice(1)}`);
  const buildDir = join(cacheDir, "whisper.cpp-build");

  await downloadFile(sourceArchive.url, archivePath);

  if (!(await exists(sourceDir))) {
    new AdmZip(archivePath).extractAllTo(cacheDir, true);
  }

  await rm(buildDir, { recursive: true, force: true });
  run("cmake", [
    "-S",
    sourceDir,
    "-B",
    buildDir,
    "-DCMAKE_BUILD_TYPE=Release",
    "-DBUILD_SHARED_LIBS=OFF",
    "-DGGML_METAL_EMBED_LIBRARY=ON",
    "-DWHISPER_BUILD_TESTS=OFF",
  ]);
  run("cmake", ["--build", buildDir, "--config", "Release", "--target", "whisper-cli", "-j"]);

  const builtBinary = await findFirstFile(buildDir, ["whisper-cli"]);

  if (!builtBinary) {
    throw new Error("Could not find built whisper-cli binary after cmake build");
  }

  await copyFile(builtBinary, destination);
  await chmodExecutable(destination);
  console.log(`Prepared whisper.cpp: ${destination}`);
}

async function prepareModel() {
  const destination = join(modelDir, model.fileName);

  if (await exists(destination)) {
    console.log(`Whisper model already exists: ${destination}`);
    return;
  }

  await downloadFile(model.url, destination, model.sha256);
  console.log(`Prepared Whisper model: ${destination}`);
}

async function downloadFile(url, destination, expectedSha256) {
  await mkdir(dirname(destination), { recursive: true });

  if (await exists(destination)) {
    if (expectedSha256) {
      await verifySha256(destination, expectedSha256);
    }
    return;
  }

  const tempDestination = `${destination}.download`;
  await rm(tempDestination, { force: true });

  console.log(`Downloading ${url}`);
  await fetchToFile(url, tempDestination);

  if (expectedSha256) {
    await verifySha256(tempDestination, expectedSha256);
  }

  await rm(destination, { force: true });
  await copyFile(tempDestination, destination);
  await rm(tempDestination, { force: true });
}

async function fetchToFile(url, destination) {
  await new Promise((resolvePromise, rejectPromise) => {
    const request = get(
      url,
      { headers: { "User-Agent": "vibe-video-transcript-manager" } },
      (response) => {
        if (
          response.statusCode &&
          response.statusCode >= 300 &&
          response.statusCode < 400 &&
          response.headers.location
        ) {
          response.resume();
          fetchToFile(response.headers.location, destination)
            .then(resolvePromise)
            .catch(rejectPromise);
          return;
        }

        if (response.statusCode !== 200) {
          response.resume();
          rejectPromise(new Error(`Download failed with HTTP ${response.statusCode}: ${url}`));
          return;
        }

        const file = createWriteStream(destination);
        response.pipe(file);
        file.on("finish", () => file.close(resolvePromise));
        file.on("error", rejectPromise);
      },
    );

    request.on("error", rejectPromise);
  });
}

async function verifySha256(path, expectedSha256) {
  const actual = await sha256(path);

  if (actual !== expectedSha256) {
    throw new Error(`SHA-256 mismatch for ${path}: expected ${expectedSha256}, got ${actual}`);
  }
}

async function sha256(path) {
  const hash = createHash("sha256");

  await new Promise((resolvePromise, rejectPromise) => {
    const stream = createReadStream(path);
    stream.on("data", (chunk) => hash.update(chunk));
    stream.on("end", resolvePromise);
    stream.on("error", rejectPromise);
  });

  return hash.digest("hex");
}

async function findFirstFile(root, names) {
  const entries = await readdir(root, { withFileTypes: true });

  for (const entry of entries) {
    const entryPath = join(root, entry.name);

    if (entry.isFile() && names.includes(entry.name)) {
      return entryPath;
    }

    if (entry.isDirectory()) {
      const nested = await findFirstFile(entryPath, names);
      if (nested) {
        return nested;
      }
    }
  }

  return null;
}

async function exists(path) {
  try {
    await stat(path);
    return true;
  } catch {
    return false;
  }
}

async function chmodExecutable(path) {
  if (process.platform !== "win32") {
    await chmod(path, 0o755);
  }
}

function run(command, args) {
  const result = spawnSync(command, args, {
    cwd: projectRoot,
    stdio: "inherit",
  });

  if (result.status !== 0) {
    throw new Error(`${command} ${args.join(" ")} failed`);
  }
}

main().catch((error) => {
  console.error(error instanceof Error ? error.message : error);
  process.exit(1);
});
