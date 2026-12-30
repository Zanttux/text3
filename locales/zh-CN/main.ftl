# Machine translation by Claude (AI); review by a native speaker required before release.
app-name = Text³
menu-file = 文件
file-open = 打开…
file-save = 存储
status-tabs = { $count ->
   *[other] { $count } 个标签页
    }
error-open = 无法打开“{ $name }”。
menu-edit = 编辑
file-new = 新建标签页
file-save-as = 存储为…
edit-undo = 撤销
edit-redo = 重做
edit-select-all = 全选
untitled = 未命名
window-title = { $dirty ->
    [yes] ● { $name } — Text³
   *[no] { $name } — Text³
    }
status-position = 行 { $line }，列 { $column }
status-selections = { $count ->
   *[other] { $count } 个选区
    }
status-saved = 已存储“{ $name }”
encoding-utf8 = UTF-8
encoding-utf8-bom = UTF-8（带 BOM）
encoding-utf16le = UTF-16 LE
encoding-utf16be = UTF-16 BE
line-ending-lf = LF
line-ending-crlf = CRLF
line-ending-cr = CR
line-ending-mixed = 混合换行符
editor-accessible-name = 文本编辑器
button-save = 存储
button-dont-save = 不存储
button-cancel = 取消
button-ok = 好
button-overwrite = 覆盖
button-save-as = 存储为…
dialog-unsaved-title = 要存储对“{ $name }”的更改吗？
dialog-unsaved-body = 如果不存储，你的更改将会丢失。
dialog-conflict-title = “{ $name }”已在磁盘上更改
dialog-conflict-body = 你打开此文件后，另一个程序修改了它。覆盖将替换这些更改。
dialog-readonly-title = “{ $name }”为只读
dialog-readonly-body = 请改用其他名称存储副本。
error-open-encoding = “{ $name }”不是 UTF-8 或 UTF-16 文本。文件未打开，因此其内容未更改。请使用“文件 > 以指定编码重新打开”选择编码。
error-save = 无法存储“{ $name }”：{ $reason }
menu-window = 窗口
edit-cut = 剪切
edit-copy = 拷贝
edit-paste = 粘贴
app-quit = 退出 Text³
app-hide = 隐藏 Text³
app-hide-others = 隐藏其他
app-show-all = 全部显示
window-minimize = 最小化
window-zoom = 缩放
status-recovered = 已恢复上次会话中未存储的更改
status-recovery-failed = 无法存储恢复副本：{ $reason }
status-hot-exit-failed = 无法为下次启动保留未保存的更改（{ $reason }），将改为询问。
status-hot-exit-too-large = { $name } 太大，无法保留到下次启动，将改为询问。
end-session-saving = 正在保留未保存的更改，供下次启动时使用
quit-waiting-unsaved = 未保存的更改保留供下次启动使用后，Text³ 将退出。
quit-waiting-history = { $name } 存入本地历史记录后，Text³ 将退出。再次退出可立即退出。
quit-waiting-history-clear = 本地历史记录清除后，Text³ 将退出。再次退出可立即退出。
status-restored-changed = 保留未保存的更改后，{ $name } 在磁盘上被修改。你的文本仍在标签页中，文件未被改动。
status-restored-missing = { $name } 已不在磁盘上。其未保存的文本保留在标签页中；保存会重新创建该文件。
edit-duplicate-line = 复制行
edit-delete-line = 删除行
edit-join-lines = 合并行
edit-move-line-up = 上移行
edit-move-line-down = 下移行
file-close-tab = 关闭标签页
file-reopen-tab = 重新打开已关闭的标签页
window-next-tab = 下一个标签页
window-prev-tab = 上一个标签页
tab-close = 关闭标签页
tab-missing-on-disk = 磁盘上找不到
tab-read-only = 只读
# Tooltip and accessible name of the arrow buttons at the left of the tab row.
# They scroll the row; they do not switch to another tab.
tabs-scroll-left = 向左滚动标签页
tabs-scroll-right = 向右滚动标签页
edit-find = 查找…
edit-find-next = 查找下一个
edit-find-prev = 查找上一个
edit-replace = 替换…
find-placeholder = 查找
replace-placeholder = 替换为
find-match-case = 区分大小写
find-whole-word = 全字匹配
find-regex = 正则表达式
find-no-results = 无结果
find-count = { $total ->
   *[other] { $total } 个匹配项
    }
find-count-current = 第 { $current } 个，共 { $total } 个
find-prev = 上一个匹配项
find-next = 下一个匹配项
find-close = 关闭查找
folder-close = 关闭文件夹搜索
replace-one = 替换
replace-all = 全部替换
status-replaced = { $count ->
   *[other] 已替换 { $count } 个匹配项
    }
