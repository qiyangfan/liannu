import { readFileSync } from 'node:fs';
import { defineConfig, type Plugin } from 'vite';

// 把 wasm 字节内联进 bundle：规格钉死 CSP `connect-src 'none'`，运行时连同源
// fetch 都会被拦，所以初始化不允许任何网络请求——字节随 JS 一起发。
// 前提：先跑 npm run build:glue（wasm-pack）产出 dist 产物。
function inlineWasm(): Plugin {
  const virtualId = 'virtual:wasm-inline';
  const resolvedId = '\0virtual:wasm-inline';
  return {
    name: 'liannu-inline-wasm',
    resolveId(id) {
      if (id === virtualId) return resolvedId;
      return null;
    },
    load(id) {
      if (id !== resolvedId) return null;
      const bytes = readFileSync(new URL('../packages/wasm/dist/liannu_wasm_bg.wasm', import.meta.url));
      return `export default ${JSON.stringify(bytes.toString('base64'))};`;
    },
  };
}

export default defineConfig({
  // 相对 base：演练场是纯静态站，部署在文档站的子路径下也能跑
  base: './',
  plugins: [inlineWasm()],
  preview: {
    headers: {
      // 规格场景从响应头读 CSP；dev 模式不带（HMR 需要 websocket，见 design D5）
      'Content-Security-Policy':
        "default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; connect-src 'none'; base-uri 'none'; form-action 'none'",
    },
  },
});
