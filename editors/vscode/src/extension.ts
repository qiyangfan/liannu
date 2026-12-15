import * as path from "node:path";
import * as vscode from "vscode";
import { LanguageClient, LanguageClientOptions, ServerOptions } from "vscode-languageclient/node";

// 薄客户端：只做「定位二进制 → 拉起 → 转发配置」。判定/审核/格式化全部在
// liannu-lsp 服务进程里（vscode-extension 规格「扩展不藏逻辑」）。
export function activate(context: vscode.ExtensionContext): void {
  const configured = vscode.workspace.getConfiguration("liannu-lsp").get<string>("server.path");
  const bundled = path.join(context.extensionPath, "bin", "liannu-lsp");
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
}

export function deactivate(): Thenable<void> | undefined {
  // LanguageClient 由 context.subscriptions 的 dispose 收口。
  return undefined;
}
