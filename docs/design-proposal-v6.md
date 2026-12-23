# ターミナル出力を統一するデザインハーネス 設計案 v6

作成日: 2026-12-23（v5 からの改訂）

## v5 からの変更点

| 変更 | 内容 | 章 |
|---|---|---|
| 残りの未決事項をすべて決定として反映 | テーマは固定（変更手段なし）、`debug` は既定で隠して `--verbose` で表示、`NO_COLOR` 時は太字などの装飾も外す、記号は幅が安定するものを試作時に実機確認して選定、配布方法は Nix（flake）とする | 5章、10章 |

## v4 からの変更点

| 変更 | 内容 | 章 |
|---|---|---|
| ツール名を `tympan` に決定 | 仮の名前 `ui` を `tympan`（活版印刷で紙を均等に押さえて綺麗に刷る枠）に置き換え。進捗用環境変数の仮名も `TYMPAN_PROGRESS` に合わせた | 全体、10章 |

## v3 からの変更点

| 変更 | 内容 | 章 |
|---|---|---|
| イベントの出力先を決定として反映 | スクリプトはイベントを基本的に stdout に出す。stderr に書かれたイベントも受け付けて描画する | 2.7章、10章 |

## v2 からの変更点

| 変更 | 内容 | 章 |
|---|---|---|
| 警告の出し方を決定として反映 | AI が `ui` を通さずに直接実行したときは出力時の警告を出さず、実行後の `ui validate` の結果を修正を促す警告として扱う。`ui` を通したときは、出力時に `ui` の stderr へ警告を出す | 0章、7章 |
| v2 の確認点 2〜8 を決定として反映 | 素のテキスト行（stdout）は違反、stderr の素のテキストは警告、未知のフィールドは違反、`summary` は最後に1つ必須で失敗時は `cause` と `next_action` も必須、`step` の `id` は必須、`hint` は `next_action` に改名、バージョンは先頭の `schema` イベントに1回、検証の終了コードは 0 / 1 / 2（警告だけなら 0） | 2章、3章、4章、6章 |
| シェル向け補助コマンド `ui text` を用意することに決定 | 外部コマンドの出力などを `text` イベントに包む。`ui to-json` は任意とし、必須にしない | 2章、8章 |
| `progress` イベントの規則を追加 | 既定では `progress` を出さない。`ui run` が進捗を求めたときだけ出す | 3章、5章、8章 |
| 未決事項を更新 | 決定した項目を外し、v1 から残っている未決の点だけを残した | 10章 |

v1〜v5 のファイルはそのまま残しています。

## v1 からの変更点（v2 で行った変更）

| 変更 | 内容 | 章 |
|---|---|---|
| AI Friendly の定義を追加 | 合意した6項目を載せ、設計をそれぞれ評価した | 1章 |
| ラップしない実行を正式に位置づけ | AI がスクリプトを直接実行する場合、出力そのものが AI Friendly である必要がある | 0章、2章 |
| 全行 JSON にする | 普通のテキストは `text` イベントとして出す。素のテキスト行は、人向けの描画では表示するが、検証では違反として扱う | 2章、3章 |
| スキーマのバージョンを出力に含める | 先頭に `schema` イベントを置く | 3章 |
| 結果を固定フィールドで表す | `summary` に成否、原因、次の行動を持たせる | 3章 |
| 正式なスキーマを追加 | JSON Schema（Draft 2020-12）で、必須フィールド、型、許される値、未知フィールドの扱いを定める | 4章 |
| 実行後の検証を追加 | `ui validate` で、保存した出力をスキーマと照合し、機械可読な結果と終了コードを返す | 6章 |
| 出力時の警告を追加 | 形式が崩れたイベントがあれば、何行目の何が問題で、どう直すかを警告として出す | 7章 |
| 壊れた行を黙って流す扱いを見直し | v1 では黙ってそのまま表示していた。v2 では表示したうえで警告する | 2章、7章 |
| 未決事項を更新 | 決定済みの項目を外し、今回の変更で生じた確認点を足した | 10章 |


## 0. 前提（これまでの決定）

- 対象は自分で作るツールだけ。git や npm など既存のサードパーティ製ツールの出力を後から整えるアダプターは作らない。
- それらのツールは、主に AI エージェントがスクリプトとして書く想定。AI が書いたスクリプトの出力が揃うように、開発体験そのものを設計する「デザインハーネス」を作る。
- 出力の形は、結果が上から下へ流れてスクロールバックに残る通常の stdout。画面全体を使う対話型 TUI ではない。対話的なプロンプトも対象外。
- 人が見るときは、共通レンダラー `tympan` が出力を描画する。
- **AI がスクリプトを実行するときは、`tympan` を通さないことが多い。** ラップせずに実行すると、NDJSON がそのまま表示される。装飾はないが内容は読め、終了コードはスクリプト自身のものになる。このため、**出力そのものが AI Friendly である必要がある**（v2 で追加）。
- 対象の言語は絞らない。どの言語からでもイベントを出せる必要がある。
- **検証は、AI がスクリプトを実行したあとに行う**（v2 で決定）。実行前の条件にはしない。
- **出力した際に警告も表示して、修正を促す**（v2 で決定）。
- **警告の出し方**（v3 で決定）: AI が `tympan` を通さずにスクリプトを直接実行したときは、出力時の警告は出ない。その場合は、実行後の `tympan validate` の結果を、修正を促す警告として扱う。`tympan` を通して実行したとき（`tympan run` またはパイプ）は、出力時に `tympan` の stderr へ警告を出す。
- **出力の形式**（v3 で決定）:
  - そのまま見せたいテキストは `text` イベントとして出す。stdout の素のテキスト行は、検証で違反とする。
  - stderr の素のテキストは、検証で違反ではなく警告とする。
  - 定義していないキー（未知のフィールド）は、検証で違反とする。
  - 最後に `summary` をちょうど1つ出す。失敗時は `cause` と `next_action` も必須とする。
  - `step` の `id` は必須とする。`error` の `hint` は `next_action` とする。
  - スキーマのバージョンは、先頭の `schema` イベントに1回だけ書く。
- **`tympan validate` の終了コード**（v3 で決定）: 違反なしは 0（警告だけでも 0）、違反ありは 1、使い方の誤りは 2。
- **補助コマンド**（v3 で決定）: シェル向けに、普通のテキスト行を `text` イベントに包む `tympan text` を用意する。既存の出力をあとから変換する `tympan to-json` は任意とし、必須にしない。
- **進捗イベント**（v3 で決定）: AI がスクリプトを直接実行するときは、`progress` イベントを出さない（3.5）。

レンダラーと検証ツールの名前は `tympan`（活版印刷で紙を均等に押さえて綺麗に刷る枠に由来）とします（v5 で決定）。

---

## 1. ゴール、非ゴール、AI Friendly の定義

### 1.1 ゴール

1. **見た目を決める場所を1か所にする。** 記号、色、インデント、折り返し、TTY かどうかの判断は、すべて共通レンダラーが持つ。スクリプト側は「何が起きたか」だけを伝える。
2. **どの言語からでも使える。** イベントは1行1件の JSON（NDJSON）で、`printf` や `echo` だけで出せる。SDK は必須にしない。
3. **AI が迷わず書ける。** AI に渡す指示は短く、イベントの種類は少なくする。
4. **あとから読み返せる。** 終わった処理の結果はスクロールバックに1行ずつ残る。途中経過だけをその場で書き換える。
5. **環境に合わせて自動で切り替わる。** 端末、パイプ、CI、`NO_COLOR`、狭い幅、日本語の混在を、レンダラーが1か所で扱う。
6. **AI がラップせずに読んでも意味が取れる。** 出力そのものが、下の AI Friendly の定義を満たす（v2 で追加）。
7. **形式の正しさを機械的に確かめられる。** キー名、必須フィールド、値の型、許される値を正式なスキーマで定め、実行後に検証できる（v2 で追加）。
8. **形式が崩れていたら、その場で分かる。** 出力時に、どこをどう直せばよいかを警告で示す（v2 で追加）。

### 1.2 非ゴール

- 既存のサードパーティ製ツールの出力を解析して整えること。
- 画面全体を占有する対話型 TUI、キー入力、選択・確認などのプロンプト。
- 実行前に出力を検査して、実行を止めたり出力を書き換えたりすること。検証は実行後に行う。
- スクリプトの処理内容そのものの正しさの検証。対象は出力の形式と、出力どうし・終了コードとの整合性まで。
- 特定の言語向けの本格的なライブラリ群。各言語の補助関数は、あれば便利という程度の位置づけにする。
- ログ収集や構造化ログ基盤との連携。

v1 では「規約違反を検出して AI に修正させる検査の仕組み」を非ゴールにしていましたが、v2 では実行後の検証と出力時の警告を設計に含めます。

### 1.3 AI Friendly な出力の定義（合意済み）

AI がレンダラーを通さずに出力を読んだとき、次を満たす出力を AI Friendly とする。

| # | 項目 | 意味 |
|---|---|---|
| 1 | 機械的に読める | すべての行が JSON で、色、記号、画面の書き換えがない |
| 2 | 意味が一意に決まる | 各行の意味が `type` で分かり、文言から推測しなくてよい |
| 3 | 形式を検証できる | キー名、必須フィールド、値の型、許される値がスキーマで定義され、適合を機械的に確認できる |
| 4 | 結果が確実に分かる | 成功か失敗か、原因、次の行動が、決まったフィールドに入っている |
| 5 | 無駄が少ない | 内容の繰り返しや装飾など、トークンを無駄にする要素がない |
| 6 | バージョンが分かる | スキーマのバージョンが出力に含まれている |

### 1.4 設計の評価

