# ターミナル出力のルール

スクリプトの stdout には、見た目ではなくイベントだけを書く。詳細は [docs/events.md](docs/events.md)、コマンドは [docs/cli.md](docs/cli.md) を参照する。

- stdout には、1行に1つの JSON（NDJSON）だけを書く。見た目（色・記号・罫線）は付けない。
- 最初の行: `{"type":"schema","version":"0.1"}`
- 最後の行: `{"type":"summary","status":"success"}` または失敗なら
  `{"type":"summary","status":"failed","cause":"原因","next_action":"次にすること"}`
- 使える type: `status`, `section`, `step`, `list`, `table`, `kv`, `text`, `error`, `summary`
  - 状態: `{"type":"status","level":"success","message":"..."}`  `level` は `info` / `success` / `warn` / `error` / `debug`
  - 見出し: `{"type":"section","title":"..."}`
  - 時間のかかる処理: `{"type":"step","id":"x","state":"start","message":"..."}` → `{"type":"step","id":"x","state":"done","status":"success"}`
  - progress（`{"type":"step","id":"x","state":"progress","current":12,"total":40}`）は、環境変数 `TYMPAN_PROGRESS=1` が設定されているときだけ出す。既定では出さない。
  - 一覧: `{"type":"list","items":["..."]}`
  - 表: `{"type":"table","columns":["..."],"rows":[["..."]]}`
  - 詳細: `{"type":"kv","items":[{"key":"...","value":"..."}]}`
  - そのまま見せるテキスト: `{"type":"text","text":"..."}`
  - エラー: `{"type":"error","message":"...","cause":"原因","next_action":"次にすること"}`
- 普通のテキストを stdout に直接書かない。外部コマンドの出力も `text` イベントにする（シェルでは `some-tool 2>&1 | tympan text`）。
- 文字列の中の `"` と改行とバックスラッシュは JSON としてエスケープする。1イベントを複数行に分けない。
- スキーマにないキーを足さない。
- 出力したら行ごとに flush する。
- 失敗したら 0 以外で終了する。
- 実行後の確認:
  1. `./script.sh > out.ndjson` で実行し、終了コードを記録する
  2. `tympan validate out.ndjson --exit-code <終了コード>` を実行する
  3. `valid` が false なら、`errors` の `fix` に従ってスクリプトを直し、もう一度確認する
  （直接実行したときは出力時の警告が出ないので、この検証結果を警告として扱う）
- 人に見せるときは `tympan run -- ./script.sh` で実行する。
