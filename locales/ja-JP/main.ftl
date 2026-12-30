# Machine translation by Claude (AI); review by a native speaker required before release.
app-name = Text³
menu-file = ファイル
file-open = 開く…
file-save = 保存
status-tabs = { $count ->
   *[other] { $count } 個のタブ
    }
error-open = { $name } を開けませんでした。
menu-edit = 編集
file-new = 新規タブ
file-save-as = 別名で保存…
edit-undo = 取り消す
edit-redo = やり直す
edit-select-all = すべてを選択
untitled = 名称未設定
window-title = { $dirty ->
    [yes] ● { $name } — Text³
   *[no] { $name } — Text³
    }
status-position = 行 { $line }、列 { $column }
status-selections = { $count ->
   *[other] { $count } 個の選択範囲
    }
status-saved = { $name } を保存しました
encoding-utf8 = UTF-8
encoding-utf8-bom = UTF-8（BOM 付き）
encoding-utf16le = UTF-16 LE
encoding-utf16be = UTF-16 BE
line-ending-lf = LF
line-ending-crlf = CRLF
line-ending-cr = CR
line-ending-mixed = 改行コードが混在
editor-accessible-name = テキストエディタ
button-save = 保存
button-dont-save = 保存しない
button-cancel = キャンセル
button-ok = OK
button-overwrite = 上書き
button-save-as = 別名で保存…
dialog-unsaved-title = { $name } への変更を保存しますか？
dialog-unsaved-body = 保存しないと、変更内容は失われます。
dialog-conflict-title = { $name } はディスク上で変更されました
dialog-conflict-body = このファイルを開いた後に、別のプログラムが変更しました。上書きするとその変更は失われます。
dialog-readonly-title = { $name } は読み出し専用です
dialog-readonly-body = 別の名前でコピーを保存してください。
error-open-encoding = { $name } は UTF-8 または UTF-16 のテキストではありません。ファイルは開かれず、内容は変更されていません。「ファイル > エンコーディングを指定して再度開く」でエンコーディングを選択してください。
error-save = { $name } を保存できませんでした: { $reason }
menu-window = ウインドウ
edit-cut = カット
edit-copy = コピー
edit-paste = ペースト
app-quit = Text³ を終了
app-hide = Text³ を非表示
app-hide-others = ほかを非表示
app-show-all = すべてを表示
window-minimize = しまう
window-zoom = 拡大/縮小
status-recovered = 前回のセッションの未保存の変更を復元しました
status-recovery-failed = 復元用コピーを保存できませんでした: { $reason }
status-hot-exit-failed = 未保存の変更を次回の起動まで保持できませんでした（{ $reason }）。代わりに確認します。
status-hot-exit-too-large = { $name } は大きすぎて次回の起動まで保持できません。代わりに確認します。
end-session-saving = 次回の起動のために未保存の変更を保持しています
quit-waiting-unsaved = 未保存の変更が次回の起動のために保持されたら Text³ を終了します。
quit-waiting-history = { $name } がローカル履歴に入ったら Text³ を終了します。すぐに終了するにはもう一度終了してください。
quit-waiting-history-clear = ローカル履歴が消去されたら Text³ を終了します。すぐに終了するにはもう一度終了してください。
status-restored-changed = 未保存の変更を保持した後で、{ $name } がディスク上で変更されました。テキストはタブにあり、ファイルには手を加えていません。
status-restored-missing = { $name } はディスク上にありません。未保存のテキストはタブに残っています。保存するとファイルが再作成されます。
edit-duplicate-line = 行を複製
edit-delete-line = 行を削除
edit-join-lines = 行を結合
edit-move-line-up = 行を上へ移動
edit-move-line-down = 行を下へ移動
file-close-tab = タブを閉じる
file-reopen-tab = 閉じたタブを再度開く
window-next-tab = 次のタブ
window-prev-tab = 前のタブ
tab-close = タブを閉じる
tab-missing-on-disk = ディスク上に見つかりません
tab-read-only = 読み取り専用
# Tooltip and accessible name of the arrow buttons at the left of the tab row.
# They scroll the row; they do not switch to another tab.
tabs-scroll-left = タブを左へスクロール
tabs-scroll-right = タブを右へスクロール
edit-find = 検索…
edit-find-next = 次を検索
edit-find-prev = 前を検索
edit-replace = 置換…
find-placeholder = 検索
replace-placeholder = 置換後の文字列
find-match-case = 大文字と小文字を区別
find-whole-word = 単語単位
find-regex = 正規表現
find-no-results = 結果なし
find-count = { $total ->
   *[other] { $total } 件一致
    }
find-count-current = { $current } / { $total }
find-prev = 前の一致
find-next = 次の一致
find-close = 検索を閉じる
folder-close = フォルダ検索を閉じる
replace-one = 置換
replace-all = すべてを置換
status-replaced = { $count ->
   *[other] { $count } 件を置換しました
    }
