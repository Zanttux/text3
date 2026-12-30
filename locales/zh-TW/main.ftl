# Machine translation by Claude (AI); review by a native speaker required before release.
app-name = Text³
menu-file = 檔案
file-open = 打開…
file-save = 儲存
status-tabs = { $count ->
   *[other] { $count } 個標籤頁
    }
error-open = 無法打開「{ $name }」。
menu-edit = 編輯
file-new = 新增標籤頁
file-save-as = 另存新檔…
edit-undo = 還原
edit-redo = 重做
edit-select-all = 全選
untitled = 未命名
window-title = { $dirty ->
    [yes] ● { $name } — Text³
   *[no] { $name } — Text³
    }
status-position = 行 { $line }，欄 { $column }
status-selections = { $count ->
   *[other] { $count } 個選取範圍
    }
status-saved = 已儲存「{ $name }」
encoding-utf8 = UTF-8
encoding-utf8-bom = UTF-8（含 BOM）
encoding-utf16le = UTF-16 LE
encoding-utf16be = UTF-16 BE
line-ending-lf = LF
line-ending-crlf = CRLF
line-ending-cr = CR
line-ending-mixed = 混合換行字元
editor-accessible-name = 文字編輯器
button-save = 儲存
button-dont-save = 不要儲存
button-cancel = 取消
button-ok = 好
button-overwrite = 覆寫
button-save-as = 另存新檔…
dialog-unsaved-title = 要儲存對「{ $name }」的變更嗎？
dialog-unsaved-body = 若不儲存，你的變更將會遺失。
dialog-conflict-title = 「{ $name }」已在磁碟上變更
dialog-conflict-body = 你打開此檔案後，另一個程式修改了它。覆寫將取代這些變更。
dialog-readonly-title = 「{ $name }」為唯讀
dialog-readonly-body = 請改用其他名稱儲存拷貝。
error-open-encoding = 「{ $name }」不是 UTF-8 或 UTF-16 文字。檔案未打開，因此其內容未變更。請使用「檔案 > 以指定編碼重新打開」選擇編碼。
error-save = 無法儲存「{ $name }」：{ $reason }
menu-window = 視窗
edit-cut = 剪下
edit-copy = 拷貝
edit-paste = 貼上
app-quit = 結束 Text³
app-hide = 隱藏 Text³
app-hide-others = 隱藏其他
app-show-all = 顯示全部
window-minimize = 縮到最小
window-zoom = 縮放
status-recovered = 已回復上次工作階段中未儲存的變更
status-recovery-failed = 無法儲存回復拷貝：{ $reason }
status-hot-exit-failed = 無法為下次啟動保留未儲存的變更（{ $reason }），將改為詢問。
status-hot-exit-too-large = { $name } 太大，無法保留到下次啟動，將改為詢問。
end-session-saving = 正在保留未儲存的變更，供下次啟動時使用
quit-waiting-unsaved = 未儲存的變更保留供下次啟動使用後，Text³ 將結束。
quit-waiting-history = { $name } 存入本機歷史記錄後，Text³ 將結束。再次結束可立即結束。
quit-waiting-history-clear = 本機歷史記錄清除後，Text³ 將結束。再次結束可立即結束。
status-restored-changed = 保留未儲存的變更後，{ $name } 在磁碟上被修改。你的文字仍在標籤頁中，檔案未被變動。
status-restored-missing = { $name } 已不在磁碟上。其未儲存的文字保留在標籤頁中；儲存會重新建立該檔案。
edit-duplicate-line = 複製行
edit-delete-line = 刪除行
edit-join-lines = 合併行
edit-move-line-up = 上移行
edit-move-line-down = 下移行
file-close-tab = 關閉標籤頁
file-reopen-tab = 重新打開已關閉的標籤頁
window-next-tab = 下一個標籤頁
window-prev-tab = 上一個標籤頁
tab-close = 關閉標籤頁
tab-missing-on-disk = 磁碟上找不到
tab-read-only = 唯讀
# Tooltip and accessible name of the arrow buttons at the left of the tab row.
# They scroll the row; they do not switch to another tab.
tabs-scroll-left = 向左捲動標籤頁
tabs-scroll-right = 向右捲動標籤頁
edit-find = 尋找…
edit-find-next = 尋找下一個
edit-find-prev = 尋找上一個
edit-replace = 取代…
find-placeholder = 尋找
replace-placeholder = 取代為
find-match-case = 大小寫須相符
find-whole-word = 全字拼寫須相符
find-regex = 規則運算式
find-no-results = 沒有結果
find-count = { $total ->
   *[other] { $total } 個符合項目
    }
find-count-current = 第 { $current } 個，共 { $total } 個
find-prev = 上一個符合項目
find-next = 下一個符合項目
find-close = 關閉尋找
folder-close = 關閉資料夾搜尋
replace-one = 取代
replace-all = 全部取代
status-replaced = { $count ->
   *[other] 已取代 { $count } 個符合項目
    }
