// 可分享只读链接（012 任务 2.4）：状态编码进 URL fragment（#s=...），
// fragment 不会发给服务器——SQL 不出浏览器的口径延伸到分享场景。
// 压缩用原生 CompressionStream('deflate-raw')，零依赖（ADR-0048 纯静态站口径）。

export interface ShareState {
  sql: string;
  dialect: string;
  policy: string;
}

const MAX_SHARE_STATE_BYTES = 2 * 1024 * 1024;
const MAX_SHARE_FRAGMENT_CHARS = Math.ceil(MAX_SHARE_STATE_BYTES * 4 / 3);

function bytesToBase64url(bytes: Uint8Array): string {
  let binary = '';
  for (const b of bytes) binary += String.fromCharCode(b);
  return btoa(binary).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
}

function base64urlToBytes(text: string): Uint8Array {
  const padded = text.replace(/-/g, '+').replace(/_/g, '/') + '='.repeat((4 - (text.length % 4)) % 4);
  const binary = atob(padded);
  const bytes = new Uint8Array(binary.length);
  for (let i = 0; i < binary.length; i++) bytes[i] = binary.charCodeAt(i);
  return bytes;
}

async function deflate(data: Uint8Array): Promise<Uint8Array> {
  if (typeof CompressionStream === 'undefined') {
    throw new Error('this browser does not support CompressionStream; use a current browser');
  }
  const stream = new Blob([data as BlobPart]).stream().pipeThrough(new CompressionStream('deflate-raw'));
  return new Uint8Array(await new Response(stream).arrayBuffer());
}

async function inflate(data: Uint8Array): Promise<Uint8Array> {
  if (typeof DecompressionStream === 'undefined') {
    throw new Error('this browser does not support DecompressionStream; use a current browser');
  }
  const stream = new Blob([data as BlobPart]).stream().pipeThrough(new DecompressionStream('deflate-raw'));
  const reader = stream.getReader();
  const chunks: Uint8Array[] = [];
  let size = 0;
  try {
    while (true) {
      const { done, value } = await reader.read();
      if (done || value === undefined) break;
      size += value.byteLength;
      if (size > MAX_SHARE_STATE_BYTES) {
        await reader.cancel();
        throw new Error('share state exceeds size limit');
      }
      chunks.push(value);
    }
  } finally {
    reader.releaseLock();
  }

  const bytes = new Uint8Array(size);
  let offset = 0;
  for (const chunk of chunks) {
    bytes.set(chunk, offset);
    offset += chunk.byteLength;
  }
  return bytes;
}

export async function encodeState(state: ShareState): Promise<string> {
  const json = JSON.stringify(state);
  const bytes = new TextEncoder().encode(json);
  if (bytes.byteLength > MAX_SHARE_STATE_BYTES) throw new Error('share state exceeds size limit');
  const compressed = await deflate(bytes);
  if (compressed.byteLength > MAX_SHARE_STATE_BYTES) throw new Error('share state exceeds size limit');
  return bytesToBase64url(compressed);
}

export async function decodeState(fragmentValue: string): Promise<ShareState | null> {
  try {
    if (fragmentValue.length > MAX_SHARE_FRAGMENT_CHARS) return null;
    const compressed = base64urlToBytes(fragmentValue);
    if (compressed.byteLength > MAX_SHARE_STATE_BYTES) return null;
    const bytes = await inflate(compressed);
    const state = JSON.parse(new TextDecoder().decode(bytes)) as Partial<ShareState>;
    if (typeof state.sql !== 'string' || typeof state.dialect !== 'string') return null;
    return { sql: state.sql, dialect: state.dialect, policy: typeof state.policy === 'string' ? state.policy : '' };
  } catch {
    return null;
  }
}

export async function buildHash(state: ShareState): Promise<string> {
  return `#s=${await encodeState(state)}`;
}
