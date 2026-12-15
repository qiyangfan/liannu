// CSP 静态校验（012 任务 2.5）：dist 产物里不得出现任何外联引用。
// 覆盖：HTML 的 src/href、CSS 的 url()、JS 里的网络 API 与绝对地址字符串字面量。
// wasm 二进制不扫（其导入面由 liannu-wasm 的 import_guard 测试另行把守）。
// 运行：node scripts/check-csp.mjs（先 npm run build）
import { readdirSync, readFileSync, statSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const distDir = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..', 'dist');

function walk(dir) {
  const out = [];
  for (const name of readdirSync(dir)) {
    const p = path.join(dir, name);
    if (statSync(p).isDirectory()) out.push(...walk(p));
    else out.push(p);
  }
  return out;
}

const files = walk(distDir).filter((p) => /\.(html|css|js)$/.test(p));
if (files.length === 0) {
  console.error('dist 为空：先跑 npm run build');
  process.exit(1);
}

const violations = [];
for (const file of files) {
  const rel = path.relative(distDir, file);
  const text = readFileSync(file, 'utf8');
  // HTML 属性外链
  for (const m of text.matchAll(/(?:src|href)\s*=\s*["']([^"']+)["']/g)) {
    const url = m[1];
    if (/^(https?:)?\/\//.test(url) && !url.startsWith('//www.w3.org')) {
      violations.push(`${rel}: 属性外链 ${url}`);
    }
  }
  // CSS 外链资源
  if (file.endsWith('.css')) {
    for (const m of text.matchAll(/url\(\s*['"]?([^'")]+)['"]?\s*\)/g)) {
      if (/^(https?:)?\/\//.test(m[1])) violations.push(`${rel}: css url() ${m[1]}`);
    }
  }
  // JS 网络调用与绝对地址字面量
  if (file.endsWith('.js')) {
    for (const api of ['XMLHttpRequest', 'WebSocket(', 'EventSource(', 'sendBeacon(']) {
      if (text.includes(api)) violations.push(`${rel}: 网络 API ${api}`);
    }
    for (const m of text.matchAll(/fetch\(\s*[`'"]([^`'"]+)/g)) {
      if (/^https?:\/\//.test(m[1])) violations.push(`${rel}: fetch 外联 ${m[1]}`);
    }
    for (const m of text.matchAll(/["'](https?:\/\/[^"'\s]+)["']/g)) {
      // SVG 命名空间等标识符不是网络请求；本仓产物不应含任何真实外链
      if (!m[1].startsWith('http://www.w3.org')) violations.push(`${rel}: 绝对地址字面量 ${m[1]}`);
    }
  }
}

if (violations.length > 0) {
  console.error('CSP 静态校验失败：');
  for (const v of violations) console.error('  ' + v);
  process.exit(1);
}
console.log(`CSP 静态校验通过：${files.length} 个产物文件无外联引用`);