language-plain = 纯文本
menu-view = 显示
app-settings = 设置…
menu-zoom = 缩放
view-zoom-in = 放大
view-zoom-out = 缩小
view-zoom-reset = 实际大小
settings-title = 设置
settings-font-size = 字体大小
settings-font-size-value = { $size } 磅
settings-tab-width = 制表符宽度
settings-insert-spaces = 按 Tab 键时插入空格
settings-theme = 主题
settings-theme-system = 跟随系统
settings-theme-system-detail = 跟随系统的浅色、深色和高对比度设置。
settings-theme-open-folder = 打开主题文件夹
settings-theme-import = 导入主题…
settings-theme-import-hint = 选择 TextMate 的 .tmTheme 或 VS Code 颜色主题 (.json)。它会一次性转换为主题文件夹中的 .theme 文件。
settings-theme-import-done = 已导入为 { $file }。颜色：{ $colours }。未使用的设置：{ $dropped }。
settings-theme-import-failed = 无法导入 { $name }：{ $reason }
settings-theme-import-too-large = 文件大于 1 MiB。
settings-theme-import-invalid = 该文件不是 TextMate .tmTheme，也不是 VS Code 颜色主题。
settings-theme-import-no-colours = 主题中没有 Text³ 可用的颜色。
settings-theme-import-no-folder = 没有设置文件夹。
# Settings › Appearance check box. The arrows scroll the row of open-file tabs sideways.
settings-tab-scroll-arrows = 显示用于滚动标签页的箭头
settings-tab-scroll-arrows-detail = 标签页放不下时，箭头显示在标签页左侧。
settings-theme-folder-failed = 无法打开主题文件夹：{ $reason }
settings-theme-light = 浅色
settings-theme-dark = 深色
settings-restore-session = 重新打开上次会话中的文件
settings-hot-exit = 退出时记住未保存的更改
settings-hot-exit-detail = 退出时不再逐个询问未保存的标签页。即使关闭了“重新打开上次会话中的文件”，未保存和无标题的标签页也会在下次启动时连同文本一起恢复。单独关闭某个标签页时仍会询问。
settings-auto-save = 自动存储文件
settings-auto-save-detail = 离开标签页或窗口时，以及输入短暂停顿后，存储已有名称的文件。绝不会替换磁盘上已被更改的文件。
settings-language = 语言
settings-language-system = 跟随系统
settings-language-note = 语言更改将在重新启动 Text³ 后生效。
settings-save-failed = 无法存储设置：{ $reason }
tools-export-settings = 导出设置…
tools-import-settings = 导入设置…
settings-file-filter = Text³ 设置
settings-exported = 设置已导出。
settings-exported-macros = 设置已导出。宏包含录制时输入的文本。
settings-export-failed = 未导出设置：{ $reason }
settings-import-failed = 未导入设置：{ $reason }
settings-import-other = 文件已损坏或不是导出的设置文件
settings-import-newer = 文件由更新版本的 Text³ 导出
settings-import-macros-full = 宏的数量会过多
settings-import-same = 这些设置已在使用。
settings-import-title = 要导入设置吗？
settings-import-button = 导入
settings-import-changes = 将更改的设置：{ $count }
settings-import-change = { $name }：{ $old } → { $new }
settings-import-more = 以及另外 { $count } 项
settings-import-shortcuts = 将更改的快捷键：{ $count }
settings-import-themes = 主题：添加 { $added } 个，替换 { $replaced } 个
settings-import-languages = 语言：添加 { $added } 个，替换 { $replaced } 个
settings-import-recipes = 配方：添加 { $added } 个，替换 { $replaced } 个
settings-import-macros = 宏：添加 { $added } 个，替换 { $replaced } 个
settings-import-note = 不会删除任何内容。文件只包含数据，不会运行代码。
settings-import-backup = 当前设置会先存储为 { $file }。要恢复，请导入该文件。已添加的项目会保留。
settings-import-no-backup = 无法先存储当前设置：{ $reason }
settings-import-left = { $reason }。已更改：{ $items }
settings-imported = 设置已导入。
settings-value-on = 开
settings-value-off = 关
view-command-palette = 命令面板…
palette-placeholder = 输入命令
view-markdown-source = Markdown 源代码
view-markdown-split = Markdown 源代码和预览
view-markdown-preview = Markdown 预览
preview-too-large = 此文稿过大，无法预览。
preview-mermaid-unsupported-type = 不支持此图表类型；正在显示源代码。
preview-mermaid-unsupported-syntax = 图表使用了无法绘制的语法；正在显示源代码。
preview-mermaid-too-large = 图表过大，无法绘制；正在显示源代码。
menu-tools = 工具
menu-encoding = 编码
menu-format = 格式化与验证
menu-clean-lines = 排序与清理行
menu-case = 转换大小写
menu-convert = 转换
menu-line-endings = 行尾
menu-indentation = 缩进
menu-compare = 比较
menu-macros = 宏
menu-folding = 折叠
menu-panes = 窗格
menu-lines = 行
menu-cursors = 多光标
menu-record-macro = 录制宏
menu-stop-macro = 停止录制宏
menu-line-ending-lf = LF (Unix/macOS)
menu-line-ending-crlf = CRLF (Windows)
tools-json-validate = 验证 JSON
tools-json-format = 格式化 JSON
tools-json-minify = 压缩 JSON
tools-sort-lines = 排序行
tools-sort-lines-desc = 降序排序行
tools-sort-lines-natural = 按自然顺序排序行
tools-sort-lines-ignoring-case = 排序行（不区分大小写）
tools-unique-lines = 移除重复行
tools-trim-trailing = 删除行尾空白
tools-upper-case = 转为大写
tools-lower-case = 转为小写
tools-title-case = 首字母大写
# The next five are written in the style they name, in every language.
tools-camel-case = camelCase
tools-pascal-case = PascalCase
tools-snake-case = snake_case
tools-kebab-case = kebab-case
tools-constant-case = CONSTANT_CASE
tools-base64-encode = Base64 编码
tools-base64-decode = Base64 解码
tools-url-encode = URL 编码
tools-url-decode = URL 解码
tools-timestamp-utc = 转换时间戳 (UTC)
tools-timestamp-local = 转换时间戳 (本地)
tools-uuid-insert = 插入 UUID
tools-base64-error = 无效的 Base64：第 { $position } 个位置有意外字符
tools-base64-not-text = 解码后的 Base64 不是有效的 UTF-8 文本
tools-url-error = 第 { $position } 个位置的百分号编码无效
tools-timestamp-error = 不是 Unix 时间戳或 ISO 8601 日期
tools-convert-partial = { $count ->
   *[other] 有 { $count } 个选区无法转换；未做任何更改
}
tools-too-large = 选区过大，无法转换（上限 10 MB）
tools-timestamp-done = 已按 { $zone } 转换
tools-zone-local = 本地时间 (UTC{ $offset })
tools-to-lf = 将换行符转换为 LF
tools-to-crlf = 将换行符转换为 CRLF
tools-indent-default = 使用默认缩进
tools-indent-spaces = 使用空格缩进
tools-indent-tabs = 使用制表符缩进
tools-indent-width-2 = 制表符宽度：2
tools-indent-width-4 = 制表符宽度：4
tools-indent-width-8 = 制表符宽度：8
tools-indent-to-spaces = 将缩进转换为空格
tools-indent-to-tabs = 将缩进转换为制表符
tools-indent-settings = 缩进设置…
tools-choose-language = 选择语法语言…
tools-json-valid = JSON 有效
tools-done = 完成。撤销可还原。
tools-no-change = 无需更改
tools-json-error = JSON 无效，位于第 { $line } 行第 { $column } 列：{ $reason }
json-reason-unterminated-string = 字符串未结束
json-reason-invalid-u-escape = 无效的 \u 转义
json-reason-invalid-escape = 无效的转义
json-reason-control-character-in-string = 字符串中含有控制字符
json-reason-invalid-number = 无效的数字
json-reason-unexpected-character = 意外的字符
json-reason-unexpected-content-after-the-value = 值后有意外内容
json-reason-unexpected-comma = 意外的逗号
json-reason-expected-a-string-key = 应为字符串键
json-reason-expected = 应为 ':'
json-reason-expected-or-a-closing-bracket = 应为 ',' 或右括号
json-reason-expected-a-value = 应为值
json-reason-empty-document = 空文稿
json-reason-unexpected-end-of-input = 输入意外结束
json-reason-too-deeply-nested-to-format = 嵌套过深，无法格式化
tools-compare = 比较…
compare-need-two = 请打开另一个标签页进行比较。
compare-pick-placeholder = 将“{ $name }”与以下项比较
compare-count = { $count ->
    [0] 无差异
   *[other] { $count } 处更改
    }
compare-to-left = 将此更改拷贝到左侧
compare-to-right = 将此更改拷贝到右侧
compare-stale = 比较期间文稿已更改。比较已刷新；请重试。
view-structured = 结构化视图 (CSV, JSON, XML, YAML)
csv-delimiter = 分隔符
csv-delimiter-comma = 逗号
csv-delimiter-semicolon = 分号
csv-delimiter-tab = 制表符
csv-delimiter-pipe = 竖线
csv-rows = { $count ->
   *[other] { $count } 行
    }
