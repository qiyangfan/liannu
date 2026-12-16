// CSP 静态校验（012 任务 2.5）：dist 产物里不得出现任何外联引用。
// 覆盖：HTML 的 src/href、CSS 的 url()、JS 里的网络 API 与绝对地址字符串字面量。
// wasm 二进制不扫（其导入面由 liannu-wasm 的 import_guard 测试另行把守）。
// 运行：node scripts/check-csp.mjs（先 npm run build）
import { readdirSync, readFileSync, statSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const distDir = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..', 'dist');

// CSP meta 的单一来源在 vite.config.ts（build 期注入 + preview 响应头共用）。
// 这里从源码提取，断言 dist 产物里 meta 存在且逐字符一致——注入是 replace，
// <head> 形态变化会静默 no-op，所以存在性与一致性都必须有守卫。
const viteConfig = readFileSync(
  new URL('../vite.config.ts', import.meta.url),
  'utf8',
);
const policyMatch = viteConfig.match(/const policy =\s*\n\s*"([^"]+)"/);
if (!policyMatch) {
  console.error('check-csp: 无法从 vite.config.ts 提取 CSP policy（形态漂移）');
  process.exit(1);
}
const cspPolicy = policyMatch[1];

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
// SVG 命名空间等 w3.org 标识符不是网络请求；属性与 JS 字面量两侧共用同一豁免。
const isW3OrgIdentifier = (url) =>
  url.startsWith('http://www.w3.org') || url.startsWith('//www.w3.org');
for (const file of files) {
  const rel = path.relative(distDir, file);
  const text = readFileSync(file, 'utf8');
  // CSP meta 存在且与 vite.config 单源一致（HTML 产物）
  if (file.endsWith('.html')) {
    const meta = text.match(
      /<meta http-equiv="Content-Security-Policy" content="([^"]+)">/,
    );
    if (!meta) violations.push(`${rel}: 缺 CSP meta`);
    else if (meta[1] !== cspPolicy) violations.push(`${rel}: CSP meta 与 vite.config 不一致`);
  }
  // HTML 属性外链
  for (const m of text.matchAll(/(?:src|href)\s*=\s*["']([^"']+)["']/g)) {
    const url = m[1];
    if (/^(https?:)?\/\//.test(url) && !isW3OrgIdentifier(url)) {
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
      if (!isW3OrgIdentifier(m[1])) violations.push(`${rel}: 绝对地址字面量 ${m[1]}`);
    }
  }
}

if (violations.length > 0) {
  console.error('CSP 静态校验失败：');
  for (const v of violations) console.error('  ' + v);
  process.exit(1);
}
console.log(`CSP 静态校验通过：${files.length} 个产物文件无外联引用`);
