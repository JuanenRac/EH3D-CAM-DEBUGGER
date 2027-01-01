<!-- =============================================================================
EH3D-CAM-DEBUGGER
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_BANNER.svg" alt="EH3D-CAM-DEBUGGER banner" width="100%">
</p>

# <img src="images/brand/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-CAM-DEBUGGER
<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | 🇯🇵 <b>日本語</b> | <a href="README_por.md">🇵🇹 Português</a></p>

### 機械に届く前の G コード プログラムの最終確認：時間と警告

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Rust-DEA584.svg" alt="Rust">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Version-0.2.1-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-functional-4CAF50.svg" alt="Maturity">
</p>

---

**正直さの確認 - 現在実際に動くもの：** Rust ライブラリとコマンドライン プログラム（`eh3d-camdebug`）で、コンピューター上で実行される 298 件のテストがあります：G コード プログラムの時間を計算し、材料への早送り、テーブル外の移動、スピンドル停止での切削、クランプ上を通るヘッドを見つけます。ウィンドウ（`--features gui` でビルド）はG コード プログラムを開き、経路を 2D で描き、行の表とともに移動を 1 つずつ順に確認でき、アラートと警告を表示するが、画面ではまだ確認しておらず、機械では試しておらず、実際のファイルの集まりでも確認していません。

---

> **安全とセキュリティの状況：** このプログラムは機械を制御せず、安全システムでもありません。出力は、機械で何かを実行する前に人が確認する必要があります。ここにあるものは実機で動かしたことがありません。


## 📋 ひと目で

| | |
|---|---|
| バージョン | `0.2.1` |
| 成熟度 | 機能する |
| テスト | 298 |
| 技術スタック | Rust |
| 実機での動作 | 未試験：ここにあるものは機械で動かしたことがありません |