csv-unterminated = 从第 { $line } 行开始的引号未闭合
csv-truncated = 仅显示前 200,000 行
csv-edit-cell = 编辑单元格
csv-insert-row-below = 在下方插入行
csv-delete-row = 删除行
csv-read-only = 只读文件：无法编辑表格
json-more = … 还有 { $count } 项
json-edit-value = 编辑值
json-rename-key = 重命名键
json-add-after = 在后面添加
json-add-inside = 在内部添加
json-delete-node = 删除
json-read-only = 只读文件：无法编辑树
json-invalid-value = 不是有效的 JSON 值
json-duplicate-key = 对象中已有同名的键
xml-edit-value = 编辑值
xml-edit-text = 编辑文本
xml-rename = 重命名
xml-add-attribute = 添加属性
xml-add-child = 添加子元素
xml-add-after = 在后面添加
xml-delete = 删除
xml-invalid-name = 不是有效的 XML 名称
xml-duplicate-attribute = 该元素已有同名属性
xml-not-well-formed = 此更改会使 XML 无效
yaml-not-preserved = 此更改会改动 YAML 的其他部分
yaml-key-too-long = 键最多 1024 个字符
yaml-read-only-flow = 流式风格（写在括号内）暂时无法在树中编辑
yaml-read-only-anchor = 带锚点 (&) 的值无法在树中编辑
yaml-read-only-tag = 带标签 (!) 的值无法在树中编辑
yaml-read-only-alias = 别名 (*) 无法在树中编辑
yaml-read-only-block-scalar = 文本块（| 或 >）暂时无法在树中编辑
yaml-read-only-complex-key = 复杂键无法在树中编辑
yaml-read-only-document = 树中只能编辑第一个文档
yaml-read-only-layout = 此条目与其他内容共用行，因此无法在此更改
yaml-read-only-only-child = 唯一的条目无法删除
dialog-open-link-title = 要在网页浏览器中打开此链接吗？
button-open = 打开
link-blocked = 为安全起见，不会打开此类链接。
link-not-found = 找不到链接的文件：{ $target }
enc-windows-1252 = 西欧语言
enc-iso-8859-15 = 西欧语言
enc-windows-1250 = 中欧语言
enc-iso-8859-2 = 中欧语言
enc-windows-1251 = 西里尔文
enc-koi8-r = 西里尔文
enc-windows-1253 = 希腊语
enc-windows-1254 = 土耳其语
enc-windows-1255 = 希伯来语
enc-windows-1256 = 阿拉伯语
enc-windows-1257 = 波罗的海语言
enc-windows-874 = 泰语
enc-shift_jis = 日语
enc-euc-jp = 日语
enc-gb18030 = 简体中文
enc-big5 = 繁体中文
enc-euc-kr = 韩语
file-reopen-encoding = 以指定编码重新打开…
file-save-encoding = 以指定编码存储…
encoding-reopen-title = 以指定编码重新打开
encoding-save-title = 以指定编码存储
encoding-not-exact = 使用此编码无法在不更改文件的情况下打开它：{ $reason }
encoding-unencodable = “{ $character }”无法以 { $encoding } 存储。请选择其他编码或修改文本；未写入任何内容。
encoding-save-first = 以其他编码重新打开前，请先存储或撤销你的更改。
image-remote = 不加载远程图像。
image-blocked = 仅显示此文稿所在文件夹中的图像。
image-unsupported = 不支持的图像格式。
image-too-large = 图像过大，无法显示。
image-unreadable = 无法读取图像。
settings-theme-high-contrast = 高对比度深色
settings-theme-high-contrast-light = 高对比度浅色
view-fold = 折叠
view-unfold = 展开
view-unfold-all = 全部展开
settings-shortcuts = 键盘快捷键
settings-keymap-preset = 预设
settings-keymap-default = Text³
settings-keymap-notepadpp = Notepad++
settings-shortcut-change = 更改
settings-shortcut-reset = 还原
settings-shortcut-press = 请按下快捷键…（按 Esc 取消）
settings-shortcut-moved = 快捷键原先分配给：
edit-find-in-folder = 在文件夹中查找…
folder-search-placeholder = 在文件夹中查找
folder-search-ignored = 搜索被忽略的文件
folder-search-ignored-detail = 同时搜索 .gitignore 指定的内容和 target 等构建文件夹。隐藏文件仍会跳过。
folder-search-ignored-count = 未搜索的忽略项：{ $count }
folder-search-run = 搜索
folder-search-stop = 停止
folder-search-no-folder = 选择文件夹
folder-search-summary = { $files ->
   *[other] { $files } 个文件中
    }共 { $count ->
   *[other] { $count } 个匹配项
    }
app-check-updates = 检查更新…
update-checking = 正在检查更新…
update-up-to-date = Text³ { $version } 是最新版本。
update-no-releases = Text³ 尚未发布任何版本。
update-failed = 无法检查更新：{ $reason }
update-invalid = 意外的响应
update-available-title = Text³ { $version } 现已推出
update-available-body = 请打开下载页面获取。Text³ 不会自行下载或安装任何内容。
update-open-page = 打开下载页面
update-later = 稍后
settings-check-updates = 检查更新
settings-check-updates-detail = 每天向 github.com 查询一次此通道的最新构建。不会发送其他任何信息。
first-run-check-updates = 每天检查一次更新
first-run-check-updates-detail = 向 github.com 查询最新版本。不会发送其他任何信息。你可以稍后在“设置 › 通用”中更改。
first-run-check-updates-nightly-detail = 检查每夜构建；每夜构建由每次更改生成，未像正式版本那样经过测试。每天向 github.com 查询一次。不会发送其他任何信息。你可以稍后在“设置 › 通用”中更改。
settings-updates-off = 关闭
settings-updates-stable = 稳定版
settings-updates-nightly = 每夜构建
settings-updates-nightly-detail = 每夜构建由每次更改生成，未像正式版本那样经过测试。每天向 github.com 查询一次。不会发送其他任何信息。
update-status-available = Text³ { $version } 现已推出
update-status-nightly = 有更新的每夜构建（{ $date }）
update-nightly-title = 有更新的每夜构建
update-nightly-body = 构建于 { $date }。请打开下载页面获取。Text³ 不会自行下载或安装任何内容。
file-local-history = 本地历史记录…
menu-local-history = 本地历史记录
file-clear-history = 清除本地历史记录…
history-title = { $name } 的本地历史记录
history-open = 打开
history-restore = 恢复
history-empty = 尚无已存储的版本。每次存储时都会保留一份副本。
history-unreadable = 无法读取此版本。
history-just-now = 刚刚
history-minutes-ago = { $count ->
   *[other] { $count } 分钟前
    }
history-hours-ago = { $count ->
   *[other] { $count } 小时前
    }
history-days-ago = { $count ->
   *[other] { $count } 天前
    }
history-purge-title = 要删除全部本地历史记录吗？
history-purge-body = 所有文件的已存储副本将从此电脑中移除。文件本身不会被更改。
history-purge-confirm = 删除历史记录
history-purged = 已删除本地历史记录。
settings-local-history = 保留已存储文件的本地历史记录
settings-local-history-detail = 每个文件最多保留 50 个版本，保留 30 天，仅存于此电脑。
file-open-log = 在日志查看器中打开…
log-lines = { $count ->
   *[other] { $count } 行
    }
log-indexing = 正在读取… { $percent }%
log-matches = { $count ->
   *[other] { $count } 行匹配
    }
log-filter-hint = 筛选行
log-bad-pattern = 无效的模式
log-follow = 跟随
log-opened-large = “{ $name }”较大，因此已在日志查看器中以只读方式打开。
tab-pin = 固定标签页
tab-unpin = 取消固定标签页
edit-add-cursor-above = 在上方添加光标
edit-add-cursor-below = 在下方添加光标
view-word-wrap = 自动换行
view-check-spelling = 检查拼写
menu-go-to = 转到
edit-next-spelling-error = 下一个拼写错误
edit-prev-spelling-error = 上一个拼写错误
spell-no-suggestions = 没有建议
spell-add = 添加到词典
spell-ignore = 在此文档中忽略
spell-no-errors = 没有拼写错误。
spell-dictionary-add-failed = 无法添加单词：{ $error }。已保存的单词没有改变。请检查个人词典文件，然后重试。
spell-search-paused = 仍在查找拼写错误。再次按 { $shortcut } 继续。
spell-search-paused-no-shortcut = 仍在查找拼写错误。再次选择“{ $command }”继续。
spell-misspelled = 拼写错误：{ $word }。建议：{ $suggestions }。
spell-misspelled-no-suggestions = 拼写错误：{ $word }。没有建议。
spell-needs-dictionary = 拼写检查需要 Hunspell 词典。请为你的语言安装一个（例如 hunspell-en-us）。
spell-needs-windows-language = 拼写检查需要支持拼写的 Windows 语言。请在“设置 › 时间和语言 › 语言和区域”中添加。
spell-unavailable = 此系统暂不支持拼写检查。
settings-spelling-language = 拼写语言
settings-spelling-match = 自动（您的语言）
view-minimap = 小地图
view-invisible-characters = 不可见字符
status-invisibles-on = 已显示不可见字符。
status-invisibles-off = 已隐藏不可见字符。
view-indent-guides = 缩进参考线
status-indent-guides-on = 已显示缩进参考线。
status-indent-guides-off = 已隐藏缩进参考线。
view-column-guide = 列参考线
status-wrap-on = 长行现在会按窗口宽度自动换行。
status-wrap-off = 长行不再自动换行。
settings-word-wrap = 长行自动换行
settings-minimap = 显示小地图
settings-invisibles = 显示不可见字符
settings-indent-guides = 显示缩进参考线
settings-indent-guides-detail = 适用于代码、配置和数据文件。
settings-color-swatches = 显示颜色样本
settings-column-guide = 显示列参考线
settings-guide-column = 参考线所在列
settings-suggest-words = 输入代码时建议单词
settings-suggest-words-detail = 输入三个字母后，显示已打开标签页中匹配的单词和语言的关键字。在 Markdown 和纯文本中，请使用“编辑”菜单中的“补全单词”。
settings-close-pairs = 自动闭合括号和引号
settings-close-pairs-detail = 适用于代码、配置和数据文件。也会闭合 HTML 和 XML 标签。选中文本时，输入的括号或引号会包围所选文本。
settings-mark-word = 标记所选单词的其他位置
edit-go-to-line = 转到行…
edit-go-to-heading = 转到标题…
goto-line-hint = 行 或 行:列
goto-line-note = { $count ->
   *[other] 文档共有 { $count } 行。
    }
