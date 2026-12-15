// 绑定门面：演练场全部通过这一行引用绑定；在 @qiuyefei/liannu-wasm 与 @qiuyefei/liannu
// 之间互换只改这几行（wasm-binding 规格「接口面与 Node 包相同」的落点）。
// wasm 字节由 vite 插件内联（CSP connect-src 'none' 禁一切运行时请求）。
import WASM_BASE64 from 'virtual:wasm-inline';

export { default as initWasm } from '../../packages/wasm/dist/liannu_wasm.js';
export * from '../../packages/wasm/dist/liannu_wasm.js';

export function wasmBytes(): Uint8Array {
  const binary = atob(WASM_BASE64);
  const bytes = new Uint8Array(binary.length);
  for (let i = 0; i < binary.length; i++) bytes[i] = binary.charCodeAt(i);
  return bytes;
}