| # | 項目 | v1 | v2 以降 | v2 以降での対応 |
|---|---|---|---|---|
| 1 | 機械的に読める | 一部満たす | 満たす（スクリプトが規約に従えば） | スクリプトは stdout に JSON の行だけを出す。普通のテキストは `text` イベントにする。色や書き換えはスクリプト側では行わない。素のテキスト行が混ざった場合は、検証で違反として報告する |
| 2 | 意味が一意に決まる | おおむね満たす | 満たす | 各行は `type` で意味が決まる。素のテキスト行は `type` を持たないので、`text` イベントに置き換える |
| 3 | 形式を検証できる | 満たさない | 満たす | JSON Schema で必須フィールド、型、許される値、未知フィールドの扱いを定める。`tympan validate` で照合する |
| 4 | 結果が確実に分かる | 一部満たす | 満たす（`summary` があれば） | `summary` を最後に1つ出すことを求め、`status`、`cause`、`next_action` を固定フィールドにする。`summary` がない、または終了コードと食い違う場合は検証で報告する |
| 5 | 無駄が少ない | おおむね満たす | おおむね満たす | 装飾は出力に含めない。バージョンは先頭の1行だけに書く。既定では `progress` イベントを出さない（3.5）。`text` イベントへの包み直しで行数は少し増えるが、全行 JSON にするために必要なもの |
| 6 | バージョンが分かる | 満たさない | 満たす | 先頭の `{"type":"schema","version":"0.1"}` で示す |

「満たす（スクリプトが規約に従えば）」とした項目は、スクリプトが規約どおりに出力することが前提です。守られているかどうかは、実行後の検証（6章）と出力時の警告（7章）で確かめます。

---

## 2. アーキテクチャ

### 2.1 全体像

```
  AI が書いたスクリプト（任意の言語）
        │  stdout: NDJSON のイベントだけ（先頭は schema イベント）
        │  stderr: スクリプト自身の診断（任意）
        │
        ├──────────────► AI が直接実行して読む（ラップしない）
        │                  ・そのまま AI Friendly な JSON 列
        │                  ・終了コードはスクリプト自身のもの
        │                  ・実行後に出力を保存して tympan validate
        │
        └──────────────► 人が見るときは tympan を通す
                           tympan run -- ./script.sh
                           ・端末向けに描画（rich / plain / ascii）
                           ・形式の問題があれば警告を stderr に表示
```

役割分担は次のとおりです。

| 担当 | 決めること |
|---|---|
| スクリプト（AI が書く） | 何が起きたか。状態、進捗、結果、エラーの内容。見た目は決めない |
| イベントスキーマ | 伝えられる意味の種類と、その JSON の形。正式には JSON Schema で定める |
| レンダラー | 人にどう見せるか。記号、色、インデント、書き換え、折り返し、環境ごとの切り替え |
| 検証 | 出力がスキーマに合っているか。実行後に行う |
| 警告 | 出力時に形式の問題を知らせ、直し方を示す |
| テーマ | 記号と色の具体的な値。レンダラーの中の設定として持つ |

### 2.2 2種類の読み手

| 読み手 | 実行方法 | 読むもの | 必要な性質 |
|---|---|---|---|
| 人 | `tympan run -- ./script.sh` など、`tympan` を通す | 描画された出力 | 見やすい、あとから読み返せる |
| AI | `./script.sh` を直接実行 | スクリプトの stdout（NDJSON） | AI Friendly（1.3） |

AI が直接実行する場合、`tympan` は出力の途中に入りません。したがって、AI Friendly かどうかはスクリプトの出力そのもので決まります。`tympan` は、人が見るための描画と、実行後の検証と、（人が `tympan` を通したときの）出力時の警告を受け持ちます。AI が直接実行したときの警告をどう届けるかは 7章で扱います。

### 2.3 スクリプトがイベントを出す方法

- 1行に1つの JSON オブジェクトを stdout に書く。
- **最初の行は `{"type":"schema","version":"0.1"}` にする。**
- **最後に `summary` を1つ出す。**
- **stdout には JSON の行だけを書く。** 普通のテキストを見せたいときは `{"type":"text","text":"..."}` として出す。
- 出力は行ごとに flush する。多くの言語は、stdout がパイプにつながると行単位ではなくブロック単位でバッファするため、flush しないと進捗がまとめて遅れて届きます。
- スクリプト自身は色や記号を付けない。見た目の判断（TTY かどうかなど）もしない。

シェルの例:

```sh
printf '{"type":"schema","version":"0.1"}\n'
printf '{"type":"status","level":"success","message":"設定を読み込みました"}\n'
```

### 2.4 起動方法: ラップなし、ラップ、パイプ

**A. ラップなし（AI が実行するときの既定）**

```sh
./deploy.sh --env prod > out.ndjson
```

- スクリプトの stdout がそのまま出力になる。規約どおりなら、全行が JSON のイベント列。
- 終了コードはスクリプト自身のもの。
- 実行後、保存した `out.ndjson` を `tympan validate` で検証する（6章）。

**B. ラップ（人が見るときの既定）**

```sh
tympan run -- ./deploy.sh --env prod
```

- レンダラーがスクリプトを子プロセスとして起動し、その stdout と stderr を両方受け取る。
- 子プロセスの終了コードを、そのまま自分の終了コードとして返す。シグナルで終了した場合も同じ意味の終了コードにする（128 + シグナル番号）。出力に形式の問題があっても、この終了コードは変えない（7章）。
- 子プロセスの stdout はパイプになるので、子プロセスが「端末ではない」と判断して色を消したり flush を変えたりする。本設計ではスクリプトは色を付けないので問題にならないが、スクリプトが外部コマンドを呼ぶ場合、その外部コマンドの色付き出力が消えることがある。必要なら `tympan run --pty -- ...` のように擬似端末で起動する選択肢を将来足せる。

**C. パイプ**

```sh
./deploy.sh | tympan
```

- スクリプトの stderr はレンダラーを通らず、そのまま端末に出る。
- パイプラインの終了コードは、既定では最後のコマンド（レンダラー）のものになる。スクリプトが失敗しても 0 になりうるので、`set -o pipefail` が必要（bash/zsh）。

v1 では「既定はラップ」としましたが、v2 では読み手によって分けます。AI が実行するときはラップなし、人が見るときはラップを既定とします。

### 2.5 行の種類と扱い

v1 では、JSON でない行や壊れた行を「普通の行」として黙ってそのまま表示していました。v2 では、行を次のように分類し、問題のある行には警告を出します。

| 行の種類 | 判定 | 人向けの描画（`tympan`） | AI が直接読む場合 | 検証 |
|---|---|---|---|---|
| 正しいイベント | JSON オブジェクトで、スキーマに適合する | イベントとして描画 | そのまま読める | 適合 |
| `text` イベント | `{"type":"text","text":"..."}` | `text` の中身をそのまま表示 | `type` で「そのまま見せるテキスト」と分かる | 適合 |
| 素のテキスト行 | JSON として読めず、`{` でも始まらない | そのまま表示し、警告する | JSON でない行として見える | 違反（`plain_text`） |
| 壊れた JSON | `{` で始まるが JSON として読めない | そのまま表示し、警告する | JSON でない行として見える | 違反（`invalid_json`） |
| スキーマ違反のイベント | JSON だが、必須フィールドがない、型が違う、許されない値など | 描画できる範囲で描画し、警告する | JSON としては読めるが、意味が欠けている | 違反（種類ごとに分類） |
| 未知の `type` | JSON オブジェクトで `type` が未知 | そのまま表示し、警告する | `type` の意味が決まらない | 違反（`unknown_type`）。ただし出力のバージョンが検証ツールより新しい場合は、警告にとどめる（4.4） |
| `type` のない JSON オブジェクト | JSON オブジェクトだが `type` がない | そのまま表示し、警告する | 意味が決まらない | 違反（`missing_type`） |

- どの行も消しません。問題のある行も、内容はそのまま表示します。
- 人向けの描画では、素のテキスト行と `text` イベントの中身は、インデントや記号を付けずにそのまま出します。外部コマンドの表や差分など、すでに整っている出力を崩さないためです。
- 進行中のステップ表示（その場で書き換えている行）があるときは、いったんその行を消してから行を出し、その下に進行中の行を描き直します。

### 2.6 全行 JSON にするための方針

AI Friendly の1項目めは「すべての行が JSON」です。v1 の「JSON でない行はそのまま流す」は、これに反します。

**決定: `text` を正式なイベントにする。**

- スクリプトは、そのまま見せたいテキストを `text` イベントとして stdout に出す。
- 外部コマンドの出力を見せたい場合、スクリプトは外部コマンドの出力を受け取り、1行ずつ `text` イベントにして出す。

```json
{"type":"text","text":"warning: deprecated option used","source":"stdout"}
```

シェルで外部コマンドの出力を包む例（補助コマンドがある場合）:

```sh
some-tool 2>&1 | tympan text
```

シェル向けには、普通のテキスト行を `text` イベントに包む補助コマンド `tympan text` を用意します（決定済み）。シェルだけで JSON を正しくエスケープするのは難しいためです。ほかの言語では、各言語の JSON ライブラリで包めます（8.3）。

**採らなかった案: 読み手が `tympan` で素のテキスト行を `text` イベントに包む。**

`tympan to-json` のような変換を用意すれば、素のテキスト行が混ざった出力も全行 JSON にできます。しかし、AI がラップせずに実行する場合はこの変換を通らないので、AI が読む出力は全行 JSON になりません。そのため、出力そのものを全行 JSON にする方針を採ります。`tympan to-json` は、必要になったときに用意してもよい任意の補助とし、必須にはしません（決定済み）。

**stderr の扱い**

