import fs from "node:fs";
import path from "node:path";

const version = process.argv[2]?.trim();
if (!version) {
  console.error("Usage: node scripts/bump-version.mjs <version>");
  process.exit(1);
}

const root = process.cwd();

// 1. Update package.json
const pkgPath = path.join(root, "package.json");
const pkg = JSON.parse(fs.readFileSync(pkgPath, "utf8"));
pkg.version = version;
fs.writeFileSync(pkgPath, JSON.stringify(pkg, null, 2) + "\n", "utf8");

// 2. Update src-tauri/tauri.conf.json
const tauriConfPath = path.join(root, "src-tauri", "tauri.conf.json");
const tauriConf = JSON.parse(fs.readFileSync(tauriConfPath, "utf8"));
tauriConf.version = version;
fs.writeFileSync(tauriConfPath, JSON.stringify(tauriConf, null, 2) + "\n", "utf8");

// 3. Update src-tauri/Cargo.toml
const cargoPath = path.join(root, "src-tauri", "Cargo.toml");
const cargoRaw = fs.readFileSync(cargoPath, "utf8");
const updatedCargo = cargoRaw.replace(
  /^(version\s*=\s*")[^"]*(")/m,
  `$1${version}$2`
);
fs.writeFileSync(cargoPath, updatedCargo, "utf8");

console.log(`Synced version to ${version}`);