language-plain = プレーンテキスト
menu-view = 表示
app-settings = 設定…
menu-zoom = ズーム
view-zoom-in = 拡大
view-zoom-out = 縮小
view-zoom-reset = 実際のサイズ
settings-title = 設定
settings-font-size = フォントサイズ
settings-font-size-value = { $size } pt
settings-tab-width = タブ幅
settings-insert-spaces = Tab キーでスペースを挿入
settings-theme = テーマ
settings-theme-system = システムに合わせる
settings-theme-system-detail = システムのライト、ダーク、ハイコントラストの設定に従います。
settings-theme-open-folder = テーマフォルダを開く
settings-theme-import = テーマをインポート…
settings-theme-import-hint = TextMate の .tmTheme または VS Code のカラーテーマ (.json) を選択します。テーマフォルダーに .theme ファイルとして一度だけ変換されます。
settings-theme-import-done = { $file } としてインポートしました。色: { $colours }。未使用の設定: { $dropped }。
settings-theme-import-failed = { $name } をインポートできませんでした: { $reason }
settings-theme-import-too-large = ファイルが 1 MiB を超えています。
settings-theme-import-invalid = TextMate の .tmTheme でも VS Code のカラーテーマでもありません。
settings-theme-import-no-colours = Text³ で使える色がテーマにありません。
settings-theme-import-no-folder = 設定フォルダーがありません。
# Settings › Appearance check box. The arrows scroll the row of open-file tabs sideways.
settings-tab-scroll-arrows = タブをスクロールする矢印を表示
settings-tab-scroll-arrows-detail = すべてのタブが収まらないとき、タブの左側に矢印が表示されます。
settings-theme-folder-failed = テーマフォルダを開けませんでした: { $reason }
settings-theme-light = ライト
settings-theme-dark = ダーク
settings-restore-session = 前回のセッションのファイルを再度開く
settings-hot-exit = 終了時に未保存の変更を記憶する
settings-hot-exit-detail = 未保存のタブごとに確認せずに終了します。未保存のタブと無題のタブは、前回のセッションのファイルを再度開く設定がオフでも、次回の起動時にテキストごと戻ります。タブを個別に閉じるときは引き続き確認します。
settings-auto-save = ファイルを自動的に保存
settings-auto-save-detail = 名前の付いたファイルを、タブやウインドウを離れたときと、入力が少し止まったときに保存します。ディスク上で変更されたファイルを置き換えることはありません。
settings-language = 言語
settings-language-system = システムに合わせる
settings-language-note = 言語の変更は Text³ の再起動後に反映されます。
settings-save-failed = 設定を保存できませんでした: { $reason }
tools-export-settings = 設定をエクスポート…
tools-import-settings = 設定をインポート…
settings-file-filter = Text³ の設定
settings-exported = 設定をエクスポートしました。
settings-exported-macros = 設定をエクスポートしました。マクロには記録中に入力したテキストが含まれます。
settings-export-failed = 設定をエクスポートできませんでした: { $reason }
settings-import-failed = 設定をインポートできませんでした: { $reason }
settings-import-other = ファイルが破損しているか、エクスポートされた設定ファイルではありません
settings-import-newer = ファイルは Text³ の新しいバージョンでエクスポートされています
settings-import-macros-full = マクロが多くなりすぎます
settings-import-same = これらの設定はすでに使われています。
settings-import-title = 設定をインポートしますか？
settings-import-button = インポート
settings-import-changes = 変更される設定: { $count }
settings-import-change = { $name }: { $old } → { $new }
settings-import-more = ほか { $count } 件
settings-import-shortcuts = 変更されるショートカット: { $count }
settings-import-themes = テーマ: { $added } 件を追加、{ $replaced } 件を置き換え
settings-import-languages = 言語: { $added } 件を追加、{ $replaced } 件を置き換え
settings-import-recipes = レシピ: { $added } 件を追加、{ $replaced } 件を置き換え
settings-import-macros = マクロ: { $added } 件を追加、{ $replaced } 件を置き換え
settings-import-note = 何も削除されません。含まれるのはデータだけで、コードは実行されません。
settings-import-backup = 現在の設定は先に { $file } として保存されます。元に戻すには、そのファイルをインポートしてください。追加された項目は残ります。
settings-import-no-backup = 現在の設定を先に保存できませんでした: { $reason }
settings-import-left = { $reason }。すでに変更されたもの: { $items }
settings-imported = 設定をインポートしました。
settings-value-on = オン
settings-value-off = オフ
view-command-palette = コマンドパレット…
palette-placeholder = コマンドを入力
view-markdown-source = Markdown ソース
view-markdown-split = Markdown ソースとプレビュー
view-markdown-preview = Markdown プレビュー
preview-too-large = この書類は大きすぎるためプレビューできません。
preview-mermaid-unsupported-type = この種類の図には対応していません。ソースを表示しています。
preview-mermaid-unsupported-syntax = 描画できない構文が図に含まれています。ソースを表示しています。
preview-mermaid-too-large = 図が大きすぎて描画できません。ソースを表示しています。
menu-tools = ツール
menu-encoding = エンコーディング
menu-format = 整形と検証
menu-clean-lines = 行の並べ替えと整理
menu-case = 大文字と小文字
menu-convert = 変換
menu-line-endings = 改行コード
menu-indentation = インデント
menu-compare = 比較
menu-macros = マクロ
menu-folding = 折りたたみ
menu-panes = ペイン
menu-lines = 行
menu-cursors = 複数カーソル
menu-record-macro = マクロを記録
menu-stop-macro = マクロの記録を停止
menu-line-ending-lf = LF (Unix/macOS)
menu-line-ending-crlf = CRLF (Windows)
tools-json-validate = JSON を検証
tools-json-format = JSON を整形
tools-json-minify = JSON を圧縮
tools-sort-lines = 行を並べ替え
tools-sort-lines-desc = 行を降順で並べ替え
tools-sort-lines-natural = 行を自然順で並べ替え
tools-sort-lines-ignoring-case = 大文字と小文字を区別せずに行を並べ替え
tools-unique-lines = 重複行を削除
tools-trim-trailing = 行末の空白を削除
tools-upper-case = 大文字に変換
tools-lower-case = 小文字に変換
tools-title-case = 単語の先頭を大文字に変換
# The next five are written in the style they name, in every language.
tools-camel-case = camelCase
tools-pascal-case = PascalCase
tools-snake-case = snake_case
tools-kebab-case = kebab-case
tools-constant-case = CONSTANT_CASE
tools-base64-encode = Base64 エンコード
tools-base64-decode = Base64 デコード
tools-url-encode = URL エンコード
tools-url-decode = URL デコード
tools-timestamp-utc = タイムスタンプを変換 (UTC)
tools-timestamp-local = タイムスタンプを変換 (ローカル)
tools-uuid-insert = UUID を挿入
tools-base64-error = 無効な Base64: { $position } 文字目に予期しない文字があります
tools-base64-not-text = デコードした Base64 は有効な UTF-8 テキストではありません
tools-url-error = { $position } 文字目のパーセントエンコードが無効です
tools-timestamp-error = Unix タイムスタンプでも ISO 8601 の日付でもありません
tools-convert-partial = { $count ->
   *[other] { $count } 件の選択範囲を変換できませんでした。何も変更していません
}
tools-too-large = 選択範囲が大きすぎて変換できません (上限 10 MB)
tools-timestamp-done = { $zone } で変換しました
tools-zone-local = ローカル時刻 (UTC{ $offset })
tools-to-lf = 改行コードを LF に変換
tools-to-crlf = 改行コードを CRLF に変換
tools-indent-default = 既定のインデントを使用
tools-indent-spaces = スペースでインデント
tools-indent-tabs = タブでインデント
tools-indent-width-2 = タブ幅: 2
tools-indent-width-4 = タブ幅: 4
tools-indent-width-8 = タブ幅: 8
tools-indent-to-spaces = インデントをスペースに変換
tools-indent-to-tabs = インデントをタブに変換
tools-indent-settings = インデントの設定…
tools-choose-language = 構文の言語を選択…
tools-json-valid = JSON は有効です
tools-done = 完了しました。取り消すと元に戻せます。
tools-no-change = 変更する箇所はありません
tools-json-error = 無効な JSON（{ $line } 行、{ $column } 列）: { $reason }
json-reason-unterminated-string = 文字列が閉じられていません
json-reason-invalid-u-escape = 無効な \u エスケープ
json-reason-invalid-escape = 無効なエスケープ
json-reason-control-character-in-string = 文字列内に制御文字があります
json-reason-invalid-number = 無効な数値
json-reason-unexpected-character = 予期しない文字
json-reason-unexpected-content-after-the-value = 値の後に予期しない内容があります
json-reason-unexpected-comma = 予期しないコンマ
json-reason-expected-a-string-key = 文字列のキーが必要です
json-reason-expected = ':' が必要です
json-reason-expected-or-a-closing-bracket = ',' または閉じ括弧が必要です
json-reason-expected-a-value = 値が必要です
json-reason-empty-document = 空の書類
json-reason-unexpected-end-of-input = 入力が途中で終了しています
json-reason-too-deeply-nested-to-format = ネストが深すぎて整形できません
tools-compare = 比較…
compare-need-two = 比較するには別のタブを開いてください。
compare-pick-placeholder = { $name } と比較する対象
compare-count = { $count ->
    [0] 差分なし
   *[other] { $count } 件の変更
    }
compare-to-left = この変更を左側にコピー
compare-to-right = この変更を右側にコピー
compare-stale = 比較中に書類が変更されました。比較を更新しました。もう一度実行してください。
view-structured = 構造化表示 (CSV, JSON, XML, YAML)
csv-delimiter = 区切り文字
csv-delimiter-comma = カンマ
csv-delimiter-semicolon = セミコロン
csv-delimiter-tab = タブ
csv-delimiter-pipe = 縦棒
csv-rows = { $count ->
   *[other] { $count } 行
    }