language-plain = 純文字
menu-view = 顯示方式
app-settings = 設定…
menu-zoom = 縮放
view-zoom-in = 放大
view-zoom-out = 縮小
view-zoom-reset = 實際大小
settings-title = 設定
settings-font-size = 字體大小
settings-font-size-value = { $size } 點
settings-tab-width = 定位點寬度
settings-insert-spaces = 按下 Tab 鍵時插入空格
settings-theme = 主題
settings-theme-system = 跟隨系統
settings-theme-system-detail = 跟隨系統的淺色、深色與高對比設定。
settings-theme-open-folder = 開啟主題資料夾
settings-theme-import = 匯入佈景主題…
settings-theme-import-hint = 選擇 TextMate 的 .tmTheme 或 VS Code 色彩主題 (.json)。它會一次性轉換為佈景主題資料夾中的 .theme 檔案。
settings-theme-import-done = 已匯入為 { $file }。顏色：{ $colours }。未使用的設定：{ $dropped }。
settings-theme-import-failed = 無法匯入 { $name }：{ $reason }
settings-theme-import-too-large = 檔案大於 1 MiB。
settings-theme-import-invalid = 此檔案不是 TextMate .tmTheme，也不是 VS Code 色彩主題。
settings-theme-import-no-colours = 主題中沒有 Text³ 可用的顏色。
settings-theme-import-no-folder = 沒有設定資料夾。
# Settings › Appearance check box. The arrows scroll the row of open-file tabs sideways.
settings-tab-scroll-arrows = 顯示捲動標籤頁的箭頭
settings-tab-scroll-arrows-detail = 標籤頁放不下時，箭頭會顯示在標籤頁左側。
settings-theme-folder-failed = 無法開啟主題資料夾：{ $reason }
settings-theme-light = 淺色
settings-theme-dark = 深色
settings-restore-session = 重新打開上次工作階段中的檔案
settings-hot-exit = 結束時記住未儲存的變更
settings-hot-exit-detail = 結束時不再逐一詢問未儲存的標籤頁。即使關閉了「重新打開上次工作階段中的檔案」，未儲存和未命名的標籤頁也會在下次啟動時連同文字一起回來。單獨關閉某個標籤頁時仍會詢問。
settings-auto-save = 自動儲存檔案
settings-auto-save-detail = 離開分頁或視窗時，以及輸入短暫停頓後，儲存已有名稱的檔案。絕不會取代磁碟上已變更的檔案。
settings-language = 語言
settings-language-system = 跟隨系統
settings-language-note = 語言變更將在重新啟動 Text³ 後生效。
settings-save-failed = 無法儲存設定：{ $reason }
tools-export-settings = 匯出設定…
tools-import-settings = 匯入設定…
settings-file-filter = Text³ 設定
settings-exported = 設定已匯出。
settings-exported-macros = 設定已匯出。巨集包含錄製時輸入的文字。
settings-export-failed = 未匯出設定：{ $reason }
settings-import-failed = 未匯入設定：{ $reason }
settings-import-other = 檔案已損壞或不是匯出的設定檔
settings-import-newer = 檔案由較新版本的 Text³ 匯出
settings-import-macros-full = 巨集會過多
settings-import-same = 這些設定已在使用。
settings-import-title = 要匯入設定嗎？
settings-import-button = 匯入
settings-import-changes = 將變更的設定：{ $count }
settings-import-change = { $name }：{ $old } → { $new }
settings-import-more = 以及另外 { $count } 項
settings-import-shortcuts = 將變更的快速鍵：{ $count }
settings-import-themes = 佈景主題：加入 { $added } 個，取代 { $replaced } 個
settings-import-languages = 語言：加入 { $added } 個，取代 { $replaced } 個
settings-import-recipes = 配方：加入 { $added } 個，取代 { $replaced } 個
settings-import-macros = 巨集：加入 { $added } 個，取代 { $replaced } 個
settings-import-note = 不會刪除任何內容。檔案只包含資料，不會執行程式碼。
settings-import-backup = 目前的設定會先儲存為 { $file }。若要復原，請匯入該檔案。已加入的項目會保留。
settings-import-no-backup = 無法先儲存目前的設定：{ $reason }
settings-import-left = { $reason }。已變更：{ $items }
settings-imported = 設定已匯入。
settings-value-on = 開
settings-value-off = 關
view-command-palette = 命令面板…
palette-placeholder = 輸入命令
view-markdown-source = Markdown 原始碼
view-markdown-split = Markdown 原始碼與預覽
view-markdown-preview = Markdown 預覽
preview-too-large = 此文件過大，無法預覽。
preview-mermaid-unsupported-type = 不支援此圖表類型；正在顯示原始碼。
preview-mermaid-unsupported-syntax = 圖表使用了無法繪製的語法；正在顯示原始碼。
preview-mermaid-too-large = 圖表過大，無法繪製；正在顯示原始碼。
menu-tools = 工具
menu-encoding = 編碼
menu-format = 格式化與驗證
menu-clean-lines = 排序與清理行
menu-case = 轉換大小寫
menu-convert = 轉換
menu-line-endings = 行尾
menu-indentation = 縮排
menu-compare = 比較
menu-macros = 巨集
menu-folding = 摺疊
menu-panes = 窗格
menu-lines = 行
menu-cursors = 多重游標
menu-record-macro = 錄製巨集
menu-stop-macro = 停止錄製巨集
menu-line-ending-lf = LF (Unix/macOS)
menu-line-ending-crlf = CRLF (Windows)
tools-json-validate = 驗證 JSON
tools-json-format = 格式化 JSON
tools-json-minify = 壓縮 JSON
tools-sort-lines = 排序行
tools-sort-lines-desc = 遞減排序行
tools-sort-lines-natural = 依自然順序排序行
tools-sort-lines-ignoring-case = 排序行（不區分大小寫）
tools-unique-lines = 移除重複行
tools-trim-trailing = 刪除行尾空白
tools-upper-case = 轉為大寫
tools-lower-case = 轉為小寫
tools-title-case = 字首大寫
# The next five are written in the style they name, in every language.
tools-camel-case = camelCase
tools-pascal-case = PascalCase
tools-snake-case = snake_case
tools-kebab-case = kebab-case
tools-constant-case = CONSTANT_CASE
tools-base64-encode = Base64 編碼
tools-base64-decode = Base64 解碼
tools-url-encode = URL 編碼
tools-url-decode = URL 解碼
tools-timestamp-utc = 轉換時間戳記 (UTC)
tools-timestamp-local = 轉換時間戳記 (本地)
tools-uuid-insert = 插入 UUID
tools-base64-error = 無效的 Base64：第 { $position } 個位置有非預期字元
tools-base64-not-text = 解碼後的 Base64 不是有效的 UTF-8 文字
tools-url-error = 第 { $position } 個位置的百分比編碼無效
tools-timestamp-error = 不是 Unix 時間戳記或 ISO 8601 日期
tools-convert-partial = { $count ->
   *[other] 有 { $count } 個選取範圍無法轉換；未變更任何內容
}
tools-too-large = 選取範圍過大，無法轉換（上限 10 MB）
tools-timestamp-done = 已依 { $zone } 轉換
tools-zone-local = 本地時間 (UTC{ $offset })
tools-to-lf = 將換行字元轉換為 LF
tools-to-crlf = 將換行字元轉換為 CRLF
tools-indent-default = 使用預設縮排
tools-indent-spaces = 使用空格縮排
tools-indent-tabs = 使用定位字元縮排
tools-indent-width-2 = 定位字元寬度：2
tools-indent-width-4 = 定位字元寬度：4
tools-indent-width-8 = 定位字元寬度：8
tools-indent-to-spaces = 將縮排轉換為空格
tools-indent-to-tabs = 將縮排轉換為定位字元
tools-indent-settings = 縮排設定…
tools-choose-language = 選擇語法語言…
tools-json-valid = JSON 有效
tools-done = 完成。還原可復原變更。
tools-no-change = 沒有需要變更的內容
tools-json-error = JSON 無效，位於第 { $line } 行第 { $column } 欄：{ $reason }
json-reason-unterminated-string = 字串未結束
json-reason-invalid-u-escape = 無效的 \u 跳脫字元
json-reason-invalid-escape = 無效的跳脫字元
json-reason-control-character-in-string = 字串中含有控制字元
json-reason-invalid-number = 無效的數字
json-reason-unexpected-character = 非預期的字元
json-reason-unexpected-content-after-the-value = 值之後有非預期的內容
json-reason-unexpected-comma = 非預期的逗號
json-reason-expected-a-string-key = 應為字串鍵
json-reason-expected = 應為 ':'
json-reason-expected-or-a-closing-bracket = 應為 ',' 或右括號
json-reason-expected-a-value = 應為值
json-reason-empty-document = 空白文件
json-reason-unexpected-end-of-input = 輸入意外結束
json-reason-too-deeply-nested-to-format = 巢狀層級過深，無法格式化
tools-compare = 比較…
compare-need-two = 請打開另一個標籤頁進行比較。
compare-pick-placeholder = 將「{ $name }」與以下項目比較
compare-count = { $count ->
    [0] 沒有差異
   *[other] { $count } 處變更
    }
compare-to-left = 將此變更拷貝到左側
compare-to-right = 將此變更拷貝到右側
compare-stale = 比較期間文件已變更。比較已重新整理；請再試一次。
view-structured = 結構化顯示方式 (CSV, JSON, XML, YAML)
csv-delimiter = 分隔字元
csv-delimiter-comma = 逗號
csv-delimiter-semicolon = 分號
csv-delimiter-tab = 定位字元
csv-delimiter-pipe = 豎線
csv-rows = { $count ->
   *[other] { $count } 列
    }
