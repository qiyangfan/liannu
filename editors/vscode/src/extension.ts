import * as path from "node:path";
import * as vscode from "vscode";
import { LanguageClient, LanguageClientOptions, ServerOptions } from "vscode-languageclient/node";

// 薄客户端：只做「定位二进制 → 拉起 → 转发配置」。判定/审核/格式化全部在
// liannu-lsp 服务进程里（vscode-extension 规格「扩展不藏逻辑」）。
export function activate(context: vscode.ExtensionContext): void {
  const configured = vscode.workspace.getConfiguration("liannu-lsp").get<string>("server.path");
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
}

export function deactivate(): Thenable<void> | undefined {
  // LanguageClient 由 context.subscriptions 的 dispose 收口。
  return undefined;
}
