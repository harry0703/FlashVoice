#!/usr/bin/env node

import fs from 'node:fs';
import path from 'node:path';

export const VERSION_PATTERN = /^\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?$/;
const PROJECT_FILES = Object.freeze({
  packageJson: 'package.json',
  tauriConfig: 'src-tauri/tauri.conf.json',
  cargoManifest: 'src-tauri/Cargo.toml',
  cargoLock: 'Cargo.lock',
});

/**
 * Read every version source in one pass.
 *
 * Releases update npm, Tauri, and two Cargo files. Reading and validating all of them first prevents the script
 * from writing a partially updated state that would require manual recovery.
 */
export function readProject(rootDir = process.cwd()) {
  const resolve = relativePath => path.join(rootDir, relativePath);
  const packageJson = JSON.parse(fs.readFileSync(resolve(PROJECT_FILES.packageJson), 'utf8'));
  const tauriConfig = JSON.parse(fs.readFileSync(resolve(PROJECT_FILES.tauriConfig), 'utf8'));
  const cargoManifest = fs.readFileSync(resolve(PROJECT_FILES.cargoManifest), 'utf8');
  const cargoLock = fs.readFileSync(resolve(PROJECT_FILES.cargoLock), 'utf8');

  const manifestMatch = cargoManifest.match(/\[package\][\s\S]*?\n\s*version\s*=\s*"([^"]+)"/);
  const lockMatch = cargoLock.match(/\[\[package\]\]\r?\nname = "FlashVoice"\r?\nversion = "([^"]+)"/);

  if (!manifestMatch || !lockMatch) {
    throw new Error('Could not locate the FlashVoice version in Cargo.toml or Cargo.lock');
  }

  return {
    rootDir,
    packageJson,
    tauriConfig,
    cargoManifest,
    cargoLock,
    versions: {
      packageJson: packageJson.version,
      tauriConfig: tauriConfig.version,
      cargoManifest: manifestMatch[1],
      cargoLock: lockMatch[1],
    },
  };
}

/** Verify that every release source uses the same version and return that version. */
export function assertConsistentVersion(versions) {
  const uniqueVersions = new Set(Object.values(versions));
  if (uniqueVersions.size !== 1) {
    const details = Object.entries(versions)
      .map(([source, version]) => `${source}=${version}`)
      .join(', ');
    throw new Error(`Version mismatch; refusing to continue: ${details}`);
  }
  return uniqueVersions.values().next().value;
}

/** Check version consistency without modifying files. Used by CI and release preparation. */
export function checkProjectVersion(rootDir = process.cwd()) {
  return assertConsistentVersion(readProject(rootDir).versions);
}

/**
 * Update every version source.
 *
 * Complete parsing and consistency checks before writing so an invalid version or existing drift cannot spread.
 */
export function updateProjectVersion(newVersion, rootDir = process.cwd()) {
  if (!VERSION_PATTERN.test(newVersion)) {
    throw new Error('Invalid version format; expected x.y.z or x.y.z-prerelease');
  }

  const project = readProject(rootDir);
  const currentVersion = assertConsistentVersion(project.versions);
  project.packageJson.version = newVersion;
  project.tauriConfig.version = newVersion;

  const nextManifest = project.cargoManifest.replace(
    /(\[package\][\s\S]*?\n\s*version\s*=\s*")([^"]+)(")/,
    `$1${newVersion}$3`
  );
  const nextLock = project.cargoLock.replace(
    /(\[\[package\]\]\r?\nname = "FlashVoice"\r?\nversion = ")([^"]+)(")/,
    `$1${newVersion}$3`
  );

  const resolve = relativePath => path.join(rootDir, relativePath);
  fs.writeFileSync(resolve(PROJECT_FILES.packageJson), `${JSON.stringify(project.packageJson, null, 2)}\n`);
  fs.writeFileSync(resolve(PROJECT_FILES.tauriConfig), `${JSON.stringify(project.tauriConfig, null, 2)}\n`);
  fs.writeFileSync(resolve(PROJECT_FILES.cargoManifest), nextManifest);
  fs.writeFileSync(resolve(PROJECT_FILES.cargoLock), nextLock);

  return { currentVersion, newVersion };
}

function main(args = process.argv.slice(2)) {
  if (args[0] === '--check') {
    const version = checkProjectVersion();
    console.info(`FlashVoice version consistency check passed: ${version}`);
    return;
  }

  const newVersion = args[0];
  if (!newVersion) {
    throw new Error('Usage: pnpm bump <x.y.z or x.y.z-prerelease>, or pnpm version:check');
  }

  const result = updateProjectVersion(newVersion);
  console.info(`FlashVoice version updated: ${result.currentVersion} -> ${result.newVersion}`);
}

// The CLI entry point always lives in the repository scripts directory. Avoiding URL conversion keeps this module
// directly importable by Vitest.
const isMainModule = process.argv[1]?.endsWith(path.join('scripts', 'bump-version.js'));
if (isMainModule) {
  try {
    main();
  } catch (error) {
    console.error(error instanceof Error ? error.message : error);
    process.exitCode = 1;
  }
}