csv-unterminated = { $line } 行目から始まる引用符が閉じられていません
csv-truncated = 最初の 200,000 行を表示しています
csv-edit-cell = セルを編集
csv-insert-row-below = 下に行を挿入
csv-delete-row = 行を削除
csv-read-only = 読み取り専用ファイル: グリッドは編集できません
json-more = … ほか { $count } 件
json-edit-value = 値を編集
json-rename-key = キー名を変更
json-add-after = 後ろに追加
json-add-inside = 中に追加
json-delete-node = 削除
json-read-only = 読み取り専用ファイル: ツリーは編集できません
json-invalid-value = 有効な JSON 値ではありません
json-duplicate-key = オブジェクトには同じ名前のキーが既にあります
xml-edit-value = 値を編集
xml-edit-text = テキストを編集
xml-rename = 名前を変更
xml-add-attribute = 属性を追加
xml-add-child = 子要素を追加
xml-add-after = 後ろに追加
xml-delete = 削除
xml-invalid-name = 有効な XML 名ではありません
xml-duplicate-attribute = この要素には同じ名前の属性が既にあります
xml-not-well-formed = この変更を行うと XML が無効になります
yaml-not-preserved = この変更は YAML の他の部分も変えてしまいます
yaml-key-too-long = キーは 1024 文字までです
yaml-read-only-flow = フロースタイル（括弧内の記述）はまだツリーで編集できません
yaml-read-only-anchor = アンカー (&) 付きの値はツリーで編集できません
yaml-read-only-tag = タグ (!) 付きの値はツリーで編集できません
yaml-read-only-alias = エイリアス (*) はツリーで編集できません
yaml-read-only-block-scalar = テキストブロック (| または >) はまだツリーで編集できません
yaml-read-only-complex-key = 複合キーはツリーで編集できません
yaml-read-only-document = ツリーで編集できるのは最初のドキュメントだけです
yaml-read-only-layout = この項目は他の内容と行を共有しているため、ここでは変更できません
yaml-read-only-only-child = 唯一の項目は削除できません
dialog-open-link-title = このリンクを Web ブラウザで開きますか？
button-open = 開く
link-blocked = 安全のため、この種類のリンクは開きません。
link-not-found = リンク先のファイルが見つかりません: { $target }
enc-windows-1252 = 西ヨーロッパ言語
enc-iso-8859-15 = 西ヨーロッパ言語
enc-windows-1250 = 中央ヨーロッパ言語
enc-iso-8859-2 = 中央ヨーロッパ言語
enc-windows-1251 = キリル文字
enc-koi8-r = キリル文字
enc-windows-1253 = ギリシャ語
enc-windows-1254 = トルコ語
enc-windows-1255 = ヘブライ語
enc-windows-1256 = アラビア語
enc-windows-1257 = バルト言語
enc-windows-874 = タイ語
enc-shift_jis = 日本語
enc-euc-jp = 日本語
enc-gb18030 = 簡体中国語
enc-big5 = 繁体中国語
enc-euc-kr = 韓国語
file-reopen-encoding = エンコーディングを指定して再度開く…
file-save-encoding = エンコーディングを指定して保存…
encoding-reopen-title = エンコーディングを指定して再度開く
encoding-save-title = エンコーディングを指定して保存
encoding-not-exact = このエンコーディングでは、ファイルを変更せずに開くことはできません: { $reason }
encoding-unencodable = “{ $character }” は { $encoding } で保存できません。別のエンコーディングを選択するか、テキストを変更してください。何も書き込まれていません。
encoding-save-first = 別のエンコーディングで再度開く前に、変更を保存するか取り消してください。
image-remote = リモート画像は読み込まれません。
image-blocked = この書類と同じフォルダ内の画像のみ表示されます。
image-unsupported = サポートされていない画像形式です。
image-too-large = 画像が大きすぎるため表示できません。
image-unreadable = 画像を読み込めませんでした。
settings-theme-high-contrast = ハイコントラスト (ダーク)
settings-theme-high-contrast-light = ハイコントラスト (ライト)
view-fold = 折りたたむ
view-unfold = 展開
view-unfold-all = すべて展開
settings-shortcuts = キーボードショートカット
settings-keymap-preset = プリセット
settings-keymap-default = Text³
settings-keymap-notepadpp = Notepad++
settings-shortcut-change = 変更
settings-shortcut-reset = リセット
settings-shortcut-press = ショートカットを押してください… (Esc でキャンセル)
settings-shortcut-moved = ショートカットの移動元:
edit-find-in-folder = フォルダ内を検索…
folder-search-placeholder = フォルダ内を検索
folder-search-ignored = 無視されるファイルも検索
folder-search-ignored-detail = .gitignore に書かれた項目と、target などのビルドフォルダーも検索します。隠しファイルは引き続き対象外です。
folder-search-ignored-count = 検索しなかった無視項目: { $count }
folder-search-run = 検索
folder-search-stop = 停止
folder-search-no-folder = フォルダを選択
folder-search-summary = { $count ->
   *[other] { $count } 件一致
    }（{ $files ->
   *[other] { $files } 個のファイル
    }）
app-check-updates = アップデートを確認…
update-checking = アップデートを確認しています…
update-up-to-date = Text³ { $version } は最新バージョンです。
update-no-releases = Text³ のリリースはまだ公開されていません。
update-failed = アップデートを確認できませんでした: { $reason }
update-invalid = 予期しない応答
update-available-title = Text³ { $version } が利用可能です
update-available-body = ダウンロードページを開いて入手してください。Text³ が自動でダウンロードやインストールを行うことはありません。
update-open-page = ダウンロードページを開く
update-later = 後で
settings-check-updates = アップデートを確認
settings-check-updates-detail = 1日に1回、このチャンネルの最新ビルドを github.com に問い合わせます。それ以外の情報は送信されません。
first-run-check-updates = 1日に1回アップデートを確認
first-run-check-updates-detail = github.com に最新リリースを問い合わせます。それ以外の情報は送信されません。あとで [設定] › [一般] で変更できます。
first-run-check-updates-nightly-detail = ナイトリービルドを確認します。ナイトリービルドは変更のたびに作成され、リリースのようなテストは行われていません。1日に1回 github.com に問い合わせます。それ以外の情報は送信されません。あとで [設定] › [一般] で変更できます。
settings-updates-off = オフ
settings-updates-stable = 安定版リリース
settings-updates-nightly = ナイトリービルド
settings-updates-nightly-detail = ナイトリービルドは変更のたびに作成され、リリースのようなテストは行われていません。1日に1回 github.com に問い合わせます。それ以外の情報は送信されません。
update-status-available = Text³ { $version } が利用可能です
update-status-nightly = 新しいナイトリービルドがあります（{ $date }）
update-nightly-title = 新しいナイトリービルドがあります
update-nightly-body = { $date } にビルドされました。ダウンロードページを開いて入手してください。Text³ が自動でダウンロードやインストールを行うことはありません。
file-local-history = ローカル履歴…
menu-local-history = ローカル履歴
file-clear-history = ローカル履歴を消去…
history-title = { $name } のローカル履歴
history-open = 開く
history-restore = 復元
history-empty = 保存されたバージョンはまだありません。保存するたびにコピーが保持されます。
history-unreadable = このバージョンを読み込めませんでした。
history-just-now = たった今
history-minutes-ago = { $count ->
   *[other] { $count } 分前
    }
history-hours-ago = { $count ->
   *[other] { $count } 時間前
    }
history-days-ago = { $count ->
   *[other] { $count } 日前
    }
history-purge-title = ローカル履歴をすべて削除しますか？
history-purge-body = すべてのファイルの保存済みコピーがこのコンピュータから削除されます。ファイル自体は変更されません。
history-purge-confirm = 履歴を削除
history-purged = ローカル履歴を削除しました。
settings-local-history = 保存したファイルのローカル履歴を保持
settings-local-history-detail = ファイルごとに最大 50 バージョンを 30 日間、このコンピュータ上にのみ保持します。
file-open-log = ログビューアで開く…
log-lines = { $count ->
   *[other] { $count } 行
    }
log-indexing = 読み込み中… { $percent }%
log-matches = { $count ->
   *[other] 一致する行: { $count }
    }
log-filter-hint = 行を絞り込む
log-bad-pattern = 無効なパターン
log-follow = 追従
log-opened-large = { $name } は大きいため、ログビューアで読み出し専用で開きました。
tab-pin = タブを固定
tab-unpin = タブの固定を解除
edit-add-cursor-above = 上にカーソルを追加
edit-add-cursor-below = 下にカーソルを追加
view-word-wrap = 折り返し
view-check-spelling = スペルチェック
menu-go-to = 移動
edit-next-spelling-error = 次のスペルミス
edit-prev-spelling-error = 前のスペルミス
spell-no-suggestions = 候補はありません
spell-add = 辞書に追加
spell-ignore = この文書では無視
spell-no-errors = スペルミスはありません。
spell-dictionary-add-failed = 単語を追加できませんでした: { $error }。保存済みの単語は変更されていません。個人用辞書のファイルを確認して、もう一度お試しください。
spell-search-paused = スペルミスをまだ検索中です。続けるにはもう一度 { $shortcut } を押してください。
spell-search-paused-no-shortcut = スペルミスをまだ検索中です。続けるにはもう一度「{ $command }」を選んでください。
spell-misspelled = スペルミス: { $word }。候補: { $suggestions }。
spell-misspelled-no-suggestions = スペルミス: { $word }。候補はありません。
spell-needs-dictionary = スペルチェックには Hunspell 辞書が必要です。使用する言語の辞書をインストールしてください (例: hunspell-en-us)。
spell-needs-windows-language = スペルチェックには、スペルチェック対応の Windows の言語が必要です。設定 › 時刻と言語 › 言語と地域 で追加してください。
spell-unavailable = このシステムではスペルチェックはまだ使えません。
settings-spelling-language = スペルチェックの言語
settings-spelling-match = 自動（使用中の言語）
view-minimap = ミニマップ
view-invisible-characters = 不可視文字
status-invisibles-on = 不可視文字を表示しています。
status-invisibles-off = 不可視文字を非表示にしました。
view-indent-guides = インデントガイド
status-indent-guides-on = インデントガイドを表示しています。
status-indent-guides-off = インデントガイドを非表示にしました。
view-column-guide = 桁ガイド
status-wrap-on = 長い行をウィンドウの幅で折り返すようになりました。
status-wrap-off = 長い行を折り返さなくなりました。
settings-word-wrap = 長い行を折り返す
settings-minimap = ミニマップを表示
settings-invisibles = 不可視文字を表示
settings-indent-guides = インデントガイドを表示
settings-indent-guides-detail = コード、設定、データのファイルで有効です。
settings-color-swatches = 色見本を表示
settings-column-guide = 桁ガイドを表示
settings-guide-column = ガイドの桁
settings-suggest-words = コードの入力中に単語を候補表示
settings-suggest-words-detail = 3 文字入力すると、開いているタブの一致する単語と言語のキーワードを表示します。Markdown とプレーンテキストでは、編集メニューの「単語を補完」を使います。
settings-close-pairs = 括弧と引用符を自動的に閉じる
settings-close-pairs-detail = コード、設定、データのファイルで有効です。HTML と XML のタグも閉じます。テキストを選択して括弧や引用符を入力すると、テキストが囲まれます。
settings-mark-word = 選択した単語のほかの出現箇所に印を付ける
edit-go-to-line = 行へ移動…
edit-go-to-heading = 見出しへ移動…
goto-line-hint = 行 または 行:列
goto-line-note = { $count ->
   *[other] この文書は { $count } 行です。
    }