goto-line-invalid = 请输入行号，可选择在后面加上 :列。
goto-heading-hint = 输入以筛选标题
goto-heading-none = 此文档没有标题。
edit-goto-anything = 转到任意位置…
goto-anything-hint = 文件名，或 :行、@符号、#文本
goto-anything-line = 转到第 { $line } 行
goto-anything-open = 已打开
goto-anything-scanning = 正在列出 { $folder } 中的文件…
goto-anything-scanned = { $folder } 中的文件：{ $count }
goto-anything-ignored = 未列出的忽略项：{ $count }
goto-anything-limit = 仅列出 { $folder } 中的前 { $max } 个文件。
folder-search-no-access = 无法访问 { $folder }。选择该文件夹以便在其中搜索。
folder-access-message = 选择 { $folder }，让 Text³ 可以访问其中的文件。
goto-anything-no-access = 无法访问 { $folder }。选择该文件夹以列出其中的文件。
folder-choose = 选择文件夹…
goto-anything-symbols-none = 此文档中没有符号。
goto-anything-matches-none = 此文档中没有匹配项。
format-xml = XML
format-yaml = YAML
tools-tree-error = { $format } 无效，位于第 { $line } 行第 { $column } 列：{ $reason }
edit-select-next-occurrence = 选择下一个匹配项
tools-record-macro = 开始或停止录制宏
tools-play-macro = 回放宏
macro-recording = 正在录制宏
macro-recorded = { $count ->
   *[other] 宏已录制：{ $count } 步。
    }
tools-compare-saved = 与已存储的版本比较
tools-compare-clipboard = 与剪贴板比较
compare-saved-label = “{ $name }”（磁盘上）
compare-clipboard-label = 剪贴板
compare-saved-failed = 无法读取已存储的文件：{ $reason }
compare-clipboard-empty = 剪贴板中没有可比较的文本。
error-save-disk-full = 未保存 { $name }：磁盘已满。磁盘上的文件未被更改，你的文本仍在这里。请释放一些空间，或使用“存储为”将其保存到其他位置。
error-save-permission = 未保存 { $name }：你没有在该位置写入的权限。磁盘上的文件未被更改。请使用“存储为”将其保存到其他位置。
error-save-read-only-volume = 未保存 { $name }：磁盘为只读。磁盘上的文件未被更改。请使用“存储为”将其保存到其他位置。
auto-save-refused = 未自动存储：{ $reason }
auto-save-changed = 磁盘上的文件已更改
auto-save-read-only = 只读
auto-save-disk-full = 磁盘已满
auto-save-permission = 没有写入权限
auto-save-missing = 已不在磁盘上
auto-save-encoding = 有字符不在 { $encoding } 中
replace-preview-title = { $count ->
   *[other] 替换 { $count } 个匹配项？
    }
replace-preview-confirm = { $count ->
   *[other] 替换 { $count } 个
    }
replace-preview-more = 仅显示前 200 行更改。
replace-preview-stale = 文档已更改，未替换任何内容。请重新运行“全部替换”。
encoding-detected = 已按 { $encoding } 打开（根据文件内容检测）。
encoding-suggested = 根据文件内容建议的编码：{ $encoding }。打开前请检查预览。
app-about = 关于 Text³
menu-help = 帮助
app-help = Text³ 帮助
app-keyboard-shortcuts = 键盘快捷键
app-report-problem = 报告问题
about-version = 版本 { $version }
about-license = 基于 Mozilla Public License 2.0 的自由开源软件。
about-ai = 在维护者的指导下，借助 AI（Anthropic 的 Claude）开发。
about-notices = 第三方组件及其许可证列于 THIRD_PARTY_NOTICES 中，每个版本均附带该文件。
about-source = GitHub 上的源代码和问题
about-privacy = 隐私政策
about-sponsor = 在 GitHub 上赞助 Text³
about-support = Text³ 免费、可离线使用，没有广告和跟踪。它的开发依靠赞助维持。
about-support-store = Text³ 免费、可离线使用，没有广告和跟踪。
about-star = 在 GitHub 上为 Text³ 加星标
support-title = 支持 Text³
support-sponsor = 在 GitHub 上赞助
support-star = 在 GitHub 上加星标
support-thanks = 感谢你使用 Text³。
support-done = 完成
support-dont-show = 不再显示
settings-support-note = 更新后显示支持提示
support-link-hint = 在浏览器中打开 github.com
tools-xml-validate = 验证 XML
tools-yaml-validate = 验证 YAML
tools-markup-valid = { $format } 有效
file-open-recent = 打开最近使用…
file-save-all = 全部存储
file-revert = 复原到存储的版本
recent-hint = 键入以过滤最近使用的文件
recent-none = 尚无最近使用的文件。
revert-title = 要放弃对“{ $name }”的更改吗？
revert-body = 将从磁盘重新载入文件。未存储的更改将丢失且无法撤销。
revert-confirm = 放弃并重新载入
revert-done = 已从磁盘重新载入“{ $name }”。
status-saved-all = { $count ->
    [0] 没有需要存储的内容。
   *[other] 已存储 { $count } 个文件。
    }
edit-toggle-comment = 切换行注释
edit-complete-word = 补全单词
menu-bookmarks = 书签
edit-toggle-bookmark = 切换书签
edit-next-bookmark = 下一个书签
edit-prev-bookmark = 上一个书签
edit-go-to-bookmark = 转到书签…
edit-clear-bookmarks = 清除书签
bookmark-added = 已在第 { $line } 行添加书签。
bookmark-removed = 已移除第 { $line } 行的书签。
bookmark-wrapped-first = 已回到第一个书签。
bookmark-wrapped-last = 已回到最后一个书签。
bookmark-none = 此文档没有书签。
bookmark-cleared = 已清除书签。
bookmark-hint = 输入以筛选书签
bookmark-line = 第 { $line } 行
menu-markdown = Markdown
edit-md-bold = 粗体
edit-md-italic = 斜体
edit-md-code = 行内代码
edit-md-link = 链接
edit-md-heading = 标题
edit-md-bullet = 项目符号列表
edit-md-numbered = 编号列表
edit-md-task = 任务列表
edit-md-quote = 引用
md-heading-level = 标题级别 { $level }。
md-heading-removed = 已移除标题。
edit-indent = 缩进行
edit-outdent = 减少行缩进
comment-unsupported = 此文件类型不支持行注释。
completion-list = 建议
completion-count = { $count ->
   *[other] { $count } 个建议
    }