csv-unterminated = 從第 { $line } 行開始的引號未閉合
csv-truncated = 僅顯示前 200,000 列
csv-edit-cell = 編輯儲存格
csv-insert-row-below = 在下方插入列
csv-delete-row = 刪除列
csv-read-only = 唯讀檔案：無法編輯表格
json-more = … 還有 { $count } 項
json-edit-value = 編輯值
json-rename-key = 重新命名鍵
json-add-after = 在後面新增
json-add-inside = 在內部新增
json-delete-node = 刪除
json-read-only = 唯讀檔案：無法編輯樹狀結構
json-invalid-value = 不是有效的 JSON 值
json-duplicate-key = 物件中已有同名的鍵
xml-edit-value = 編輯值
xml-edit-text = 編輯文字
xml-rename = 重新命名
xml-add-attribute = 新增屬性
xml-add-child = 新增子元素
xml-add-after = 在後面新增
xml-delete = 刪除
xml-invalid-name = 不是有效的 XML 名稱
xml-duplicate-attribute = 該元素已有同名的屬性
xml-not-well-formed = 此變更會使 XML 無效
yaml-not-preserved = 此變更會改動 YAML 的其他部分
yaml-key-too-long = 鍵最多 1024 個字元
yaml-read-only-flow = 流式風格（寫在括號內）暫時無法在樹中編輯
yaml-read-only-anchor = 帶錨點 (&) 的值無法在樹中編輯
yaml-read-only-tag = 帶標籤 (!) 的值無法在樹中編輯
yaml-read-only-alias = 別名 (*) 無法在樹中編輯
yaml-read-only-block-scalar = 文字區塊（| 或 >）暫時無法在樹中編輯
yaml-read-only-complex-key = 複雜鍵無法在樹中編輯
yaml-read-only-document = 樹中只能編輯第一個文件
yaml-read-only-layout = 此項目與其他內容共用行，因此無法在此變更
yaml-read-only-only-child = 唯一的項目無法刪除
dialog-open-link-title = 要在網頁瀏覽器中打開此連結嗎？
button-open = 打開
link-blocked = 基於安全考量，不會打開此類連結。
link-not-found = 找不到連結的檔案：{ $target }
enc-windows-1252 = 西歐語系
enc-iso-8859-15 = 西歐語系
enc-windows-1250 = 中歐語系
enc-iso-8859-2 = 中歐語系
enc-windows-1251 = 斯拉夫語系
enc-koi8-r = 斯拉夫語系
enc-windows-1253 = 希臘文
enc-windows-1254 = 土耳其文
enc-windows-1255 = 希伯來文
enc-windows-1256 = 阿拉伯文
enc-windows-1257 = 波羅的海語系
enc-windows-874 = 泰文
enc-shift_jis = 日文
enc-euc-jp = 日文
enc-gb18030 = 簡體中文
enc-big5 = 繁體中文
enc-euc-kr = 韓文
file-reopen-encoding = 以指定編碼重新打開…
file-save-encoding = 以指定編碼儲存…
encoding-reopen-title = 以指定編碼重新打開
encoding-save-title = 以指定編碼儲存
encoding-not-exact = 使用此編碼無法在不變更檔案的情況下打開它：{ $reason }
encoding-unencodable = 「{ $character }」無法以 { $encoding } 儲存。請選擇其他編碼或修改文字；未寫入任何內容。
encoding-save-first = 以其他編碼重新打開前，請先儲存或還原你的變更。
image-remote = 不載入遠端影像。
image-blocked = 僅顯示此文件所在檔案夾中的影像。
image-unsupported = 不支援的影像格式。
image-too-large = 影像過大，無法顯示。
image-unreadable = 無法讀取影像。
settings-theme-high-contrast = 高對比深色
settings-theme-high-contrast-light = 高對比淺色
view-fold = 收合
view-unfold = 展開
view-unfold-all = 全部展開
settings-shortcuts = 鍵盤快速鍵
settings-keymap-preset = 預設組
settings-keymap-default = Text³
settings-keymap-notepadpp = Notepad++
settings-shortcut-change = 更改
settings-shortcut-reset = 重置
settings-shortcut-press = 請按下快速鍵…（按 Esc 取消）
settings-shortcut-moved = 快速鍵原先指定給：
edit-find-in-folder = 在檔案夾中尋找…
folder-search-placeholder = 在檔案夾中尋找
folder-search-ignored = 搜尋被忽略的檔案
folder-search-ignored-detail = 同時搜尋 .gitignore 指定的內容和 target 等建置資料夾。隱藏檔案仍會略過。
folder-search-ignored-count = 未搜尋的忽略項目：{ $count }
folder-search-run = 搜尋
folder-search-stop = 停止
folder-search-no-folder = 選擇檔案夾
folder-search-summary = { $files ->
   *[other] { $files } 個檔案中
    }共 { $count ->
   *[other] { $count } 個符合項目
    }
app-check-updates = 檢查更新項目…
update-checking = 正在檢查更新項目…
update-up-to-date = Text³ { $version } 是最新版本。
update-no-releases = Text³ 尚未發布任何版本。
update-failed = 無法檢查更新項目：{ $reason }
update-invalid = 非預期的回應
update-available-title = Text³ { $version } 現已推出
update-available-body = 請開啟下載頁面取得。Text³ 不會自行下載或安裝任何內容。
update-open-page = 開啟下載頁面
update-later = 稍後
settings-check-updates = 檢查更新
settings-check-updates-detail = 每天向 github.com 查詢一次此頻道的最新建置。不會傳送其他任何資訊。
first-run-check-updates = 每天檢查一次更新項目
first-run-check-updates-detail = 向 github.com 查詢最新版本。不會傳送其他任何資訊。你可以稍後在「設定 › 一般」中變更。
first-run-check-updates-nightly-detail = 檢查每夜建置；每夜建置由每次變更產生，未像正式版本那樣經過測試。每天向 github.com 查詢一次。不會傳送其他任何資訊。你可以稍後在「設定 › 一般」中變更。
settings-updates-off = 關閉
settings-updates-stable = 穩定版
settings-updates-nightly = 每夜建置
settings-updates-nightly-detail = 每夜建置由每次變更產生，未像正式版本那樣經過測試。每天向 github.com 查詢一次。不會傳送其他任何資訊。
update-status-available = Text³ { $version } 現已推出
update-status-nightly = 有較新的每夜建置（{ $date }）
update-nightly-title = 有較新的每夜建置
update-nightly-body = 建置於 { $date }。請開啟下載頁面取得。Text³ 不會自行下載或安裝任何內容。
file-local-history = 本機歷史記錄…
menu-local-history = 本機歷史記錄
file-clear-history = 清除本機歷史記錄…
history-title = { $name } 的本機歷史記錄
history-open = 打開
history-restore = 回復
history-empty = 尚無已儲存的版本。每次儲存時都會保留一份副本。
history-unreadable = 無法讀取此版本。
history-just-now = 剛剛
history-minutes-ago = { $count ->
   *[other] { $count } 分鐘前
    }
history-hours-ago = { $count ->
   *[other] { $count } 小時前
    }
history-days-ago = { $count ->
   *[other] { $count } 天前
    }
history-purge-title = 要刪除全部本機歷史記錄嗎？
history-purge-body = 所有檔案的已儲存副本將從這部電腦中移除。檔案本身不會變更。
history-purge-confirm = 刪除歷史記錄
history-purged = 已刪除本機歷史記錄。
settings-local-history = 保留已儲存檔案的本機歷史記錄
settings-local-history-detail = 每個檔案最多保留 50 個版本，保留 30 天，僅存於這部電腦。
file-open-log = 在記錄檢視器中開啟…
log-lines = { $count ->
   *[other] { $count } 行
    }
log-indexing = 正在讀取… { $percent }%
log-matches = { $count ->
   *[other] { $count } 行符合
    }