goto-line-invalid = 行番号を入力してください（必要に応じて :列 を付けます）。
goto-heading-hint = 入力して見出しを絞り込む
goto-heading-none = この文書には見出しがありません。
edit-goto-anything = どこへでも移動…
goto-anything-hint = ファイル名、または :行、@シンボル、#テキスト
goto-anything-line = { $line } 行目へ移動
goto-anything-open = 開いています
goto-anything-scanning = { $folder } のファイルを一覧表示しています…
goto-anything-scanned = { $folder } のファイル: { $count }
goto-anything-ignored = 表示していない無視項目: { $count }
goto-anything-limit = { $folder } の最初の { $max } 個のファイルのみ表示しています。
folder-search-no-access = { $folder } にアクセスできません。検索するにはフォルダを選択してください。
folder-access-message = { $folder } を選択すると、Text³ がそのファイルにアクセスできます。
goto-anything-no-access = { $folder } にアクセスできません。ファイルを一覧表示するにはフォルダを選択してください。
folder-choose = フォルダを選択…
goto-anything-symbols-none = この文書にはシンボルがありません。
goto-anything-matches-none = この文書に一致する箇所はありません。
format-xml = XML
format-yaml = YAML
tools-tree-error = 無効な { $format }（{ $line } 行、{ $column } 列）: { $reason }
edit-select-next-occurrence = 次の出現箇所を選択
tools-record-macro = マクロの記録を開始/停止
tools-play-macro = マクロを再生
macro-recording = マクロを記録中
macro-recorded = { $count ->
   *[other] マクロを記録しました: { $count } ステップ。
    }
tools-compare-saved = 保存済みのバージョンと比較
tools-compare-clipboard = クリップボードと比較
compare-saved-label = { $name }（ディスク上）
compare-clipboard-label = クリップボード
compare-saved-failed = 保存済みのファイルを読み込めませんでした: { $reason }
compare-clipboard-empty = クリップボードに比較するテキストがありません。
error-save-disk-full = { $name } を保存できませんでした: ディスクがいっぱいです。ディスク上のファイルは変更されておらず、テキストはこのまま残っています。空き容量を確保するか、「別名で保存」で別の場所に保存してください。
error-save-permission = { $name } を保存できませんでした: その場所に書き込む権限がありません。ディスク上のファイルは変更されていません。「別名で保存」で別の場所に保存してください。
error-save-read-only-volume = { $name } を保存できませんでした: ディスクは読み取り専用です。ディスク上のファイルは変更されていません。「別名で保存」で別の場所に保存してください。
auto-save-refused = 自動保存されませんでした: { $reason }
auto-save-changed = ディスク上で変更されています
auto-save-read-only = 読み取り専用です
auto-save-disk-full = ディスクに空きがありません
auto-save-permission = 書き込み権限がありません
auto-save-missing = ディスク上にありません
auto-save-encoding = { $encoding } で表せない文字があります
replace-preview-title = { $count ->
   *[other] { $count } 件を置換しますか？
    }
replace-preview-confirm = { $count ->
   *[other] { $count } 件を置換
    }
replace-preview-more = 変更される最初の 200 行のみを表示しています。
replace-preview-stale = ドキュメントが変更されたため、何も置換されませんでした。もう一度「すべてを置換」を実行してください。
encoding-detected = { $encoding } で開きました（ファイルの内容から検出）。
encoding-suggested = ファイルの内容から推定: { $encoding }。開く前にプレビューを確認してください。
app-about = Text³ について
menu-help = ヘルプ
app-help = Text³ ヘルプ
app-keyboard-shortcuts = キーボードショートカット
app-report-problem = 問題を報告
about-version = バージョン { $version }
about-license = Mozilla Public License 2.0 に基づく自由なオープンソースソフトウェアです。
about-ai = AI（Anthropic の Claude）の支援を受け、メンテナーの指揮のもとで開発されています。
about-notices = サードパーティ製コンポーネントとそのライセンスは、各リリースに含まれる THIRD_PARTY_NOTICES に記載されています。
about-source = GitHub のソースコードと Issue
about-privacy = プライバシーポリシー
about-sponsor = GitHub で Text³ を支援
about-support = Text³ は無料でオフラインで動作し、広告も追跡もありません。開発はスポンサーによって支えられています。
about-support-store = Text³ は無料でオフラインで動作し、広告も追跡もありません。
about-star = GitHub で Text³ にスターを付ける
support-title = Text³ を応援
support-sponsor = GitHub でスポンサーになる
support-star = GitHub でスターを付ける
support-thanks = Text³ をご利用いただきありがとうございます。
support-done = 完了
support-dont-show = 今後表示しない
settings-support-note = 更新後に応援のお知らせを表示する
support-link-hint = github.com をブラウザで開きます
tools-xml-validate = XML を検証
tools-yaml-validate = YAML を検証
tools-markup-valid = { $format } は有効です
file-open-recent = 最近使った項目を開く…
file-save-all = すべてを保存
file-revert = 保存された状態に戻す
recent-hint = 入力して最近使ったファイルを絞り込み
recent-none = 最近使ったファイルはまだありません。
revert-title = { $name } への変更を破棄しますか?
revert-body = ファイルをディスクから再読み込みします。保存されていない変更は失われ、取り消すことはできません。
revert-confirm = 破棄して再読み込み
revert-done = { $name } をディスクから再読み込みしました。
status-saved-all = { $count ->
    [0] 保存するものはありません。
   *[other] { $count } 個のファイルを保存しました。
    }
edit-toggle-comment = 行コメントの切り替え
edit-complete-word = 単語を補完
menu-bookmarks = ブックマーク
edit-toggle-bookmark = ブックマークの切り替え
edit-next-bookmark = 次のブックマーク
edit-prev-bookmark = 前のブックマーク
edit-go-to-bookmark = ブックマークへ移動…
edit-clear-bookmarks = ブックマークをすべて解除
bookmark-added = { $line } 行目にブックマークを追加しました。
bookmark-removed = { $line } 行目のブックマークを解除しました。
bookmark-wrapped-first = 最初のブックマークに戻りました。
bookmark-wrapped-last = 最後のブックマークに戻りました。
bookmark-none = この文書にはブックマークがありません。
bookmark-cleared = ブックマークを解除しました。
bookmark-hint = 入力してブックマークを絞り込む
bookmark-line = { $line } 行
menu-markdown = Markdown
edit-md-bold = 太字
edit-md-italic = 斜体
edit-md-code = インラインコード
edit-md-link = リンク
edit-md-heading = 見出し
edit-md-bullet = 箇条書き
edit-md-numbered = 番号付きリスト
edit-md-task = タスクリスト
edit-md-quote = 引用
md-heading-level = 見出しレベル { $level }。
md-heading-removed = 見出しを解除しました。
edit-indent = 行のインデント
edit-outdent = 行のインデント解除
comment-unsupported = このファイル形式には行コメントがありません。
completion-list = 候補
completion-count = { $count ->
   *[other] { $count } 件の候補
    }