completion-none = 没有建议
tab-close-others = 关闭其他标签页
tab-close-all = 关闭所有标签页
file-copy-path = 复制文件路径
file-reveal-macos = 在访达中显示
file-reveal-windows = 在资源管理器中显示
file-reveal-other = 在文件管理器中显示
status-path-copied = 已复制文件路径。
tabs-kept-unsaved = { $count ->
   *[other] 已保留 { $count } 个含未保存更改的标签页。
    }
status-indent-tabs = 制表符
status-indent-spaces = 空格: { $count }
find-searching = 正在搜索…
compare-ignore-whitespace = 忽略空白
tools-compare-file = 与文件比较…
compare-file-failed = 无法与 { $name } 比较：{ $reason }
cli-help =
    用法：
      text3 [文件…]          打开文件
      text3 文件:12:5        在指定的行和列打开文件
      text3 --wait 文件      等待文件关闭
      text3 -                打开其他程序的输出
      text3 --diff 左 右     并排比较两个文件
      text3 --version        显示版本
      text3 --help           显示此帮助
    以短横线开头的文件名前请使用 --。
input-too-large = 输入超过 { $size } MB，未打开。
input-unreadable = 无法将输入读取为 UTF-8 或 UTF-16 文本。
cli-unknown-option = 未知选项 { $option }。
cli-diff-needs-two = --diff 需要两个文件：text3 --diff 左 右
window-move-tab-left = 向左移动标签页
window-move-tab-right = 向右移动标签页
edit-skip-occurrence = 跳到下一个匹配项
edit-insert-at-cursors = 插入文本或数字…
insert-at-cursors-hint = 文本，或像 1、10+5、001、0x0A 这样的数字
insert-at-cursors-empty = 输入文本，或起始数字加可选的 +步长 或 -步长。以撇号开头可将数字作为文本插入。
insert-at-cursors-numbers = 在{ $count ->
        [one] 1 个光标处
       *[other] { $count } 个光标处
    }插入 { $values }
insert-at-cursors-text = 在{ $count ->
        [one] 1 个光标处
       *[other] { $count } 个光标处
    }插入“{ $text }”
insert-at-cursors-below-zero = 序列在第 { $n } 个光标处小于 0。请使用更小的步长。
insert-at-cursors-too-large = 序列在第 { $n } 个光标处过大。请使用更小的起始值或步长。
insert-at-cursors-nothing = 未插入任何内容。
tools-play-macro-times = 多次回放宏…
macro-times-hint = 次数
macro-times-note = 1 到 { $max }
macro-times-invalid = 请输入 1 到 { $max } 之间的数字。
view-outline = 大纲
view-distraction-free = 免打扰模式
focus-mode-on = 免打扰模式。按 Esc 退出。
focus-mode-off = 已退出免打扰模式
view-log-follow = 跟随日志
view-compare-ignore-whitespace = 比较时忽略空白
outline-empty = 此文档中没有标题。
outline-close = 关闭大纲
folder-replace-placeholder = 替换为
folder-replace-name = 在文件夹中替换为
folder-replace-run = 在文件中替换…
replace-files-title = 要替换 { $files ->
   *[other] { $files } 个文件中
    }的 { $count ->
   *[other] { $count } 个匹配项
    }吗？
replace-files-body = 在标签页中打开的文件会在标签页中更改，并且可以撤销；请自行保存这些文件。其他文件会立即保存，如果已启用本地历史记录，其先前内容会保留在本地历史记录中。在此期间已在磁盘上更改的文件将被跳过。
replace-files-confirm = { $files ->
    [one] 在 { $files } 个文件中替换
   *[other] 在 { $files } 个文件中替换
}
replace-files-no-history = 本地历史记录已关闭，现在保存的文件将无法恢复。
replace-files-done = 已替换 { $files ->
   *[other] { $files } 个文件中
    }的 { $count ->
   *[other] { $count } 个匹配项
    }（在标签页中打开：{ $open } 个，未保存）。
replace-files-failed = { $failed ->
   *[other] { $failed } 个文件未更改；第一个：
    } { $first }
image-outside = 此图像位于文稿所在文件夹之外。
image-allow = 显示此文件夹中的图像
cli-help-integration =
    与文件管理器集成（仅限当前用户）：
      text3 --register            将 Text³ 添加到“打开方式”（Linux、Windows）
      text3 --unregister          再次移除
      text3 --default-apps[=plain,markdown,code,data,web]
                                  将 Text³ 设为这些文件的默认应用