log-filter-hint = 篩選行
log-bad-pattern = 無效的模式
log-follow = 跟隨
log-opened-large = 「{ $name }」較大，因此已在記錄檢視器中以唯讀方式開啟。
tab-pin = 釘選標籤頁
tab-unpin = 取消釘選標籤頁
edit-add-cursor-above = 在上方新增游標
edit-add-cursor-below = 在下方新增游標
view-word-wrap = 自動換行
view-check-spelling = 檢查拼字
menu-go-to = 移至
edit-next-spelling-error = 下一個拼字錯誤
edit-prev-spelling-error = 上一個拼字錯誤
spell-no-suggestions = 沒有建議
spell-add = 加入字典
spell-ignore = 在此文件中忽略
spell-no-errors = 沒有拼字錯誤。
spell-dictionary-add-failed = 無法新增單字：{ $error }。已儲存的單字沒有變更。請檢查個人字典檔案，然後再試一次。
spell-search-paused = 仍在尋找拼字錯誤。再按一次 { $shortcut } 以繼續。
spell-search-paused-no-shortcut = 仍在尋找拼字錯誤。再選一次「{ $command }」以繼續。
spell-misspelled = 拼字錯誤：{ $word }。建議：{ $suggestions }。
spell-misspelled-no-suggestions = 拼字錯誤：{ $word }。沒有建議。
spell-needs-dictionary = 拼字檢查需要 Hunspell 字典。請為你的語言安裝一個（例如 hunspell-en-us）。
spell-needs-windows-language = 拼字檢查需要支援拼字的 Windows 語言。請在「設定 › 時間與語言 › 語言與地區」中新增。
spell-unavailable = 此系統尚不支援拼字檢查。
settings-spelling-language = 拼字語言
settings-spelling-match = 自動（您的語言）
view-minimap = 小地圖
view-invisible-characters = 不可見字元
status-invisibles-on = 已顯示不可見字元。
status-invisibles-off = 已隱藏不可見字元。
view-indent-guides = 縮排參考線
status-indent-guides-on = 已顯示縮排參考線。
status-indent-guides-off = 已隱藏縮排參考線。
view-column-guide = 欄參考線
status-wrap-on = 長行現在會依視窗寬度自動換行。
status-wrap-off = 長行不再自動換行。
settings-word-wrap = 長行自動換行
settings-minimap = 顯示小地圖
settings-invisibles = 顯示不可見字元
settings-indent-guides = 顯示縮排參考線
settings-indent-guides-detail = 適用於程式碼、設定和資料檔案。
settings-color-swatches = 顯示色彩樣本
settings-column-guide = 顯示欄參考線
settings-guide-column = 參考線所在欄
settings-suggest-words = 輸入程式碼時建議單字
settings-suggest-words-detail = 輸入三個字母後，顯示已開啟標籤頁中相符的單字與語言的關鍵字。在 Markdown 與純文字中，請使用「編輯」選單中的「補全單字」。
settings-close-pairs = 自動閉合括號和引號
settings-close-pairs-detail = 適用於程式碼、設定和資料檔案。也會關閉 HTML 和 XML 標籤。選取文字時，輸入的括號或引號會包住所選文字。
settings-mark-word = 標示所選單字的其他位置
edit-go-to-line = 移至行…
edit-go-to-heading = 移至標題…
goto-line-hint = 行 或 行:欄
goto-line-note = { $count ->
   *[other] 文件共有 { $count } 行。
    }
goto-line-invalid = 請輸入行號，可選擇在後面加上 :欄。
goto-heading-hint = 輸入以篩選標題
goto-heading-none = 此文件沒有標題。
edit-goto-anything = 移至任何位置…
goto-anything-hint = 檔名，或 :行、@符號、#文字
goto-anything-line = 移至第 { $line } 行
goto-anything-open = 已開啟
goto-anything-scanning = 正在列出 { $folder } 中的檔案…
goto-anything-scanned = { $folder } 中的檔案：{ $count }
goto-anything-ignored = 未列出的忽略項目：{ $count }
goto-anything-limit = 僅列出 { $folder } 中的前 { $max } 個檔案。
folder-search-no-access = 無法存取 { $folder }。選擇該資料夾以便在其中搜尋。
folder-access-message = 選擇 { $folder }，讓 Text³ 可以存取其中的檔案。
goto-anything-no-access = 無法存取 { $folder }。選擇該資料夾以列出其中的檔案。
folder-choose = 選擇資料夾…
goto-anything-symbols-none = 此文件中沒有符號。
goto-anything-matches-none = 此文件中沒有相符項目。
format-xml = XML
format-yaml = YAML
tools-tree-error = { $format } 無效，位於第 { $line } 行第 { $column } 欄：{ $reason }
edit-select-next-occurrence = 選取下一個符合項目
tools-record-macro = 開始或停止錄製巨集
tools-play-macro = 播放巨集
macro-recording = 正在錄製巨集
macro-recorded = { $count ->
   *[other] 巨集已錄製：{ $count } 個步驟。
    }
tools-compare-saved = 與已儲存的版本比較
tools-compare-clipboard = 與剪貼簿比較
compare-saved-label = 「{ $name }」（磁碟上）
compare-clipboard-label = 剪貼簿
compare-saved-failed = 無法讀取已儲存的檔案：{ $reason }
compare-clipboard-empty = 剪貼簿中沒有可比較的文字。
error-save-disk-full = 未儲存 { $name }：磁碟已滿。磁碟上的檔案未變更，你的文字仍在這裡。請釋放一些空間，或使用「另存新檔」將其儲存到其他位置。
error-save-permission = 未儲存 { $name }：你沒有在該位置寫入的權限。磁碟上的檔案未變更。請使用「另存新檔」將其儲存到其他位置。
error-save-read-only-volume = 未儲存 { $name }：磁碟為唯讀。磁碟上的檔案未變更。請使用「另存新檔」將其儲存到其他位置。
auto-save-refused = 未自動儲存：{ $reason }
auto-save-changed = 磁碟上的檔案已變更
auto-save-read-only = 唯讀
auto-save-disk-full = 磁碟已滿
auto-save-permission = 沒有寫入權限
auto-save-missing = 已不在磁碟上
auto-save-encoding = 有字元不在 { $encoding } 中
replace-preview-title = { $count ->
   *[other] 取代 { $count } 個符合項目？
    }
replace-preview-confirm = { $count ->
   *[other] 取代 { $count } 個
    }
replace-preview-more = 僅顯示前 200 行變更。
replace-preview-stale = 文件已變更，未取代任何內容。請重新執行「全部取代」。
encoding-detected = 已以 { $encoding } 打開（根據檔案內容偵測）。
encoding-suggested = 根據檔案內容建議的編碼：{ $encoding }。打開前請檢查預覽。
app-about = 關於 Text³
menu-help = 說明
app-help = Text³ 說明
app-keyboard-shortcuts = 鍵盤快速鍵
app-report-problem = 回報問題
about-version = 版本 { $version }
about-license = 依 Mozilla Public License 2.0 授權的自由開放原始碼軟體。
about-ai = 在維護者的指導下，借助 AI（Anthropic 的 Claude）開發。
about-notices = 第三方元件及其授權條款列於 THIRD_PARTY_NOTICES，隨每個版本一併提供。
about-source = GitHub 上的原始碼與問題回報
about-privacy = 隱私權政策
about-sponsor = 在 GitHub 上贊助 Text³
about-support = Text³ 免費、可離線使用，沒有廣告與追蹤。它的開發靠贊助維持。
about-support-store = Text³ 免費、可離線使用，沒有廣告與追蹤。
about-star = 在 GitHub 上為 Text³ 加星號
support-title = 支持 Text³
support-sponsor = 在 GitHub 上贊助
support-star = 在 GitHub 上加星號
support-thanks = 感謝你使用 Text³。
support-done = 完成
support-dont-show = 不再顯示
settings-support-note = 更新後顯示支持提示
support-link-hint = 在瀏覽器中開啟 github.com
tools-xml-validate = 驗證 XML
tools-yaml-validate = 驗證 YAML
tools-markup-valid = { $format } 有效
file-open-recent = 打開最近使用的項目…
file-save-all = 全部儲存
file-revert = 回復至已儲存的版本
recent-hint = 輸入以篩選最近使用的檔案
recent-none = 尚無最近使用的檔案。
revert-title = 要丟棄「{ $name }」的變更嗎？
revert-body = 將從磁碟重新載入檔案。未儲存的變更會遺失且無法還原。
revert-confirm = 丟棄並重新載入
revert-done = 已從磁碟重新載入「{ $name }」。
status-saved-all = { $count ->
    [0] 沒有需要儲存的內容。
   *[other] 已儲存 { $count } 個檔案。
    }
edit-toggle-comment = 切換行註解
edit-complete-word = 補全單字
menu-bookmarks = 書籤
edit-toggle-bookmark = 切換書籤
edit-next-bookmark = 下一個書籤
edit-prev-bookmark = 上一個書籤
edit-go-to-bookmark = 前往書籤…
edit-clear-bookmarks = 清除書籤
bookmark-added = 已在第 { $line } 行加入書籤。
bookmark-removed = 已移除第 { $line } 行的書籤。
bookmark-wrapped-first = 已回到第一個書籤。
bookmark-wrapped-last = 已回到最後一個書籤。
bookmark-none = 此文件沒有書籤。
bookmark-cleared = 已清除書籤。
bookmark-hint = 輸入以篩選書籤
bookmark-line = 第 { $line } 行
menu-markdown = Markdown
edit-md-bold = 粗體
edit-md-italic = 斜體
edit-md-code = 行內程式碼
edit-md-link = 連結
edit-md-heading = 標題
edit-md-bullet = 項目符號清單
edit-md-numbered = 編號清單
edit-md-task = 工作清單
edit-md-quote = 引言
md-heading-level = 標題層級 { $level }。
md-heading-removed = 已移除標題。
edit-indent = 縮排行
edit-outdent = 減少行縮排
comment-unsupported = 此檔案類型不支援行註解。
completion-list = 建議
completion-count = { $count ->
   *[other] { $count } 個建議
    }
