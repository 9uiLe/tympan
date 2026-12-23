# tympan

ターミナル出力を統一するデザインハーネスです。スクリプトは「何が起きたか」だけを NDJSON で伝え、見た目（記号、色、桁揃え、TTY 判定）は `tympan` が描画します。

イベントの正式な形はスキーマ `0.1` です。先頭行は `{"type":"schema","version":"0.1"}`、末尾行は `summary` です。

![rich モードで描画した成功時の出力](docs/assets/render-rich-success.png)

失敗時と `NO_COLOR` の見え方は [docs/rendering.md](docs/rendering.md) にあります。

## ビルド

```sh
cargo build --release
# または
nix build
```

実行時の直接依存は `libc`、`serde`、`serde_json`、`unicode-width` の 4 つです。CLI 引数は標準ライブラリだけで解析します。

## クイックスタート

```sh
# 人が見るとき
tympan run -- ./script.sh

# パイプ
./script.sh | tympan

# 実行後の検証
./script.sh > out.ndjson
tympan validate out.ndjson --exit-code $?

# 外部コマンドの出力を text イベントに包む
some-tool 2>&1 | tympan text
```

`examples/` に、シェル・Python・Node.js が同じイベント列を出す短いスクリプトがあります。

```sh
export PATH="$PWD/target/release:$PATH"
tympan --mode plain run -- bash examples/sample.sh
```

## ドキュメント

| ファイル | 読む理由 |
|---|---|
| [docs/architecture.md](docs/architecture.md) | 役割分担、実行のしかた、実装の構成を知る |
| [docs/events.md](docs/events.md) | イベント `0.1` の種類、フィールド、出力全体の規則を知る |
| [docs/cli.md](docs/cli.md) | `run` / パイプ / `validate` / `text` とオプションを知る |
| [docs/rendering.md](docs/rendering.md) | 描画結果の見た目と表示モードを知る |
| [schema/event-0.1.schema.json](schema/event-0.1.schema.json) | 1行のイベントを JSON Schema で照合する |
| [AGENTS.md](AGENTS.md) | スクリプトが守る出力ルールを確認する |
| [SECURITY.md](SECURITY.md) | 脆弱性の報告手順を確認する |
