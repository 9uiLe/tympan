#!/usr/bin/env node
// Emit the canonical tympan 0.1 event stream used by the cross-language check.
"use strict";

const { spawnSync } = require("child_process");
const path = require("path");

function emit(event) {
  process.stdout.write(JSON.stringify(event) + "\n");
}

function main() {
  emit({ type: "schema", version: "0.1" });
  emit({ type: "section", title: "ビルド" });
  emit({ type: "status", level: "info", message: "依存関係を確認しています" });
  emit({ type: "status", level: "success", message: "設定を読み込みました" });
  emit({ type: "status", level: "debug", message: "config path: ./config.json" });
  emit({ type: "step", id: "build", state: "start", message: "コンパイル中" });
  if (process.env.TYMPAN_PROGRESS === "1") {
    emit({ type: "step", id: "build", state: "progress", current: 1, total: 2 });
    emit({ type: "step", id: "build", state: "progress", current: 2, total: 2 });
  }
  emit({
    type: "step",
    id: "build",
    state: "done",
    status: "success",
    message: "コンパイル完了",
    duration_ms: 4200,
  });
  emit({ type: "list", items: ["README.md", "src/main.rs"] });
  emit({
    type: "table",
    columns: ["ターゲット", "結果", "時間"],
    rows: [
      ["iOS", "成功", "12.3s"],
      ["macOS", "成功", "8.1s"],
    ],
  });
  emit({
    type: "kv",
    items: [
      { key: "バージョン", value: "1.4.0" },
      { key: "出力先", value: "./dist" },
    ],
  });
  const proc = spawnSync(path.join(__dirname, "external-output.sh"), {
    encoding: "utf8",
  });
  if (proc.status !== 0) {
    process.exit(proc.status ?? 1);
  }
  for (const line of proc.stdout.split(/\n/)) {
    if (line.length === 0 && proc.stdout.endsWith("\n")) {
      continue;
    }
    if (line.length === 0) {
      continue;
    }
    emit({ type: "text", text: line });
  }
  emit({ type: "summary", status: "success", message: "すべて完了しました" });
}

main();