completion-none = 沒有建議
tab-close-others = 關閉其他標籤頁
tab-close-all = 關閉所有標籤頁
file-copy-path = 複製檔案路徑
file-reveal-macos = 在 Finder 中顯示
file-reveal-windows = 在檔案總管中顯示
file-reveal-other = 在檔案管理員中顯示
status-path-copied = 已複製檔案路徑。
tabs-kept-unsaved = { $count ->
   *[other] 已保留 { $count } 個含未儲存變更的標籤頁。
    }
status-indent-tabs = 定位字元
status-indent-spaces = 空格: { $count }
find-searching = 正在搜尋…
compare-ignore-whitespace = 忽略空白
tools-compare-file = 與檔案比較…
compare-file-failed = 無法與 { $name } 比較：{ $reason }
cli-help =
    用法：
      text3 [檔案…]          開啟檔案
      text3 檔案:12:5        在指定的行與欄開啟檔案
      text3 --wait 檔案      等待檔案關閉
      text3 -                開啟其他程式的輸出
      text3 --diff 左 右     並排比較兩個檔案
      text3 --version        顯示版本
      text3 --help           顯示此說明
    以連字號開頭的檔案名稱前請使用 --。
input-too-large = 輸入超過 { $size } MB，未開啟。
input-unreadable = 無法將輸入讀取為 UTF-8 或 UTF-16 文字。
cli-unknown-option = 未知的選項 { $option }。
cli-diff-needs-two = --diff 需要兩個檔案：text3 --diff 左 右
window-move-tab-left = 向左移動標籤頁
window-move-tab-right = 向右移動標籤頁
edit-skip-occurrence = 跳至下一個符合項目
edit-insert-at-cursors = 插入文字或數字…
insert-at-cursors-hint = 文字，或像 1、10+5、001、0x0A 這樣的數字
insert-at-cursors-empty = 輸入文字，或起始數字加選用的 +間隔 或 -間隔。以撇號開頭可將數字當作文字插入。
insert-at-cursors-numbers = 在{ $count ->
        [one] 1 個游標處
       *[other] { $count } 個游標處
    }插入 { $values }
insert-at-cursors-text = 在{ $count ->
        [one] 1 個游標處
       *[other] { $count } 個游標處
    }插入「{ $text }」
insert-at-cursors-below-zero = 序列在第 { $n } 個游標處小於 0。請使用較小的間隔。
insert-at-cursors-too-large = 序列在第 { $n } 個游標處過大。請使用較小的起始值或間隔。
insert-at-cursors-nothing = 未插入任何內容。
tools-play-macro-times = 多次播放巨集…
macro-times-hint = 次數
macro-times-note = 1 到 { $max }
macro-times-invalid = 請輸入 1 到 { $max } 之間的數字。
view-outline = 大綱
view-distraction-free = 專注模式
focus-mode-on = 專注模式。按 Esc 離開。
focus-mode-off = 已離開專注模式
view-log-follow = 跟隨記錄
view-compare-ignore-whitespace = 比較時忽略空白
outline-empty = 此文件中沒有標題。
outline-close = 關閉大綱
folder-replace-placeholder = 取代為
folder-replace-name = 在檔案夾中取代為
folder-replace-run = 在檔案中取代…
replace-files-title = 要取代 { $files ->
   *[other] { $files } 個檔案中
    }的 { $count ->
   *[other] { $count } 個符合項目
    }嗎？
replace-files-body = 在標籤頁中開啟的檔案會在標籤頁中變更，且可以復原；請自行儲存這些檔案。其他檔案會立即儲存，若已啟用本機歷史記錄，其先前內容會保留在本機歷史記錄中。在此期間已於磁碟上變更的檔案將會略過。
replace-files-confirm = { $files ->
    [one] 在 { $files } 個檔案中取代
   *[other] 在 { $files } 個檔案中取代
}
replace-files-no-history = 本機歷史記錄已關閉，現在儲存的檔案將無法還原。
replace-files-done = 已取代 { $files ->
   *[other] { $files } 個檔案中
    }的 { $count ->
   *[other] { $count } 個符合項目
    }（在標籤頁中開啟：{ $open } 個，未儲存）。
replace-files-failed = { $failed ->
   *[other] { $failed } 個檔案未變更；第一個：
    } { $first }
image-outside = 此影像位於文件所在檔案夾之外。
image-allow = 顯示此檔案夾中的影像
cli-help-integration =
    與檔案管理器整合（僅限目前使用者）：
      text3 --register            將 Text³ 加入「開啟檔案」（Linux、Windows）
      text3 --unregister          再次移除
      text3 --default-apps[=plain,markdown,code,data,web]
                                  將 Text³ 設為這些檔案的預設 App