completion-none = 候補はありません
tab-close-others = 他のタブを閉じる
tab-close-all = すべてのタブを閉じる
file-copy-path = ファイルパスをコピー
file-reveal-macos = Finderで表示
file-reveal-windows = エクスプローラーで表示
file-reveal-other = ファイルマネージャーで表示
status-path-copied = ファイルパスをコピーしました。
tabs-kept-unsaved = { $count ->
   *[other] 未保存の変更があるタブ { $count } 個を開いたままにしました。
    }
status-indent-tabs = タブ
status-indent-spaces = スペース: { $count }
find-searching = 検索中…
compare-ignore-whitespace = 空白を無視
tools-compare-file = ファイルと比較…
compare-file-failed = { $name } と比較できませんでした: { $reason }
cli-help =
    使い方:
      text3 [ファイル…]      ファイルを開く
      text3 ファイル:12:5    行と桁を指定してファイルを開く
      text3 --wait ファイル  ファイルが閉じられるまで待つ
      text3 -                別のプログラムの出力を開く
      text3 --diff 左 右     2 つのファイルを並べて比較
      text3 --version        バージョンを表示
      text3 --help           このヘルプを表示
    ダッシュで始まるファイル名の前には -- を付けてください。
input-too-large = 入力が { $size } MB を超えているため、開きませんでした。
input-unreadable = 入力を UTF-8 または UTF-16 のテキストとして読み取れませんでした。
cli-unknown-option = 不明なオプション { $option }。
cli-diff-needs-two = --diff には 2 つのファイルが必要です: text3 --diff 左 右
window-move-tab-left = タブを左に移動
window-move-tab-right = タブを右に移動
edit-skip-occurrence = 次の出現箇所へスキップ
edit-insert-at-cursors = テキストまたは数値を挿入…
insert-at-cursors-hint = テキスト、または 1、10+5、001、0x0A のような数値
insert-at-cursors-empty = テキスト、または開始番号と任意の +増分・-増分を入力します。数値をテキストとして挿入するにはアポストロフィで始めます。
insert-at-cursors-numbers = { $count ->
        [one] 1 個のカーソル
       *[other] { $count } 個のカーソル
    }に { $values } を挿入
insert-at-cursors-text = { $count ->
        [one] 1 個のカーソル
       *[other] { $count } 個のカーソル
    }に「{ $text }」を挿入
insert-at-cursors-below-zero = カーソル { $n } で連番が 0 未満になります。増分を小さくしてください。
insert-at-cursors-too-large = カーソル { $n } で連番が大きすぎます。開始値か増分を小さくしてください。
insert-at-cursors-nothing = 何も挿入されませんでした。
tools-play-macro-times = マクロを指定回数再生…
macro-times-hint = 回数
macro-times-note = 1～{ $max }
macro-times-invalid = 1～{ $max } の数値を入力してください。
view-outline = アウトライン
view-distraction-free = 集中モード
focus-mode-on = 集中モード。Esc キーで終了します。
focus-mode-off = 集中モードを終了しました
view-log-follow = ログを追跡
view-compare-ignore-whitespace = 比較で空白を無視
outline-empty = このドキュメントには見出しがありません。
outline-close = アウトラインを閉じる
folder-replace-placeholder = 置換後の文字列
folder-replace-name = フォルダ内の置換後の文字列
folder-replace-run = ファイル内で置換…
replace-files-title = { $files ->
   *[other] { $files } 個のファイル
    }で { $count ->
   *[other] { $count } 件
    }を置換しますか？
replace-files-body = タブで開いているファイルはタブ内で変更され、元に戻すことができます。これらはご自身で保存してください。その他のファイルはすぐに保存され、ローカル履歴が有効な場合は以前の内容がローカル履歴に保存されます。その間にディスク上で変更されたファイルはスキップされます。
replace-files-confirm = { $files ->
    [one] { $files } 個のファイルで置換
   *[other] { $files } 個のファイルで置換
}
replace-files-no-history = ローカル履歴がオフのため、今保存されるファイルは元に戻せません。
replace-files-done = { $files ->
   *[other] { $files } 個のファイル
    }で { $count ->
   *[other] { $count } 件
    }を置換しました（タブで開いているもの: { $open }、未保存）。
replace-files-failed = { $failed ->
   *[other] { $failed } 個のファイルは変更されませんでした。最初のファイル:
    } { $first }
image-outside = この画像は書類のフォルダの外にあります。
image-allow = このフォルダの画像を表示
cli-help-integration =
    ファイルマネージャーとの統合（現在のユーザーのみ）:
      text3 --register            Text³ を「プログラムから開く」に追加（Linux、Windows）
      text3 --unregister          再び削除
      text3 --default-apps[=plain,markdown,code,data,web]
                                  これらのファイルの既定のアプリを Text³ にする
