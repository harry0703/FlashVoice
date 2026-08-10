import assert from 'node:assert/strict';
import { mkdtempSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { afterEach, describe, it } from 'node:test';
import { checkProjectVersion, updateProjectVersion } from '../../scripts/bump-version.js';

const temporaryDirectories = [];

/** Create a minimal release fixture without reading or writing the repository's real version files. */
function createProjectFixture(version = '1.2.3') {
  const rootDir = mkdtempSync(join(tmpdir(), 'flashvoice-version-'));
  temporaryDirectories.push(rootDir);

  const files = {
    'package.json': `${JSON.stringify({ name: 'flashvoice', version }, null, 2)}\n`,
    'src-tauri/tauri.conf.json': `${JSON.stringify({ productName: 'FlashVoice', version }, null, 2)}\n`,
    'src-tauri/Cargo.toml': `[package]\nname = "FlashVoice"\nversion = "${version}"\n`,
    'Cargo.lock': `[[package]]\nname = "FlashVoice"\nversion = "${version}"\n`,
  };

  for (const [relativePath, content] of Object.entries(files)) {
    const absolutePath = join(rootDir, relativePath);
    mkdirSync(dirname(absolutePath), { recursive: true });
    writeFileSync(absolutePath, content);
  }

  return rootDir;
}

afterEach(() => {
  for (const directory of temporaryDirectories.splice(0)) {
    rmSync(directory, { recursive: true, force: true });
  }
});

describe('version management script', () => {
  it('confirms that all four release sources use the same version', () => {
    assert.equal(checkProjectVersion(createProjectFixture()), '1.2.3');
  });

  it('rejects version drift', () => {
    const rootDir = createProjectFixture();
    writeFileSync(join(rootDir, 'package.json'), `${JSON.stringify({ version: '9.9.9' }, null, 2)}\n`);

    assert.throws(() => checkProjectVersion(rootDir), /Version mismatch/);
  });

  it('updates every release source in one operation', () => {
    const rootDir = createProjectFixture();

    assert.deepEqual(updateProjectVersion('2.0.0-beta.1', rootDir), {
      currentVersion: '1.2.3',
      newVersion: '2.0.0-beta.1',
    });
    assert.equal(checkProjectVersion(rootDir), '2.0.0-beta.1');
    assert.match(readFileSync(join(rootDir, 'Cargo.lock'), 'utf8'), /version = "2\.0\.0-beta\.1"/);
  });

  it('rejects versions that do not follow the release format', () => {
    const rootDir = createProjectFixture();

    assert.throws(() => updateProjectVersion('v2', rootDir), /Invalid version format/);
  });
});