cli-registered = 已將 Text³ 加入「開啟檔案」。{ $place }
cli-unregistered = 已從「開啟檔案」中移除 Text³。
cli-register-failed = 無法變更檔案管理器整合：{ $reason }
cli-register-macos = macOS 上無需註冊：只要 Text³.app 位於「應用程式」檔案夾中，Finder 就會在「開啟檔案」中提供它。
cli-register-store-windows = Microsoft Store 版本不需註冊：Windows 會在「開啟檔案」中提供 Text³，預設應用程式可在「設定 › 應用程式 › 預設應用程式」中選擇。
cli-default-apps-set = Text³ 現在會開啟這些檔案類型：{ $types }
cli-default-apps-unknown = 不明的檔案類型群組：{ $group }。可用的群組：plain, markdown, code, data, web。
setup-title = 設定 Text³
default-apps-title = 用 Text³ 開啟檔案
default-apps-body = Text³ 可以成為按兩下這些檔案時開啟它們的 App。你可以稍後在「設定 › 一般」中變更。
default-apps-body-windows = 在 Windows 中，預設 App 由你自行選擇：Text³ 會開啟「設定 › 預設應用程式」，你可以在那裡為每種檔案類型選擇 Text³。
default-apps-unavailable = 此 Text³ 副本無法變更預設 App：它是可攜版，或在 macOS 上不是從 Text³.app 啟動的。
# Do not translate xdg-mime and xdg-utils (program and package names).
default-apps-unavailable-xdg = Text³ 無法變更預設應用程式：缺少 xdg-mime 程式。請安裝 xdg-utils 套件，然後重新開啟此視窗。
default-apps-stopped = 背景工作已停止。
default-apps-plain = 文字與記錄檔
default-apps-markdown = Markdown
default-apps-code = 原始碼與指令碼
default-apps-data = 資料與設定
default-apps-web = 網頁與樣式
default-apps-is-default = 已是 Text³
default-apps-apply = 將 Text³ 設為預設
default-apps-open-settings = 開啟 Windows 設定
default-apps-not-now = 以後再說
default-apps-close = 關閉
window-close = 關閉
default-apps-done = Text³ 現在會開啟所選的檔案類型。
default-apps-settings-opened = Windows 設定已開啟：請為 Text³ 應開啟的檔案類型選擇 Text³。
default-apps-failed = 無法變更預設 App：{ $reason }
settings-default-apps = 預設 App
settings-default-apps-button = 選擇檔案類型…
settings-tab-general = 一般
settings-tab-editor = 編輯器
settings-tab-appearance = 外觀
settings-shortcut-search = 搜尋命令或按鍵
settings-font = 字體
settings-font-default = 內建等寬字體
settings-font-filter = 篩選字型
settings-font-none = 沒有相符的字型
settings-font-count = { $count } 種字型
settings-font-loading = 正在尋找已安裝的字體…
settings-font-missing = 找不到字體 { $font }，改用內建字體。
language-auto = 自動偵測
language-choose = 選擇此分頁的語法語言
tools-xml-format = 格式化 XML
tools-save-macro = 儲存巨集…
tools-play-saved-macro = 播放已儲存的巨集…
tools-delete-saved-macro = 刪除已儲存的巨集…
macro-save-hint = 巨集名稱
macro-save-note = 同名的已儲存巨集將被取代。
macro-save-empty = 沒有可儲存的內容：請先錄製巨集。
macro-saved = 巨集已儲存：{ $name }
macro-deleted = 巨集已刪除：{ $name }
macro-name-invalid = 請輸入 1 到 { $max } 個字元的單行名稱。
macro-save-too-large = 此巨集太長，無法儲存。
macro-save-full = 最多可儲存 { $max } 個巨集。請先刪除一個。
macro-save-failed = 無法儲存巨集：{ $error }
macro-saved-hint = 輸入以篩選已儲存的巨集
macro-saved-none = 尚無已儲存的巨集。
settings-shortcut-import-npp = 從 Notepad++ 匯入…
settings-shortcut-import-npp-hint = 選擇 Notepad++ 的 shortcuts.xml。在 Windows 上它位於 %AppData%\Notepad++\shortcuts.xml。
settings-shortcut-import-npp-done = 已從 Notepad++ 匯入：{ $imported }。已略過：{ $skipped }。剩餘衝突：{ $conflicts }。
settings-shortcut-import-npp-failed = 無法匯入 { $name }：{ $reason }
settings-shortcut-import-npp-too-large = 檔案大於 1 MiB。
settings-shortcut-import-npp-invalid = 此檔案不是有效的 Notepad++ shortcuts.xml。
view-split-right = 向右分割
view-split-down = 向下分割
view-close-pane = 關閉窗格
view-focus-next-pane = 聚焦下一個窗格
view-focus-prev-pane = 聚焦上一個窗格
view-focus-next-region = 聚焦下一個區域
view-focus-prev-region = 聚焦上一個區域
status-pane-limit = 已達窗格上限（最多 { $max } 個）。
a11y-csv-grid = CSV 表格
a11y-log-lines = 記錄行
a11y-grid-cell = 第 { $row } 列，第 { $column } 欄：{ $name }
a11y-grid-cell-plain = 第 { $row } 列，第 { $column } 欄
a11y-grid-column-header = 第 { $column } 欄標題
a11y-grid-row-header = 第 { $row } 列
a11y-edit-field = 正在編輯：{ $item }
a11y-json-tree = JSON 樹
a11y-xml-tree = XML 樹
a11y-yaml-tree = YAML 樹
a11y-tree-item = 第 { $level } 層
a11y-tree-item-expanded = 第 { $level } 層，已展開
a11y-tree-item-collapsed = 第 { $level } 層，已收合
a11y-tree-object = 物件，項目數：{ $count }
a11y-tree-list = 清單，元素數：{ $count }
a11y-tree-element = 元素 { $name }
a11y-tree-attribute = 屬性 { $name }
a11y-tree-text = 文字
a11y-pane = 窗格 { $pane }/{ $count }：{ $name }
a11y-pane-active = 窗格 { $pane }/{ $count }：{ $name }，使用中
a11y-pane-editor = 文字編輯器，窗格 { $pane }/{ $count }：{ $name }
a11y-mermaid-flowchart = 流程圖。節點：{ $nodes }，連線：{ $links }。
a11y-mermaid-sequence = 循序圖。參與者：{ $participants }，訊息：{ $messages }。
a11y-mermaid-state = 狀態圖。狀態：{ $states }，轉換：{ $transitions }。
a11y-mermaid-class = 類別圖。類別：{ $classes }，關係：{ $relations }。
a11y-mermaid-er = 實體關聯圖。實體：{ $entities }，關聯：{ $relations }。
a11y-mermaid-gantt = 甘特圖，{ $title }。區段：{ $sections }，工作：{ $tasks }，從 { $start } 到 { $end }。
a11y-mermaid-gantt-untitled = 甘特圖。區段：{ $sections }，工作：{ $tasks }，從 { $start } 到 { $end }。
preview-mermaid-gantt-excludes = 已忽略排除的日期；期間以日曆天數計算。
a11y-mermaid-pie = 圓餅圖，{ $title }。{ $list }。
a11y-mermaid-pie-untitled = 圓餅圖。{ $list }。
a11y-mermaid-journey = 使用者旅程，{ $title }。區段：{ $sections }，工作：{ $tasks }。
a11y-mermaid-journey-untitled = 使用者旅程。區段：{ $sections }，工作：{ $tasks }。
preview-mermaid-journey-score = { $score }/5
a11y-mermaid-timeline = 時間軸，{ $title }。時期：{ $periods }，事件：{ $events }。
a11y-mermaid-timeline-untitled = 時間軸。時期：{ $periods }，事件：{ $events }。
a11y-mermaid-mindmap = 心智圖，{ $root }。想法：{ $ideas }。
a11y-mermaid-quadrant = 象限圖，{ $title }。點：{ $list }。
a11y-mermaid-quadrant-untitled = 象限圖。點：{ $list }。
preview-mermaid-pie-ignored = 不顯示值為零或負數的扇區。
a11y-task-empty = 空白任務
a11y-shortcut-change = 變更「{ $command }」的快速鍵
a11y-shortcut-change-current = 變更「{ $command }」的快速鍵，目前為 { $keys }
a11y-shortcut-reset = 重設「{ $command }」的快速鍵
status-line-ending-choose = 變更此檔案的換行字元
status-encoding-choose = 以其他編碼重新開啟或儲存
status-indent-choose = 變更此檔案的縮排
status-position-choose = 前往行
a11y-settings-sections = 設定區段
a11y-tab-strip = 已開啟的檔案
a11y-tab-unsaved = { $name }，有未儲存的變更
a11y-tab-log = { $name }，記錄檢視器，唯讀
a11y-tab-compare = { $left } 與 { $right } 的比較
migration-copied = 已將早期版本的設定和資料複製到 Text³。舊資料夾未作變更。

# Character and word count (status bar)
# How one thousand is written with digit grouping: the characters between
# 1 and 000 separate groups of three digits.
number-thousand = 1{ "," }000
count-status = 字元: { $chars } · 字詞: { $words }
count-status-selection = 字元: { $chars } / { $total-chars } · 字詞: { $words } / { $total-words }
count-choose = 字元、字詞、行與位元組數
count-a11y-pending = 字元與字詞：尚未計算。開啟即可計算。
count-heading-selection = 所選內容
count-heading-document = 文件
count-characters = 字元
count-characters-no-spaces = 字元（不含空格）
count-words = 字詞
count-lines = 行
count-bytes = 位元組 ({ $encoding })
count-unencodable = 部分字元無法以 { $encoding } 儲存。
count-counting = 正在計算…
settings-show-counts = 在狀態列顯示字元數與字詞數
view-folder-sidebar = 資料夾側邊欄
file-open-folder = 開啟資料夾…
view-reveal-in-sidebar = 在側邊欄中顯示目前檔案
sidebar-refresh = 重新整理
sidebar-close = 關閉資料夾側邊欄
sidebar-name = 資料夾側邊欄：{ $folder }
sidebar-name-empty = 資料夾側邊欄
sidebar-empty-title = 未開啟資料夾
sidebar-empty-body = 開啟資料夾即可在此檢視其中的檔案。
sidebar-loading = 正在載入…
sidebar-more = { $count ->
    [one] … 還有 1 項
   *[other] … 還有 { $count } 項
    }
