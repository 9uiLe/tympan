# tympan

ターミナル出力を統一するデザインハーネスです。スクリプトは「何が起きたか」だけを NDJSON で伝え、見た目（記号、色、桁揃え、TTY 判定）は `tympan` が描画します。

設計の詳細は [docs/design-proposal-v6.md](docs/design-proposal-v6.md) を参照してください。

## ビルド

```sh
cargo build --release
# または
nix build
```

実行時の直接依存は `libc`、`serde`、`serde_json`、`unicode-width` の 4 つです。CLI 引数は標準ライブラリだけで解析します。

## 使い方

```sh
# 人が見るとき
tympan run -- ./script.sh

# パイプ
./script.sh | tympan

# 実行後の検証（AI が直接実行したあと）
./script.sh > out.ndjson
tympan validate out.ndjson --exit-code $?

# 外部コマンドの出力を text イベントに包む
some-tool 2>&1 | tympan text
```

表示モードは `--mode rich|plain|ascii`、色は `--color auto|always|never`、debug は `--verbose` で表示します。`NO_COLOR` が空でないときは色と太字などの装飾を外します。ヘルプは `tympan --help`、バージョンは `tympan --version` です。

## 表示

- `section` は `==> 見出し` として出します。
- `error` は記号なしの `エラー: メッセージ` として出します。
- `summary` の前に 20 文字の区切り線を置きます。
- `table` と `kv` は前後に空行を入れ、見出しの下に罫線を引きます。

## イベント

先頭は `{"type":"schema","version":"0.1"}`、末尾は `summary` です。正式な形は [schema/event-0.1.schema.json](schema/event-0.1.schema.json) にあります。

## 例

`examples/` に、シェル・Python・Node.js が同じイベント列を出す短いスクリプトがあります。

```sh
export PATH="$PWD/target/release:$PATH"
tympan --mode plain run -- bash examples/sample.sh
```

## セキュリティ

脆弱性は公開 Issue ではなく、[SECURITY.md](SECURITY.md) の手順で報告してください。