- AI が stdout だけを読むなら、stderr は AI Friendly の判定に影響しません。
- AI の実行環境が stdout と stderr をまとめて1つの出力として返す場合、stderr に普通のテキストがあると、全行 JSON ではなくなります。
- **決定:** スクリプトは stderr にも、できれば JSON の行だけを書く。外部コマンドの stderr も `text` イベント（`"source":"stderr"`）として出す。ただし、外部コマンドの失敗時の出力など、どうしても制御できない場合があるので、検証では stderr の素のテキストを違反ではなく警告として扱う。

### 2.7 stdout と stderr

- **イベントは stdout に出す（v4 で決定）。** 結果もイベントで表すので、イベント列がそのまま「そのスクリプトの出力」になる。
- **スクリプトの stderr** は、`tympan` を通した場合、レンダラーが行単位で受け取り、stdout と同じ分類で扱う。stderr にイベントが書かれていれば、それもイベントとして描画する。
- **レンダラーの出力先**: 描画した結果は stdout に出す。形式の問題の警告と、レンダラー自身の内部エラーは stderr に出す（7章）。
- 一般的な CLI の慣習では、進捗などの状態表示は stderr に出し、stdout はデータ用に空けることが推奨されています（[clig.dev](https://clig.dev/)）。本設計では、スクリプトの stdout 自体が構造化されたデータになるので、AI が読むデータと人に見せる内容を分ける必要がありません。

### 2.8 終了コード

| 状況 | 終了コード |
|---|---|
| ラップなしで実行 | スクリプト自身の終了コード |
| ラップで子プロセスが終了 | 子プロセスの終了コードをそのまま返す |
| ラップで子プロセスがシグナルで終了 | 128 + シグナル番号 |
| パイプで入力が終わった | 0（スクリプトの終了コードはパイプからは分からない。`pipefail` を使う） |
| `tympan` の起動引数が不正 | 2（検証の「出力が不正」と同じ値にしないよう、実装時に整理する） |
| 出力に形式の問題がある | `tympan run` や描画の終了コードは変えない。形式の問題は `tympan validate` の終了コードで表す（6章） |

スクリプトの終了コードと `summary.status` の食い違い（たとえば終了コードが 0 なのに `"status":"failed"`）は、実行後の検証で報告します（6章）。

---

## 3. イベントの種類

### 3.1 方針

- 種類は少なくする。AI が選ぶのに迷わない数に抑える。
- すべてのイベントは `type` を持つ。
- スキーマのバージョンは、先頭の `schema` イベントに1回だけ書く。各イベントには書かない（トークンを無駄にしないため）。
- 文字列はそのまま表示する。Markdown などの記法は解釈しない。
- 正式な定義は 4章の JSON Schema に置く。この章は読み物としての一覧と例。

### 3.2 イベント一覧

| type | 意味 | 必須フィールド | 任意フィールド |
|---|---|---|---|
| `schema` | スキーマのバージョン宣言。先頭に1回 | `type`, `version` | なし |
| `status` | 1行の状態メッセージ | `type`, `level`, `message` | なし |
| `section` | 見出し・区切り | `type`, `title` | なし |
| `step` | 時間のかかる処理の開始・途中経過・終了 | `type`, `id`, `state`（`done` では `status` も必須） | `message`, `current`, `total`, `status`, `duration_ms` |
| `list` | 箇条書き | `type`, `items` | `ordered` |
| `table` | 表 | `type`, `columns`, `rows` | なし |
| `kv` | キーと値の詳細表示 | `type`, `items` | なし |
| `text` | そのまま見せるテキスト（v2 で追加） | `type`, `text` | `source` |
| `error` | 原因と次の行動を伴うエラー | `type`, `message` | `cause`, `next_action`, `location` |
| `summary` | 最後のまとめ。成否、原因、次の行動 | `type`, `status`（`failed` では `cause` と `next_action` も必須） | `message`, `cause`, `next_action`, `counts` |

v1 からの変更:

- `schema` と `text` を追加しました。
- `step` の `id` を必須にしました。v1 では省略時に「直前に開始したステップ」を対象にしていましたが、どの処理の途中経過なのかを推測しなくて済むようにするためです。
- `step` の `done` では `status` を必須にしました。終わった処理が成功したかどうかを、文言から判断しなくて済むようにするためです。
- `error` の `hint` を `next_action` に改め、`cause` を足しました。「結果が確実に分かる」の「原因」と「次の行動」を、`error` と `summary` で同じ名前のフィールドにするためです。
- `summary` が `failed` のときは、`cause` と `next_action` を必須にしました。

### 3.3 例

**schema**

```json
{"type":"schema","version":"0.1"}
```

**status**

```json
{"type":"status","level":"info","message":"依存関係を確認しています"}
{"type":"status","level":"success","message":"設定を読み込みました"}
{"type":"status","level":"warn","message":"キャッシュが古いため再取得します"}
{"type":"status","level":"debug","message":"config path: ./config.json"}
```

`level` は `info` / `success` / `warn` / `error` / `debug`。

**section**

```json
{"type":"section","title":"ビルド"}
```

**step**

```json
{"type":"step","id":"build","state":"start","message":"コンパイル中"}
{"type":"step","id":"build","state":"progress","current":12,"total":40}
{"type":"step","id":"build","state":"done","status":"success","message":"コンパイル完了","duration_ms":4200}
{"type":"step","id":"upload","state":"done","status":"failed","message":"アップロードに失敗しました"}
```

- `id` は同じ処理の start / progress / done を結び付ける文字列。
- `total` があれば進捗バー、なければ経過時間つきのスピナーとして表示する。`progress` がないときは、スピナーと経過時間を表示する（3.5）。
- `done` の `status` は `success` / `failed` / `skipped`。
- `progress` は既定では出さない（3.5）。

**list**

```json
{"type":"list","items":["README.md","src/main.swift","Package.swift"]}
{"type":"list","ordered":true,"items":["設定を確認","ビルド","アップロード"]}
```

**table**

```json
{"type":"table","columns":["ターゲット","結果","時間"],"rows":[["iOS","成功","12.3s"],["macOS","成功","8.1s"]]}
```

**kv**

```json
{"type":"kv","items":[{"key":"バージョン","value":"1.4.0"},{"key":"出力先","value":"./dist"}]}
```

**text**

```json
{"type":"text","text":"warning: deprecated option used"}
{"type":"text","text":"clang: error: no such file","source":"stderr"}
```

**error**

```json
{"type":"error","message":"config.json が見つかりません","location":"./config.json","next_action":"tympan init で雛形を作成する"}
{"type":"error","message":"アップロードに失敗しました","cause":"認証トークンの期限切れ","next_action":"login コマンドで再ログインする"}
```

**summary**

```json
{"type":"summary","status":"success","message":"すべて完了しました"}
{"type":"summary","status":"failed","message":"2件中1件が失敗しました","cause":"認証トークンの期限切れ","next_action":"login コマンドで再ログインしてから再実行する","counts":{"success":1,"failed":1}}
```

### 3.4 入れないもの

- 差分（diff）、コード表示、ツリー表示。必要になったら追加する。
- プロンプト、選択。対話を扱わないため。
- 色や記号の指定。見た目はレンダラーが決めるので、スクリプトからは指定させない。

### 3.5 `progress` イベントの規則（v3 で決定）

決定は「AI がスクリプトを直接実行するときは、`progress` イベントを出さない」です。これを次の規則にします。

1. **既定では `progress` を出さない。** スクリプトは、何も指定されていなければ `progress` イベントを書きません。AI が直接実行するときは何も指定されないので、出力に `progress` は含まれません。
2. **`tympan run` が進捗を求めたときだけ出す。** `tympan run` は、子プロセスを起動するときに環境変数（仮に `TYMPAN_PROGRESS=1`）を設定します。スクリプトは、この環境変数が設定されているときだけ `progress` を出します。
3. **パイプの場合。** `./script.sh | tympan` では、`tympan` はスクリプトを起動しないので環境変数を設定できません。進捗の件数や割合を表示したいときは、人が `TYMPAN_PROGRESS=1 ./script.sh | tympan` のように指定します。
4. **`progress` がなくても、人向けの表示はできる。** `start` と `done` は常に出します。人向けの描画では、`start` から `done` までのあいだ、スピナーと経過時間を表示します。件数や割合（`12/40` など）は、`progress` があるときだけ表示します。

**前提と注意:**

- スクリプトが「AI が実行しているか、人が見ているか」を自分で判断する必要はありません。`tympan run` が環境変数で伝えるので、スクリプトはその値を見るだけです。
- 環境変数の名前 `TYMPAN_PROGRESS` は仮のものです。
- パイプで環境変数を付け忘れた場合でも、スピナーと経過時間は表示されるので、表示が壊れることはありません。
- `progress` はスキーマ上は正しいイベントなので、AI が直接実行した出力に `progress` が含まれていても、検証では違反にしません。規則を守っているかは、AI への指示で伝えます。
- スクリプトが環境変数を見て出し分ける手間が増えます。進捗の件数を人に見せる必要がないスクリプトでは、`progress` をまったく実装しなくても構いません。

---

## 4. 正式なスキーマ（JSON Schema）

### 4.1 方針

- 1行のイベントを JSON Schema Draft 2020-12 で定義する（[JSON Schema](https://json-schema.org/draft/2020-12)）。
- `type` の値ごとに定義を分け、`oneOf` でまとめる。
- 各定義で `required`（必須フィールド）、`type`（値の型）、`enum` / `const`（許される値）を定める。
- 各定義で `"additionalProperties": false` とし、定義していないキーを許さない。AI がキー名を間違えた場合（たとえば `msg` や `mesage`）を検出するためです。
- JSON Schema は1行単位の形を検証する。行の順番や対応関係など、出力全体に関わる規則は JSON Schema では表しにくいので、4.3 の「出力全体の規則」として別に定める。

### 4.2 スキーマ本体（案）

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "https://example.invalid/tympan/event-0.1.schema.json",
  "title": "tympan event schema 0.1",
  "oneOf": [
    { "$ref": "#/$defs/schema" },
    { "$ref": "#/$defs/status" },
    { "$ref": "#/$defs/section" },
    { "$ref": "#/$defs/step" },
    { "$ref": "#/$defs/list" },
    { "$ref": "#/$defs/table" },
    { "$ref": "#/$defs/kv" },
    { "$ref": "#/$defs/text" },
    { "$ref": "#/$defs/error" },
    { "$ref": "#/$defs/summary" }
  ],
  "$defs": {
    "nonEmptyString": { "type": "string", "minLength": 1 },

    "schema": {
      "type": "object",
      "required": ["type", "version"],
      "properties": {
        "type": { "const": "schema" },
        "version": { "type": "string", "pattern": "^[0-9]+\\.[0-9]+$" }
      },
      "additionalProperties": false
    },

    "status": {
      "type": "object",
      "required": ["type", "level", "message"],
      "properties": {
        "type": { "const": "status" },
        "level": { "enum": ["info", "success", "warn", "error", "debug"] },
        "message": { "$ref": "#/$defs/nonEmptyString" }
      },
      "additionalProperties": false
    },

    "section": {
      "type": "object",
      "required": ["type", "title"],
      "properties": {
        "type": { "const": "section" },
        "title": { "$ref": "#/$defs/nonEmptyString" }
      },
      "additionalProperties": false
    },

    "step": {
      "type": "object",
      "required": ["type", "id", "state"],
      "properties": {
        "type": { "const": "step" },
        "id": { "$ref": "#/$defs/nonEmptyString" },
        "state": { "enum": ["start", "progress", "done"] },
        "message": { "type": "string" },
        "current": { "type": "number", "minimum": 0 },
        "total": { "type": "number", "exclusiveMinimum": 0 },
        "status": { "enum": ["success", "failed", "skipped"] },
        "duration_ms": { "type": "integer", "minimum": 0 }
      },
      "if": { "properties": { "state": { "const": "done" } }, "required": ["state"] },
      "then": { "required": ["status"] },
      "additionalProperties": false
    },

    "list": {
      "type": "object",
      "required": ["type", "items"],
      "properties": {
        "type": { "const": "list" },
        "items": { "type": "array", "items": { "type": "string" } },
        "ordered": { "type": "boolean" }
      },
      "additionalProperties": false
    },

    "table": {
      "type": "object",
      "required": ["type", "columns", "rows"],
      "properties": {
        "type": { "const": "table" },
        "columns": { "type": "array", "items": { "type": "string" }, "minItems": 1 },
        "rows": {
          "type": "array",
          "items": { "type": "array", "items": { "type": "string" } }
        }
      },
      "additionalProperties": false
    },

    "kv": {
      "type": "object",
      "required": ["type", "items"],
      "properties": {
        "type": { "const": "kv" },
        "items": {
          "type": "array",
          "items": {
            "type": "object",
            "required": ["key", "value"],
            "properties": {
              "key": { "$ref": "#/$defs/nonEmptyString" },
              "value": { "type": "string" }
            },
            "additionalProperties": false
          }
        }
      },
      "additionalProperties": false
    },

    "text": {
      "type": "object",
      "required": ["type", "text"],
      "properties": {
        "type": { "const": "text" },
        "text": { "type": "string" },
        "source": { "enum": ["stdout", "stderr"] }
      },
      "additionalProperties": false
    },

    "error": {
      "type": "object",
      "required": ["type", "message"],
      "properties": {
        "type": { "const": "error" },
        "message": { "$ref": "#/$defs/nonEmptyString" },
        "cause": { "type": "string" },
        "next_action": { "type": "string" },
        "location": { "type": "string" }
      },
      "additionalProperties": false
    },

    "summary": {
      "type": "object",
      "required": ["type", "status"],
      "properties": {
        "type": { "const": "summary" },
        "status": { "enum": ["success", "failed"] },
        "message": { "type": "string" },
        "cause": { "$ref": "#/$defs/nonEmptyString" },
        "next_action": { "$ref": "#/$defs/nonEmptyString" },
        "counts": {
          "type": "object",
          "properties": {
            "success": { "type": "integer", "minimum": 0 },
            "failed": { "type": "integer", "minimum": 0 },
            "skipped": { "type": "integer", "minimum": 0 }
          },
          "additionalProperties": false
        }
      },
      "if": { "properties": { "status": { "const": "failed" } }, "required": ["status"] },
      "then": { "required": ["cause", "next_action"] },
      "additionalProperties": false
    }
  }
}
```

補足:

- `table` の各行の要素数が `columns` の数と一致することは、JSON Schema では表しにくいので、出力全体の規則として検証する。
- `$id` の URL は仮のもの。
- このスキーマは、JSON Schema の検証ライブラリ（Python の `jsonschema`）で確かめました。3章と8章に載せた正しい例はすべて適合し、必須フィールドの欠け、許されない値、定義していないキー、`id` のない `step`、`status` のない `done`、`cause` のない失敗の `summary` などは、いずれも不適合になりました。ただし、出力全体の規則（4.3）はこの確認に含めていません。
- `oneOf` でまとめたまま検証すると、不適合の理由が「どの定義にも当てはまらない」という形になり、何が問題かを伝えにくくなります。検証ツールは、まず `type` を読んで対応する定義を選び、その定義で照合する実装にします。こうすると、「`message` がない」「`level` の値が許されていない」のように、フィールド単位の理由を出せます。

### 4.3 出力全体の規則

1行ずつでは判断できない規則です。

| 規則 | 違反のコード（案） |
|---|---|
| 最初の空でない行は `schema` イベント | `missing_schema` |
| `schema` イベントは1回だけ | `duplicate_schema` |
| 最後のイベントは `summary` | `missing_summary` |
| `summary` は1回だけで、そのあとにイベントを出さない | `duplicate_summary` / `after_summary` |
| `step` の `progress` と `done` は、同じ `id` の `start` のあとにある | `step_without_start` |
| `step` の `start` には、同じ `id` の `done` がある（スクリプトが途中で異常終了した場合を除く） | `step_without_done` |
| `table` の各行の要素数は `columns` の数と一致する | `table_row_width` |
| すべての行が JSON オブジェクト | `plain_text` / `invalid_json` |
| 終了コードが 0 なら `summary.status` は `success`、0 以外なら `failed`（終了コードが分かる場合） | `exit_status_mismatch` |

### 4.4 未知のフィールドと、バージョンの違い

- **未知のフィールド:** 検証では違反とする（`additionalProperties: false`）。描画では、そのフィールドを無視して残りを描画する。
- v1 では「知らないフィールドは無視する。あとからフィールドを足しても古いレンダラーが壊れないようにするため」としていました。v2 では、キー名の間違いを見つけることを優先して、検証では違反にします。将来フィールドを足すときは、スキーマのバージョンを上げます。
- **出力のバージョンが検証ツールより新しい場合:** 先頭の `schema.version` が、検証ツールの知っているバージョンより新しければ、未知の `type` や未知のフィールドは違反ではなく警告（`newer_schema`）として扱う。
- **出力のバージョンが古い場合:** 検証ツールは古いバージョンのスキーマでも検証できるようにする。対応する範囲は実装時に決める。

---

## 5. 描画ルール

### 5.1 表示モード

レンダラーは起動時に環境を見て、次の3つのモードから1つを選ぶ。

| モード | 条件 | 特徴 |
|---|---|---|
| `rich` | レンダラーの stdout が端末 | 色、記号、進行中の行の書き換え |
| `plain` | stdout が端末でない（パイプ、ファイル、多くの CI） | 色なし、書き換えなし、1イベント1行以上を順番に出す |
| `ascii` | `rich` だが Unicode が使えないと判断した場合（`TERM=dumb`、ロケールが UTF-8 でないなど） | 記号を ASCII に置き換える |

判定に使う環境変数:

- `NO_COLOR`: 空でない値が設定されていれば色を付けない（[no-color.org](https://no-color.org/)）。記号と書き換えは残す。
- `CLICOLOR_FORCE`: 端末でなくても色を付ける指定。尊重する。
- `CI`: CI 上では、端末であっても書き換えを避け、`plain` に近い表示にする。CI のログはあとから読むもので、途中の書き換えは読みにくいためです。
- `COLUMNS`: 端末幅が取れないときの幅。
- モードを明示するオプション `--mode rich|plain|ascii` と、色の `--color auto|always|never` を用意する。

### 5.2 イベントごとの見た目（rich モード）

| イベント | 記号 | 色 | インデント | 例 |
|---|---|---|---|---|
| schema | なし | なし | なし | 表示しない |
| status info | `•` | 既定（記号だけ青） | 0 | `• 依存関係を確認しています` |
| status success | `✓` | 緑 | 0 | `✓ 設定を読み込みました` |
| status warn | `⚠` | 黄 | 0 | `⚠ キャッシュが古いため再取得します` |
| status error | `✗` | 赤 | 0 | `✗ 接続できませんでした` |
| status debug | `·` | 薄い色 | 0 | 既定では表示しない。`--verbose` で表示 |
| section | なし | 太字 | 0 | 前に空行を1つ置き、`ビルド` を太字で表示 |
| step start / progress | スピナー `⠋` など | シアン | 0 | `⠋ コンパイル中 12/40 2.1s` |
| step done success | `✓` | 緑 | 0 | `✓ コンパイル完了 (4.2s)` |
| step done failed | `✗` | 赤 | 0 | `✗ アップロードに失敗しました (1.0s)` |
| step done skipped | `-` | 薄い色 | 0 | `- アップロードをスキップしました` |
| list | `-` または `1.` | 既定 | 2 | `  - README.md` |
| table | 罫線なし、列を空白で揃える | 見出し行を太字 | 2 | 下記モックアップ参照 |
| kv | なし | キーを薄い色 | 2 | `  バージョン  1.4.0` |
| text | なし | なし | 0 | `text` の中身をそのまま表示 |
| error | `✗` | 赤（見出し語 `エラー`） | 0、詳細は2 | 下記参照 |
| summary | `✓` または `✗` | 緑または赤 | 0 | 前に空行を1つ置く |
| 形式に問題のある行 | なし | なし | 0 | 内容をそのまま表示。警告は stderr に出す（7章） |

error の表示例:

```
✗ エラー: config.json が見つかりません
    場所: ./config.json
    次の行動: tympan init で雛形を作成する
```

summary（失敗）の表示例:

```
✗ 2件中1件が失敗しました
    原因: 認証トークンの期限切れ
    次の行動: login コマンドで再ログインしてから再実行する
```

原則:

- **色だけに意味を持たせない。** 成功・警告・失敗は、必ず記号でも区別できるようにする。色が見えない環境や、色の区別がつきにくい人のためです。
- **記号は1種類の意味に1つ。** ツールごとに `✓` と `OK` が混ざらないようにする。
- 色は端末の標準16色（または基本8色）を使い、背景色が明るいか暗いかに依存しにくくする。

### 5.3 進行中のステップ

- `rich` モードでは、進行中のステップを画面の一番下の1行（並行している場合は複数行）に表示し、更新のたびにその行を書き換える。
- `done` が来たら、進行中の行を消して、結果の1行（`✓ コンパイル完了 (4.2s)`）を確定した行として書く。この行はスクロールバックに残る。
- 同時に複数のステップが進行中なら、開始順に並べて表示する。
- スクリプトが `done` を出さずに終了した場合、進行中の行を消し、`! コンパイル中 (完了が報告されませんでした)` のように残す。
- `progress` は既定では出ない（3.5）。その場合、進行中の行にはスピナーと経過時間を表示し、件数や割合は表示しない。`progress` があるときは、件数や割合も表示する。

### 5.4 plain モード（非 TTY、パイプ、CI）

- 色、スピナー、行の書き換えを使わない。
- `step` は `start` で1行、`done` で1行を出す。`progress` は既定では出さない（ログが長くなるため）。必要なら `--progress-lines` で、一定間隔ごとに1行出す。
- 記号は Unicode のまま出す。ログファイルでも読めるためです。ASCII にしたい場合は `--mode ascii`。

```
> コンパイル中
✓ コンパイル完了 (4.2s)
```

### 5.5 NO_COLOR

- `NO_COLOR` が空でない値で設定されていれば、色のエスケープシーケンスを出さない。
- **決定（v6）:** `NO_COLOR` が設定されているときは、色だけでなく太字や薄い表示などの装飾もすべて外し、記号と配置だけで区別します。
- 書き換えは色ではないので、`NO_COLOR` でも `rich` モードなら行う。

### 5.6 狭い幅と折り返し

- 端末幅は、端末から取得し、取れなければ `COLUMNS`、それもなければ 80 とする。
- 幅を超えるメッセージは、表示幅で折り返し、2行目以降は本文の開始位置に揃える。

```
⚠ キャッシュが古いため再取得します。ネットワークの状態に
  よっては時間がかかることがあります
```

- 表が幅に収まらない場合は、いちばん長い列から縮めて省略記号 `…` を付ける。極端に狭い場合は、表ではなく kv の並び（1行に1項目）に切り替える。
- 進行中の行は折り返さず、幅に収まるように末尾を省略する。折り返すと、書き換え時に行数が変わって表示が崩れるためです。

### 5.7 日本語（全角文字）

- 文字数ではなく、端末上の表示幅（桁数）で揃える。漢字・かな・全角記号は2桁として扱う。
- 表や kv の桁揃えは表示幅で計算する。
- 「曖昧幅（Ambiguous）」の文字（`⚠` や `✓`、罫線など）は、環境によって1桁にも2桁にも表示される。記号は原則として、後ろに空白を1つ置いて影響を小さくする。記号の選定は試作で実際の端末を見て決める。
- 絵文字（結合絵文字を含む）の幅は端末によって差があるため、記号には使わない。

### 5.8 ascii モードの記号

| Unicode | ASCII |
|---|---|
| `✓` | `+` |
| `✗` | `x` |
| `⚠` | `!` |
| `•` | `*` |
| `·` | `.` |
| スピナー | `-`、バックスラッシュ、縦棒、`/` の4つを順に切り替える |

---
## 6. 実行後の検証

### 6.1 位置づけ

- 検証は、AI がスクリプトを実行したあとに行う。実行前の条件にはしない。
- 検証は出力を書き換えない。スクリプトの終了コードも変えない。
- 目的は、AI が「自分の書いたスクリプトの出力がスキーマに合っているか」を機械的に確かめ、合っていなければ直せるようにすること。
- **AI が `tympan` を通さずに直接実行した場合、この検証結果が、修正を促す警告の役割を果たす**（決定済み、7.4）。

### 6.2 使い方

```sh
# 1. AI がスクリプトを直接実行し、stdout と終了コードを記録する
./deploy.sh --env prod > out.ndjson
echo $?

# 2. 実行後に検証する
tympan validate out.ndjson --exit-code 0
```

- 入力は、保存した出力ファイル、または標準入力。
- `--exit-code` で、スクリプトの終了コードを渡すと、`summary.status` との食い違いも確認する。
- `--stderr err.txt` で、保存した stderr も渡せる。stderr の素のテキストは警告として扱う（2.6）。
- 人が `tympan run` で実行した場合のために、描画しながら出力を保存する `tympan run --record out.ndjson -- ./deploy.sh` を用意する案もある。保存するのは描画前のイベント列。

### 6.3 検証の流れ

1. 先頭の `schema` イベントからバージョンを読み、対応するスキーマを選ぶ。
2. 各行を分類する（2.5）。
3. JSON オブジェクトの行を、JSON Schema と照合する。
4. 出力全体の規則（4.3）を確認する。
5. 結果をまとめて出す。

### 6.4 検証結果の形式

検証結果は JSON で stdout に出す。結果の形式自体にもバージョンを付ける。

問題がなかった場合:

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

問題があった場合:

```json
{
  "type": "validation_result",
  "version": "0.1",
  "valid": false,
  "schema_version": "0.1",
  "lines": 12,
  "errors": [
    {
      "line": 4,
      "stream": "stdout",
      "code": "missing_required",
      "path": "/message",
      "message": "status に必須の message がありません",
      "fix": "\"message\" に状態を説明する文字列を追加してください",
      "raw": "{\"type\":\"status\",\"level\":\"success\"}"
    },
    {
      "line": 7,
      "stream": "stdout",
      "code": "plain_text",
      "message": "JSON ではない行があります",
      "fix": "そのまま見せたいテキストは {\"type\":\"text\",\"text\":\"...\"} として出してください",
      "raw": "warning: deprecated option used"
    },
    {
      "line": 9,
      "stream": "stdout",
      "code": "invalid_enum",
      "path": "/level",
      "message": "level の値 \"ok\" は許されていません",
      "fix": "level は info / success / warn / error / debug のいずれかにしてください",
      "raw": "{\"type\":\"status\",\"level\":\"ok\",\"message\":\"完了\"}"
    }
  ],
  "warnings": []
}
```

各問題は次のフィールドを持つ。

| フィールド | 内容 |
|---|---|
| `line` | 何行目か（1始まり） |
| `stream` | `stdout` または `stderr` |
| `code` | 問題の種類（下の表） |
| `path` | 問題のあるフィールド（JSON Pointer）。行全体の問題では省略 |
| `message` | 何が問題か |
| `fix` | どう直すか |
| `raw` | その行の元の内容 |

問題の種類（`code`）の案:

| code | 意味 |
|---|---|
| `plain_text` | JSON ではない素のテキスト行 |
| `invalid_json` | `{` で始まるが JSON として読めない |
| `not_object` | JSON だがオブジェクトではない（配列、数値など） |
| `missing_type` | `type` がない |
| `unknown_type` | `type` が未知 |
| `missing_required` | 必須フィールドがない |
| `wrong_type` | 値の型が違う |
| `invalid_enum` | 許されていない値 |
| `unknown_field` | 定義していないキーがある |
| `missing_schema` / `duplicate_schema` | `schema` イベントがない、または複数ある |
| `missing_summary` / `duplicate_summary` / `after_summary` | `summary` に関する規則違反 |
| `step_without_start` / `step_without_done` | `step` の対応関係の違反 |
| `table_row_width` | 表の行の要素数が列数と一致しない |
| `exit_status_mismatch` | 終了コードと `summary.status` が食い違う |
| `newer_schema` | 出力のバージョンが検証ツールより新しい（警告） |
| `stderr_plain_text` | stderr に素のテキストがある（警告） |

人が読む場合のために、`tympan validate --format text` で文章の形でも出せるようにする。

### 6.5 終了コードの約束

| `tympan validate` の終了コード | 意味 |
|---|---|
| 0 | 違反なし（警告だけなら 0） |
| 1 | 違反あり |
| 2 | 検証ツールの使い方の誤り、入力ファイルが読めないなど |

- スクリプトの終了コードと、検証の終了コードは別のもの。スクリプトが失敗しても出力の形式が正しければ、検証は 0 を返す。
- 警告だけで 0 にすることは決定済みです。

---

## 7. 出力時の警告

### 7.1 目的

「出力した際に警告も表示して、修正を促す」という決定を受けて、出力が出た時点で形式の問題を知らせる。警告には、次の3つを含める。

1. 何行目か
2. 何が問題か
3. どう直すか

### 7.2 警告の対象

2.5 の分類のうち、次のものを警告の対象にする。

- 素のテキスト行
- 壊れた JSON（イベントのように見える行）
- 未知の `type`、`type` のない JSON オブジェクト
- 必須フィールドがない、値の型が違う、許されていない値、定義していないキー
- 出力全体の規則の違反（`schema` がない、`summary` がないなど）。これは出力が終わった時点で判定する

v1 では、壊れた行や素のテキスト行を黙ってそのまま表示していました。v2 では、内容はそのまま表示したうえで、警告を出します。

### 7.3 警告の形

**人が読む形（stderr に出す）**

```
tympan: 警告 4行目: status に必須の "message" がありません
    {"type":"status","level":"success"}
    修正: "message" に状態を説明する文字列を追加してください
tympan: 警告 7行目: JSON ではない行があります
    warning: deprecated option used
    修正: そのまま見せたいテキストは {"type":"text","text":"..."} として出してください
tympan: 警告: summary イベントがありません
    修正: 最後に {"type":"summary","status":"success"} または失敗の内容を出してください
tympan: 出力に 3 件の形式の問題があります。詳しくは tympan validate で確認できます
```

**機械が読む形（`--warnings json` のとき）**

```json
{"type":"output_warning","version":"0.1","line":4,"stream":"stdout","code":"missing_required","path":"/message","message":"status に必須の message がありません","fix":"\"message\" に状態を説明する文字列を追加してください"}
```

警告の `code`、`path`、`message`、`fix` は、検証結果（6.4）と同じ意味にする。出力時の警告と実行後の検証で、同じ問題が同じ言葉で報告されるようにするためです。

### 7.4 どこに警告が出るか

| 実行のしかた | 警告が出るか | どこに出るか |
|---|---|---|
| 人が `tympan run -- ./script.sh` で実行 | 出る | `tympan` の stderr。描画結果（stdout）には混ぜない |
| 人が `./script.sh \| tympan` で実行 | 出る | `tympan` の stderr |
| AI が `./script.sh` を直接実行 | **出ない** | `tympan` が途中に入らないため |

**決定した方針**

- **AI が `tympan` を通さずに直接実行したとき:** 出力時の警告は出ない。`tympan` が出力の途中に入らないためです。この場合は、実行後の `tympan validate` の結果を、修正を促す警告として扱う。検証結果には、何行目か、何が問題か、どう直すかが入っているので、警告と同じ役割を果たす。
- **`tympan` を通して実行したとき（`tympan run` またはパイプ）:** 出力時に、形式の問題を `tympan` の stderr へ警告として出す。

v2 で挙げていた、補助コマンドがその場で警告する案や、スクリプト自身に確かめさせる案は採りません。

### 7.5 stdout を汚さないこと

- 警告は `tympan` の stderr に出す。描画結果の stdout には混ぜない。
- AI が直接読む stdout には、警告を一切書き込まない。スクリプトの出力をそのまま保つ。
- スクリプト自身が警告を stdout に書くことも求めない。
- 人が `tympan` の stdout をファイルに保存しても、警告は混ざらない。

### 7.6 警告と終了コード

- 警告が出ても、`tympan run` は子プロセスの終了コードをそのまま返す。
- 形式の問題によって終了コードを変えると、スクリプト自体の失敗と区別できなくなるためです。
- 形式の問題を終了コードで知りたい場合は、実行後に `tympan validate` を使う。

### 7.7 警告の量が多くなる場合

- 同じ種類の問題が大量に出ると、警告だけで画面が埋まる。
- **提案:** 同じ `code` の警告は最初の数件（たとえば5件）まで表示し、残りは件数だけを最後にまとめる。すべて見たい場合は `tympan validate` を使う。

---

## 8. AI が書くときの開発体験

### 8.1 考え方

- AI に求めるのは「意味をイベントで出す」こと。見た目のルールを AI に守らせる必要はない。
- v1 では、出力を揃えられなかったときの責任をハーネス側で吸収する方向にし、JSON でない行や壊れた JSON を黙って流していました。v2 では、内容は消さずに表示しますが、問題は警告と検証で AI に伝え、修正を促します。
- AI に渡す指示は短くする。詳しい規則は JSON Schema に置き、指示文からは参照する。

### 8.2 AI に渡す指示（AGENTS.md やスキルに入れる短い文面の案）

```markdown
## ターミナル出力のルール

- stdout には、1行に1つの JSON（NDJSON）だけを書く。見た目（色・記号・罫線）は付けない。
- 最初の行: {"type":"schema","version":"0.1"}
- 最後の行: {"type":"summary","status":"success"} または失敗なら
  {"type":"summary","status":"failed","cause":"原因","next_action":"次にすること"}
- 使える type: status, section, step, list, table, kv, text, error, summary
  - 状態: {"type":"status","level":"success","message":"..."}  level は info / success / warn / error / debug
  - 見出し: {"type":"section","title":"..."}
  - 時間のかかる処理: {"type":"step","id":"x","state":"start","message":"..."} → {"type":"step","id":"x","state":"done","status":"success"}
  - progress（{"type":"step","id":"x","state":"progress","current":12,"total":40}）は、環境変数 TYMPAN_PROGRESS=1 が設定されているときだけ出す。既定では出さない。
  - 一覧: {"type":"list","items":["..."]}
  - 表: {"type":"table","columns":["..."],"rows":[["..."]]}
  - 詳細: {"type":"kv","items":[{"key":"...","value":"..."}]}
  - そのまま見せるテキスト: {"type":"text","text":"..."}
  - エラー: {"type":"error","message":"...","cause":"原因","next_action":"次にすること"}
- 普通のテキストを stdout に直接書かない。外部コマンドの出力も text イベントにする（シェルでは some-tool 2>&1 | tympan text）。
- 文字列の中の " と改行とバックスラッシュは JSON としてエスケープする。1イベントを複数行に分けない。
- スキーマにないキーを足さない。
- 出力したら行ごとに flush する。
- 失敗したら 0 以外で終了する。
- 実行後の確認:
  1. ./script.sh > out.ndjson で実行し、終了コードを記録する
  2. tympan validate out.ndjson --exit-code <終了コード> を実行する
  3. valid が false なら、errors の fix に従ってスクリプトを直し、もう一度確認する
  （直接実行したときは出力時の警告が出ないので、この検証結果を警告として扱う）
- 人に見せるときは tympan run -- ./script.sh で実行する。
```

あわせて、JSON Schema のファイルと、各イベントの描画例（5章の表）を参照できるようにすると、AI がキー名や許される値を確かめやすくなります。

### 8.3 各言語の小さな補助（任意）

SDK は必須にしませんが、JSON のエスケープを手で書くと AI でも間違えやすいので、薄い補助関数があると安全です。

- シェル: `tympan emit status --level success --message "設定を読み込みました"` のような小さなコマンド。中で JSON のエスケープを行う。
- シェル: `some-tool 2>&1 | tympan text` で、外部コマンドの出力を `text` イベントに包む。`tympan text` は用意することが決まっています。
- Python / Node / Swift など: 標準の JSON ライブラリで1行書くだけで済むので、数行の関数で足りる。

補助がなくても、`printf` で出せることを前提にします。

### 8.4 AI がスクリプトを書いたあとの流れ（案）

```
1. AI がスクリプトを書く
2. AI が ./script.sh > out.ndjson で直接実行し、終了コードを記録する
3. AI が out.ndjson を読み、結果（summary）を確認する
4. AI が tympan validate out.ndjson --exit-code <終了コード> を実行する
5. valid が false なら、errors の line / message / fix を見てスクリプトを直す
6. 2〜5 を valid が true になるまで繰り返す
7. 人が tympan run -- ./script.sh で見た目を確認する
```

### 8.5 出力の前後比較（モックアップ）

**AI が書いたスクリプトが出すもの（ラップせずに実行した場合。AI はこれを読む）**

```
{"type":"schema","version":"0.1"}
{"type":"section","title":"ビルド"}
{"type":"status","level":"info","message":"依存関係を確認しています"}
{"type":"step","id":"build","state":"start","message":"コンパイル中"}
{"type":"step","id":"build","state":"done","status":"success","message":"コンパイル完了","duration_ms":4200}
{"type":"text","text":"warning: deprecated option used"}
{"type":"table","columns":["ターゲット","結果","時間"],"rows":[["iOS","成功","12.3s"],["macOS","成功","8.1s"]]}
{"type":"step","id":"upload","state":"start","message":"アップロード中"}
{"type":"step","id":"upload","state":"done","status":"failed","message":"アップロードに失敗しました","duration_ms":1000}
{"type":"error","message":"アップロードに失敗しました","cause":"認証トークンの期限切れ","next_action":"login コマンドで再ログインする"}
{"type":"summary","status":"failed","message":"2件中1件が失敗しました","cause":"認証トークンの期限切れ","next_action":"login コマンドで再ログインしてから再実行する","counts":{"success":1,"failed":1}}
```

全行が JSON で、先頭にバージョンがあり、最後の `summary` に成否、原因、次の行動が入っています。直接実行なので、`progress` イベントは含まれていません。

**`tympan run --` で表示したもの（rich モード、終了後。スクロールバックに残る内容）**

```
ビルド

• 依存関係を確認しています
✓ コンパイル完了 (4.2s)
warning: deprecated option used
  ターゲット  結果  時間
  iOS         成功  12.3s
  macOS       成功  8.1s
✗ アップロードに失敗しました (1.0s)
✗ エラー: アップロードに失敗しました
    原因: 認証トークンの期限切れ
    次の行動: login コマンドで再ログインする

✗ 2件中1件が失敗しました
    原因: 認証トークンの期限切れ
    次の行動: login コマンドで再ログインしてから再実行する
```

**形式が崩れた出力の例（スクリプトが出したもの）**

```
{"type":"section","title":"ビルド"}
{"type":"status","level":"success"}
{"type":"step","state":"start","message":"コンパイル中"}
warning: deprecated option used
{"type":"status","level":"ok","message":"完了"}
{"type":"summary","status":"failed","message":"失敗しました"}
```

**`tympan run --` で表示したもの（stdout）と警告（stderr）**

stdout（描画結果）:

```
ビルド

{"type":"status","level":"success"}
⠋ コンパイル中
warning: deprecated option used
{"type":"status","level":"ok","message":"完了"}

✗ 失敗しました
```

stderr（警告）:

```
tympan: 警告 1行目の前: 先頭に schema イベントがありません
    修正: 最初の行に {"type":"schema","version":"0.1"} を出してください
tympan: 警告 2行目: status に必須の "message" がありません
    {"type":"status","level":"success"}
    修正: "message" に状態を説明する文字列を追加してください
tympan: 警告 3行目: step に必須の "id" がありません
    {"type":"step","state":"start","message":"コンパイル中"}
    修正: "id" に処理を識別する文字列を追加してください
tympan: 警告 4行目: JSON ではない行があります
    warning: deprecated option used
    修正: そのまま見せたいテキストは {"type":"text","text":"..."} として出してください
tympan: 警告 5行目: level の値 "ok" は許されていません
    {"type":"status","level":"ok","message":"完了"}
    修正: level は info / success / warn / error / debug のいずれかにしてください
tympan: 警告 6行目: summary が failed ですが、"cause" と "next_action" がありません
    修正: 失敗の原因を "cause" に、次にすることを "next_action" に書いてください
tympan: 出力に 6 件の形式の問題があります。詳しくは tympan validate で確認できます
```

上の例では、進行中のステップ表示が残っています。`id` がない `step` をどう描画するかは試作で決めます。

**実行後の `tympan validate` の結果（抜粋）**

```json
{
  "type": "validation_result",
  "version": "0.1",
  "valid": false,
  "schema_version": null,
  "lines": 6,
  "errors": [
    {"line": 1, "stream": "stdout", "code": "missing_schema", "message": "先頭に schema イベントがありません", "fix": "最初の行に {\"type\":\"schema\",\"version\":\"0.1\"} を出してください"},
    {"line": 2, "stream": "stdout", "code": "missing_required", "path": "/message", "message": "status に必須の message がありません", "fix": "\"message\" に状態を説明する文字列を追加してください"},
    {"line": 4, "stream": "stdout", "code": "plain_text", "message": "JSON ではない行があります", "fix": "そのまま見せたいテキストは {\"type\":\"text\",\"text\":\"...\"} として出してください"}
  ],
  "warnings": []
}
```

**比較: ハーネスがない場合に AI が書きがちな出力**

```
=== Build ===
[INFO] checking dependencies...
Building... done! (4.2 sec)
warning: deprecated option used
iOS: OK (12.3s) / macOS: OK (8.1s)
Upload failed :(
ERROR: token expired. please login again
Finished with errors
```

同じ意味でも、見出し、状態、結果の書き方がスクリプトごとに変わります。成功か失敗か、原因、次の行動も、文言から読み取る必要があります。

---
## 9. レンダラーの技術比較

### 9.1 レンダラーに必要なこと

1. 単一バイナリとして配れる。スクリプトを書く環境（macOS が中心、CI では Linux）に、追加のランタイムなしで置ける。
2. 起動が速い。短いスクリプトのたびに起動されるため。
3. 標準入力や子プロセスの出力を行単位で読み、すぐ描画できる（ストリーミング）。
4. 進行中の行を書き換えられる。
5. 表示幅を、日本語の全角文字を含めて正しく計算できる。
6. TTY、`NO_COLOR`、CI を判定できる。
7. 子プロセスを起動し、stdout と stderr を分けて受け取り、終了コードやシグナルを扱える。
8. 龍弥さんが読んだり直したりしやすい。

今回は画面全体を使う TUI ではないので、bubbletea や ratatui のような full-screen 向けフレームワークは必須ではありません。必要なのは、行の書き換え、色、表示幅の計算です。参考までに、ratatui には画面全体ではなく通常の出力の中に描画領域を置く inline viewport もあります（[ratatui Viewport](https://docs.rs/ratatui/latest/ratatui/enum.Viewport.html)）。

### 9.2 比較表

| 観点 | Rust | Go | TypeScript（Bun 単一バイナリ） | Python | Swift |
|---|---|---|---|---|---|
| 単一バイナリ配布 | できる。musl で静的リンクもしやすい | できる。標準で静的に近い単一バイナリ | できる。`bun build --compile` でランタイムごと1ファイルにする（[Bun single-file executable](https://bun.com/docs/compiler/executables)） | 標準では不可。PyInstaller で固められるが、固めた OS ごとに実行が必要（[PyInstaller](https://pyinstaller.org/en/stable/operating-mode.html)） | macOS は可。Linux は Static Linux SDK で静的リンクできる（[Swift Static Linux SDK](https://www.swift.org/documentation/articles/static-linux-getting-started.html)） |
| バイナリサイズ | 小さい傾向 | 中程度 | 大きい。ランタイムを含むため | 大きい。インタプリタを含むため | 中〜大。ランタイムを含むため |
| 起動時間 | 速い傾向 | 速い傾向 | Bun は bytecode 化で起動を速くできるが、ネイティブより不利になりやすい（同上） | インタプリタ起動の分だけ不利 | 速い傾向 |
| クロスビルド | ターゲット追加が必要。クロス用ツールを使うこともある | `GOOS` / `GOARCH` の指定だけで容易（[Go cross-compiling](https://opensource.com/article/21/1/go-cross-compiling)） | `--target` で Linux / macOS / Windows 向けに出せる（Bun 同上） | クロスビルド不可（同上） | Linux 向けは Static Linux SDK で可 |
| JSON のストリーミング | `serde_json` の `StreamDeserializer` で連続する JSON を読める（[docs](https://docs.rs/serde_json/latest/serde_json/struct.StreamDeserializer.html)）。行単位で読むなら標準ライブラリで足りる | `encoding/json` の `Decoder` で連続する JSON を読める（[pkg.go.dev](https://pkg.go.dev/encoding/json)） | 標準の JSON 機能で足りる | 標準の `json` で足りる | `Codable` と `JSONDecoder` で足りる |
| 進捗・行の書き換え | `indicatif`（進捗バー、スピナー、複数バーの `MultiProgress`。既定で stderr に描き、非端末では隠れる）（[docs](https://docs.rs/indicatif/latest/indicatif/)） | `bubbles` の progress / spinner があるが Bubble Tea 向け（[bubbles progress](https://pkg.go.dev/github.com/charmbracelet/bubbles/progress)）。単純な書き換えなら ANSI を直接出す | ライブラリはあるが、行の書き換えは ANSI を直接出すのが単純 | `rich` に進捗表示がある（[Rich](https://rich.readthedocs.io/en/stable/reference/console.html)） | 定番の進捗ライブラリは少なく、自前実装になりやすい |
| 表示幅（全角） | `unicode-width`。Unicode Annex #11 に基づき、CJK 向けの `width_cjk` もある（[docs](https://docs.rs/unicode-width/latest/unicode_width/)）。`console` にも `measure_text_width` がある（[docs](https://docs.rs/console/latest/console/)） | lipgloss などで扱える | `Bun.stringWidth` が ANSI、絵文字、全角文字を考慮した桁数を返す（[Bun docs](https://bun.com/docs/runtime/utils)） | `rich` などが扱う | 標準にはなく、自前か外部ライブラリ |
| 色・環境判定 | `anstyle-query` が `NO_COLOR`、`CLICOLOR_FORCE`、CI 判定、端末の色対応を調べる（[docs](https://docs.rs/anstyle-query/latest/anstyle_query/)） | lipgloss v2（2026-02-24 公開）は環境に応じて色を落とす処理を持ち、stderr を基準にした判定もできる（[lipgloss v2.0.0](https://github.com/charmbracelet/lipgloss/releases/tag/v2.0.0)） | 自前で判定する | `rich` が判定する | 自前で判定する |
| 龍弥さんにとっての扱いやすさ | 学習コストはある。ただし AI に書かせる前提なら負担は小さい | Rust より読みやすい。CLI の実例が多い | 読みやすい | 読みやすい | いちばん慣れている |

表の「傾向」と書いた項目は一般的な性質で、今回の用途での実測はしていません。試作で起動時間とバイナリサイズを測るのが確実です。

### 9.3 各候補の評価

**Rust**
- 必要な部品が揃っている。進捗表示（indicatif）、表示幅（unicode-width）、環境判定（anstyle-query）、JSON（serde_json）。
- 単一バイナリで小さく速い。
- クロスビルドは Go ほど簡単ではないが、配布用のツール（旧 cargo-dist、現在の [dist](https://axo-blog.pages.dev/2024/10/new-name)）で複数プラットフォーム向けのビルドをまとめられる。
- 弱点は、龍弥さんにとって読み書きの負担が Rust 自体にあること。

**Go**
- クロスビルドが最も簡単で、単一バイナリも作りやすい。
- lipgloss v2 は色とスタイルの扱いが充実している。bubbletea も同日に v2.0.0 が出ています（[bubbletea v2.0.0](https://github.com/charmbracelet/bubbletea/releases/tag/v2.0.0)）が、今回は full-screen を使わないので必須ではない。
- 進捗の書き換えは、ライブラリに頼らず ANSI を直接出す形でも十分小さい。
- Rust に近い候補で、保守のしやすさを重視するなら有力。

**TypeScript（Bun）**
- `--compile` で単一バイナリになり、`--target` でクロスビルドできる。`Bun.stringWidth` が表示幅を扱える。
- ランタイムを含むためバイナリが大きく、起動もネイティブより不利になりやすい。毎回起動されるレンダラーには少し向かない。
- ink のような React ベースの端末ライブラリは対話型の用途が中心で、今回の streaming 出力には大げさ。

**Python**
- rich は表示機能が豊富だが、配布に Python か PyInstaller が必要で、クロスビルドもできない。どの環境にも置くハーネスには向かない。

**Swift**
- 龍弥さんがいちばん慣れていて、macOS では自然に配れる。Linux も Static Linux SDK で静的バイナリにできる。
- ただし、端末向けの進捗表示や表示幅計算の定番ライブラリが少なく、自前実装が増えやすい。Static Linux SDK では動的リンクが使えない制約もある。

### 9.4 推奨: Rust

理由:

1. **表示の正しさに関わる部品が揃っている。** 日本語の表示幅（unicode-width）、進捗の書き換え（indicatif）、`NO_COLOR` や CI の判定（anstyle-query）が、それぞれ実績のあるライブラリで用意されている。
2. **配布しやすい。** 単一バイナリで、小さく、起動も速い傾向がある。毎回起動されるハーネスに向いている。
3. **書き手の負担は AI が引き受けられる。** スクリプトを AI が書くのと同じように、レンダラーの実装や修正も AI に任せられる。龍弥さんは、描画結果の見た目を見て判断すればよい。
4. **幅や書き換えの細部を制御しやすい。** 進行中の行と普通の行が混ざるときの制御など、細かい端末操作を扱う必要がある。

次点は Go です。龍弥さん自身がレンダラーを読み書きする比重が大きい場合や、クロスビルドの手軽さを優先する場合は、Go でも設計は変わりません。スキーマと描画ルールは言語に依存しないためです。

---

## 10. 未決事項・リスクと次の一歩

### 10.1 v2 の確認点の結果（すべて決定済み）

| # | 確認点 | 決定 |
|---|---|---|
| 1 | AI が直接実行したときの警告 | AI が `tympan` を通さずに直接実行したときは出力時の警告を出さない。その場合は、実行後の `tympan validate` の結果を修正を促す警告として扱う。`tympan` を通したとき（`tympan run` またはパイプ）は、出力時に `tympan` の stderr へ警告を出す |
| 2 | 素のテキスト行の扱い | そのまま見せたいテキストは `text` イベントとして出す。stdout の素のテキスト行は検証で違反とする |
| 3 | stderr の扱い | stderr の素のテキストは、検証で違反ではなく警告とする |
| 4 | 未知のフィールド | 検証で違反とする |
| 5 | `summary` の必須化 | 最後に `summary` をちょうど1つ出す。失敗時は `cause` と `next_action` も必須とする |
| 6 | `step` の `id` と `hint` | `step` の `id` は必須とする。`error` の `hint` は `next_action` に改める |
| 7 | バージョンの書き方 | 先頭の `schema` イベントに1回だけ書く |
| 8 | 検証の終了コード | 違反なしは 0（警告だけでも 0）、違反ありは 1、使い方の誤りは 2 |
| 9 | `text` イベントに包む補助 | シェル向けの `tympan text` を用意する。`tympan to-json` は任意とし、必須にしない |
| 10 | 進捗イベントの量 | AI がスクリプトを直接実行するときは `progress` イベントを出さない。規則は 3.5 |

### 10.2 v4〜v6 で決定した項目

| 項目 | 決定 |
|---|---|
| ツール名 | `tympan`（v5 で決定） |
| イベントの出力先 | stdout を基本とし、stderr に書かれたイベントも受け付けて描画する（v4 で決定） |
| テーマの変更手段 | 不要。記号と色はレンダラー内で固定する（v6 で決定） |
| `debug` の扱い | 既定では表示せず、`--verbose` 指定時のみ表示する（v6 で決定） |
| `NO_COLOR` 時の装飾 | 色だけでなく太字などの装飾もすべて外し、記号と配置で区別する（v6 で決定） |
| 記号の選定方針 | 幅が安定しやすい記号を使い、試作時に実機端末（Terminal.app、iTerm2、Ghostty など）で表示幅を確認して確定する（`ascii` モード用フォールバックあり）（v6 で決定） |
| 配布方法 | Nix（`flake.nix`）で配布する（v6 で決定） |

設計上の未決事項はすべて決まりました。実装時の確認事項として残っているのは、実機端末での具体的な記号の選定と、進捗を求める環境変数名（仮に `TYMPAN_PROGRESS`）の確定だけです。

### 10.3 リスク

- **flush 忘れ。** スクリプトが flush しないと、進捗が遅れてまとめて表示される。AI への指示に書くが、言語によって既定のバッファ動作が違うので、試作で主要な言語を確認する。
- **外部コマンドの出力。** スクリプトが外部コマンドを呼ぶとき、その出力を `text` イベントに包み忘れると、素のテキスト行が混ざる。補助コマンドで包みやすくする。
- **シェルでの JSON エスケープ。** シェルだけで `text` イベントを作ると、引用符やバックスラッシュの扱いで壊れやすい。
- **誤判定。** 普通の出力がたまたま `{` で始まり、既知の `type` を持つ JSON だと、イベントとして扱われてしまう。可能性は低いが、必要なら接頭辞（Nix の `@nix ` のような）を導入する余地を残す。
- **警告の多さ。** 問題が多い出力では警告が大量に出る。7.7 のように件数を制限する。
- **検証を忘れる。** 実行後の検証は AI が自分で行う前提なので、AI への指示に検証の手順を必ず入れる必要がある。
- **進行中の行と普通の行の混在。** 進行中の表示と `text` イベントが混ざると、見た目が崩れることがある。
- **並行出力。** スクリプトが複数プロセスから同時に書くと、行が途中で混ざることがある。1行が PIPE_BUF（多くの環境で 4096 バイト）を超えると、書き込みが分割されうる。
- **曖昧幅の文字と絵文字。** 端末やフォントによって桁数が変わり、桁揃えが崩れることがある。
- **Windows。** 今回の主な対象ではないが、対応する場合は ANSI の扱いが異なる。
- **スキーマの変更。** イベントを変えると、AI への指示と JSON Schema の両方を更新する必要がある。バージョンを先頭に書くことで、どのスキーマで検証すべきかを判断できる。

### 10.4 次の一歩（小さな試作）

1. Rust で、レンダラーの最小版を作る。対象は `schema`、`status`、`section`、`step`、`text`、`error`、`summary`。
2. JSON Schema を用意し、正しい例と誤った例で、期待どおりに判定されるか確かめる。
3. `tympan validate` を作り、機械可読な結果と終了コードを確認する。
4. `tympan run` で、形式の問題があるときに stderr に警告が出ること、stdout の描画結果に警告が混ざらないことを確認する。
5. ラップなし、ラップ、パイプのそれぞれで、終了コードが期待どおりか確認する。
6. `rich` / `plain` / `ascii` と `NO_COLOR` を切り替え、それぞれの出力を記録する。
7. シェル、Python、Node の短いスクリプトで同じイベント列を出し、表示が同じになること、flush の違いがないこと、外部コマンドの出力を `text` イベントに包めることを確かめる。
8. 日本語を含む表と kv で桁揃えを確認する。
9. 起動時間とバイナリサイズを測り、必要なら Go 版と比べる。
10. 描画結果と警告のモックアップを龍弥さんに見てもらい、記号、色、余白、警告の文面の好みを決める。デザインの良し悪しは言葉にしにくい部分なので、実際の出力を並べて比べる形がよいと考えます。

---

## 参考

- [Command Line Interface Guidelines](https://clig.dev/)
- [NO_COLOR](https://no-color.org/)
- [JSON Schema Draft 2020-12](https://json-schema.org/draft/2020-12)
- [Nix logging.cc（`@nix ` 接頭辞の JSON ログ）](https://github.com/NixOS/nix/blob/master/src/libutil/logging.cc)
- [nix-output-monitor](https://github.com/maralorn/nix-output-monitor)
- [BuildKit progress display（auto / tty / plain / rawjson）](https://github.com/moby/buildkit/blob/master/util/progress/progressui/display.go)
- [indicatif](https://docs.rs/indicatif/latest/indicatif/)
- [unicode-width](https://docs.rs/unicode-width/latest/unicode_width/)
- [console](https://docs.rs/console/latest/console/)
- [anstyle-query](https://docs.rs/anstyle-query/latest/anstyle_query/)
- [serde_json StreamDeserializer](https://docs.rs/serde_json/latest/serde_json/struct.StreamDeserializer.html)
- [ratatui Viewport](https://docs.rs/ratatui/latest/ratatui/enum.Viewport.html)
- [lipgloss v2.0.0](https://github.com/charmbracelet/lipgloss/releases/tag/v2.0.0)
- [bubbletea v2.0.0](https://github.com/charmbracelet/bubbletea/releases/tag/v2.0.0)
- [bubbles progress](https://pkg.go.dev/github.com/charmbracelet/bubbles/progress)
- [Go encoding/json](https://pkg.go.dev/encoding/json)
- [Go cross-compiling](https://opensource.com/article/21/1/go-cross-compiling)
- [Bun single-file executable](https://bun.com/docs/compiler/executables)
- [Bun.stringWidth](https://bun.com/docs/runtime/utils)
- [PyInstaller operating mode](https://pyinstaller.org/en/stable/operating-mode.html)
- [Swift Static Linux SDK](https://www.swift.org/documentation/articles/static-linux-getting-started.html)
- [dist（旧 cargo-dist）](https://axo-blog.pages.dev/2024/10/new-name)