sidebar-failed = 無法讀取此資料夾：{ $reason }
sidebar-open = 開啟
sidebar-open-other-pane = 在另一窗格中開啟
sidebar-new-file = 新增檔案
sidebar-new-folder = 新增資料夾
sidebar-rename = 重新命名
sidebar-trash = 移到垃圾桶
sidebar-name-field = 名稱
sidebar-trashed = 已將 { $name } 移到{ $bin }
sidebar-bin-macos = 垃圾桶
sidebar-bin-windows = 資源回收筒
sidebar-bin-other = 垃圾桶
sidebar-trash-title = 要將 { $name } 移到{ $bin }嗎？
sidebar-trash-body = 其中的項目數：{ $count }。可從{ $bin }還原。
sidebar-err-exists = 此處已有 { $name }。
sidebar-err-invalid = 名稱不得為空，也不得包含 \ : * ? { "\"" } < > |。
sidebar-err-outside = 該位置在已開啟的資料夾之外。
sidebar-err-rename = 無法重新命名 { $name }：{ $reason }。未變更任何內容。
sidebar-err-create = 無法建立 { $name }：{ $reason }。未變更任何內容。
sidebar-err-trash = 無法將 { $name } 移到{ $bin }：{ $reason }。未刪除。
sidebar-renamed = 已重新命名：{ $name }
sidebar-created = 已建立：{ $name }
file-rename = 重新命名檔案
goto-anything-no-folder = 儲存檔案或開啟資料夾以列出其中的檔案。

language-open-folder = 開啟語言定義資料夾
language-folder-failed = 無法開啟語言定義資料夾：{ $reason }
language-loaded = 已載入語言「{ $name }」。
language-error-line = { $file }，第 { $line } 行：{ $reason }
language-error-format = 應為「鍵 = 值」
language-error-key = 未知的鍵「{ $key }」
language-error-value = 「{ $key }」的值不被允許
language-error-limit = 「{ $key }」的項目超過 { $max } 個
language-error-name = { $file }：缺少名稱，或名稱已被其他語言使用
language-error-size = { $file } 大於 { $max } KB
language-error-read = 無法讀取 { $file }：{ $reason }
language-error-encoding = { $file } 不是 UTF-8 文字
language-error-too-many = 未讀取 { $file }：只讀取前 { $max } 個語言檔案
language-error-skipped = { $error }。此檔案未載入；其他語言仍可正常使用。請修正後重新儲存。

language-pick-hint = 輸入以篩選語法語言
theme-error-line = { $file }，第 { $line } 行：{ $reason }
theme-error-format = 應為「鍵 = 值」
theme-error-key = 未知的鍵「{ $key }」
theme-error-color = 「{ $key }」不是 #RRGGBB 色彩
theme-error-style = 「{ $key }」的色彩之後只能是 bold、italic 或 underline
theme-error-name = { $file }：缺少名稱
theme-error-size = { $file } 大於 { $max } KB
theme-error-encoding = { $file } 不是 UTF-8 文字
theme-error-read = 無法讀取 { $file }：{ $reason }
theme-error-too-many = 未讀取 { $file }：只讀取前 { $max } 個佈景主題檔案
theme-error-kept = { $error }。主題維持目前外觀；請修正檔案後重新儲存。
theme-file-missing = 主題檔案遺失或為空。主題維持目前外觀；請還原檔案並儲存。
theme-contrast-low = 對比度低：「{ $key }」在「{ $background }」上為 { $ratio }:1。建議至少 { $needed }:1。

file-print = 列印…
file-export-pdf = 匯出為 PDF…
print-line-numbers = 行號
print-syntax-colors = 語法顏色
print-header-footer = 頁首和頁尾
print-range = 要列印的文字
print-range-all = 全部文字
print-range-selection = 選取範圍
print-markdown-label = Markdown：
print-markdown = Markdown
print-markdown-source = 原始碼
print-markdown-preview = 預覽
print-page-of = 第 { $page } 頁，共 { $pages } 頁
print-preparing = 正在準備列印 { $name }
print-failed = 未列印 { $name }。你的文字未變更。
print-quit-waiting = { $name } 送到印表機後 Text³ 將結束。再次結束可立即結束。
print-quit-waiting-export = { $pdf } 儲存後 Text³ 將結束。再次結束可立即結束而不儲存。
pdf-export-title = 匯出為 PDF
pdf-export-button = 匯出
pdf-export-selection = 僅選取範圍
pdf-exporting = 正在匯出 { $pdf }。按 Esc 停止。
pdf-exported = 已匯出 { $pdf }
pdf-export-failed = 未儲存 { $pdf }：{ $reason }。你的文字未變更。請選擇其他位置後再試一次。
pdf-export-tab-closed = { $pdf } 未匯出：其分頁已關閉。
pdf-reason-denied = 無法儲存到該資料夾
pdf-reason-full = 磁碟已滿
pdf-reason-no-printer = 「Microsoft Print to PDF」印表機已在 Windows 功能中關閉或未安裝
pdf-reason-printer = 「Microsoft Print to PDF」印表機回報了工作問題
pdf-reason-other = 系統無法寫入 PDF
pdf-reason-open = 該檔案已在 Text³ 中開啟
pdf-export-in-use = { $pdf } 正由其他應用程式使用，因此未取代。新的 PDF 為 { $kept }。
pdf-export-appeared = 匯出期間出現了名為 { $pdf } 的檔案，因此未取代。新的 PDF 為 { $kept }。
goto-anything-moved = 此快捷鍵現在用於列印。移至任何位置為 { $shortcut }。
macos-local-network-usage = 讓列印對話框找到你區域網路上的印表機。Text³ 不會將其用於任何其他用途。

# Toolbar (#548)
view-toolbar = 工具列
menu-show = 顯示
settings-tab-toolbar = 工具列
settings-toolbar-show = 顯示工具列
settings-toolbar-items = 工具列項目
settings-toolbar-move-up = 上移
settings-toolbar-move-down = 下移
settings-toolbar-remove = 移除
settings-toolbar-add-command = 新增命令…
settings-toolbar-add-separator = 新增分隔線
settings-toolbar-reset = 還原為預設值
settings-toolbar-hint = 命令會新增在所選項目之後。拖曳項目可調整順序。
settings-toolbar-separator = 分隔線
settings-toolbar-empty = 工具列沒有項目。請新增命令，或還原為預設值。
settings-toolbar-moved = { $command }，第 { $position } 項，共 { $count } 項
toolbar-customize = 自訂工具列…
toolbar-hide = 隱藏工具列
toolbar-remove-item = 從工具列移除
toolbar-more = 更多工具列命令
a11y-toolbar = 工具列
palette-add-to-toolbar = 選擇要新增到工具列的命令
palette-on-toolbar = 已在工具列上

# Toolbar appearance (#780)
toolbar-display = 顯示
toolbar-icons-only = 僅圖示
toolbar-icons-text = 圖示與文字
toolbar-text-only = 僅文字
toolbar-icon-size = 圖示大小
toolbar-icon-small = 小
toolbar-icon-large = 大
toolbar-change-icon = 變更圖示…
toolbar-reset-icon = 重設圖示

# Change marks against the committed version (#466)
tools-compare-committed = 與已提交版本比較
compare-committed-label = 已提交版本
edit-next-change = 下一處變更
edit-prev-change = 上一處變更
edit-stage-change = 暫存變更
edit-discard-change = 捨棄變更
change-staged = 已暫存第 { $index } 處變更（共 { $total } 處）。
change-staged-unsaved = 已從編輯器中的文字暫存第 { $index } 處變更（共 { $total } 處，尚未儲存）。
change-discarded = 已捨棄第 { $index } 處變更（共 { $total } 處）。
change-already-staged = 第 { $index } 處變更已暫存。
change-none-here = 游標處沒有變更。
change-err-no-git = 找不到 Git。未做任何變更。
change-err-locked = Git 正忙於其他作業（index.lock）。請稍後再試。
change-err-conflict = 此檔案有合併衝突。請先解決。
change-err-failed = 無法暫存該變更：{ $reason }。您的文字未改變。
change-err-encoding = 只能暫存 UTF-8 檔案。未做任何變更。
settings-change-marks = 在邊欄標示已變更的行
change-added = 第 { $index }/{ $total } 處變更，{ $count ->
    [1] 第 { $first } 行
   *[other] 第 { $first }–{ $last } 行
    }，已新增
change-changed = 第 { $index }/{ $total } 處變更，{ $count ->
    [1] 第 { $first } 行
   *[other] 第 { $first }–{ $last } 行
    }，已修改
