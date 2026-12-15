// 血缘面板（012 任务 2.2）：edges 结构化数据自绘 SVG（设计 D5：不引图库，
// CSP 友好）。左列为来源表，右列为输出列，连线颜色区分 direct / transform / unknown。
import type { LineageEdge } from './types.ts';

const RELATION_COLOR: Record<string, string> = {
  direct: '#4ade80',
  transform: '#facc15',
  unknown: '#94a3b8',
};

export function lineageSvg(edges: LineageEdge[]): string {
  const sources = [...new Set(edges.map((e) => e.source_table ?? '（未知来源）'))];
  const targets = [...new Set(edges.map((e) => e.target))];

  const pad = 14;
  const rowH = 26;
  const nodeW = 170;
  const height = Math.max(sources.length, targets.length, 1) * rowH + pad * 2 + 24;
  const width = 620;
  const leftX = pad;
  const rightX = width - nodeW - pad;
  const bodyY = pad + 24;

  const srcY = (i: number) => bodyY + i * rowH;
  const tgtY = (i: number) => bodyY + i * rowH;

  let s = `<svg class="lineage-svg" viewBox="0 0 ${width} ${height}" xmlns="http://www.w3.org/2000/svg" role="img" aria-label="血缘图">`;
  s += `<text x="${pad}" y="${pad + 8}" fill="#8b97b8" font-size="12">来源表</text>`;
  s += `<text x="${rightX}" y="${pad + 8}" fill="#8b97b8" font-size="12">输出列</text>`;

  sources.forEach((name, i) => {
    s += `<rect x="${leftX}" y="${srcY(i)}" width="${nodeW}" height="${rowH - 8}" rx="6" fill="#1f2a44" />`;
    s += `<text x="${leftX + 10}" y="${srcY(i) + 13}" fill="#dbe4ff" font-size="12" font-family="monospace">${escapeXml(name)}</text>`;
  });
  targets.forEach((name, i) => {
    s += `<rect x="${rightX}" y="${tgtY(i)}" width="${nodeW}" height="${rowH - 8}" rx="6" fill="#0d1426" stroke="#1f2a44" />`;
    s += `<text x="${rightX + 10}" y="${tgtY(i) + 13}" fill="#dbe4ff" font-size="12" font-family="monospace">${escapeXml(name)}</text>`;
  });

  edges.forEach((e) => {
    const srcIdx = sources.indexOf(e.source_table ?? '（未知来源）');
    const tgtIdx = targets.indexOf(e.target);
    if (srcIdx < 0 || tgtIdx < 0) return;
    const x1 = leftX + nodeW;
    const y1 = srcY(srcIdx) + (rowH - 8) / 2;
    const x2 = rightX;
    const y2 = tgtY(tgtIdx) + (rowH - 8) / 2;
    const color = RELATION_COLOR[e.relation] ?? RELATION_COLOR.unknown;
    const midX = (x1 + x2) / 2;
    s += `<path d="M ${x1} ${y1} C ${midX} ${y1}, ${midX} ${y2}, ${x2} ${y2}" fill="none" stroke="${color}" stroke-width="1.6" />`;
    s += `<text x="${midX}" y="${(y1 + y2) / 2 - 4}" fill="${color}" font-size="10" text-anchor="middle">${escapeXml(e.relation)}</text>`;
  });

  s += '</svg>';
  return s;
}

function escapeXml(text: string): string {
  return text
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;');
}
