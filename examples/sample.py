#!/usr/bin/env python3
"""Emit the canonical tympan 0.1 event stream used by the cross-language check."""
from __future__ import annotations

import json
import os
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent


def emit(event: dict) -> None:
    sys.stdout.write(json.dumps(event, ensure_ascii=False, separators=(",", ":")) + "\n")
    sys.stdout.flush()


def main() -> None:
    emit({"type": "schema", "version": "0.1"})
    emit({"type": "section", "title": "ビルド"})
    emit({"type": "status", "level": "info", "message": "依存関係を確認しています"})
    emit({"type": "status", "level": "success", "message": "設定を読み込みました"})
    emit({"type": "status", "level": "debug", "message": "config path: ./config.json"})
    emit({"type": "step", "id": "build", "state": "start", "message": "コンパイル中"})
    if os.environ.get("TYMPAN_PROGRESS") == "1":
        emit({"type": "step", "id": "build", "state": "progress", "current": 1, "total": 2})
        emit({"type": "step", "id": "build", "state": "progress", "current": 2, "total": 2})
    emit(
        {
            "type": "step",
            "id": "build",
            "state": "done",
            "status": "success",
            "message": "コンパイル完了",
            "duration_ms": 4200,
        }
    )
    emit({"type": "list", "items": ["README.md", "src/main.rs"]})
    emit(
        {
            "type": "table",
            "columns": ["ターゲット", "結果", "時間"],
            "rows": [["iOS", "成功", "12.3s"], ["macOS", "成功", "8.1s"]],
        }
    )
    emit(
        {
            "type": "kv",
            "items": [
                {"key": "バージョン", "value": "1.4.0"},
                {"key": "出力先", "value": "./dist"},
            ],
        }
    )
    proc = subprocess.run(
        [str(ROOT / "external-output.sh")],
        check=True,
        capture_output=True,
        text=True,
    )
    for line in proc.stdout.splitlines():
        emit({"type": "text", "text": line})
    emit({"type": "summary", "status": "success", "message": "すべて完了しました"})


if __name__ == "__main__":
    main()