change-deleted = 第 { $index }/{ $total } 處變更，在第 { $line } 行之前刪除
change-deleted-end = 第 { $index }/{ $total } 處變更，在結尾刪除
change-none = 自上次提交以來沒有變更。
change-not-committed = 此檔案沒有已提交的版本。
change-too-large = 檔案太大，無法顯示變更標記。
compare-committed-unavailable = 無法開始讀取已提交的版本。
change-tip-added = 已新增的行
change-tip-changed = 已修改的行
change-tip-deleted = 上方有已刪除的行
settings-keymode = 按鍵模式
settings-keymode-standard = 標準
settings-keymode-vim = Vim
view-vim-mode = Vim 按鍵
vim-mode-normal = 一般
vim-mode-insert = 插入
vim-mode-visual = 視覺
vim-mode-visual-line = 視覺行
vim-announce-normal = 一般模式
vim-announce-insert = 插入模式
vim-announce-visual = 視覺模式
vim-announce-visual-line = 視覺行模式
vim-too-large = 該次數會產生過多文字。未做任何變更。
vim-label-search = 搜尋
vim-label-search-back = 向後搜尋
vim-label-command = 命令列
vim-not-found = 找不到模式：{ $pattern }
vim-no-search = 沒有上一次搜尋
vim-not-a-command = 不是 Text³ 指令：{ $text }

# Extension packages, data only (#942). A package is a folder in the
# extensions folder; “package” and “extension” mean that, not a software
# update or a spelling dictionary.
extensions-open-folder = 開啟擴充功能資料夾
extensions-folder-failed = 無法開啟擴充功能資料夾：{ $reason }
menu-extensions = 擴充功能
extensions-install-folder = 從資料夾安裝擴充功能…
extensions-install-file = 從檔案安裝擴充功能…
extensions-file-filter = 擴充功能壓縮檔
extensions-manage = 管理擴充功能…
extensions-use = 使用擴充功能
extensions-none = 尚未安裝任何擴充功能。
extension-not-loaded = 未載入：{ $reason }
extension-remove = 移除…
extension-remove-name = 移除「{ $name }」…
extension-install-title = 要安裝「{ $name }」嗎？
extension-replace-title = 要取代「{ $name }」嗎？
extension-install-version = 版本 { $version }
extension-install-author = 作者：{ $author }
extension-install-description = 說明：{ $description }
extension-install-contents = 語言：{ $languages }，佈景主題：{ $themes }，配方：{ $recipes }
extension-install-data-only = 其中只有資料，不會執行任何程式碼。
extension-install-hash = SHA-256
extension-replace-installed = 已安裝：版本 { $version }
extension-replace-new = 新的：版本 { $version }
extension-replace-note = 已安裝的檔案會被移除。
extension-replace-unreadable = 無法讀取已安裝的版本。
extension-install-confirm = 安裝
extension-replace-confirm = 取代
extension-installed = 擴充功能已安裝：{ $name }
extension-preparing = 正在檢查擴充功能…
extension-same = 這個擴充功能已經安裝。
extension-install-failed = 未安裝：{ $reason }。沒有任何變更。
extension-error-archive = 壓縮檔已損毀或無法讀取
extension-error-entry = 「{ $file }」的路徑不被允許
extension-error-duplicate = 「{ $file }」出現了兩次
extension-error-archive-size = 壓縮檔解開後的資料過多
extension-error-write = 無法寫入檔案
extension-error-changed = 對話框顯示後，已安裝的擴充功能發生了變更
extension-error-read = 無法讀取檔案
extension-what-mb = MB
extension-error-package = { $package }：{ $reason }
extension-error-manifest = package.toml 遺失或無效
extension-error-id = 資料夾名稱只能使用 a-z、0-9 和「-」，最多 32 個字元
extension-error-file-id = 檔案名稱只能使用 a-z、0-9 和「-」，最多 32 個字元
extension-error-limit = 超過 { $max } 個{ $what }
extension-what-packages = 套件
extension-what-files = 檔案
extension-error-link = 「{ $file }」是連結；不會跟隨連結
extension-error-recipe = { $file } 不是不超過 { $max } KB 的 UTF-8 文字
extension-error-clash = 「{ $name }」已被使用；此項未載入
extension-error-claimed = 「{ $name }」使用內建語言已處理的檔案類型；此項未載入
extension-error-more = 以及另外 { $count } 個問題
extension-what-recipe-mb = MB 的配方檔案

settings-icons = 圖示
settings-icons-default = Text³（預設）
icon-pack-error-size = 圖示包「{ $name }」超過 { $max } KB，將使用內建圖示
icon-pack-error-encoding = 圖示包「{ $name }」不是 UTF-8 文字，將使用內建圖示
icon-pack-error-read = 無法讀取圖示包「{ $name }」：{ $reason }
icon-pack-skipped = 圖示包「{ $name }」：{ $count } 個未使用，改為繪製內建圖示。第一個問題在第 { $line } 行：{ $reason }
icon-pack-why-syntax = 無法理解
icon-pack-why-range = 數字超出 -2 到 18 的範圍（圓半徑 0.1 到 10）
icon-pack-why-size = 線段或點太多
icon-pack-why-duplicate = 圖示定義了兩次
icon-pack-why-many = 只讀取前 200 個圖示

# Recipes (#956)
menu-recipes = 配方
tools-run-recipe = 執行配方…
tools-open-recipes-folder = 開啟配方資料夾
recipe-palette-entry = 配方：{ $name }
recipe-pick-hint = 選擇要執行的配方
recipe-pick-none = 尚無配方。請將 .t3recipe.json 檔案放入配方資料夾（工具 › 配方 › 開啟配方資料夾）。
recipe-error-step-failed = 第 { $n } 步（{ $action }）無法執行：{ $reason }。你的文字未變更。
recipe-error-unknown-step = 此配方使用了 Text³ 沒有的動作（{ $id }），未執行。
recipe-error-invalid = 此配方檔案無效。你的文字未變更。
recipe-cancelled = 配方已取消。你的文字未變更。
recipe-done = 配方已完成。步驟數：{ $count }。復原可還原。
recipe-stale = 配方執行期間文字已變更。你的文字未變更。
recipe-reason-too-large = 結果超過 64 MB
recipe-running = 正在執行 { $name }…
recipe-preview-title = 預覽：{ $name }
recipe-preview-confirm = 套用配方
recipe-folder-failed = 無法開啟配方資料夾：{ $reason }
recipe-loading = 正在尋找配方…
recipe-error-crashed = 配方意外停止。你的文字未變更。
recipe-example-tidy-lines = 整理行
recipe-example-unique-sorted = 移除重複並排序行
recipe-example-base64-json = 將 Base64 解碼為易讀的 JSON
recipe-example-json-url = 為 URL 壓縮 JSON
recipe-example-spaces-lf = 空格與 LF
recipe-example-label = { $name }（範例）
tools-copy-example-recipe = 複製範例配方…
recipe-copy-hint = 選擇要複製的範例
recipe-copied = 已複製到你的配方：{ $name }
recipe-copy-failed = 無法複製範例：{ $reason }
tools-save-recipe = 將最近的操作儲存為配方…
recipe-save-hint = 配方名稱
recipe-save-note = 步驟：{ $steps }。你的同名配方會被取代。
recipe-save-empty = 沒有可儲存的內容。請先使用「排序行」等工具操作。
recipe-save-too-long = 最多可儲存 { $max } 個操作。未儲存任何內容。
recipe-save-full = 最多可儲存 { $max } 個配方。請先刪除一個。
recipe-saved = 配方已儲存：{ $name }
recipe-save-failed = 無法儲存配方：{ $reason }
tools-new-recipe = 新增配方…
tools-edit-recipe = 編輯配方…
recipe-editor-title = 配方編輯器
recipe-edit-hint = 選擇要編輯的配方
recipe-steps = 步驟
recipe-add-step = 新增步驟…
recipe-no-steps = 還沒有步驟。請新增步驟。
recipe-step-remove-empty = 移除空行
recipe-step-reverse = 反轉行序
recipe-name-taken = 已有同名配方。
settings-editor-example-recipes = 顯示範例配方