cli-registered = Text³ を「プログラムから開く」に追加しました。{ $place }
cli-unregistered = Text³ を「プログラムから開く」から削除しました。
cli-register-failed = ファイルマネージャーとの統合を変更できませんでした: { $reason }
cli-register-macos = macOS では登録は不要です。Text³.app を「アプリケーション」フォルダに入れると、Finder の「プログラムから開く」に表示されます。
cli-register-store-windows = Microsoft Store 版は登録不要です。Windows が [プログラムから開く] に Text³ を表示し、既定のアプリは [設定] › [アプリ] › [既定のアプリ] で選びます。
cli-default-apps-set = Text³ で次のファイルの種類を開くようになりました: { $types }
cli-default-apps-unknown = 不明なファイルの種類グループです: { $group }。使用できるグループ: plain, markdown, code, data, web。
setup-title = Text³ のセットアップ
default-apps-title = Text³ でファイルを開く
default-apps-body = ダブルクリックしたときにこれらのファイルを開くアプリを Text³ にできます。あとで [設定] › [一般] で変更できます。
default-apps-body-windows = Windows では既定のアプリをご自身で選びます。Text³ が [設定] › [既定のアプリ] を開くので、ファイルの種類ごとに Text³ を選んでください。
default-apps-unavailable = この Text³ は既定のアプリを変更できません。ポータブル版であるか、macOS で Text³.app から起動されていません。
# Do not translate xdg-mime and xdg-utils (program and package names).
default-apps-unavailable-xdg = Text³ は既定のアプリを変更できません: xdg-mime プログラムがありません。xdg-utils パッケージをインストールしてから、このウィンドウをもう一度開いてください。
default-apps-stopped = バックグラウンドのタスクが停止しました。
default-apps-plain = テキストとログ
default-apps-markdown = Markdown
default-apps-code = ソースコードとスクリプト
default-apps-data = データと設定ファイル
default-apps-web = Web ページとスタイル
default-apps-is-default = 既に Text³
default-apps-apply = Text³ を既定にする
default-apps-open-settings = Windows の設定を開く
default-apps-not-now = 後で
default-apps-close = 閉じる
window-close = 閉じる
default-apps-done = 選んだファイルの種類を Text³ で開くようになりました。
default-apps-settings-opened = Windows の設定が開いています。Text³ で開くファイルの種類に Text³ を選んでください。
default-apps-failed = 既定のアプリを変更できませんでした: { $reason }
settings-default-apps = 既定のアプリ
settings-default-apps-button = ファイルの種類を選択…
settings-tab-general = 一般
settings-tab-editor = エディタ
settings-tab-appearance = 外観
settings-shortcut-search = コマンドまたはキーを検索
settings-font = フォント
settings-font-default = 内蔵の等幅フォント
settings-font-filter = フォントを絞り込む
settings-font-none = 一致するフォントはありません
settings-font-count = { $count } 件のフォント
settings-font-loading = インストール済みのフォントを検索しています…
settings-font-missing = フォント { $font } が見つかりません。内蔵フォントを使用します。
language-auto = 自動検出
language-choose = このタブの構文の言語を選択
tools-xml-format = XML を整形
tools-save-macro = マクロを保存…
tools-play-saved-macro = 保存したマクロを再生…
tools-delete-saved-macro = 保存したマクロを削除…
macro-save-hint = マクロ名
macro-save-note = 同じ名前の保存済みマクロは置き換えられます。
macro-save-empty = 保存するものがありません。先にマクロを記録してください。
macro-saved = マクロを保存しました: { $name }
macro-deleted = マクロを削除しました: { $name }
macro-name-invalid = 1～{ $max } 文字の名前を 1 行で入力してください。
macro-save-too-large = このマクロは長すぎて保存できません。
macro-save-full = 保存できるマクロは最大 { $max } 個です。先にいずれかを削除してください。
macro-save-failed = マクロを保存できませんでした: { $error }
macro-saved-hint = 入力して保存したマクロを絞り込み
macro-saved-none = 保存したマクロはまだありません。
settings-shortcut-import-npp = Notepad++ からインポート…
settings-shortcut-import-npp-hint = Notepad++ の shortcuts.xml を選択してください。Windows では %AppData%\Notepad++\shortcuts.xml にあります。
settings-shortcut-import-npp-done = Notepad++ からインポート: { $imported }。スキップ: { $skipped }。残っている競合: { $conflicts }。
settings-shortcut-import-npp-failed = { $name } をインポートできませんでした: { $reason }
settings-shortcut-import-npp-too-large = ファイルが 1 MiB を超えています。
settings-shortcut-import-npp-invalid = このファイルは有効な Notepad++ の shortcuts.xml ではありません。
view-split-right = 右に分割
view-split-down = 下に分割
view-close-pane = ペインを閉じる
view-focus-next-pane = 次のペインにフォーカス
view-focus-prev-pane = 前のペインにフォーカス
view-focus-next-region = 次の領域にフォーカス
view-focus-prev-region = 前の領域にフォーカス
status-pane-limit = ペインの上限に達しました（最大 { $max }）。
a11y-csv-grid = CSV 表
a11y-log-lines = ログの行
a11y-grid-cell = { $row } 行目、{ $column } 列目: { $name }
a11y-grid-cell-plain = { $row } 行目、{ $column } 列目
a11y-grid-column-header = { $column } 列目の見出し
a11y-grid-row-header = { $row } 行目
a11y-edit-field = 編集中: { $item }
a11y-json-tree = JSON ツリー
a11y-xml-tree = XML ツリー
a11y-yaml-tree = YAML ツリー
a11y-tree-item = レベル { $level }
a11y-tree-item-expanded = レベル { $level }、展開
a11y-tree-item-collapsed = レベル { $level }、折りたたみ
a11y-tree-object = オブジェクト、項目数: { $count }
a11y-tree-list = リスト、要素数: { $count }
a11y-tree-element = 要素 { $name }
a11y-tree-attribute = 属性 { $name }
a11y-tree-text = テキスト
a11y-pane = ペイン { $pane }/{ $count }: { $name }
a11y-pane-active = ペイン { $pane }/{ $count }: { $name }、アクティブ
a11y-pane-editor = テキストエディタ、ペイン { $pane }/{ $count }: { $name }
a11y-mermaid-flowchart = フローチャート。ノード: { $nodes }、リンク: { $links }。
a11y-mermaid-sequence = シーケンス図。参加者: { $participants }、メッセージ: { $messages }。
a11y-mermaid-state = 状態遷移図。状態: { $states }、遷移: { $transitions }。
a11y-mermaid-class = クラス図。クラス: { $classes }、関係: { $relations }。
a11y-mermaid-er = ER 図。エンティティ: { $entities }、リレーションシップ: { $relations }。
a11y-mermaid-gantt = ガントチャート、{ $title }。セクション: { $sections }、タスク: { $tasks }、{ $start } から { $end }。
a11y-mermaid-gantt-untitled = ガントチャート。セクション: { $sections }、タスク: { $tasks }、{ $start } から { $end }。
preview-mermaid-gantt-excludes = 除外日は無視され、期間は暦日で数えます。
a11y-mermaid-pie = 円グラフ、{ $title }。{ $list }。
a11y-mermaid-pie-untitled = 円グラフ。{ $list }。
a11y-mermaid-journey = ユーザージャーニー、{ $title }。セクション: { $sections }、タスク: { $tasks }。
a11y-mermaid-journey-untitled = ユーザージャーニー。セクション: { $sections }、タスク: { $tasks }。
preview-mermaid-journey-score = { $score }/5
a11y-mermaid-timeline = タイムライン、{ $title }。期間: { $periods }、出来事: { $events }。
a11y-mermaid-timeline-untitled = タイムライン。期間: { $periods }、出来事: { $events }。
a11y-mermaid-mindmap = マインドマップ、{ $root }。アイデア: { $ideas }。
a11y-mermaid-quadrant = 四象限チャート、{ $title }。点: { $list }。
a11y-mermaid-quadrant-untitled = 四象限チャート。点: { $list }。
preview-mermaid-pie-ignored = 値が 0 以下の項目は表示されません。
a11y-task-empty = 空のタスク
a11y-shortcut-change = { $command } のショートカットを変更
a11y-shortcut-change-current = { $command } のショートカットを変更、現在 { $keys }
a11y-shortcut-reset = { $command } のショートカットをリセット
status-line-ending-choose = このファイルの改行コードを変更
status-encoding-choose = 別のエンコーディングで開き直すか保存
status-indent-choose = このファイルのインデントを変更
status-position-choose = 行へ移動
a11y-settings-sections = 設定のセクション
a11y-tab-strip = 開いているファイル
a11y-tab-unsaved = { $name }、未保存の変更あり
a11y-tab-log = { $name }、ログビューア、読み取り専用
a11y-tab-compare = { $left } と { $right } の比較
migration-copied = 以前のバージョンの設定とデータを Text³ にコピーしました。古いフォルダーは変更されていません。

# Character and word count (status bar)
# How one thousand is written with digit grouping: the characters between
# 1 and 000 separate groups of three digits.
number-thousand = 1{ "," }000
count-status = 文字数: { $chars } · 単語数: { $words }
count-status-selection = 文字数: { $chars } / { $total-chars } · 単語数: { $words } / { $total-words }
count-choose = 文字数・単語数・行数・バイト数
count-a11y-pending = 文字数と単語数はまだ数えていません。開くと数えます。
count-heading-selection = 選択範囲
count-heading-document = 文書
count-characters = 文字数
count-characters-no-spaces = 文字数 (空白を除く)
count-words = 単語数
count-lines = 行数
count-bytes = バイト数 ({ $encoding })
count-unencodable = 一部の文字は { $encoding } で保存できません。
count-counting = カウント中…
settings-show-counts = ステータスバーに文字数と単語数を表示する
view-folder-sidebar = フォルダサイドバー
file-open-folder = フォルダを開く…
view-reveal-in-sidebar = アクティブなファイルをサイドバーで表示
sidebar-refresh = 更新
sidebar-close = フォルダサイドバーを閉じる
sidebar-name = フォルダサイドバー: { $folder }
sidebar-name-empty = フォルダサイドバー
sidebar-empty-title = フォルダが開かれていません
sidebar-empty-body = フォルダを開くと、ここにファイルが表示されます。
sidebar-loading = 読み込み中…
sidebar-more = { $count ->
    [one] … ほか 1 件
   *[other] … ほか { $count } 件
    }
sidebar-failed = このフォルダを読み込めませんでした: { $reason }
sidebar-open = 開く
sidebar-open-other-pane = もう一方のペインで開く
sidebar-new-file = 新規ファイル
sidebar-new-folder = 新規フォルダ
sidebar-rename = 名前を変更
sidebar-trash = ゴミ箱に入れる
sidebar-name-field = 名前
sidebar-trashed = { $name } を{ $bin }に移動しました
sidebar-bin-macos = ゴミ箱
sidebar-bin-windows = ゴミ箱
sidebar-bin-other = ゴミ箱
sidebar-trash-title = { $name } を{ $bin }に入れますか?
sidebar-trash-body = 中の項目数: { $count }。{ $bin }から元に戻せます。
sidebar-err-exists = { $name } はここにすでに存在します。
sidebar-err-invalid = 名前を空にしたり、\ : * ? { "\"" } < > | を含めたりすることはできません。
sidebar-err-outside = 開いているフォルダの外です。
sidebar-err-rename = { $name } の名前を変更できませんでした: { $reason }。何も変更されていません。
sidebar-err-create = { $name } を作成できませんでした: { $reason }。何も変更されていません。
sidebar-err-trash = { $name } を{ $bin }に移動できませんでした: { $reason }。削除されていません。
sidebar-renamed = 名前を変更しました: { $name }
sidebar-created = 作成しました: { $name }
file-rename = ファイル名を変更
goto-anything-no-folder = ファイルを保存するか、フォルダを開くとファイルが一覧表示されます。