cli-registered = 已将 Text³ 添加到“打开方式”。{ $place }
cli-unregistered = 已从“打开方式”中移除 Text³。
cli-register-failed = 无法更改文件管理器集成：{ $reason }
cli-register-macos = macOS 上无需注册：只要 Text³.app 位于“应用程序”文件夹中，访达就会在“打开方式”中提供它。
cli-register-store-windows = Microsoft Store 版本无需注册：Windows 会在“打开方式”中提供 Text³，默认应用可在“设置 › 应用 › 默认应用”中选择。
cli-default-apps-set = Text³ 现在会打开这些文件类型：{ $types }
cli-default-apps-unknown = 未知的文件类型组：{ $group }。可用的组：plain, markdown, code, data, web。
setup-title = 设置 Text³
default-apps-title = 用 Text³ 打开文件
default-apps-body = Text³ 可以成为双击这些文件时打开它们的应用。你可以稍后在“设置 › 通用”中更改。
default-apps-body-windows = 在 Windows 中，默认应用由你自己选择：Text³ 会打开“设置 › 默认应用”，你可以在那里为每种文件类型选择 Text³。
default-apps-unavailable = 此 Text³ 副本无法更改默认应用：它是便携版，或者在 macOS 上不是从 Text³.app 启动的。
# Do not translate xdg-mime and xdg-utils (program and package names).
default-apps-unavailable-xdg = Text³ 无法更改默认应用：缺少 xdg-mime 程序。请安装 xdg-utils 软件包，然后重新打开此窗口。
default-apps-stopped = 后台任务已停止。
default-apps-plain = 文本和日志
default-apps-markdown = Markdown
default-apps-code = 源代码和脚本
default-apps-data = 数据和配置
default-apps-web = 网页和样式
default-apps-is-default = 已是 Text³
default-apps-apply = 将 Text³ 设为默认
default-apps-open-settings = 打开 Windows 设置
default-apps-not-now = 以后再说
default-apps-close = 关闭
window-close = 关闭
default-apps-done = Text³ 现在会打开所选的文件类型。
default-apps-settings-opened = Windows 设置已打开：请为 Text³ 应打开的文件类型选择 Text³。
default-apps-failed = 无法更改默认应用：{ $reason }
settings-default-apps = 默认应用
settings-default-apps-button = 选择文件类型…
settings-tab-general = 常规
settings-tab-editor = 编辑器
settings-tab-appearance = 外观
settings-shortcut-search = 搜索命令或按键
settings-font = 字体
settings-font-default = 内置等宽字体
settings-font-filter = 筛选字体
settings-font-none = 没有匹配的字体
settings-font-count = { $count } 种字体
settings-font-loading = 正在查找已安装的字体…
settings-font-missing = 未找到字体 { $font }，正在使用内置字体。
language-auto = 自动检测
language-choose = 选择此标签页的语法语言
tools-xml-format = 格式化 XML
tools-save-macro = 保存宏…
tools-play-saved-macro = 回放已保存的宏…
tools-delete-saved-macro = 删除已保存的宏…
macro-save-hint = 宏名称
macro-save-note = 同名的已保存宏将被替换。
macro-save-empty = 没有可保存的内容：请先录制宏。
macro-saved = 宏已保存：{ $name }
macro-deleted = 宏已删除：{ $name }
macro-name-invalid = 请输入 1 到 { $max } 个字符的单行名称。
macro-save-too-large = 此宏太长，无法保存。
macro-save-full = 最多可保存 { $max } 个宏。请先删除一个。
macro-save-failed = 无法保存宏：{ $error }
macro-saved-hint = 键入以过滤已保存的宏
macro-saved-none = 尚无已保存的宏。
settings-shortcut-import-npp = 从 Notepad++ 导入…
settings-shortcut-import-npp-hint = 选择 Notepad++ 的 shortcuts.xml。在 Windows 上它位于 %AppData%\Notepad++\shortcuts.xml。
settings-shortcut-import-npp-done = 已从 Notepad++ 导入：{ $imported }。已跳过：{ $skipped }。剩余冲突：{ $conflicts }。
settings-shortcut-import-npp-failed = 无法导入 { $name }：{ $reason }
settings-shortcut-import-npp-too-large = 文件大于 1 MiB。
settings-shortcut-import-npp-invalid = 该文件不是有效的 Notepad++ shortcuts.xml。
view-split-right = 向右拆分
view-split-down = 向下拆分
view-close-pane = 关闭窗格
view-focus-next-pane = 聚焦下一个窗格
view-focus-prev-pane = 聚焦上一个窗格
view-focus-next-region = 聚焦下一个区域
view-focus-prev-region = 聚焦上一个区域
status-pane-limit = 已达到窗格上限（最多 { $max } 个）。
a11y-csv-grid = CSV 表格
a11y-log-lines = 日志行
a11y-grid-cell = 第 { $row } 行，第 { $column } 列：{ $name }
a11y-grid-cell-plain = 第 { $row } 行，第 { $column } 列
a11y-grid-column-header = 第 { $column } 列标题
a11y-grid-row-header = 第 { $row } 行
a11y-edit-field = 正在编辑：{ $item }
a11y-json-tree = JSON 树
a11y-xml-tree = XML 树
a11y-yaml-tree = YAML 树
a11y-tree-item = 第 { $level } 级
a11y-tree-item-expanded = 第 { $level } 级，已展开
a11y-tree-item-collapsed = 第 { $level } 级，已折叠
a11y-tree-object = 对象，条目数：{ $count }
a11y-tree-list = 列表，元素数：{ $count }
a11y-tree-element = 元素 { $name }
a11y-tree-attribute = 属性 { $name }
a11y-tree-text = 文本
a11y-pane = 窗格 { $pane }/{ $count }：{ $name }
a11y-pane-active = 窗格 { $pane }/{ $count }：{ $name }，活动
a11y-pane-editor = 文本编辑器，窗格 { $pane }/{ $count }：{ $name }
a11y-mermaid-flowchart = 流程图。节点：{ $nodes }，连线：{ $links }。
a11y-mermaid-sequence = 时序图。参与者：{ $participants }，消息：{ $messages }。
a11y-mermaid-state = 状态图。状态：{ $states }，转换：{ $transitions }。
a11y-mermaid-class = 类图。类：{ $classes }，关系：{ $relations }。
a11y-mermaid-er = 实体关系图。实体：{ $entities }，关系：{ $relations }。
a11y-mermaid-gantt = 甘特图，{ $title }。部分：{ $sections }，任务：{ $tasks }，从 { $start } 到 { $end }。
a11y-mermaid-gantt-untitled = 甘特图。部分：{ $sections }，任务：{ $tasks }，从 { $start } 到 { $end }。
preview-mermaid-gantt-excludes = 已忽略排除的日期；时长按日历天数计算。
a11y-mermaid-pie = 饼图，{ $title }。{ $list }。
a11y-mermaid-pie-untitled = 饼图。{ $list }。
a11y-mermaid-journey = 用户旅程，{ $title }。部分：{ $sections }，任务：{ $tasks }。
a11y-mermaid-journey-untitled = 用户旅程。部分：{ $sections }，任务：{ $tasks }。
preview-mermaid-journey-score = { $score }/5
a11y-mermaid-timeline = 时间线，{ $title }。时期：{ $periods }，事件：{ $events }。
a11y-mermaid-timeline-untitled = 时间线。时期：{ $periods }，事件：{ $events }。
a11y-mermaid-mindmap = 思维导图，{ $root }。想法：{ $ideas }。
a11y-mermaid-quadrant = 象限图，{ $title }。点：{ $list }。
a11y-mermaid-quadrant-untitled = 象限图。点：{ $list }。
preview-mermaid-pie-ignored = 不显示值为零或负数的扇区。
a11y-task-empty = 空任务
a11y-shortcut-change = 更改“{ $command }”的快捷键
a11y-shortcut-change-current = 更改“{ $command }”的快捷键，当前为 { $keys }
a11y-shortcut-reset = 重置“{ $command }”的快捷键
status-line-ending-choose = 更改此文件的换行符
status-encoding-choose = 以其他编码重新打开或保存
status-indent-choose = 更改此文件的缩进
status-position-choose = 转到行
a11y-settings-sections = 设置分区
a11y-tab-strip = 打开的文件
a11y-tab-unsaved = { $name }，有未保存的更改
a11y-tab-log = { $name }，日志查看器，只读
a11y-tab-compare = { $left } 与 { $right } 的比较
migration-copied = 已将早期版本的设置和数据复制到 Text³。旧文件夹未作更改。

# Character and word count (status bar)
# How one thousand is written with digit grouping: the characters between
# 1 and 000 separate groups of three digits.
number-thousand = 1{ "," }000
count-status = 字符: { $chars } · 字词: { $words }
count-status-selection = 字符: { $chars } / { $total-chars } · 字词: { $words } / { $total-words }
count-choose = 字符、字词、行和字节数
count-a11y-pending = 字符和字词：尚未统计。打开即可统计。
count-heading-selection = 所选内容
count-heading-document = 文档
count-characters = 字符
count-characters-no-spaces = 字符（不含空格）
count-words = 字词
count-lines = 行
count-bytes = 字节 ({ $encoding })
count-unencodable = 部分字符无法以 { $encoding } 保存。
count-counting = 正在统计…
settings-show-counts = 在状态栏中显示字符数和字词数
view-folder-sidebar = 文件夹侧边栏
file-open-folder = 打开文件夹…
view-reveal-in-sidebar = 在侧边栏中显示当前文件
sidebar-refresh = 刷新
sidebar-close = 关闭文件夹侧边栏
sidebar-name = 文件夹侧边栏：{ $folder }
sidebar-name-empty = 文件夹侧边栏
sidebar-empty-title = 未打开文件夹
sidebar-empty-body = 打开文件夹即可在此查看其中的文件。
sidebar-loading = 正在加载…
sidebar-more = { $count ->
    [one] … 还有 1 项
   *[other] … 还有 { $count } 项
    }
sidebar-failed = 无法读取此文件夹：{ $reason }
sidebar-open = 打开
sidebar-open-other-pane = 在另一窗格中打开
sidebar-new-file = 新建文件
sidebar-new-folder = 新建文件夹
sidebar-rename = 重命名
sidebar-trash = 移到回收站
sidebar-name-field = 名称
sidebar-trashed = 已将 { $name } 移到{ $bin }
sidebar-bin-macos = 废纸篓
sidebar-bin-windows = 回收站
sidebar-bin-other = 回收站
sidebar-trash-title = 将 { $name } 移到{ $bin }?
sidebar-trash-body = 其中的项目数：{ $count }。可从{ $bin }还原。
sidebar-err-exists = 此处已存在 { $name }。
sidebar-err-invalid = 名称不能为空，也不能包含 \ : * ? { "\"" } < > |。
sidebar-err-outside = 该位置在已打开的文件夹之外。
sidebar-err-rename = 无法重命名 { $name }：{ $reason }。未做任何更改。
sidebar-err-create = 无法创建 { $name }：{ $reason }。未做任何更改。
sidebar-err-trash = 无法将 { $name } 移到{ $bin }：{ $reason }。未删除。
sidebar-renamed = 已重命名：{ $name }
sidebar-created = 已创建：{ $name }
file-rename = 重命名文件
goto-anything-no-folder = 保存文件或打开文件夹以列出其中的文件。

