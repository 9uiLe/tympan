# CLI

`tympan` のコマンド、オプション、終了コード。イベントの形は [events.md](events.md)、描画結果は [rendering.md](rendering.md) を参照する。

ヘルプは `tympan --help`、バージョンは `tympan --version`（`tympan 0.1.0`）で表示する。使い方の誤りは終了コード 2 になる。

## 起動

```text
tympan [オプション]                  パイプした NDJSON を描画する
tympan [オプション] run [runオプション] -- コマンド [引数...]
tympan [オプション] validate --exit-code 終了コード [ファイル]
tympan [オプション] text [--source stdout|stderr]
```

標準入力が端末で、コマンドもパイプもないときは使い方を表示して 2 で終わる。

共通オプションはコマンドの前でも後でも指定できる。

| オプション | 意味 |
|---|---|
| `--mode rich\|plain\|ascii` | 表示モード |
| `--color auto\|always\|never` | 色の付け方。既定は `auto` |
| `-v`, `--verbose` | `debug` の `status` を表示する |
| `--warnings text\|json` | 出力時の警告の形式。既定は `text` |
| `--progress-lines` | `plain` でも `progress` を一定間隔で出す |
| `-h`, `--help` | ヘルプ |
| `-V`, `--version` | バージョン |

## run

```sh
tympan run -- ./script.sh
tympan run --record out.ndjson -- ./script.sh
```

コマンドを子プロセスとして起動し、stdout と stderr のイベントを描画する。`--` のあと、または最初のコマンド名以降は子プロセスへそのまま渡す。

- 子プロセスには `TYMPAN_PROGRESS=1` を設定する。
- `--record` は描画前の stdout 行を保存する。
- 終了コードは子プロセスのものを返す。シグナル終了は `128 + シグナル番号`。コマンドが見つからないときは 127。
- 形式の問題は stderr に警告し、終了コードは変えない。

## パイプ

```sh
./script.sh | tympan
```

標準入力の NDJSON を描画する。スクリプトの stderr は `tympan` を通らない。終了コードは入力が終わると 0 になる。スクリプトの終了コードを見るには `pipefail` を使う。

進捗の件数を出すときは、スクリプト側で `TYMPAN_PROGRESS=1` を付ける。

```sh
TYMPAN_PROGRESS=1 ./script.sh | tympan
```

## validate

```sh
./script.sh > out.ndjson
tympan validate out.ndjson --exit-code $?
tympan validate --exit-code 0 --stderr err.txt --format text out.ndjson
```

保存した NDJSON をスキーマと出力全体の規則で検証する。`--exit-code` は必須。ファイルを省略するか `-` を渡すと標準入力を読む。`--stderr` で保存した stderr も渡せる。`--format` は `json`（既定）または `text`。

JSON の結果:

```json
{
  "type": "validation_result",
  "version": "0.1",
  "valid": true,
  "schema_version": "0.1",
  "lines": 12,
  "errors": [],
  "warnings": []
}
```

各問題は `line`、`stream`、`code`、`path`、`message`、`fix`、`raw` を持つ。行全体の問題では `path` を省略することがある。

| 終了コード | 意味 |
|---|---|
| 0 | 違反なし。警告だけでも 0 |
| 1 | 違反あり |
| 2 | 使い方の誤り、入力ファイルが読めない |

スクリプトが失敗しても、出力の形式が正しければ検証は 0 を返す。直接実行したときは出力時の警告が出ないので、この検証結果を修正の手がかりにする。

## text

```sh
some-tool 2>&1 | tympan text
some-tool 2>&1 | tympan text --source stderr
```

標準入力の各行を `text` イベントに包み、JSON としてエスケープする。`--source` を付けると `source` フィールドを足す。成功時の終了コードは 0、入力を読めないときは 2。

## 出力時の警告

`tympan run` とパイプでは、形式の問題を stderr に出す。同じ `code` の警告は最初の 5 件まで表示し、最後に件数をまとめる。

テキスト形式:

```text
tympan: 警告 4行目: JSON ではない行があります
    warning: deprecated option used
    修正: そのまま見せたいテキストは {"type":"text","text":"..."} として出してください
tympan: 出力に 1 件の形式の問題があります。詳しくは tympan validate で確認できます
```

`--warnings json` では、1行1件の `output_warning` を出す。`code`、`path`、`message`、`fix` は検証結果と同じ意味である。

## 環境変数

| 変数 | 効果 |
|---|---|
| `TYMPAN_PROGRESS` | `1` のとき、スクリプトは `progress` を出してよい。`tympan run` が子プロセスに設定する |
| `NO_COLOR` | 空でないとき、色と太字などの装飾を外す |
| `CLICOLOR_FORCE` | 空でないとき、端末でなくても色を付ける |
| `CI` | 空でないとき、`--mode` 未指定なら `plain` にする |
| `COLUMNS` | 端末幅が取れないときの幅 |
| `TERM` / `LANG` / `LC_ALL` / `LC_CTYPE` | Unicode が使えるかの判定に使う |
