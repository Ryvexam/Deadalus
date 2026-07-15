#!/usr/bin/env node
/**
 * Guided, native Tauri build for Daedalus.
 *
 * Native installers must be built on their target OS. Use the release workflow
 * for other operating systems instead of attempting a cross-build locally.
 */
import { execFile as execFileCallback, spawn } from "node:child_process";
import { createInterface } from "node:readline/promises";
import { stdin as input, stdout as output } from "node:process";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { promisify } from "node:util";

const execFile = promisify(execFileCallback);
const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const platformNames = { win32: "windows", darwin: "macos", linux: "linux" };
const hostPlatform = platformNames[process.platform];
const defaults = { windows: ["nsis", "msi"], macos: ["app", "dmg"], linux: ["deb", "appimage"] };
const supported = { windows: ["nsis", "msi"], macos: ["app", "dmg"], linux: ["deb", "appimage"] };

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  main().catch((error) => {
    console.error(`\nBuild failed: ${error instanceof Error ? error.message : error}`);
    process.exitCode = 1;
  });
}

function parseArgs(argv) {
  const args = { platform: null, formats: null, dryRun: false, skipInstall: false, yes: false, ci: false };
  for (let i = 0; i < argv.length; i += 1) {
    const arg = argv[i];
    if (arg === "--dry-run") args.dryRun = true;
    else if (arg === "--skip-install") args.skipInstall = true;
    else if (arg === "--yes" || arg === "--install") args.yes = true;
    else if (arg === "--ci") args.ci = true;
    else if (arg === "--platform") args.platform = argv[++i];
    else if (arg.startsWith("--platform=")) args.platform = arg.slice(11);
    else if (arg === "--format" || arg === "--formats" || arg === "--bundles") args.formats = argv[++i]?.split(",");
    else if (arg.startsWith("--format=") || arg.startsWith("--formats=") || arg.startsWith("--bundles=")) args.formats = arg.slice(arg.indexOf("=") + 1).split(",");
    else if (arg === "--help" || arg === "-h") {
      console.log("Usage: node scripts/build.mjs [--platform windows|macos|linux] [--format fmt[,fmt]] [--dry-run] [--skip-install] [--yes] [--ci]");
      process.exit(0);
    } else throw new Error(`Unknown option ${arg}`);
  }
  return args;
}

async function main() {
  if (!hostPlatform) throw new Error(`Unsupported host platform: ${process.platform}. Build on Windows, macOS, or Linux.`);
  const args = parseArgs(process.argv.slice(2));
  const interactive = !args.ci && Boolean(process.stdin.isTTY && process.stdout.isTTY);
  const platform = args.platform ?? (interactive ? await choosePlatform() : hostPlatform);
  if (platform === "host") args.platform = hostPlatform;
  if (!supported[platform]) throw new Error(`Unknown platform '${platform}'. Choose windows, macos, or linux.`);
  if (platform !== hostPlatform) {
    throw new Error(`Native ${platform} installers cannot be built on ${hostPlatform}. Run this command on ${platform}, or use the release CI workflow (.github/workflows/release.yml).`);
  }
  let formats = args.formats?.filter(Boolean) ?? (interactive ? await chooseFormats(platform) : defaults[platform]);
  if (!formats.length || formats.some((format) => !supported[platform].includes(format))) {
    throw new Error(`Unsupported format. ${platform} supports: ${supported[platform].join(", ")}.`);
  }
  const plan = { platform, formats };
  printPlan(plan, args);
  if (interactive && !args.yes && !(await ask("Continue? [Y/n] ", true))) return;
  await preflight(args);
  if (!args.skipInstall) await run("npm", ["ci"], args, "Installing JavaScript dependencies");
  else console.log("\nSkipping npm ci (--skip-install).");
  await ensureRustTarget(args);
  await run("npm", ["run", "prepare-sidecars"], args, "Preparing ripgrep sidecar");
  const config = path.join("src-tauri", `tauri.${platform}.conf.json`);
  await run("npm", ["run", "tauri", "--", "build", "--config", "src-tauri/tauri.sidecars.conf.json", "--config", config, "--bundles", formats.join(",")], args, "Building native Tauri installer");
  console.log("\nBuild complete. Artifacts are in src-tauri/target/release/bundle/.");
}

async function choosePlatform() {
  const answer = await ask(`Target platform [${hostPlatform}] (windows/macos/linux): `, false);
  return answer || hostPlatform;
}
async function chooseFormats(platform) {
  const answer = await ask(`Formats (${supported[platform].join(", ")}) [${defaults[platform].join(",")}]: `, false);
  return answer ? answer.split(",").map((item) => item.trim()) : defaults[platform];
}
async function ask(question, defaultYes = false) {
  const rl = createInterface({ input, output });
  const answer = (await rl.question(question)).trim().toLowerCase();
  rl.close();
  return answer ? answer === "y" || answer === "yes" : defaultYes;
}
function printPlan(plan, args) {
  console.log(`\nDaedalus native build (${os.platform()}/${process.arch})`);
  console.log(`  platform: ${plan.platform}\n  formats:  ${plan.formats.join(", ")}\n  mode:     ${args.dryRun ? "dry-run" : "build"}`);
}

async function preflight(args) {
  const tools = ["node", "npm", "rustc", "cargo", "rustup"];
  const missing = [];
  for (const tool of tools) if (!(await available(tool))) missing.push(tool);
  if (missing.length) {
    const advice = missing.includes("rustup") ? "Install Rust with https://rustup.rs/ (rustup includes rustc and cargo)." : `Install missing tools: ${missing.join(", ")}.`;
    throw new Error(`${advice} Re-run the build after installation.`);
  }
  if (process.platform === "linux" && !(await available("pkg-config"))) {
    console.warn("Warning: pkg-config is missing; Tauri Linux builds usually need WebKitGTK and GTK development packages.");
    console.warn("Debian/Ubuntu: sudo apt install build-essential libwebkit2gtk-4.1-dev libappindicator3-dev librsvg2-dev patchelf");
  }
  if (process.platform === "darwin" && !(await available("xcode-select"))) console.warn("Install Xcode Command Line Tools: xcode-select --install");
  if (args.dryRun) console.log("Dry-run: commands are validated and printed but not executed.");
}
async function available(command) {
  try { await execFile(process.platform === "win32" ? "where" : "which", [command]); return true; } catch { return false; }
}
async function ensureRustTarget(args) {
  const target = process.platform === "win32" ? "x86_64-pc-windows-msvc" : process.platform === "darwin" ? (process.arch === "arm64" ? "aarch64-apple-darwin" : "x86_64-apple-darwin") : (process.arch === "arm64" ? "aarch64-unknown-linux-gnu" : "x86_64-unknown-linux-gnu");
  await run("rustup", ["target", "add", target], args, `Ensuring Rust target ${target}`);
}
async function run(command, args, options, label) {
  console.log(`\n${label}: ${command} ${args.join(" ")}`);
  if (options.dryRun) return;
  await new Promise((resolve, reject) => {
    const child = spawn(command, args, { cwd: root, stdio: "inherit", shell: false });
    child.on("error", reject);
    child.on("exit", (code) => code === 0 ? resolve() : reject(new Error(`${command} exited with code ${code}`)));
  });
}

export { parseArgs, supported };
