#!/usr/bin/env node

/**
 * 版本同步脚本
 * 将 package.json 的版本号同步到 Tauri 和 Cargo 配置文件
 */

import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);

const ROOT_DIR = path.join(__dirname, '..');
const PACKAGE_JSON = path.join(ROOT_DIR, 'package.json');
const TAURI_CONF = path.join(ROOT_DIR, 'src-tauri', 'tauri.conf.json');
const CARGO_TOML = path.join(ROOT_DIR, 'src-tauri', 'Cargo.toml');

function main() {
  try {
    // 读取 package.json 版本
    const packageData = JSON.parse(fs.readFileSync(PACKAGE_JSON, 'utf8'));
    const version = packageData.version;

    if (!version) {
      console.error('❌ 无法从 package.json 读取版本号');
      process.exit(1);
    }

    console.log(`📦 当前版本: ${version}`);

    // 更新 tauri.conf.json
    console.log('🔄 更新 tauri.conf.json...');
    const tauriConf = JSON.parse(fs.readFileSync(TAURI_CONF, 'utf8'));
    tauriConf.version = version;
    fs.writeFileSync(TAURI_CONF, JSON.stringify(tauriConf, null, 2) + '\n', 'utf8');
    console.log('✅ tauri.conf.json 已更新');

    // 更新 Cargo.toml
    console.log('🔄 更新 Cargo.toml...');
    let cargoContent = fs.readFileSync(CARGO_TOML, 'utf8');
    cargoContent = cargoContent.replace(
      /^version\s*=\s*"[^"]*"/m,
      `version = "${version}"`
    );
    fs.writeFileSync(CARGO_TOML, cargoContent, 'utf8');
    console.log('✅ Cargo.toml 已更新');

    console.log(`\n✨ 版本同步完成: v${version}`);
    console.log('📝 已更新的文件:');
    console.log('   - src-tauri/tauri.conf.json');
    console.log('   - src-tauri/Cargo.toml');

  } catch (error) {
    console.error('❌ 版本同步失败:', error.message);
    process.exit(1);
  }
}

main();
