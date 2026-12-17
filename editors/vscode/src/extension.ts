import * as path from "node:path";
import * as vscode from "vscode";
import {
  LanguageClient,
  LanguageClientOptions,
  ServerOptions,
} from "vscode-languageclient/node";

// 薄客户端：只做「定位二进制 → 拉起 → 转发配置 → 注册命令」。判定/审核/
// 格式化/解释/计划分析全部在 liannu-lsp 服务进程里（vscode-extension 规格
// 「扩展不藏逻辑」；018：解释 SQL 走 liannu/interpret，分析查询计划走
// liannu/explainPlan，血缘走 liannu/lineage——都是服务端请求）。
export function activate(context: vscode.ExtensionContext): void {
  const configured = vscode.workspace
    .getConfiguration("liannu-lsp")
    .get<string>("server.path");
  // 随包二进制只覆盖本地打包形态；Windows 产物是 liannu-lsp.exe，平台后缀在此补齐
  // （分平台 vsix 打包是 015 的 Non-goal，远程/异平台一律走 server.path 显式指定）。
  const exe = process.platform === "win32" ? "liannu-lsp.exe" : "liannu-lsp";
  const bundled = path.join(context.extensionPath, "bin", exe);
  const command = configured && configured.length > 0 ? configured : bundled;

  const serverOptions: ServerOptions = { command, args: [] };
  const clientOptions: LanguageClientOptions = {
    documentSelector: [{ language: "sql" }],
    synchronize: {
      // .liannu.yaml / .liannu.json 变化 → didChangeWatchedFiles → 服务器重载配置重诊。
      fileEvents: vscode.workspace.createFileSystemWatcher("**/.liannu.{yaml,yml,json}"),
    },
  };
  const client = new LanguageClient("liannu-lsp", "liannu", serverOptions, clientOptions);
  context.subscriptions.push(client);
  void client.start();

  const sendToServer = (method: string, params: unknown): Promise<unknown> =>
    client.sendRequest(method, params);

  // 预览面板（Markdown 渲染；1.121 起 webview 内置 Mermaid 支持）。
  const preview = (title: string, body: string): void => {
    const panel = vscode.window.createWebviewPanel("liannuPreview", title, {
      viewColumn: vscode.ViewColumn.Beside,
    });
    panel.webview.html = `<!DOCTYPE html><html><head><meta charset="utf-8">
<style>body{font-family:var(--vscode-font-family);margin:12px}pre{white-space:pre-wrap}</style>
</head><body>${body}</body></html>`;
  };

  const escapeHtml = (text: string): string =>
    text.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");

  // 「解释 SQL」：光标语句 → liannu/interpret → Markdown 预览（语义报告 + 血缘图）。
  context.subscriptions.push(
    vscode.commands.registerCommand("liannu.explainSql", async () => {
      const editor = vscode.window.activeTextEditor;
      if (!editor) {
        void vscode.window.showErrorMessage("liannu: open a SQL file first.");
        return;
      }
      const params = {
        textDocument: client.code2ProtocolConverter.asTextDocumentIdentifier(editor.document),
        position: editor.selection.active,
      };
      const report = (await sendToServer("liannu/interpret", params)) as {
        contract_version?: string;
        verdict?: string;
        reason?: string;
        findings?: { code?: string; message?: string }[];
        lineage_mermaid?: string;
      };
      const findings = (report.findings ?? [])
        .map((f) => `<li>${escapeHtml(String(f.code ?? ""))} ${escapeHtml(String(f.message ?? ""))}</li>`)
        .join("");
      preview(
        "liannu: 解释 SQL",
        `<h2>verdict: ${escapeHtml(String(report.verdict ?? "?"))}</h2>` +
          (report.reason ? `<p>${escapeHtml(report.reason)}</p>` : "") +
          (findings ? `<ul>${findings}</ul>` : "<p>无问题项</p>") +
          `<hr><div class="mermaid">${escapeHtml(String(report.lineage_mermaid ?? ""))}</div>`,
      );
    }),
  );

  // 「分析查询计划」：收集方言/格式/版本，开一个无标题文档让用户粘贴计划载荷；
  // 元数据存 workspaceState，由 liannu.analyzePlanRun 读取并发送 liannu/explainPlan。
  const PLAN_META_KEY = "liannu.planMeta";
  context.subscriptions.push(
    vscode.commands.registerCommand("liannu.analyzePlan", async () => {
      const dialect = await vscode.window.showInputBox({
        prompt: "Dialect (postgres, mysql, sqlite, duckdb, clickhouse, oracle, mssql, snowflake, bigquery, redshift, hive, spark, databricks, teradata)",
      });
      if (!dialect) return;
      const planFormat = await vscode.window.showInputBox({
        prompt: "Plan format id (e.g. postgres-json, mysql-tree, sqlite-eqp-rows, mssql-showplan-xml)",
      });
      if (!planFormat) return;
      const planVersion = await vscode.window.showInputBox({
        prompt: "Product version (required by SQLite and text profiles; leave empty otherwise)",
      });
      await context.workspaceState.update(PLAN_META_KEY, {
        dialect,
        planFormat,
        planVersion: planVersion || undefined,
      });
      const doc = await vscode.workspace.openTextDocument({
        content:
          "Paste the plan payload below this line, save, then run: liannu: 分析查询计划（运行）\n\n",
        language: "plaintext",
      });
      await vscode.window.showTextDocument(doc);
      void vscode.window.showInformationMessage(
        "liannu: 粘贴计划载荷并保存后，运行「liannu: 分析查询计划（运行）」。",
      );
    }),
    vscode.commands.registerCommand("liannu.analyzePlanRun", async () => {
      const meta = context.workspaceState.get<{ dialect: string; planFormat: string; planVersion?: string }>(
        PLAN_META_KEY,
      );
      if (!meta) {
        void vscode.window.showErrorMessage("liannu: run「liannu: 分析查询计划」先收集方言与格式。");
        return;
      }
      const editor = vscode.window.activeTextEditor;
      if (!editor) {
        void vscode.window.showErrorMessage("liannu: 粘贴计划的无标题文档不在前台。");
        return;
      }
      const text = editor.document.getText();
      const marker = "\n\n";
      const idx = text.indexOf(marker);
      const payload = idx >= 0 ? text.slice(idx + marker.length).trim() : text.trim();
      if (!payload) {
        void vscode.window.showErrorMessage("liannu: 计划载荷为空。");
        return;
      }
      const planInput = {
        dialect: meta.dialect,
        format_id: meta.planFormat,
        product_version: meta.planVersion,
        payload,
      };
      const report = (await sendToServer("liannu/explainPlan", planInput)) as {
        status?: string;
        completeness?: string;
        findings?: { rule?: string; message?: string }[];
        error?: { code?: string; message?: string };
        skipped_rules?: { rule?: string; reason?: string }[];
      };
      const findings = (report.findings ?? [])
        .map((f) => `<li>${escapeHtml(String(f.rule ?? ""))} ${escapeHtml(String(f.message ?? ""))}</li>`)
        .join("");
      const skipped = (report.skipped_rules ?? [])
        .map((s) => `<li>${escapeHtml(String(s.rule ?? ""))}: ${escapeHtml(String(s.reason ?? ""))}</li>`)
        .join("");
      preview(
        "liannu: 查询计划分析",
        `<h2>status: ${escapeHtml(String(report.status ?? "?"))}（completeness: ${escapeHtml(
          String(report.completeness ?? "?"),
        )}）</h2>` +
          `<p>BLOCKED 表示需要复核，不是安全拦截；PASS 只表示当前规则未命中。</p>` +
          (findings ? `<ul>${findings}</ul>` : "<p>无计划发现。</p>") +
          (report.error
            ? `<p>error: ${escapeHtml(String(report.error.code ?? ""))} ${escapeHtml(
                String(report.error.message ?? ""),
              )}</p>`
            : "") +
          (skipped ? `<p>skipped:</p><ul>${skipped}</ul>` : ""),
      );
    }),
  );

  // 「查看血缘」：光标语句 → liannu/lineage → Mermaid 预览。
  const lineageOf = async (): Promise<string | undefined> => {
    const editor = vscode.window.activeTextEditor;
    if (!editor) {
      void vscode.window.showErrorMessage("liannu: open a SQL file first.");
      return undefined;
    }
    const params = {
      textDocument: client.code2ProtocolConverter.asTextDocumentIdentifier(editor.document),
      position: editor.selection.active,
    };
    const lineage = (await sendToServer("liannu/lineage", params)) as { mermaid?: string };
    return lineage.mermaid;
  };
  context.subscriptions.push(
    vscode.commands.registerCommand("liannu.showLineage", async () => {
      const mermaid = await lineageOf();
      if (mermaid === undefined) return;
      preview("liannu: 血缘图", `<div class="mermaid">${escapeHtml(mermaid)}</div>`);
    }),
    // 兜底命令「复制血缘图的源码」：预览画不出图时能拿到可渲染的 Mermaid 文本。
    vscode.commands.registerCommand("liannu.copyMermaid", async () => {
      const mermaid = await lineageOf();
      if (mermaid === undefined) return;
      await vscode.env.clipboard.writeText(mermaid);
      void vscode.window.showInformationMessage("liannu: 血缘 Mermaid 源码已复制。");
    }),
    // 「检查文件」：展示当前文件的诊断（判定 + 静态审核；服务端 push 模型）。
    vscode.commands.registerCommand("liannu.checkFile", async () => {
      const editor = vscode.window.activeTextEditor;
      if (!editor) {
        void vscode.window.showErrorMessage("liannu: open a SQL file first.");
        return;
      }
      const diagnostics = vscode.languages.getDiagnostics(editor.document.uri);
      if (diagnostics.length === 0) {
        void vscode.window.showInformationMessage("liannu: 当前文件没有诊断（判定与静态审核均无问题项）。");
        return;
      }
      const lines = diagnostics.map((d) => `- [${d.code ?? ""}] ${d.message}`).join("\n");
      preview("liannu: 检查文件", `<pre>${escapeHtml(lines)}</pre>`);
    }),
    // 「切换方言」：写入首行声明（方言确定顺序第 1 位；服务器已支持）。
    vscode.commands.registerCommand("liannu.switchDialect", async () => {
      const editor = vscode.window.activeTextEditor;
      if (!editor) {
        void vscode.window.showErrorMessage("liannu: open a SQL file first.");
        return;
      }
      const dialect = await vscode.window.showQuickPick(
        [
          "postgres", "mysql", "sqlite", "duckdb", "clickhouse", "oracle", "mssql",
          "snowflake", "bigquery", "redshift", "hive", "spark", "databricks", "teradata",
        ],
        { placeHolder: "liannu dialect" },
      );
      if (!dialect) return;
      const declaration = `-- liannu:dialect=${dialect}`;
      const firstLine = editor.document.lineAt(0).text;
      if (firstLine.startsWith("-- liannu:dialect=")) {
        await editor.edit((build) => build.replace(editor.document.lineAt(0).range, declaration));
      } else {
        await editor.edit((build) => build.insert(editor.document.positionAt(0), `${declaration}\n`));
      }
      void vscode.window.showInformationMessage(`liannu: 方言已切换为 ${dialect}。`);
    }),
  );
}

export function deactivate(): Thenable<void> | undefined {
  // LanguageClient 由 context.subscriptions 的 dispose 收口。
  return undefined;
}