language-open-folder = 言語定義フォルダを開く
language-folder-failed = 言語定義フォルダを開けませんでした: { $reason }
language-loaded = 言語「{ $name }」を読み込みました。
language-error-line = { $file }、{ $line } 行目: { $reason }
language-error-format = 「キー = 値」の形式が必要です
language-error-key = 不明なキー「{ $key }」
language-error-value = 「{ $key }」の値は使用できません
language-error-limit = 「{ $key }」の項目が { $max } 個を超えています
language-error-name = { $file }: 名前がないか、ほかの言語ですでに使われています
language-error-size = { $file } が { $max } KB を超えています
language-error-read = { $file } を読み込めませんでした: { $reason }
language-error-encoding = { $file } は UTF-8 テキストではありません
language-error-too-many = { $file } は読み込まれませんでした: 読み込むのは最初の { $max } 個の言語ファイルだけです
language-error-skipped = { $error }。このファイルは読み込まれませんでした。ほかの言語は引き続き使えます。修正して保存し直してください。

language-pick-hint = 入力して構文の言語を絞り込み
theme-error-line = { $file }、{ $line } 行目: { $reason }
theme-error-format = 「キー = 値」の形式が必要です
theme-error-key = 不明なキー「{ $key }」
theme-error-color = 「{ $key }」は #RRGGBB 形式の色ではありません
theme-error-style = 「{ $key }」の色の後ろに書けるのは bold、italic、underline のみです
theme-error-name = { $file }: 名前がありません
theme-error-size = { $file } が { $max } KB を超えています
theme-error-encoding = { $file } は UTF-8 テキストではありません
theme-error-read = { $file } を読み込めませんでした: { $reason }
theme-error-too-many = { $file } は読み込まれませんでした: 読み込むのは最初の { $max } 個のテーマファイルだけです
theme-error-kept = { $error }。テーマは現在の見た目のままです。ファイルを修正して保存し直してください。
theme-file-missing = テーマファイルが見つからないか空です。テーマは現在の見た目のままです。ファイルを復元して保存してください。
theme-contrast-low = コントラスト不足: 「{ $background }」上の「{ $key }」は { $ratio }:1 です。{ $needed }:1 以上を推奨します。

file-print = プリント…
file-export-pdf = PDF として書き出す…
print-line-numbers = 行番号
print-syntax-colors = 構文の色
print-header-footer = ヘッダとフッタ
print-range = 印刷するテキスト
print-range-all = すべてのテキスト
print-range-selection = 選択範囲
print-markdown-label = Markdown：
print-markdown = Markdown
print-markdown-source = ソース
print-markdown-preview = プレビュー
print-page-of = { $page }/{ $pages } ページ
print-preparing = { $name } をプリントの準備中
print-failed = { $name } はプリントされませんでした。テキストは変更されていません。
print-quit-waiting = { $name } がプリンターに送られたら Text³ を終了します。すぐに終了するにはもう一度終了してください。
print-quit-waiting-export = { $pdf } が保存されたら Text³ を終了します。保存せずにすぐ終了するにはもう一度終了してください。
pdf-export-title = PDF として書き出す
pdf-export-button = 書き出す
pdf-export-selection = 選択範囲のみ
pdf-exporting = { $pdf } を書き出しています。Esc で中止します。
pdf-exported = { $pdf } を書き出しました
pdf-export-failed = { $pdf } は保存されませんでした: { $reason }。テキストは変更されていません。別の場所を選んでもう一度お試しください。
pdf-export-tab-closed = { $pdf } はエクスポートされませんでした: タブが閉じられました。
pdf-reason-denied = そのフォルダーには保存できません
pdf-reason-full = ディスクがいっぱいです
pdf-reason-no-printer = 「Microsoft Print to PDF」プリンターが Windows の機能でオフになっているか、インストールされていません
pdf-reason-printer = 「Microsoft Print to PDF」プリンターがジョブの問題を報告しました
pdf-reason-other = システムが PDF を書き込めませんでした
pdf-reason-open = そのファイルは Text³ で開いています
pdf-export-in-use = { $pdf } は別のアプリで使用中のため置き換えませんでした。新しい PDF は { $kept } です。
pdf-export-appeared = 書き出し中に { $pdf } という名前のファイルが現れたため、置き換えませんでした。新しい PDF は { $kept } です。
goto-anything-moved = このショートカットはプリントになりました。どこへでも移動は { $shortcut } です。
macos-local-network-usage = プリントダイアログがローカルネットワーク上のプリンタを見つけるために使います。Text³ はほかの目的には使いません。

# Toolbar (#548)
view-toolbar = ツールバー
menu-show = 表示/非表示
settings-tab-toolbar = ツールバー
settings-toolbar-show = ツールバーを表示
settings-toolbar-items = ツールバーの項目
settings-toolbar-move-up = 上へ移動
settings-toolbar-move-down = 下へ移動
settings-toolbar-remove = 削除
settings-toolbar-add-command = コマンドを追加…
settings-toolbar-add-separator = 区切り線を追加
settings-toolbar-reset = 既定に戻す
settings-toolbar-hint = コマンドは選択した項目の後に追加されます。項目をドラッグして並べ替えられます。
settings-toolbar-separator = 区切り線
settings-toolbar-empty = ツールバーに項目がありません。コマンドを追加するか、既定に戻してください。
settings-toolbar-moved = { $command }、{ $count } 個中 { $position } 番目
toolbar-customize = ツールバーをカスタマイズ…
toolbar-hide = ツールバーを隠す
toolbar-remove-item = ツールバーから削除
toolbar-more = その他のツールバーコマンド
a11y-toolbar = ツールバー
palette-add-to-toolbar = ツールバーに追加するコマンドを選択
palette-on-toolbar = ツールバーにあり

# Toolbar appearance (#780)
toolbar-display = 表示
toolbar-icons-only = アイコンのみ
toolbar-icons-text = アイコンとテキスト
toolbar-text-only = テキストのみ
toolbar-icon-size = アイコンのサイズ
toolbar-icon-small = 小
toolbar-icon-large = 大
toolbar-change-icon = アイコンを変更…
toolbar-reset-icon = アイコンをリセット

# Change marks against the committed version (#466)
tools-compare-committed = コミット済みのバージョンと比較
compare-committed-label = コミット済みのバージョン
edit-next-change = 次の変更
edit-prev-change = 前の変更
edit-stage-change = 変更をステージ
edit-discard-change = 変更を破棄
change-staged = 変更 { $index }/{ $total } をステージしました。
change-staged-unsaved = エディタ内のテキストから変更 { $index }/{ $total } をステージしました (未保存)。
change-discarded = 変更 { $index }/{ $total } を破棄しました。
change-already-staged = 変更 { $index } はすでにステージされています。
change-none-here = キャレット位置に変更はありません。
change-err-no-git = Git が見つかりません。何も変更されていません。
change-err-locked = Git が別の操作を実行中です (index.lock)。しばらくしてからもう一度お試しください。
change-err-conflict = このファイルにはマージの競合があります。先に解決してください。
change-err-failed = 変更をステージできませんでした: { $reason }。テキストは変更されていません。
change-err-encoding = UTF-8 のファイルのみステージできます。何も変更されていません。
settings-change-marks = 変更された行を余白に表示
change-added = 変更 { $index }/{ $total }、{ $count ->
    [1] { $first } 行目
   *[other] { $first }～{ $last } 行目
    }、追加
change-changed = 変更 { $index }/{ $total }、{ $count ->
    [1] { $first } 行目
   *[other] { $first }～{ $last } 行目
    }、変更
