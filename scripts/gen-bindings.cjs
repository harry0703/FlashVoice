#!/usr/bin/env node

const fs = require('fs');
const path = require('path');
const { execSync } = require('child_process');

function main() {
  console.log('🚀 Starting TypeScript bindings generation...\n');

  const pluginsDir = path.join('src-tauri', 'plugins');

  if (!fs.existsSync(pluginsDir)) {
    console.error(`❌ Plugins directory not found: ${pluginsDir}`);
    process.exit(1);
  }

  const plugins = findPluginsWithBindings(pluginsDir);

  if (plugins.length === 0) {
    console.log('No plugins with bindings found.');
    return;
  }

  console.log(`Found ${plugins.length} plugin(s) with bindings:`);
  plugins.forEach(plugin => {
    console.log(`  - ${plugin}`);
  });
  console.log();

  let successCount = 0;
  let failureCount = 0;

  for (const plugin of plugins) {
    if (generateBindingsForPlugin(plugin)) {
      successCount++;
    } else {
      failureCount++;
    }
    console.log();
  }

  console.log('📊 Summary:');
  console.log(`  ✅ Success: ${successCount}`);
  console.log(`  ❌ Failed: ${failureCount}`);

  if (failureCount > 0) {
    process.exit(1);
  }
}

function findPluginsWithBindings(pluginsDir) {
  const plugins = [];

  try {
    const entries = fs.readdirSync(pluginsDir, { withFileTypes: true });

    for (const entry of entries) {
      if (entry.isDirectory()) {
        const pluginName = entry.name;
        const libPath = path.join(pluginsDir, pluginName, 'src', 'lib.rs');

        if (fs.existsSync(libPath)) {
          try {
            const content = fs.readFileSync(libPath, 'utf8');
            if (content.includes('export_types')) {
              plugins.push(pluginName);
            }
          } catch (error) {
            console.warn(`⚠️ Could not read ${libPath}: ${error.message}`);
          }
        }
      }
    }
  } catch (error) {
    console.error(`❌ Error reading plugins directory: ${error.message}`);
    return [];
  }

  return plugins.sort();
}

function generateBindingsForPlugin(plugin) {
  console.log(`🔄 Generating bindings for plugin: ${plugin}`);

  const pluginPath = path.join('src-tauri', 'plugins', plugin);

  try {
    execSync('cargo test export_types', {
      cwd: pluginPath,
      stdio: 'inherit',
    });

    console.log(`✅ Successfully generated bindings for ${plugin}`);
    return true;
  } catch (error) {
    console.error(`❌ Failed to generate bindings for ${plugin}:`);
    console.error(`Error: ${error.message}`);
    return false;
  }
}

// Run the generator.
if (require.main === module) {
  main();
}

module.exports = { main, findPluginsWithBindings, generateBindingsForPlugin };
