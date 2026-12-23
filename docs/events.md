# イベント仕様 0.1

スクリプトが stdout に出す NDJSON の仕様。1行が1イベントである。正式な1行の定義は [schema/event-0.1.schema.json](../schema/event-0.1.schema.json)（JSON Schema Draft 2020-12）にある。この文書は、種類、フィールド、出力全体の規則を説明する。

描画結果は [rendering.md](rendering.md)、検証コマンドは [cli.md](cli.md) を参照する。

## 出力の約束

- 1行に1つの JSON オブジェクトを書く。
- 最初の行は `{"type":"schema","version":"0.1"}` にする。
- 最後に `summary` をちょうど1つ出す。
- stdout には JSON の行だけを書く。そのまま見せたいテキストは `text` イベントにする。
- 文字列はそのまま表示する。Markdown などの記法は解釈しない。
- スキーマにないキーは付けない。
- 出力は行ごとに flush する。
- イベントは stdout に出す。stderr に書いたイベントも、`tympan run` では描画する。

## イベント一覧

| type | 意味 | 必須フィールド | 任意フィールド |
|---|---|---|---|
| `schema` | スキーマのバージョン宣言。先頭に1回 | `type`, `version` | なし |
| `status` | 1行の状態メッセージ | `type`, `level`, `message` | なし |
| `section` | 見出し | `type`, `title` | なし |
| `step` | 時間のかかる処理の開始・途中経過・終了 | `type`, `id`, `state`（`done` では `status` も必須） | `message`, `current`, `total`, `status`, `duration_ms` |
| `list` | 箇条書き | `type`, `items` | `ordered` |
| `table` | 表 | `type`, `columns`, `rows` | なし |
| `kv` | キーと値 | `type`, `items` | なし |
| `text` | そのまま見せるテキスト | `type`, `text` | `source` |
| `error` | 原因と次の行動を伴うエラー | `type`, `message` | `cause`, `next_action`, `location` |
| `summary` | 最後のまとめ | `type`, `status`（`failed` では `cause` と `next_action` も必須） | `message`, `cause`, `next_action`, `counts` |

`schema.version` は `数字.数字` の形にする。現行ツールが解釈するバージョンは `0.1` である。

### schema

```json
{"type":"schema","version":"0.1"}
```

### status

```json
{"type":"status","level":"info","message":"依存関係を確認しています"}
{"type":"status","level":"success","message":"設定を読み込みました"}
{"type":"status","level":"warn","message":"キャッシュが古いため再取得します"}
{"type":"status","level":"debug","message":"config path: ./config.json"}
```

`level` は `info` / `success` / `warn` / `error` / `debug`。`message` は空でない文字列。

### section

```json
{"type":"section","title":"ビルド"}
```

`title` は空でない文字列。

### step

```json
{"type":"step","id":"build","state":"start","message":"コンパイル中"}
{"type":"step","id":"build","state":"progress","current":12,"total":40}
{"type":"step","id":"build","state":"done","status":"success","message":"コンパイル完了","duration_ms":4200}
{"type":"step","id":"upload","state":"done","status":"failed","message":"アップロードに失敗しました"}
```

- `id` は同じ処理の `start` / `progress` / `done` を結び付ける、空でない文字列。
- `state` は `start` / `progress` / `done`。
- `done` の `status` は `success` / `failed` / `skipped`。
- `current` は 0 以上、`total` は 0 より大きい数。`duration_ms` は 0 以上の整数。

`progress` は既定では出さない。

1. 何も指定されていなければ、スクリプトは `progress` を書かない。
2. `tympan run` は子プロセスに `TYMPAN_PROGRESS=1` を設定する。スクリプトは、この値が設定されているときだけ `progress` を出す。
3. パイプでは `tympan` がスクリプトを起動しない。件数や割合を出したいときは `TYMPAN_PROGRESS=1 ./script.sh | tympan` のように指定する。
4. `progress` がなくても、`start` と `done` は出す。描画側は経過時間を表示できる。

`progress` はスキーマ上は正しいイベントなので、直接実行した出力に含まれていても検証では違反にしない。

### list

```json
{"type":"list","items":["README.md","src/main.rs"]}
{"type":"list","ordered":true,"items":["設定を確認","ビルド","アップロード"]}
```

`items` は文字列の配列。`ordered` は真偽値。

### table

```json
{"type":"table","columns":["ターゲット","結果","時間"],"rows":[["iOS","成功","12.3s"],["macOS","成功","8.1s"]]}
```

`columns` は1つ以上の文字列。各行の要素数は `columns` の数と一致させる。

### kv

```json
{"type":"kv","items":[{"key":"バージョン","value":"1.4.0"},{"key":"出力先","value":"./dist"}]}
```

各項目は空でない `key` と文字列の `value` を持つ。

### text

```json
{"type":"text","text":"warning: deprecated option used"}
{"type":"text","text":"clang: error: no such file","source":"stderr"}
```

`source` は `stdout` または `stderr`。シェルで外部コマンドの出力を包むときは `tympan text` を使う。

### error

```json
{"type":"error","message":"config.json が見つかりません","location":"./config.json","next_action":"設定ファイルを置く"}
{"type":"error","message":"アップロードに失敗しました","cause":"認証トークンの期限切れ","next_action":"login コマンドで再ログインする"}
```

`message` は空でない文字列。

### summary

```json
{"type":"summary","status":"success","message":"すべて完了しました"}
{"type":"summary","status":"failed","message":"2件中1件が失敗しました","cause":"認証トークンの期限切れ","next_action":"login コマンドで再ログインしてから再実行する","counts":{"success":1,"failed":1}}
```

`status` は `success` または `failed`。`failed` では空でない `cause` と `next_action` が必須。`counts` は `success` / `failed` / `skipped` の 0 以上の整数。

## 出力全体の規則

1行ずつでは判断できない規則。

| 規則 | 違反のコード |
|---|---|
| 最初の行は `schema` イベント | `missing_schema` |
| `schema` イベントは1回だけ | `duplicate_schema` |
| 最後のイベントは `summary` | `missing_summary` |
| `summary` は1回だけで、そのあとにイベントを出さない | `duplicate_summary` / `after_summary` |
| `step` の `progress` と `done` は、同じ `id` の `start` のあとにある | `step_without_start` |
| `step` の `start` には、同じ `id` の `done` がある | `step_without_done` |
| `table` の各行の要素数は `columns` の数と一致する | `table_row_width` |
| stdout のすべての行が JSON オブジェクト | `plain_text` / `invalid_json` / `not_object` |
| 終了コードが 0 なら `summary.status` は `success`、0 以外なら `failed` | `exit_status_mismatch` |

終了コードとの照合は、`tympan validate --exit-code` に終了コードを渡したときに行う。

## 未知のフィールドとバージョン

- 定義していないキーは検証で違反（`unknown_field`）とする。
- 先頭の `schema.version` がツールの知っている `0.1` より新しい場合、未知の `type` や未知のフィールドは違反ではなく警告（`newer_schema`）とする。
- stderr の素のテキストは違反ではなく警告（`stderr_plain_text`）とする。

1行の照合で使う主なコードは、`missing_type`、`unknown_type`、`missing_required`、`wrong_type`、`invalid_enum`、`unknown_field` である。
