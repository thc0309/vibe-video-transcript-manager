import { spawnSync } from "node:child_process";

const args = ["tauri", "build", "--config", "src-tauri/tauri.bundle.conf.json"];

if (process.platform === "win32") {
  args.push("--no-bundle");
}

const result = spawnSync("npx", args, {
  cwd: process.cwd(),
  shell: process.platform === "win32",
  stdio: "inherit",
});

process.exit(result.status ?? 1);
