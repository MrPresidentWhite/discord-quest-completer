#!/usr/bin/env node
import { spawnSync } from "node:child_process";

const isWindows = process.platform === "win32";
const isLinux = process.platform === "linux";

function run(command, args) {
  const result = spawnSync(command, args, { stdio: "inherit", shell: false });
  if (result.status !== 0) {
    process.exit(result.status ?? 1);
  }
}

if (isWindows) {
  run("pnpm", ["run", "build:runner:win"]);
  run("pnpm", ["run", "copy:runner:win"]);
} else if (isLinux) {
  run("pnpm", ["run", "build:runner:linux"]);
  run("pnpm", ["run", "copy:runner:linux"]);
} else {
  console.error(`Unsupported platform for runner sync: ${process.platform}`);
  process.exit(1);
}