change-deleted = 変更 { $index }/{ $total }、{ $line } 行目の前で削除
change-deleted-end = 変更 { $index }/{ $total }、末尾で削除
change-none = 最後のコミット以降の変更はありません。
change-not-committed = このファイルにはコミット済みのバージョンがありません。
change-too-large = ファイルが大きすぎるため変更マークを表示できません。
compare-committed-unavailable = コミット済みバージョンの読み取りを開始できませんでした。
change-tip-added = 追加された行
change-tip-changed = 変更された行
change-tip-deleted = 上で削除された行
settings-keymode = キーモード
settings-keymode-standard = 標準
settings-keymode-vim = Vim
view-vim-mode = Vim キー
vim-mode-normal = ノーマル
vim-mode-insert = 挿入
vim-mode-visual = ビジュアル
vim-mode-visual-line = 行ビジュアル
vim-announce-normal = ノーマルモード
vim-announce-insert = 挿入モード
vim-announce-visual = ビジュアルモード
vim-announce-visual-line = 行ビジュアルモード
vim-too-large = その回数ではテキストが多くなりすぎます。何も変更されていません。
vim-label-search = 検索
vim-label-search-back = 後方検索
vim-label-command = コマンドライン
vim-not-found = パターンが見つかりません: { $pattern }
vim-no-search = 以前の検索はありません
vim-not-a-command = Text³ のコマンドではありません: { $text }

# Extension packages, data only (#942). A package is a folder in the
# extensions folder; “package” and “extension” mean that, not a software
# update or a spelling dictionary.
extensions-open-folder = 拡張機能フォルダーを開く
extensions-folder-failed = 拡張機能フォルダーを開けませんでした: { $reason }
menu-extensions = 拡張機能
extensions-install-folder = フォルダーから拡張機能をインストール…
extensions-install-file = ファイルから拡張機能をインストール…
extensions-file-filter = 拡張機能アーカイブ
extensions-manage = 拡張機能を管理…
extensions-use = 拡張機能を使用する
extensions-none = 拡張機能はインストールされていません。
extension-not-loaded = 読み込まれていません: { $reason }
extension-remove = 削除…
extension-remove-name = 「{ $name }」を削除…
extension-install-title = 「{ $name }」をインストールしますか？
extension-replace-title = 「{ $name }」を置き換えますか？
extension-install-version = バージョン { $version }
extension-install-author = 作者: { $author }
extension-install-description = 説明: { $description }
extension-install-contents = 言語: { $languages }、テーマ: { $themes }、レシピ: { $recipes }
extension-install-data-only = 含まれるのはデータだけです。コードは実行されません。
extension-install-hash = SHA-256
extension-replace-installed = インストール済み: バージョン { $version }
extension-replace-new = 新規: バージョン { $version }
extension-replace-note = インストール済みのファイルは削除されます。
extension-replace-unreadable = インストール済みのバージョンを読み取れません。
extension-install-confirm = インストール
extension-replace-confirm = 置き換える
extension-installed = 拡張機能をインストールしました: { $name }
extension-preparing = 拡張機能を確認しています…
extension-same = この拡張機能はすでにインストールされています。
extension-install-failed = インストールできませんでした: { $reason }。何も変更されていません。
extension-error-archive = アーカイブが壊れているか、読み取れません
extension-error-entry = 「{ $file }」のパスは許可されていません
extension-error-duplicate = 「{ $file }」が2回含まれています
extension-error-archive-size = アーカイブの展開後のデータが大きすぎます
extension-error-write = ファイルを書き込めませんでした
extension-error-changed = ダイアログの表示後に、インストール済みの拡張機能が変更されました
extension-error-read = ファイルを読み取れませんでした
extension-what-mb = MB
extension-error-package = { $package }: { $reason }
extension-error-manifest = package.toml がないか、無効です
extension-error-id = フォルダー名には a-z、0-9、「-」だけを使え、32 文字までです
extension-error-file-id = ファイル名には a-z、0-9、「-」だけを使え、32 文字までです
extension-error-limit = { $max } 個を超える{ $what }
extension-what-packages = パッケージ
extension-what-files = ファイル
extension-error-link = 「{ $file }」はリンクです。リンクはたどりません
extension-error-recipe = { $file } は { $max } KB 以下の UTF-8 テキストではありません
extension-error-clash = 「{ $name }」はすでに使われています。これは読み込まれませんでした
extension-error-claimed = 「{ $name }」は組み込み言語がすでに扱っているファイル種別を使っています。これは読み込まれませんでした
extension-error-more = ほか { $count } 件の問題
extension-what-recipe-mb = MB のレシピファイル

settings-icons = アイコン
settings-icons-default = Text³（既定）
icon-pack-error-size = アイコンパック「{ $name }」は { $max } KB を超えています。内蔵アイコンを使います
icon-pack-error-encoding = アイコンパック「{ $name }」は UTF-8 のテキストではありません。内蔵アイコンを使います
icon-pack-error-read = アイコンパック「{ $name }」を読み込めませんでした: { $reason }
icon-pack-skipped = アイコンパック「{ $name }」: { $count } 件は使われず、内蔵アイコンで描画します。最初の問題は { $line } 行目: { $reason }
icon-pack-why-syntax = 理解できません
icon-pack-why-range = 数値が -2 から 18 の範囲外です（円の半径は 0.1 から 10）
icon-pack-why-size = 線分または点が多すぎます
icon-pack-why-duplicate = アイコンが 2 回定義されています
icon-pack-why-many = 読み込まれるのは先頭の 200 個のアイコンだけです

# Recipes (#956)
menu-recipes = レシピ
tools-run-recipe = レシピを実行…
tools-open-recipes-folder = レシピフォルダを開く
recipe-palette-entry = レシピ: { $name }
recipe-pick-hint = 実行するレシピを選択
recipe-pick-none = レシピはまだありません。.t3recipe.json ファイルをレシピフォルダに置いてください（ツール › レシピ › レシピフォルダを開く）。
recipe-error-step-failed = ステップ { $n }（{ $action }）を実行できませんでした: { $reason }。テキストは変更されていません。
recipe-error-unknown-step = このレシピは Text³ にない操作（{ $id }）を使っています。実行されませんでした。
recipe-error-invalid = このレシピファイルは無効です。テキストは変更されていません。
recipe-cancelled = レシピをキャンセルしました。テキストは変更されていません。
recipe-done = レシピが完了しました。ステップ数: { $count }。元に戻すで取り消せます。
recipe-stale = レシピの実行中にテキストが変更されました。テキストは変更されていません。
recipe-reason-too-large = 結果が 64 MB を超えています
recipe-running = { $name } を実行中…
recipe-preview-title = プレビュー: { $name }
recipe-preview-confirm = レシピを適用
recipe-folder-failed = レシピフォルダを開けませんでした: { $reason }
recipe-loading = レシピを検索中…
recipe-error-crashed = レシピが予期せず停止しました。テキストは変更されていません。
recipe-example-tidy-lines = 行を整える
recipe-example-unique-sorted = 重複のない並べ替え済みの行
recipe-example-base64-json = Base64 を読みやすい JSON にデコード
recipe-example-json-url = JSON を URL 用に圧縮
recipe-example-spaces-lf = スペースと LF
recipe-example-label = { $name }（サンプル）
tools-copy-example-recipe = サンプルレシピをコピー…
recipe-copy-hint = コピーするサンプルを選択
recipe-copied = 自分のレシピにコピーしました: { $name }
recipe-copy-failed = サンプルをコピーできませんでした: { $reason }
tools-save-recipe = 直前の操作をレシピとして保存…
recipe-save-hint = レシピ名
recipe-save-note = 手順: { $steps }。同じ名前の自分のレシピは置き換えられます。
recipe-save-empty = 保存するものがありません。先に「行を並べ替え」などのツールの操作を使ってください。
recipe-save-too-long = 保存できる操作は最大 { $max } 件です。何も保存されませんでした。
recipe-save-full = 保存できるレシピは最大 { $max } 個です。先にいずれかを削除してください。
recipe-saved = レシピを保存しました: { $name }
recipe-save-failed = レシピを保存できませんでした: { $reason }
tools-new-recipe = 新規レシピ…
tools-edit-recipe = レシピを編集…
recipe-editor-title = レシピエディター
recipe-edit-hint = 編集するレシピを選択
recipe-steps = 手順
recipe-add-step = 手順を追加…
recipe-no-steps = 手順はまだありません。手順を追加してください。
recipe-step-remove-empty = 空行を削除
recipe-step-reverse = 行の順序を逆にする
recipe-name-taken = この名前のレシピは既にあります。
settings-editor-example-recipes = サンプルレシピを表示する