language-open-folder = 打开语言定义文件夹
language-folder-failed = 无法打开语言定义文件夹：{ $reason }
language-loaded = 已加载语言“{ $name }”。
language-error-line = { $file }，第 { $line } 行：{ $reason }
language-error-format = 应为“键 = 值”
language-error-key = 未知的键“{ $key }”
language-error-value = “{ $key }”的值不允许
language-error-limit = “{ $key }”的条目超过 { $max } 个
language-error-name = { $file }：缺少名称，或名称已被其他语言使用
language-error-size = { $file } 大于 { $max } KB
language-error-read = 无法读取 { $file }：{ $reason }
language-error-encoding = { $file } 不是 UTF-8 文本
language-error-too-many = 未读取 { $file }：只读取前 { $max } 个语言文件
language-error-skipped = { $error }。此文件未加载；其他语言仍可正常使用。请修正后重新保存。

language-pick-hint = 键入以过滤语法语言
theme-error-line = { $file }，第 { $line } 行：{ $reason }
theme-error-format = 应为“键 = 值”
theme-error-key = 未知的键“{ $key }”
theme-error-color = “{ $key }”不是 #RRGGBB 颜色
theme-error-style = “{ $key }”的颜色之后只能是 bold、italic 或 underline
theme-error-name = { $file }：缺少名称
theme-error-size = { $file } 大于 { $max } KB
theme-error-encoding = { $file } 不是 UTF-8 文本
theme-error-read = 无法读取 { $file }：{ $reason }
theme-error-too-many = 未读取 { $file }：只读取前 { $max } 个主题文件
theme-error-kept = { $error }。主题保持当前外观；请修正文件后重新保存。
theme-file-missing = 主题文件缺失或为空。主题保持当前外观；请恢复文件并保存。
theme-contrast-low = 对比度低：“{ $key }”在“{ $background }”上为 { $ratio }:1。建议至少 { $needed }:1。

file-print = 打印…
file-export-pdf = 导出为 PDF…
print-line-numbers = 行号
print-syntax-colors = 语法颜色
print-header-footer = 页眉和页脚
print-range = 要打印的文本
print-range-all = 全部文本
print-range-selection = 所选内容
print-markdown-label = Markdown：
print-markdown = Markdown
print-markdown-source = 源代码
print-markdown-preview = 预览
print-page-of = 第 { $page } 页，共 { $pages } 页
print-preparing = 正在准备打印 { $name }
print-failed = 未打印 { $name }。你的文本未更改。
print-quit-waiting = { $name } 发送到打印机后 Text³ 将退出。再次退出可立即退出。
print-quit-waiting-export = { $pdf } 保存后 Text³ 将退出。再次退出可立即退出而不保存。
pdf-export-title = 导出为 PDF
pdf-export-button = 导出
pdf-export-selection = 仅所选内容
pdf-exporting = 正在导出 { $pdf }。按 Esc 停止。
pdf-exported = 已导出 { $pdf }
pdf-export-failed = 未保存 { $pdf }：{ $reason }。你的文本未更改。请选择其他位置后重试。
pdf-export-tab-closed = { $pdf } 未导出：其标签页已关闭。
pdf-reason-denied = 无法保存到该文件夹
pdf-reason-full = 磁盘已满
pdf-reason-no-printer = “Microsoft Print to PDF”打印机已在 Windows 功能中关闭或未安装
pdf-reason-printer = “Microsoft Print to PDF”打印机报告了作业问题
pdf-reason-other = 系统无法写入 PDF
pdf-reason-open = 该文件已在 Text³ 中打开
pdf-export-in-use = { $pdf } 正被其他应用使用，因此未被替换。新的 PDF 为 { $kept }。
pdf-export-appeared = 导出期间出现了名为 { $pdf } 的文件，因此未被替换。新的 PDF 为 { $kept }。
goto-anything-moved = 此快捷键现在用于打印。转到任意位置为 { $shortcut }。
macos-local-network-usage = 让打印对话框找到你本地网络上的打印机。Text³ 不会将其用于其他任何用途。

# Toolbar (#548)
view-toolbar = 工具栏
menu-show = 显示/隐藏
settings-tab-toolbar = 工具栏
settings-toolbar-show = 显示工具栏
settings-toolbar-items = 工具栏项目
settings-toolbar-move-up = 上移
settings-toolbar-move-down = 下移
settings-toolbar-remove = 移除
settings-toolbar-add-command = 添加命令…
settings-toolbar-add-separator = 添加分隔线
settings-toolbar-reset = 恢复默认
settings-toolbar-hint = 命令会添加到所选项目之后。拖动项目可调整顺序。
settings-toolbar-separator = 分隔线
settings-toolbar-empty = 工具栏没有项目。请添加命令，或恢复默认。
settings-toolbar-moved = { $command }，第 { $position } 项，共 { $count } 项
toolbar-customize = 自定义工具栏…
toolbar-hide = 隐藏工具栏
toolbar-remove-item = 从工具栏移除
toolbar-more = 更多工具栏命令
a11y-toolbar = 工具栏
palette-add-to-toolbar = 选择要添加到工具栏的命令
palette-on-toolbar = 已在工具栏上

# Toolbar appearance (#780)
toolbar-display = 显示
toolbar-icons-only = 仅图标
toolbar-icons-text = 图标和文字
toolbar-text-only = 仅文字
toolbar-icon-size = 图标大小
toolbar-icon-small = 小
toolbar-icon-large = 大
toolbar-change-icon = 更改图标…
toolbar-reset-icon = 重置图标

# Change marks against the committed version (#466)
tools-compare-committed = 与已提交版本比较
compare-committed-label = 已提交版本
edit-next-change = 下一处更改
edit-prev-change = 上一处更改
edit-stage-change = 暂存更改
edit-discard-change = 放弃更改
change-staged = 已暂存第 { $index } 处更改（共 { $total } 处）。
change-staged-unsaved = 已从编辑器中的文本暂存第 { $index } 处更改（共 { $total } 处，尚未保存）。
change-discarded = 已放弃第 { $index } 处更改（共 { $total } 处）。
change-already-staged = 第 { $index } 处更改已暂存。
change-none-here = 光标处没有更改。
change-err-no-git = 未找到 Git。未做任何更改。
change-err-locked = Git 正忙于其他操作（index.lock）。请稍后重试。
change-err-conflict = 此文件存在合并冲突。请先解决。
change-err-failed = 无法暂存该更改：{ $reason }。您的文本未改变。
change-err-encoding = 只能暂存 UTF-8 文件。未做任何更改。
settings-change-marks = 在边栏标记已更改的行
change-added = 第 { $index }/{ $total } 处更改，{ $count ->
    [1] 第 { $first } 行
   *[other] 第 { $first }–{ $last } 行
    }，已添加
change-changed = 第 { $index }/{ $total } 处更改，{ $count ->
    [1] 第 { $first } 行
   *[other] 第 { $first }–{ $last } 行
    }，已修改