**移動先：** [概要](#-概要) · [アーキテクチャ](#-アーキテクチャ) · [クイックスタート](#-クイックスタート) · [テスト](#-テスト) · [構成](#-リポジトリの構成) · [関連](#-関連プロジェクト)

## 🚦 プロジェクトの状況

各行はこのリポジトリの一部分で、信号は今日どこまで進んでいるかを示します。計画ではなく、リポジトリが示せるもの（テスト、ビルド、実行）に基づいて書かれています。

🟢 完了・検証済み · 🟡 動作する（既知の制限あり） · 🟠 一部のみ、または未検証 · 🔴 未実装または動作しない

| 領域 | 状態 | ここでの意味 |
|---|---|---|
| コア | 🟡 | G コード プログラムの時間を計算し、材料への早送り、テーブル外の移動、スピンドル停止での切削、クランプ上を通るヘッドを見つけます。コンピューター上で通常入力と破損入力でテスト済み。実際のファイルの集まりでは未確認。 |
| コマンドライン | 🟡 | `eh3d-camdebug` はライブラリと同じ関数を実行して結果を表示します。エラーはメッセージと 0 以外の終了コードで返ります。 |
| テスト | 🟡 | 298 件のテストが通ります（`cargo test`）。通常ケース、境界ケース、破損入力を含みます。固定シードによるプログラムを実行してデバッガーと突き合わせる機械のシミュレーション（障害の注入と復旧を含む）も含まれます。 |
| セキュリティ | 🟡 | 安全な Rust のみ（`forbid(unsafe_code)`）。受け取ったファイルでパニックせず、不正な値は理由付きのエラーになります。独立したレビューはありません。 |
| ウィンドウ | 🟠 | 作成済み（egui、`--features gui`）：プログラムを開くかドロップ、経路の 2D 表示、移動の 1 つずつの確認と再生、移動の表、アラートと警告、機械の設定と範囲、カッター径、プロジェクトのクランプ。ロジックはテスト済みですが、まだ画面での確認はしていません。 |
| 実機 | 🔴 | 未試験：ここにあるものは機械で実行したことがありません。 |
| ドキュメント | 🟡 | 8 言語の README、変更履歴、`docs/` から描いた 2 枚の図。 |

## 🎯 概要

* **時間**（`src/timeline.rs`）：各移動は、機械の加速度と早送り速度による停止から停止までの速度台形として計算します。円弧は弧に沿って測り、送りのない切削は既定値を使い、合計は切削と早送りに分けます。実際のコントローラーは移動間で止まらないため、上限値です。 `G4` の待機（`P` は秒、Marlin ではミリ秒で `S` が秒）は移動ではないため、別に加算されます。
* **材料除去**（`src/removal.rs`）：素材は、それぞれ残った材料の高さを持つセルの格子で、プログラムの各切削移動が、カッターの平ら・球状・V 形の形で格子を削ります（2.5 次元のモデルで、アンダーカットもシャンクもありません）。結果は同じ格子上の部品と比較され、まだ切るべき量と切りすぎた量が分かります。格子、経路の点、作業量には上限があり、それ以上を要するプログラムは拒否されます。3D 表示はまだなく（ウィンドウには表示されません）、実際の切削とは比較されていません。コマンド `removal` は平らな部品に対して計算し、作業のクランプはプロジェクトに保存できます（`src/job.rs`、`src/eh3dfile.rs`）。
* **警報**（`src/checks.rs`）：材料内への早送り（G0）や表面下での横移動、テーブル外への移動、機械の最低 Z より下の Z、高さより低くクランプの上を通るヘッドは警報（終了コード 1）です。スピンドル停止での切削、送りなしの切削、上限を超える送りは警告です。直線移動は各クランプに対して厳密に判定されるため、どのステップよりも薄いクランプでも見つかります。 動作のないプログラムには確認する対象がありません。`no findings` ではなく、確認が判定できないという警告になります（終了コード 3、`--strict` では 1）。`--config` のファイルに `inconclusive_exit_zero = yes` を指定するとこの確認は 0 で終了しますが、出力にはその旨が表示されます。 `M3` または `M4` が有効で回転数が 0（`S0`）のまま切削するのも警報です。`S` がまだ一度も指定されていない場合は警告です（GRBL ではスピンドルが停止したままになります）。
* **スピンドルやレーザーの切り忘れ：** `M5`、`M2`、`M30` がなく入ったまま終わるプログラムは警告です（`--laser` ではアラート）。`--laser` では、定出力（`M3`）のままの待機（`G4`）や一時停止（`M0`、`M1`）はアラートです。
* **リーダーが理解できなかったもの**（工具径補正、固定サイクル、壊れた行）は行番号付きの警報として現れるため、誤読されたプログラムが問題なしと報告されることはありません。
* **円弧、`--strict`、原点を動かすコード：** テーブルの範囲とクランプは、G2・G3 の弦ではなく円弧に沿って検査されます。`--strict` はすべての警告をアラートにし（終了コード 1）、終了コードを機械の前の関門にする運用で使えます。G92、G92.1、G92.2、G53、G28、G30、G10 を含むプログラムは、問題なしとして通らず報告されます。別のワーク原点（G55～G59）を選択するプログラムも同様で、比較するテーブル、クランプ、素材がある場合はアラートになります。
* **読み込みとコード別の通知：** プログラムはバイト列から読み込まれます（`--max-bytes N` は上限（既定 256 MiB）を超えるファイルを拒否し、UTF-8 でないテキストは Latin-1 として読み、コード `input-not-utf8` で報告します）。リーダーの指摘はそれぞれ安定したコードを示し、`--ignore CODE[,CODE]` でそのコードの通知を省けます。コントローラーが別の読み方をするものは、問題なしにはしません：`realtime-character`（GRBL が即座に実行する文字を含むコメント）、`feed-mode-unsupported`（`G93`、`G95`）、`word-repeated`（同じワードの重複、または同じグループのコード 2 つ）。Marlin プリンター用のプログラムを既定の GRBL 方言で読んだ場合（`E` ワードや温度コードがある場合）は、それに関する最初の指摘で `--dialect marlin` を示します。方言を選んでいない場合、確実に 3D プリンター用であるプログラム（値を持つ温度コードと `E` ワードを持つ移動があり、`M3`・`M4`・`M6` がないもの）は Marlin として読み込み、出力とウィンドウでそれを知らせます。`--dialect grbl` やウィンドウでの選択が常に優先され、判断できない場合は GRBL として読みます。

## 🧩 EH3D での役割

EH3D-CAM-DEBUGGER は EH3D Fabrication Suite のプログラムの一つです。ライブラリとコマンドラインとして動作し、`--features gui` でビルドすると、スイートの他のプログラムと共通の外観のウィンドウとしても動作します。単純なファイルを読み書きするため、単独でも他のプログラムの間でも使えます。

## 🏛️ アーキテクチャ

<p align="center">
  <img src="images/architecture.svg" alt="EH3D-CAM-DEBUGGER のアーキテクチャ：誰が使い、何を持ち、何に依存するか" width="100%">
</p>


このリポジトリの各部分の関係：誰が使い、何を持ち、何に依存するか。図は `docs/architecture.json` から描かれ、コードと照合されます。

## 🖼️ スクリーンショット

<p align="center">
  <img src="images/screens/cam-debugger-01-window.png" alt="サンプルプログラムを開いたウィンドウ" width="100%">
</p>

<p align="center"><em>サンプルプログラムを開いたウィンドウ。動作の経路が種類別に色分けされ、経路上に警告が示され、右側に現在のステップと動作の一覧、左側に検出結果があります。</em></p>

## ✨ 機能

* **ライブラリとコマンドライン：** `eh3d-camdebug` の各コマンドはライブラリの関数なので、スイートの他のプログラムがプロセスを起動せずに呼び出せます。
* **破損入力のテスト：** 空のファイル、ゴミデータ、巨大な数値、途中で切れたファイルも与え、どれもパニックしてはいけません。
* **推測しない：** 意味のない値は、どの値かと理由を示すエラーになり、見かけだけ正しい結果にはなりません。
* **unsafe コードなし：** ライブラリとプログラムに `#![forbid(unsafe_code)]`。
* **送りの欠落は一度だけ知らせ、レーザーモードを読みます：** 送りのない移動ごとに指摘は 1 件で（`--ignore feed-missing` で消せます）、`--laser` は `S0` の `M3` または `M4` をレーザーが消えているものとして読みます。
* **突っ込み送りの上限、プログラムの終わり方、サマリー、`--json`：** `--max-plunge MM_MIN` は、上限より速い突っ込み（進む距離以上に下がる切削移動）を警告し、`--end-z Z` はプログラムが Z より下に工具がある状態で終わる場合（最後の移動で）に警告し、`--require-end` は `M2` または `M30` で終わらない場合に警告します。いずれも指定しない限り確認されません。`check` はさらに、動いたすべての範囲、早送り・直線切削・円弧の数、プログラムが選択する工具、切削送りの範囲を表示し、`check --json` はそれらすべてと時間、各指摘を、同じ終了コードで、他のプログラム向けに 1 つの JSON オブジェクトとして表示します。ウィンドウでもこの 3 つの上限を指定できます。`check` はさらに、`G20`/`G21` や `G90`/`G91` より前の移動、表面の高さまたは `--safe-z Z` より下での横方向の早送り、GRBL として読んだプログラムの `M6` を警告します。`--max-z Z` より上の移動とサブプログラム呼び出し（`M98`）はアラートです。`removal --through MM` は素材の底より下へ切削できる深さを指定し、`--ignore` を使うと省いた通知の数が表示されます。コンピューター上でのみテストしています。
* **クランプのためのカッター径：** `--tool-diameter MM`（既定は 0、0〜1000）は、動きを調べる前に各クランプをカッター半径ぶんだけ四方に広げるので、軸の脇でクランプをかすめるカッターも見つかります。0 のときは従来どおり工具の軸だけを調べます。角も広げるため、半径より少し離れて角を通るカッターが報告されることがあります。ウィンドウではこれを設定項目として指定でき、各クランプの周りに広げた範囲を描きます。`.eh3d` プロジェクトをウィンドウで開くかドロップすると、保存されたクランプが追加されます。コンピューター上でのみテスト済みです。
* **クランプとの衝突と、除去の報告：** 1 つの移動が当たるクランプは最初の 1 つだけでなくすべて報告します（1 つの移動につき最大 8 個）。`removal` は `--clamp` と `--project` のクランプを `--tool` のカッター（または `--tool-diameter`）で調べます。当たる移動は切削か早送りかを示して列挙し、終了コードは 1 です。`removal --json` は材料、比較、衝突を 1 つの JSON オブジェクトで出力し、`--strict` は削り残しをアラートにし、`--to-server` は報告を保存します。コンピューター上でのみテスト済みです。
* **ドリルサイクル、工具径補正、工具長（制御装置が対応している場合）：** 指定しない限りどれも有効になりません。GRBL はこの 3 つのいずれも持たないためです。指定しなければ、これらの行は従来どおりアラートになります。`--cycles` は `G81`・`G82`・`G83` を実際の移動として追跡します（`G73` と `G84`〜`G89` は引き続き報告し、`G82` のドウェルは時間に含みません）。唯一の例外として、`--dialect planetcnc`、またはウィンドウでこの方言を選んだ場合、これらのサイクルは常に追跡され、`--cycles` は不要です。`--cutter D,DIAMETER` は `G41`・`G42` をカッター中心の経路として追跡します。全体を追跡できない補正はアラートになり、`steps` と `removal` はプログラム上の経路を使わずに停止します（そのようなプログラムではサイクルは追跡しません）。`--tool-length H,MM` は `G43` の表です。`H` のない `G43`、表にない工具、`G44` はアラート、装着中と異なる工具の長さは警告、工具交換後に `G43` なしで行う Z 移動はアラート、工具の長さより深い切削もアラートです。ウィンドウでも 3 つを設定できます。コンピューター上でのみテスト済みです。

## 🔒 セキュリティと安全

| 脅威 | 対策 |
|---|---|
| 破損・途中切れ・空のファイル | パニックなし：テストは有効な入力をあらゆる位置で切り、ゴミデータも与えます |
| 意味のない数値（負、無限、極端に大きい） | 値を示すエラーで拒否され、もっともらしい値に丸められることはありません |
| 安全でないメモリ使用 | `forbid(unsafe_code)` の安全な Rust のみ |

**防御していないこと：** エラーなく作られた結果は、検証された結果ではありません。ここには機械の限界を知るものはなく、プログラムは独立したレビューを受けていません。脆弱性は非公開で報告してください（[SECURITY.md](SECURITY.md) 参照）。

## 🔌 インターフェース

ライブラリは `eh3d_cam_debugger`（`use eh3d_cam_debugger::...`）、コマンドラインは `eh3d-camdebug` です。コマンドは次のとおりで、結果は標準出力に表示され、エラーは標準エラー出力に 0 以外の終了コードで報告されます。サーバーモードを指定しない限り、ネットワークは使いません（「設定」の項を参照）。

```text
eh3d-camdebug check FILE.nc [options]     the time, the findings; exit code 1 when there is an alert, 3 when there are only warnings (a program with no move is one: nothing was checked), 2 for a wrong option
eh3d-camdebug steps FILE.nc [options]     every move with its line, length and time
eh3d-camdebug removal FILE.nc --stock X0,Y0,WIDTH,DEPTH,TOP,BOTTOM --tool DIAMETER [options]   the material the program removes, as a heightfield; with --part-z, what is left to cut and what was cut too deep
eh3d-camdebug clamps PROJECT.eh3d [--save FILE.txt]   the clamps the project keeps for the job, or with --save the ones of that file kept in the project
eh3d-camdebug server [status] [--config FILE]   the link to the EH3D server and what it answers
eh3d-camdebug [gui] [FILE.nc]             the window (a build with --features gui); with no arguments it opens
eh3d-camdebug gui [FILE...] --shot OUT.png [--size WxH] [--theme forge|dark|light] [--wait N] [--lang CODE] [--replace]   a picture of the window
options: --accel MM_S2 (500)  --rapid MM_MIN (3000)  --feed MM_MIN (300)  --dialect grbl|marlin|planetcnc  --table WIDTH,DEPTH  --surface Z (0)  --min-z Z  --max-feed MM_MIN  --max-plunge MM_MIN  --end-z Z  --safe-z Z  --max-z Z
         --laser  --clamp X0,Y0,X1,Y1,HEIGHT  --project PROJECT.eh3d  --strict  --ignore CODE[,CODE]  --max-bytes N  --require-end  --tool-diameter MM  --json  --config FILE  --to-server
         --cycles  --cutter D,DIAMETER  --tool-length H,MM
removal: --cell MM (0.5)  --shape flat|ball|vee:ANGLE (flat)  --rapids  --part-z Z  --tolerance MM (0.01)  --through MM (0)  --clamp  --project  --tool-diameter MM  --json  --strict
```

## ⚙️ 設定

選択は（インターフェースを参照）コマンドラインの引数で渡します。設定ファイルは `--config FILE` のもの（サーバーへの接続と `inconclusive_exit_zero`）だけで、各既定値はコマンドのヘルプ（`eh3d-camdebug help`）に書かれています。固定の上限はコード内の名前付き定数で、テストで確認されています。

**サーバーモード。** `check --to-server` は、テキストと JSON のどちらを表示する場合でも、検査の JSON レポート（指摘事項、時間、件数）をアーティファクトとして EH3D サーバーに保存し、`steps --to-server` は動作の一覧を保存します。スイートの他のプログラムがそこで見つけられます。 接続はスイート共通のクライアント（EH3D-COMMON の `eh3d-serverclient`）で、設定ファイルのキーは次のとおりです: `server_address`（`host:port`、空ならオフ）、`server_token`（書き込み専用で表示されません）、`server_machine`、`server_timeout_s`（1〜120、既定 15）、`server_retries`（0〜5、既定 2）、`server_mdns`（既定 `off`）、`server_max_answer_mib`（1〜256、既定 8）。サーバーの拒否はコードに基づき、システムの言語で説明されます。`eh3d-camdebug server status --config FILE` は設定（トークンは `***`）とサーバーの応答を表示します。アドレスがなければ何も送信されず、ローカルの作業がサーバーに依存することはありません。

## 🚀 クイックスタート

安定版の Rust ツールチェーン（1.88 以降）が必要です。

```bash
cargo build --release
cargo test
cargo run --release -- check examples/sample.nc --table 100,80 --clamp 20,-5,30,5,6
cargo run --release --features gui   # the window
cargo run --release --features gui -- --shot screen.png examples/sample.nc   # a picture of the window
```

手動で開かずにウィンドウの画像を撮るには、`--shot FILE.png` を付けて実行します（`--size WxH`, `--theme forge|dark|light`, `--wait N`, `--lang CODE`, `--open FILE`, `--replace` も使えます）。指定のサイズで開き、PNG を保存し、設定は保持せず、自動で閉じます（終了コードは、ファイルを書き込めたら 0、書けなければ 1、引数が誤りなら 2）。

## 🧪 テスト

テストは 298 件あります（`cargo test`、CI では Windows と Linux で実行）。通常ケース、境界ケース、破損入力を確認し、空のファイル、ゴミデータ、途中で切れたファイルでもパニックしません。CI は `cargo fmt --check`、警告をエラーにした `cargo clippy`、`python -I tools/ci_validate.py` も実行します。

## 🏗️ ビルドとリリース

バージョンは `Cargo.toml` と `eh3d.project.json` にあり、各バージョンは [CHANGELOG.md](CHANGELOG.md) に項目があります。`build.bat` / `build.sh` でビルド、`test.bat` / `test.sh` でテスト、`run.bat` / `run.sh` でサンプル実行します。リリースは GitHub で公開されます。

**ダウンロード:** このリポジトリのリリースごとに、各システム向けのビルド済みプログラムが公開されます。Windows (64 ビットと 32 ビット)、Linux (64 ビット) です。各パッケージ (`cam-debugger-<バージョン>-<システム>.zip` または `.tar.gz`) には、プログラム、ライセンス、この README、変更履歴、アイコン、サンプルファイルが入っており、`.sha256` ファイルが付きます。リリースには全ファイルを SHA-256 とともに一覧にした `eh3d-release.json` も含まれます。各バージョンには、そのすべてのファイルの SHA-256 を記載した `SHA256SUMS` ファイルもあります（`sha256sum -c --ignore-missing SHA256SUMS`）。このファイルが追加される前に公開されたバージョンにはありません。

**署名と検証:** リリースのパッケージは EH3D のリリース鍵で署名され、各パッケージの `.sig` ファイルがその隣に公開されます (OpenSSH 署名、名前空間 `eh3d-release`)。実行する前にダウンロードを確認してください。SHA-256 を比較し (`sha256sum -c cam-debugger-<バージョン>-<システム>.tar.gz.sha256`、Windows では `Get-FileHash`)、署名を `ssh-keygen -Y verify -f allowed_signers -I eh3d-release -n eh3d-release -s <パッケージ>.sig < <パッケージ>` で検証します。`allowed_signers` には `eh3d-release <鍵の種類> <EH3D リリースの公開鍵>` の行を入れます。

## 📂 リポジトリの構成

<p align="center">
  <img src="images/repository-structure.svg" alt="EH3D-CAM-DEBUGGER のリポジトリ構成" width="100%">
</p>

<details>
<summary>ツリーのテキスト版</summary>

```text
EH3D-CAM-DEBUGGER/
├── src/
│   ├── checks.rs                                ロジックの一部
│   ├── eh3dfile.rs                              スイートのプロジェクトに保存する作業のクランプ
│   ├── lib.rs                                   ライブラリ：各コマンドが使うもの
│   ├── main.rs                                  コマンドライン
│   ├── removal.rs                               高さマップとしての材料除去、部品との比較
│   ├── timeline.rs                              ロジックの一部
│   ├── gui.rs                                   ウィンドウ（egui、gui 機能）：状態を描き、操作を伝える
│   ├── job.rs                                   コマンドとしての材料除去
│   ├── lang.rs                                  ウィンドウの文言（8言語）
│   ├── shot.rs                                  ウィンドウの画像モード（--shot）：画面なしで読み取り・検証される引数
│   ├── window.rs                                画面なしのウィンドウの状態：プログラム、設定、移動、ステップ
│   ├── words.rs                                 8 言語で伝える検出結果
│   └── server.rs                                サーバーモード：プログラムの結果を成果物として EH3D サーバーに保存する
├── tests/
│   ├── debugger.rs                              ライブラリとコマンドラインのテスト
│   ├── reading.rs                               ファイル読み込みのテスト：サイズ上限、UTF-8以外のテキスト、コード別の通知
│   ├── readme.rs                                READMEとrunスクリプトが約束する内容を実行するテスト
│   ├── window_cli.rs                            gui 機能なしのビルドがコマンドラインのままであることのテスト
│   ├── reqs.rs                                  要件レジスターのテスト
│   ├── behaviour.rs                             各規則の境界でのデバッガーのテスト：検出事項、円弧、時間
│   ├── machine_twin.rs                          コントローラーのようにプログラムを実行する機械のツインに対するテスト
│   ├── more.rs                                  追加のテスト：移動の時間、拒否される機械、円弧
│   ├── program_checks.rs                        突っ込み送り、プログラムの終わり方、要約、`check --json` のテスト
│   └── removal_job.rs                           `removal` と `.eh3d` プロジェクトに保存したクランプのテスト
├── examples/
│   └── sample.nc                                試すためのサンプル
├── docs/
│   ├── architecture.json                        アーキテクチャ図のデータ
│   ├── NOT_YET.md                               このバージョンに含めない良いアイデアとその理由、再検討の時期
│   ├── REQUIREMENTS.md                          要件の一覧：それぞれの状態、証拠、テスト
│   ├── SCOPE.md                                 目的、行わないこと、決して判断しないこと
│   ├── STATUS.md                                存在するもの、足りないもの、未決のこと
│   ├── THREAT_MODEL.md                          脅威モデル：守るものと信頼しないもの
│   ├── structure.json                           構成図のデータ
│   └── THIRD_PARTY_NOTICES                      サードパーティの通知：プログラムのビルドに使うクレートとそのライセンス
├── tools/                                       CI と README のチェック、図のツール
├── images/                                      バナーとアーキテクチャ・リポジトリ構成の図
├── .github/                                     CI とリリースのワークフロー、Issue と PR のテンプレート
├── eh3d.project.json                            マニフェスト：バージョン、役割、成熟度、ビルドコマンド
├── Cargo.toml Cargo.lock                        ワークスペースと固定された依存関係
├── rust-toolchain.toml                          固定されたRustツールチェーン
├── CHANGELOG.md                                 各バージョンの変更点
├── AGENTS.md                                    リポジトリを変更する人のための規則
├── SECURITY.md SUPPORT.md                       脆弱性の報告方法と問い合わせ先
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   貢献方法、行動規範、ライセンス
```

</details>

## 🗺️ ロードマップと既知の制限

**現時点で分かっている制限**

* ウィンドウはまだ画面で確認しておらず、経路を真上から表示します（3D 表示なし）。ウィンドウは検出結果を自身の言語で表示し、コマンドラインとレポートは英語のままです。
* 機械でも実際のファイルの集まりでも試しておらず、独立したレビューも受けていません。
* 3D シミュレーションはまだなく（材料除去は表示のない高さマップです）、クランプは手で記述する直方体です。

**次のステップ**

* スイートのウィンドウで材料除去を 3D でシミュレートし、結果を部品と比較する。
* ウィンドウを画面で確認して仕上げる。
* 実際のファイルとスイートの他のプログラムで試す。

## 🌍 言語

README とテキストは、英語、スペイン語、フランス語、イタリア語、ドイツ語、中国語、日本語、ヨーロッパポルトガル語で提供されています。

## 🔗 関連プロジェクト

* [EH3D-CORE-LIBS](https://github.com/JuanenRac/EH3D-CORE-LIBS): Gerber、Excellon、G コードのリーダー
* [EH3D-ISOCAM](https://github.com/JuanenRac/EH3D-ISOCAM): 銅箔の絶縁ミリング
* [EH3D-ROUTEPRO](https://github.com/JuanenRac/EH3D-ROUTEPRO): 輪郭ミリング プログラム
* [EH3D-AUTOLEVEL](https://github.com/JuanenRac/EH3D-AUTOLEVEL): 高さマップと G コードの補正
* [EH3D-PHOENIX-CNC](https://github.com/JuanenRac/EH3D-PHOENIX-CNC): 機械制御プログラム

## 📚 ドキュメント

* [変更履歴](CHANGELOG.md)
* [スコープ](docs/SCOPE.md)： このプログラムの目的、行わないこと、決して判断しないこと。
* [要件](docs/REQUIREMENTS.md)： 機能の一覧、それぞれの状態、それを示すテスト。
* [状況](docs/STATUS.md)： 存在するもの、足りないもの、まだ未決のこと。
* [脅威モデル](docs/THREAT_MODEL.md)： プログラムが守るもの、信頼しないもの、未解決の点。
* [まだ対象外](docs/NOT_YET.md)： このバージョンに含めなかった良いアイデア。
* [リポジトリ変更の規則](AGENTS.md)： リポジトリを変更する人のための規則。
* [アーキテクチャと構成のデータ](docs/architecture.json)：2 枚の図を描くためのデータ。
* [サードパーティの通知](docs/THIRD_PARTY_NOTICES)：プログラムのビルドに使うクレート、そのライセンスと著作権表示。

## 🤝 コントリビュートとコミュニティ

* プルリクエストの前に `cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test`、`python -I tools/ci_validate.py` を実行し、すべて通してください。[CONTRIBUTING.md](CONTRIBUTING.md) と[行動規範](CODE_OF_CONDUCT.md)を参照。
* README は 8 言語あります。文章の変更は 8 ファイルすべてで行い、2 枚の図は `tools/make_architecture.py` と `tools/make_structure.py` が `docs/architecture.json` と `docs/structure.json` から描きます。
* 脆弱性は非公開で報告してください：[SECURITY.md](SECURITY.md)。質問・提案・報告：electrohobby3d@gmail.com（[SUPPORT.md](SUPPORT.md)）。

## 👤 作者

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 ライセンス

ソフトウェア：GPL-3.0-or-later。[LICENSE](LICENSE) を参照。スイートのハードウェア設計には CERN OHL-S を使います。