change-deleted = 第 { $index }/{ $total } 处更改，在第 { $line } 行之前删除
change-deleted-end = 第 { $index }/{ $total } 处更改，在末尾删除
change-none = 自上次提交以来没有更改。
change-not-committed = 此文件没有已提交的版本。
change-too-large = 文件太大，无法显示更改标记。
compare-committed-unavailable = 无法开始读取已提交的版本。
change-tip-added = 已添加的行
change-tip-changed = 已修改的行
change-tip-deleted = 上方有已删除的行
settings-keymode = 按键模式
settings-keymode-standard = 标准
settings-keymode-vim = Vim
view-vim-mode = Vim 按键
vim-mode-normal = 普通
vim-mode-insert = 插入
vim-mode-visual = 可视
vim-mode-visual-line = 可视行
vim-announce-normal = 普通模式
vim-announce-insert = 插入模式
vim-announce-visual = 可视模式
vim-announce-visual-line = 可视行模式
vim-too-large = 该次数会产生过多文本。未作任何更改。
vim-label-search = 搜索
vim-label-search-back = 向后搜索
vim-label-command = 命令行
vim-not-found = 未找到模式：{ $pattern }
vim-no-search = 没有上一次搜索
vim-not-a-command = 不是 Text³ 命令：{ $text }

# Extension packages, data only (#942). A package is a folder in the
# extensions folder; “package” and “extension” mean that, not a software
# update or a spelling dictionary.
extensions-open-folder = 打开扩展文件夹
extensions-folder-failed = 无法打开扩展文件夹：{ $reason }
menu-extensions = 扩展
extensions-install-folder = 从文件夹安装扩展…
extensions-install-file = 从文件安装扩展…
extensions-file-filter = 扩展压缩包
extensions-manage = 管理扩展…
extensions-use = 使用扩展
extensions-none = 未安装任何扩展。
extension-not-loaded = 未加载：{ $reason }
extension-remove = 移除…
extension-remove-name = 移除“{ $name }”…
extension-install-title = 要安装“{ $name }”吗？
extension-replace-title = 要替换“{ $name }”吗？
extension-install-version = 版本 { $version }
extension-install-author = 作者：{ $author }
extension-install-description = 说明：{ $description }
extension-install-contents = 语言：{ $languages }，主题：{ $themes }，配方：{ $recipes }
extension-install-data-only = 其中只有数据，不会运行任何代码。
extension-install-hash = SHA-256
extension-replace-installed = 已安装：版本 { $version }
extension-replace-new = 新的：版本 { $version }
extension-replace-note = 已安装的文件将被删除。
extension-replace-unreadable = 无法读取已安装的版本。
extension-install-confirm = 安装
extension-replace-confirm = 替换
extension-installed = 扩展已安装：{ $name }
extension-preparing = 正在检查扩展…
extension-same = 此扩展已经安装。
extension-install-failed = 未安装：{ $reason }。没有任何更改。
extension-error-archive = 压缩包已损坏或无法读取
extension-error-entry = “{ $file }”的路径不允许
extension-error-duplicate = “{ $file }”出现了两次
extension-error-archive-size = 压缩包解压后的数据过多
extension-error-write = 无法写入文件
extension-error-changed = 对话框显示后，已安装的扩展发生了变化
extension-error-read = 无法读取文件
extension-what-mb = MB
extension-error-package = { $package }：{ $reason }
extension-error-manifest = package.toml 缺失或无效
extension-error-id = 文件夹名称只能使用 a-z、0-9 和“-”，最多 32 个字符
extension-error-file-id = 文件名只能使用 a-z、0-9 和“-”，最多 32 个字符
extension-error-limit = 超过 { $max } 个{ $what }
extension-what-packages = 包
extension-what-files = 文件
extension-error-link = “{ $file }”是链接；不会跟随链接
extension-error-recipe = { $file } 不是不超过 { $max } KB 的 UTF-8 文本
extension-error-clash = “{ $name }”已被使用；此项未加载
extension-error-claimed = “{ $name }”使用内置语言已处理的文件类型；此项未加载
extension-error-more = 以及另外 { $count } 个问题
extension-what-recipe-mb = MB 的配方文件

settings-icons = 图标
settings-icons-default = Text³（默认）
icon-pack-error-size = 图标包“{ $name }”超过 { $max } KB，将使用内置图标
icon-pack-error-encoding = 图标包“{ $name }”不是 UTF-8 文本，将使用内置图标
icon-pack-error-read = 无法读取图标包“{ $name }”：{ $reason }
icon-pack-skipped = 图标包“{ $name }”：{ $count } 个未使用，改为绘制内置图标。第一个问题在第 { $line } 行：{ $reason }
icon-pack-why-syntax = 无法理解
icon-pack-why-range = 数字超出 -2 到 18 的范围（圆半径 0.1 到 10）
icon-pack-why-size = 线段或点太多
icon-pack-why-duplicate = 图标定义了两次
icon-pack-why-many = 只读取前 200 个图标

# Recipes (#956)
menu-recipes = 配方
tools-run-recipe = 运行配方…
tools-open-recipes-folder = 打开配方文件夹
recipe-palette-entry = 配方：{ $name }
recipe-pick-hint = 选择要运行的配方
recipe-pick-none = 还没有配方。请把 .t3recipe.json 文件放入配方文件夹（工具 › 配方 › 打开配方文件夹）。
recipe-error-step-failed = 第 { $n } 步（{ $action }）无法运行：{ $reason }。你的文本未更改。
recipe-error-unknown-step = 此配方使用了 Text³ 没有的操作（{ $id }），未运行。
recipe-error-invalid = 此配方文件无效。你的文本未更改。
recipe-cancelled = 配方已取消。你的文本未更改。
recipe-done = 配方已完成。步骤数：{ $count }。撤销可还原。
recipe-stale = 配方运行期间文本发生了变化。你的文本未更改。
recipe-reason-too-large = 结果超过 64 MB
recipe-running = 正在运行 { $name }…
recipe-preview-title = 预览：{ $name }
recipe-preview-confirm = 应用配方
recipe-folder-failed = 无法打开配方文件夹：{ $reason }
recipe-loading = 正在查找配方…
recipe-error-crashed = 配方意外停止。你的文本未更改。
recipe-example-tidy-lines = 整理行
recipe-example-unique-sorted = 去重并排序行
recipe-example-base64-json = 将 Base64 解码为易读的 JSON
recipe-example-json-url = 为 URL 压缩 JSON
recipe-example-spaces-lf = 空格和 LF
recipe-example-label = { $name }（示例）
tools-copy-example-recipe = 复制示例配方…
recipe-copy-hint = 选择要复制的示例
recipe-copied = 已复制到你的配方：{ $name }
recipe-copy-failed = 无法复制示例：{ $reason }
tools-save-recipe = 将最近的操作存为配方…
recipe-save-hint = 配方名称
recipe-save-note = 步骤：{ $steps }。你的同名配方会被替换。
recipe-save-empty = 没有可保存的内容。请先使用“排序行”等工具操作。
recipe-save-too-long = 最多可保存 { $max } 个操作。未保存任何内容。
recipe-save-full = 最多可保存 { $max } 个配方。请先删除一个。
recipe-saved = 配方已保存：{ $name }
recipe-save-failed = 无法保存配方：{ $reason }
tools-new-recipe = 新建配方…
tools-edit-recipe = 编辑配方…
recipe-editor-title = 配方编辑器
recipe-edit-hint = 选择要编辑的配方
recipe-steps = 步骤
recipe-add-step = 添加步骤…
recipe-no-steps = 还没有步骤。请添加步骤。
recipe-step-remove-empty = 移除空行
recipe-step-reverse = 反转行序
recipe-name-taken = 已有同名配方。
settings-editor-example-recipes = 显示示例配方
