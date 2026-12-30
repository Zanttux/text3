# Machine translation by Claude (AI); review by a native speaker required before release.
app-name = Text³
menu-file = Tệp
file-open = Mở…
file-save = Lưu
status-tabs = { $count ->
   *[other] { $count } thẻ
    }
error-open = Không thể mở { $name }.
menu-edit = Sửa
file-new = Thẻ mới
file-save-as = Lưu thành…
edit-undo = Hoàn tác
edit-redo = Làm lại
edit-select-all = Chọn tất cả
untitled = Không tên
window-title = { $dirty ->
    [yes] ● { $name } — Text³
   *[no] { $name } — Text³
    }
status-position = Dòng { $line }, Cột { $column }
status-selections = { $count ->
   *[other] { $count } vùng chọn
    }
status-saved = Đã lưu { $name }
encoding-utf8 = UTF-8
encoding-utf8-bom = UTF-8 có BOM
encoding-utf16le = UTF-16 LE
encoding-utf16be = UTF-16 BE
line-ending-lf = LF
line-ending-crlf = CRLF
line-ending-cr = CR
line-ending-mixed = Kết thúc dòng hỗn hợp
editor-accessible-name = Trình soạn thảo văn bản
button-save = Lưu
button-dont-save = Không lưu
button-cancel = Hủy
button-ok = OK
button-overwrite = Ghi đè
button-save-as = Lưu thành…
dialog-unsaved-title = Lưu thay đổi cho { $name }?
dialog-unsaved-body = Các thay đổi sẽ bị mất nếu bạn không lưu.
dialog-conflict-title = { $name } đã thay đổi trên đĩa
dialog-conflict-body = Một chương trình khác đã sửa tệp này sau khi bạn mở. Ghi đè sẽ thay thế những thay đổi đó.
dialog-readonly-title = { $name } chỉ đọc
dialog-readonly-body = Hãy lưu một bản sao với tên khác.
error-open-encoding = { $name } không phải văn bản UTF-8 hoặc UTF-16. Tệp chưa được mở nên nội dung không thay đổi. Dùng Tệp > Mở lại với mã hóa để chọn mã hóa cho tệp.
error-save = Không thể lưu { $name }: { $reason }
menu-window = Cửa sổ
edit-cut = Cắt
edit-copy = Sao chép
edit-paste = Dán
app-quit = Thoát Text³
app-hide = Ẩn Text³
app-hide-others = Ẩn ứng dụng khác
app-show-all = Hiện tất cả
window-minimize = Thu nhỏ
window-zoom = Phóng to
status-recovered = Đã khôi phục các thay đổi chưa lưu từ phiên trước
status-recovery-failed = Không thể lưu bản sao khôi phục: { $reason }
status-hot-exit-failed = Không thể giữ các thay đổi chưa lưu cho lần khởi động sau ({ $reason }); thay vào đó sẽ hỏi bạn.
status-hot-exit-too-large = { $name } quá lớn để giữ đến lần khởi động sau; thay vào đó sẽ hỏi bạn.
end-session-saving = Đang giữ các thay đổi chưa lưu cho lần khởi động sau
quit-waiting-unsaved = Text³ sẽ thoát khi các thay đổi chưa lưu của bạn được giữ cho lần khởi động sau.
quit-waiting-history = Text³ sẽ thoát khi { $name } đã vào lịch sử cục bộ. Thoát lần nữa để thoát ngay.
quit-waiting-history-clear = Text³ sẽ thoát khi lịch sử cục bộ đã được xóa. Thoát lần nữa để thoát ngay.
status-restored-changed = { $name } đã thay đổi trên đĩa sau khi các thay đổi chưa lưu của bạn được giữ lại. Văn bản của bạn nằm trong thẻ; tệp không bị động đến.
status-restored-missing = { $name } không còn trên đĩa. Văn bản chưa lưu vẫn nằm trong thẻ; lưu sẽ tạo lại tệp.
edit-duplicate-line = Nhân đôi dòng
edit-delete-line = Xóa dòng
edit-join-lines = Nối dòng
edit-move-line-up = Di chuyển dòng lên
edit-move-line-down = Di chuyển dòng xuống
file-close-tab = Đóng thẻ
file-reopen-tab = Mở lại thẻ đã đóng
window-next-tab = Thẻ tiếp theo
window-prev-tab = Thẻ trước
tab-close = Đóng thẻ
tab-missing-on-disk = Không tìm thấy trên đĩa
tab-read-only = Chỉ đọc
# Tooltip and accessible name of the arrow buttons at the left of the tab row.
# They scroll the row; they do not switch to another tab.
tabs-scroll-left = Cuộn thẻ sang trái
tabs-scroll-right = Cuộn thẻ sang phải
edit-find = Tìm…
edit-find-next = Tìm tiếp
edit-find-prev = Tìm trước
edit-replace = Thay thế…
find-placeholder = Tìm
replace-placeholder = Thay bằng
find-match-case = Phân biệt chữ hoa/thường
find-whole-word = Nguyên từ
find-regex = Biểu thức chính quy
find-no-results = Không có kết quả
find-count = { $total ->
   *[other] { $total } kết quả khớp
    }
find-count-current = { $current } / { $total }
find-prev = Kết quả trước
find-next = Kết quả tiếp theo
find-close = Đóng tìm kiếm
folder-close = Đóng tìm kiếm thư mục
replace-one = Thay thế
replace-all = Thay thế tất cả
status-replaced = { $count ->
   *[other] Đã thay thế { $count } kết quả khớp
    }
language-plain = Văn bản thuần
menu-view = Xem
app-settings = Cài đặt…
menu-zoom = Thu phóng
view-zoom-in = Phóng to
view-zoom-out = Thu nhỏ
view-zoom-reset = Kích thước thực
settings-title = Cài đặt
settings-font-size = Cỡ chữ
settings-font-size-value = { $size } pt
settings-tab-width = Độ rộng Tab
settings-insert-spaces = Chèn khoảng trắng khi nhấn Tab
settings-theme = Chủ đề
settings-theme-system = Theo hệ thống
settings-theme-system-detail = Theo cài đặt sáng, tối và độ tương phản cao của hệ thống.
settings-theme-open-folder = Mở thư mục chủ đề
settings-theme-import = Nhập giao diện…
settings-theme-import-hint = Chọn tệp .tmTheme của TextMate hoặc giao diện màu VS Code (.json). Nó được chuyển đổi một lần thành tệp .theme trong thư mục giao diện.
settings-theme-import-done = Đã nhập thành { $file }. Màu: { $colours }. Cài đặt không dùng: { $dropped }.
settings-theme-import-failed = Không thể nhập { $name }: { $reason }
settings-theme-import-too-large = Tệp lớn hơn 1 MiB.
settings-theme-import-invalid = Tệp không phải .tmTheme của TextMate hay giao diện màu VS Code.
settings-theme-import-no-colours = Giao diện không có màu nào Text³ dùng được.
settings-theme-import-no-folder = Không có thư mục cài đặt.
# Settings › Appearance check box. The arrows scroll the row of open-file tabs sideways.
settings-tab-scroll-arrows = Hiện mũi tên để cuộn các thẻ
settings-tab-scroll-arrows-detail = Mũi tên xuất hiện bên trái các thẻ khi không đủ chỗ cho tất cả các thẻ.
settings-theme-folder-failed = Không thể mở thư mục chủ đề: { $reason }
settings-theme-light = Sáng
settings-theme-dark = Tối
settings-restore-session = Mở lại các tệp từ phiên trước
settings-hot-exit = Ghi nhớ thay đổi chưa lưu khi thoát
settings-hot-exit-detail = Thoát mà không bị hỏi về từng thẻ chưa lưu. Các thẻ chưa lưu và thẻ chưa đặt tên sẽ trở lại cùng văn bản ở lần khởi động sau, kể cả khi tùy chọn mở lại tệp từ phiên trước đang tắt. Đóng một thẻ riêng lẻ vẫn sẽ hỏi.
settings-auto-save = Tự động lưu tệp
settings-auto-save-detail = Lưu tệp đã có tên khi bạn rời thẻ của tệp hoặc cửa sổ và sau một khoảng dừng gõ ngắn. Tệp đã thay đổi trên ổ đĩa không bao giờ bị thay thế.
settings-language = Ngôn ngữ
settings-language-system = Theo hệ thống
settings-language-note = Thay đổi ngôn ngữ có hiệu lực sau khi khởi động lại Text³.
settings-save-failed = Không thể lưu cài đặt: { $reason }
tools-export-settings = Xuất cài đặt…
tools-import-settings = Nhập cài đặt…
settings-file-filter = Cài đặt Text³
settings-exported = Đã xuất cài đặt.
settings-exported-macros = Đã xuất cài đặt. Macro chứa văn bản được gõ khi ghi.
settings-export-failed = Chưa xuất cài đặt: { $reason }
settings-import-failed = Chưa nhập cài đặt: { $reason }
settings-import-other = tệp bị hỏng hoặc không phải là tệp cài đặt đã xuất
settings-import-newer = tệp được xuất từ phiên bản Text³ mới hơn
settings-import-macros-full = sẽ có quá nhiều macro
settings-import-same = Các cài đặt này đang được dùng.
settings-import-title = Nhập cài đặt?
settings-import-button = Nhập
settings-import-changes = Cài đặt sẽ thay đổi: { $count }
settings-import-change = { $name }: { $old } → { $new }
settings-import-more = và { $count } mục khác
settings-import-shortcuts = Phím tắt sẽ thay đổi: { $count }
settings-import-themes = Chủ đề: thêm { $added }, thay thế { $replaced }
settings-import-languages = Ngôn ngữ: thêm { $added }, thay thế { $replaced }
settings-import-recipes = Công thức: thêm { $added }, thay thế { $replaced }
settings-import-macros = Macro: thêm { $added }, thay thế { $replaced }
settings-import-note = Không có gì bị xóa. Tệp chỉ chứa dữ liệu. Không có mã nào được chạy.
settings-import-backup = Cài đặt hiện tại được lưu trước vào { $file }. Để quay lại, hãy nhập tệp đó. Các mục đã thêm vẫn còn.
settings-import-no-backup = không thể lưu trước cài đặt hiện tại: { $reason }
settings-import-left = { $reason }. Đã thay đổi: { $items }
settings-imported = Đã nhập cài đặt.
settings-value-on = Bật
settings-value-off = Tắt
view-command-palette = Bảng lệnh…
palette-placeholder = Nhập lệnh
view-markdown-source = Mã nguồn Markdown
view-markdown-split = Mã nguồn và xem trước Markdown
view-markdown-preview = Xem trước Markdown
preview-too-large = Tài liệu này quá lớn để xem trước.
preview-mermaid-unsupported-type = Không hỗ trợ loại sơ đồ này; đang hiện mã nguồn.
preview-mermaid-unsupported-syntax = Sơ đồ dùng cú pháp không thể vẽ được; đang hiện mã nguồn.
preview-mermaid-too-large = Sơ đồ quá lớn để vẽ; đang hiện mã nguồn.
menu-tools = Công cụ
menu-encoding = Mã hóa
menu-format = Định dạng và kiểm tra
menu-clean-lines = Sắp xếp và dọn dòng
menu-case = Đổi chữ hoa/thường
menu-convert = Chuyển đổi
menu-line-endings = Kết thúc dòng
menu-indentation = Thụt lề
menu-compare = So sánh
menu-macros = Macro
menu-folding = Thu gọn
menu-panes = Ngăn
menu-lines = Dòng
menu-cursors = Nhiều con trỏ
menu-record-macro = Ghi macro
menu-stop-macro = Dừng ghi macro
menu-line-ending-lf = LF (Unix/macOS)
menu-line-ending-crlf = CRLF (Windows)
tools-json-validate = Kiểm tra JSON
tools-json-format = Định dạng JSON
tools-json-minify = Rút gọn JSON
tools-sort-lines = Sắp xếp dòng
tools-sort-lines-desc = Sắp xếp dòng giảm dần
tools-sort-lines-natural = Sắp xếp dòng theo thứ tự tự nhiên
tools-sort-lines-ignoring-case = Sắp xếp dòng không phân biệt chữ hoa chữ thường
tools-unique-lines = Xóa dòng trùng lặp
tools-trim-trailing = Cắt khoảng trắng cuối dòng
tools-upper-case = Chữ hoa
tools-lower-case = Chữ thường
tools-title-case = Viết hoa đầu từ
# The next five are written in the style they name, in every language.
tools-camel-case = camelCase
tools-pascal-case = PascalCase
tools-snake-case = snake_case
tools-kebab-case = kebab-case
tools-constant-case = CONSTANT_CASE
tools-base64-encode = Mã hóa Base64
tools-base64-decode = Giải mã Base64
tools-url-encode = Mã hóa URL
tools-url-decode = Giải mã URL
tools-timestamp-utc = Chuyển đổi dấu thời gian (UTC)
tools-timestamp-local = Chuyển đổi dấu thời gian (Cục bộ)
tools-uuid-insert = Chèn UUID
tools-base64-error = Base64 không hợp lệ: ký tự không mong đợi ở vị trí { $position }
tools-base64-not-text = Base64 đã giải mã không phải văn bản UTF-8 hợp lệ
tools-url-error = Mã hóa phần trăm không hợp lệ ở vị trí { $position }
tools-timestamp-error = Không phải dấu thời gian Unix hay ngày ISO 8601
tools-convert-partial = { $count ->
   *[other] Không thể chuyển đổi { $count } vùng chọn; không có gì thay đổi
}
tools-too-large = Vùng chọn quá lớn để chuyển đổi (giới hạn 10 MB)
tools-timestamp-done = Đã chuyển đổi bằng { $zone }
tools-zone-local = giờ địa phương (UTC{ $offset })
tools-to-lf = Chuyển kết thúc dòng sang LF
tools-to-crlf = Chuyển kết thúc dòng sang CRLF
tools-indent-default = Dùng thụt lề mặc định
tools-indent-spaces = Thụt lề bằng dấu cách
tools-indent-tabs = Thụt lề bằng tab
tools-indent-width-2 = Độ rộng tab: 2
tools-indent-width-4 = Độ rộng tab: 4
tools-indent-width-8 = Độ rộng tab: 8
tools-indent-to-spaces = Chuyển thụt lề thành dấu cách
tools-indent-to-tabs = Chuyển thụt lề thành tab
tools-indent-settings = Cài đặt thụt lề…
tools-choose-language = Chọn ngôn ngữ cú pháp…
tools-json-valid = JSON hợp lệ
tools-done = Đã xong. Có thể hoàn tác bằng Hoàn tác.
tools-no-change = Không có gì để thay đổi
tools-json-error = JSON không hợp lệ tại dòng { $line }, cột { $column }: { $reason }
json-reason-unterminated-string = chuỗi chưa được đóng
json-reason-invalid-u-escape = chuỗi thoát \u không hợp lệ
json-reason-invalid-escape = chuỗi thoát không hợp lệ
json-reason-control-character-in-string = ký tự điều khiển trong chuỗi
json-reason-invalid-number = số không hợp lệ
json-reason-unexpected-character = ký tự không mong đợi
json-reason-unexpected-content-after-the-value = nội dung không mong đợi sau giá trị
json-reason-unexpected-comma = dấu phẩy không mong đợi
json-reason-expected-a-string-key = cần một khóa chuỗi
json-reason-expected = cần ':'
json-reason-expected-or-a-closing-bracket = cần ',' hoặc dấu ngoặc đóng
json-reason-expected-a-value = cần một giá trị
json-reason-empty-document = tài liệu trống
json-reason-unexpected-end-of-input = kết thúc dữ liệu đầu vào không mong đợi
json-reason-too-deeply-nested-to-format = lồng nhau quá sâu để định dạng
tools-compare = So sánh với…
compare-need-two = Mở một thẻ khác để so sánh.
compare-pick-placeholder = So sánh { $name } với
compare-count = { $count ->
    [0] Không có khác biệt
   *[other] { $count } thay đổi
    }
compare-to-left = Sao chép thay đổi này sang trái
compare-to-right = Sao chép thay đổi này sang phải
compare-stale = Một tài liệu đã thay đổi trong khi so sánh. Kết quả so sánh đã được làm mới; hãy thử lại.
view-structured = Chế độ xem có cấu trúc (CSV, JSON, XML, YAML)
csv-delimiter = Dấu phân cách
csv-delimiter-comma = Dấu phẩy
csv-delimiter-semicolon = Dấu chấm phẩy
csv-delimiter-tab = Tab
csv-delimiter-pipe = Dấu gạch đứng
csv-rows = { $count ->
   *[other] { $count } hàng
    }
csv-unterminated = Dấu ngoặc kép chưa đóng bắt đầu từ dòng { $line }
csv-truncated = Đang hiện 200.000 hàng đầu tiên
csv-edit-cell = Sửa ô
csv-insert-row-below = Chèn hàng bên dưới
csv-delete-row = Xóa hàng
csv-read-only = Tệp chỉ đọc: không thể sửa lưới
json-more = … còn { $count } mục
json-edit-value = Sửa giá trị
json-rename-key = Đổi tên khóa
json-add-after = Thêm phía sau
json-add-inside = Thêm vào bên trong
json-delete-node = Xóa
json-read-only = Tệp chỉ đọc: không thể sửa cây
json-invalid-value = Không phải giá trị JSON hợp lệ
json-duplicate-key = Đối tượng đã có khóa với tên này
xml-edit-value = Sửa giá trị
xml-edit-text = Sửa văn bản
xml-rename = Đổi tên
xml-add-attribute = Thêm thuộc tính
xml-add-child = Thêm phần tử con
xml-add-after = Thêm phía sau
xml-delete = Xóa
xml-invalid-name = Không phải tên XML hợp lệ
xml-duplicate-attribute = Phần tử đã có thuộc tính với tên này
xml-not-well-formed = Thay đổi này sẽ khiến XML không hợp lệ
yaml-not-preserved = Thay đổi này sẽ làm thay đổi các phần khác của YAML
yaml-key-too-long = Khóa chỉ được dài tối đa 1024 ký tự
yaml-read-only-flow = Kiểu flow (viết trong dấu ngoặc) chưa thể chỉnh sửa trong cây
yaml-read-only-anchor = Không thể chỉnh sửa giá trị có anchor (&) trong cây
yaml-read-only-tag = Không thể chỉnh sửa giá trị có tag (!) trong cây
yaml-read-only-alias = Không thể chỉnh sửa alias (*) trong cây
yaml-read-only-block-scalar = Khối văn bản (| hoặc >) chưa thể chỉnh sửa trong cây
yaml-read-only-complex-key = Không thể chỉnh sửa khóa phức hợp trong cây
yaml-read-only-document = Chỉ có thể chỉnh sửa tài liệu đầu tiên trong cây
yaml-read-only-layout = Mục này dùng chung dòng với nội dung khác nên không thể thay đổi ở đây
yaml-read-only-only-child = Không thể xóa mục duy nhất
dialog-open-link-title = Mở liên kết này trong trình duyệt web?
button-open = Mở
link-blocked = Loại liên kết này không được mở vì lý do an toàn.
link-not-found = Không tìm thấy tệp được liên kết: { $target }
enc-windows-1252 = Tây Âu
enc-iso-8859-15 = Tây Âu
enc-windows-1250 = Trung Âu
enc-iso-8859-2 = Trung Âu
enc-windows-1251 = Kirin
enc-koi8-r = Kirin
enc-windows-1253 = Tiếng Hy Lạp
enc-windows-1254 = Tiếng Thổ Nhĩ Kỳ
enc-windows-1255 = Tiếng Do Thái
enc-windows-1256 = Tiếng Ả Rập
enc-windows-1257 = Baltic
enc-windows-874 = Tiếng Thái
enc-shift_jis = Tiếng Nhật
enc-euc-jp = Tiếng Nhật
enc-gb18030 = Tiếng Trung, Giản thể
enc-big5 = Tiếng Trung, Phồn thể
enc-euc-kr = Tiếng Hàn
file-reopen-encoding = Mở lại với mã hóa…
file-save-encoding = Lưu với mã hóa…
encoding-reopen-title = Mở lại với mã hóa
encoding-save-title = Lưu với mã hóa
encoding-not-exact = Mã hóa này không thể mở tệp mà không thay đổi tệp: { $reason }
encoding-unencodable = Không thể lưu “{ $character }” dưới dạng { $encoding }. Hãy chọn mã hóa khác hoặc sửa văn bản; chưa có gì được ghi.
encoding-save-first = Hãy lưu hoặc hoàn tác các thay đổi trước khi mở lại với mã hóa khác.
image-remote = Hình ảnh từ xa không được tải.
image-blocked = Chỉ hiển thị hình ảnh trong thư mục của tài liệu này.
image-unsupported = Định dạng hình ảnh không được hỗ trợ.
image-too-large = Hình ảnh quá lớn để hiển thị.
image-unreadable = Không thể đọc hình ảnh.
settings-theme-high-contrast = Tương phản cao tối
settings-theme-high-contrast-light = Tương phản cao sáng
view-fold = Thu gọn
view-unfold = Mở rộng
view-unfold-all = Mở rộng tất cả
settings-shortcuts = Phím tắt
settings-keymap-preset = Cấu hình sẵn
settings-keymap-default = Text³
settings-keymap-notepadpp = Notepad++
settings-shortcut-change = Thay đổi
settings-shortcut-reset = Đặt lại
settings-shortcut-press = Nhấn tổ hợp phím… (Esc để hủy)
settings-shortcut-moved = Phím tắt đã được chuyển từ:
edit-find-in-folder = Tìm trong thư mục…
folder-search-placeholder = Tìm trong thư mục
folder-search-ignored = Tìm trong tệp bị bỏ qua
folder-search-ignored-detail = Cũng tìm trong những gì .gitignore nêu và các thư mục dựng như target. Tệp ẩn vẫn bị bỏ qua.
folder-search-ignored-count = Mục bị bỏ qua chưa được tìm: { $count }
folder-search-run = Tìm kiếm
folder-search-stop = Dừng
folder-search-no-folder = Chọn thư mục
folder-search-summary = { $count ->
   *[other] { $count } kết quả khớp
    } trong { $files ->
   *[other] { $files } tệp
    }
app-check-updates = Kiểm tra bản cập nhật…
update-checking = Đang kiểm tra bản cập nhật…
update-up-to-date = Text³ { $version } là phiên bản mới nhất.
update-no-releases = Chưa có bản phát hành Text³ nào được công bố.
update-failed = Không thể kiểm tra bản cập nhật: { $reason }
update-invalid = phản hồi không mong đợi
update-available-title = Đã có Text³ { $version }
update-available-body = Mở trang tải xuống để tải về. Text³ không tự tải xuống hay cài đặt bất cứ thứ gì.
update-open-page = Mở trang tải xuống
update-later = Để sau
settings-check-updates = Kiểm tra bản cập nhật
settings-check-updates-detail = Hỏi github.com mỗi ngày một lần về bản dựng mới nhất trên kênh này. Không gửi gì khác.
first-run-check-updates = Kiểm tra bản cập nhật mỗi ngày một lần
first-run-check-updates-detail = Hỏi github.com về bản phát hành mới nhất. Không gửi gì khác. Bạn có thể thay đổi điều này sau trong Cài đặt › Chung.
first-run-check-updates-nightly-detail = Kiểm tra bản dựng hằng đêm, được tạo từ mọi thay đổi và không được kiểm thử như bản phát hành. Hỏi github.com mỗi ngày một lần. Không gửi gì khác. Bạn có thể thay đổi điều này sau trong Cài đặt › Chung.
settings-updates-off = Tắt
settings-updates-stable = Bản phát hành ổn định
settings-updates-nightly = Bản dựng hằng đêm
settings-updates-nightly-detail = Bản dựng hằng đêm được tạo từ mọi thay đổi và không được kiểm thử như bản phát hành. Hỏi github.com mỗi ngày một lần. Không gửi gì khác.
update-status-available = Đã có Text³ { $version }
update-status-nightly = Có bản dựng hằng đêm mới hơn ({ $date })
update-nightly-title = Có bản dựng hằng đêm mới hơn
update-nightly-body = Dựng ngày { $date }. Mở trang tải xuống để tải về. Text³ không tự tải xuống hay cài đặt bất cứ thứ gì.
file-local-history = Lịch sử cục bộ…
menu-local-history = Lịch sử cục bộ
file-clear-history = Xóa lịch sử cục bộ…
history-title = Lịch sử cục bộ của { $name }
history-open = Mở
history-restore = Khôi phục
history-empty = Chưa có phiên bản nào được lưu. Mỗi lần bạn lưu, một bản sao sẽ được giữ lại.
history-unreadable = Không thể đọc phiên bản này.
history-just-now = Vừa xong
history-minutes-ago = { $count ->
   *[other] { $count } phút trước
    }
history-hours-ago = { $count ->
   *[other] { $count } giờ trước
    }
history-days-ago = { $count ->
   *[other] { $count } ngày trước
    }
history-purge-title = Xóa toàn bộ lịch sử cục bộ?
history-purge-body = Các bản sao đã lưu của mọi tệp sẽ bị xóa khỏi máy tính này. Bản thân các tệp của bạn không bị thay đổi.
history-purge-confirm = Xóa lịch sử
history-purged = Đã xóa lịch sử cục bộ.
settings-local-history = Giữ lịch sử cục bộ của các tệp đã lưu
settings-local-history-detail = Giữ tối đa 50 phiên bản cho mỗi tệp trong 30 ngày, chỉ trên máy tính này.
file-open-log = Mở trong trình xem nhật ký…
log-lines = { $count ->
   *[other] { $count } dòng
    }
log-indexing = Đang đọc… { $percent }%
log-matches = { $count ->
   *[other] { $count } dòng khớp
    }
log-filter-hint = Lọc dòng
log-bad-pattern = Mẫu không hợp lệ
log-follow = Theo dõi
log-opened-large = { $name } quá lớn nên đã được mở ở chế độ chỉ đọc trong trình xem nhật ký.
tab-pin = Ghim thẻ
tab-unpin = Bỏ ghim thẻ
edit-add-cursor-above = Thêm con trỏ phía trên
edit-add-cursor-below = Thêm con trỏ phía dưới
view-word-wrap = Ngắt dòng tự động
view-check-spelling = Kiểm tra chính tả
menu-go-to = Đi tới
edit-next-spelling-error = Lỗi chính tả tiếp theo
edit-prev-spelling-error = Lỗi chính tả trước
spell-no-suggestions = Không có gợi ý
spell-add = Thêm vào từ điển
spell-ignore = Bỏ qua trong tài liệu này
spell-no-errors = Không có lỗi chính tả.
spell-dictionary-add-failed = Không thể thêm từ: { $error }. Các từ đã lưu không thay đổi. Hãy kiểm tra tệp từ điển cá nhân rồi thử lại.
spell-search-paused = Vẫn đang tìm lỗi chính tả. Nhấn { $shortcut } lần nữa để tiếp tục.
spell-search-paused-no-shortcut = Vẫn đang tìm lỗi chính tả. Chọn { $command } lần nữa để tiếp tục.
spell-misspelled = Sai chính tả: { $word }. Gợi ý: { $suggestions }.
spell-misspelled-no-suggestions = Sai chính tả: { $word }. Không có gợi ý.
spell-needs-dictionary = Kiểm tra chính tả cần từ điển Hunspell. Hãy cài một từ điển cho ngôn ngữ của bạn (ví dụ hunspell-vi).
spell-needs-windows-language = Kiểm tra chính tả cần một ngôn ngữ Windows có hỗ trợ chính tả. Thêm trong Cài đặt › Thời gian & ngôn ngữ › Ngôn ngữ & khu vực.
spell-unavailable = Kiểm tra chính tả chưa có trên hệ thống này.
settings-spelling-language = Ngôn ngữ chính tả
settings-spelling-match = Tự động (các ngôn ngữ của bạn)
view-minimap = Bản đồ thu nhỏ
view-invisible-characters = Ký tự ẩn
status-invisibles-on = Đang hiện ký tự ẩn.
status-invisibles-off = Đã giấu ký tự ẩn.
view-indent-guides = Đường kẻ thụt lề
status-indent-guides-on = Đang hiện đường kẻ thụt lề.
status-indent-guides-off = Đã giấu đường kẻ thụt lề.
view-column-guide = Đường kẻ cột
status-wrap-on = Các dòng dài giờ được ngắt theo chiều rộng cửa sổ.
status-wrap-off = Các dòng dài không còn được ngắt nữa.
settings-word-wrap = Ngắt các dòng dài
settings-minimap = Hiện bản đồ thu nhỏ
settings-invisibles = Hiện ký tự ẩn
settings-indent-guides = Hiện đường kẻ thụt lề
settings-indent-guides-detail = Trong tệp mã, cấu hình và dữ liệu.
settings-color-swatches = Hiện mẫu màu
settings-column-guide = Hiện đường kẻ cột
settings-guide-column = Cột của đường kẻ
settings-suggest-words = Gợi ý từ khi gõ mã
settings-suggest-words-detail = Sau ba chữ cái, hiện các từ khớp trong các thẻ đang mở và từ khóa của ngôn ngữ. Trong Markdown và văn bản thuần, hãy dùng Hoàn thành từ trong menu Sửa.
settings-close-pairs = Tự động đóng ngoặc và dấu nháy
settings-close-pairs-detail = Trong tệp mã, cấu hình và dữ liệu. Cũng đóng thẻ HTML và XML. Khi đang chọn văn bản, dấu ngoặc hoặc dấu nháy bạn gõ sẽ bao quanh văn bản đó.
settings-mark-word = Đánh dấu các vị trí khác của từ đã chọn
edit-go-to-line = Đi tới dòng…
edit-go-to-heading = Đi tới tiêu đề…
goto-line-hint = Dòng hoặc dòng:cột
goto-line-note = { $count ->
   *[other] Tài liệu có { $count } dòng.
    }
goto-line-invalid = Nhập số dòng, có thể kèm theo :cột.
goto-heading-hint = Nhập để lọc tiêu đề
goto-heading-none = Tài liệu này không có tiêu đề.
edit-goto-anything = Đi tới bất cứ đâu…
goto-anything-hint = Tên tệp, hoặc :dòng, @ký hiệu, #văn bản
goto-anything-line = Đi tới dòng { $line }
goto-anything-open = đang mở
goto-anything-scanning = Đang liệt kê tệp trong { $folder }…
goto-anything-scanned = Tệp trong { $folder }: { $count }
goto-anything-ignored = Mục bị bỏ qua không được liệt kê: { $count }
goto-anything-limit = Chỉ liệt kê { $max } tệp đầu tiên trong { $folder }.
folder-search-no-access = Không có quyền truy cập { $folder }. Chọn thư mục để có thể tìm kiếm trong đó.
folder-access-message = Chọn { $folder } để cho Text³ truy cập các tệp trong đó.
goto-anything-no-access = Không có quyền truy cập { $folder }. Chọn thư mục để liệt kê các tệp.
folder-choose = Chọn thư mục…
goto-anything-symbols-none = Tài liệu này không có ký hiệu nào.
goto-anything-matches-none = Không có kết quả khớp trong tài liệu này.
format-xml = XML
format-yaml = YAML
tools-tree-error = { $format } không hợp lệ tại dòng { $line }, cột { $column }: { $reason }
edit-select-next-occurrence = Chọn lần xuất hiện tiếp theo
tools-record-macro = Bắt đầu hoặc dừng ghi macro
tools-play-macro = Phát macro
macro-recording = Đang ghi macro
macro-recorded = { $count ->
   *[other] Đã ghi macro: { $count } bước.
    }
tools-compare-saved = So sánh với phiên bản đã lưu
tools-compare-clipboard = So sánh với bảng nhớ tạm
compare-saved-label = { $name } (trên đĩa)
compare-clipboard-label = Bảng nhớ tạm
compare-saved-failed = Không thể đọc tệp đã lưu: { $reason }
compare-clipboard-empty = Bảng nhớ tạm không có văn bản để so sánh.
error-save-disk-full = Chưa lưu { $name }: ổ đĩa đã đầy. Tệp trên ổ đĩa không thay đổi và văn bản của bạn vẫn còn ở đây. Hãy giải phóng dung lượng hoặc dùng Lưu thành để lưu vào nơi khác.
error-save-permission = Chưa lưu { $name }: bạn không có quyền ghi vào vị trí đó. Tệp trên ổ đĩa không thay đổi. Hãy dùng Lưu thành để lưu vào nơi khác.
error-save-read-only-volume = Chưa lưu { $name }: ổ đĩa ở chế độ chỉ đọc. Tệp trên ổ đĩa không thay đổi. Hãy dùng Lưu thành để lưu vào nơi khác.
auto-save-refused = Chưa tự động lưu: { $reason }
auto-save-changed = đã thay đổi trên ổ đĩa
auto-save-read-only = chỉ đọc
auto-save-disk-full = ổ đĩa đầy
auto-save-permission = không có quyền ghi
auto-save-missing = không còn trên ổ đĩa
auto-save-encoding = có ký tự không thuộc { $encoding }
replace-preview-title = { $count ->
   *[other] Thay thế { $count } kết quả khớp?
    }
replace-preview-confirm = { $count ->
   *[other] Thay thế { $count }
    }
replace-preview-more = Chỉ hiển thị 200 dòng thay đổi đầu tiên.
replace-preview-stale = Tài liệu đã thay đổi; không có gì được thay thế. Hãy chạy lại Thay thế tất cả.
encoding-detected = Đã mở dưới dạng { $encoding } (phát hiện từ nội dung tệp).
encoding-suggested = Đề xuất dựa trên nội dung tệp: { $encoding }. Hãy kiểm tra bản xem trước trước khi mở.
app-about = Giới thiệu về Text³
menu-help = Trợ giúp
app-help = Trợ giúp Text³
app-keyboard-shortcuts = Phím tắt
app-report-problem = Báo cáo sự cố
about-version = Phiên bản { $version }
about-license = Phần mềm tự do và mã nguồn mở theo Mozilla Public License 2.0.
about-ai = Được phát triển với sự hỗ trợ của AI (Claude của Anthropic) dưới sự chỉ đạo của người duy trì.
about-notices = Các thành phần của bên thứ ba và giấy phép của chúng được liệt kê trong THIRD_PARTY_NOTICES, đi kèm mỗi bản phát hành.
about-source = Mã nguồn và báo lỗi trên GitHub
about-privacy = Chính sách quyền riêng tư
about-sponsor = Tài trợ Text³ trên GitHub
about-support = Text³ miễn phí, hoạt động ngoại tuyến, không quảng cáo và không theo dõi. Việc phát triển được tài trợ nhờ nhà tài trợ.
about-support-store = Text³ miễn phí và hoạt động ngoại tuyến, không quảng cáo, không theo dõi.
about-star = Gắn sao cho Text³ trên GitHub
support-title = Ủng hộ Text³
support-sponsor = Tài trợ trên GitHub
support-star = Gắn sao trên GitHub
support-thanks = Cảm ơn bạn đã dùng Text³.
support-done = Xong
support-dont-show = Không hiển thị lại
settings-support-note = Hiện lời nhắn ủng hộ sau khi cập nhật
support-link-hint = Mở github.com trong trình duyệt
tools-xml-validate = Kiểm tra XML
tools-yaml-validate = Kiểm tra YAML
tools-markup-valid = { $format } hợp lệ
file-open-recent = Mở gần đây…
file-save-all = Lưu tất cả
file-revert = Hoàn nguyên về bản đã lưu
recent-hint = Nhập để lọc các tệp gần đây
recent-none = Chưa có tệp gần đây nào.
revert-title = Hủy các thay đổi trong { $name }?
revert-body = Tệp được tải lại từ đĩa. Các thay đổi chưa lưu sẽ bị mất và không thể hoàn tác.
revert-confirm = Hủy và tải lại
revert-done = Đã tải lại { $name } từ đĩa.
status-saved-all = { $count ->
    [0] Không có gì để lưu.
   *[other] Đã lưu { $count } tệp.
    }
edit-toggle-comment = Bật/tắt chú thích dòng
edit-complete-word = Hoàn thành từ
menu-bookmarks = Dấu trang
edit-toggle-bookmark = Bật/tắt dấu trang
edit-next-bookmark = Dấu trang tiếp theo
edit-prev-bookmark = Dấu trang trước
edit-go-to-bookmark = Đi tới dấu trang…
edit-clear-bookmarks = Xóa dấu trang
bookmark-added = Đã thêm dấu trang ở dòng { $line }.
bookmark-removed = Đã bỏ dấu trang ở dòng { $line }.
bookmark-wrapped-first = Quay lại dấu trang đầu tiên.
bookmark-wrapped-last = Quay lại dấu trang cuối cùng.
bookmark-none = Tài liệu này không có dấu trang.
bookmark-cleared = Đã xóa dấu trang.
bookmark-hint = Gõ để lọc dấu trang
bookmark-line = Dòng { $line }
menu-markdown = Markdown
edit-md-bold = Đậm
edit-md-italic = Nghiêng
edit-md-code = Mã nội dòng
edit-md-link = Liên kết
edit-md-heading = Tiêu đề
edit-md-bullet = Danh sách dấu đầu dòng
edit-md-numbered = Danh sách đánh số
edit-md-task = Danh sách việc cần làm
edit-md-quote = Trích dẫn
md-heading-level = Tiêu đề cấp { $level }.
md-heading-removed = Đã bỏ tiêu đề.
edit-indent = Thụt lề dòng
edit-outdent = Giảm thụt lề dòng
comment-unsupported = Loại tệp này không có chú thích dòng.
completion-list = Gợi ý
completion-count = { $count ->
   *[other] { $count } gợi ý
    }
completion-none = Không có gợi ý
tab-close-others = Đóng các thẻ khác
tab-close-all = Đóng tất cả thẻ
file-copy-path = Sao chép đường dẫn tệp
file-reveal-macos = Hiển thị trong Finder
file-reveal-windows = Hiển thị trong File Explorer
file-reveal-other = Hiển thị trong trình quản lý tệp
status-path-copied = Đã sao chép đường dẫn tệp.
tabs-kept-unsaved = { $count ->
   *[other] Đã giữ mở { $count } thẻ có thay đổi chưa lưu.
    }
status-indent-tabs = Tab
status-indent-spaces = Khoảng trắng: { $count }
find-searching = Đang tìm kiếm…
compare-ignore-whitespace = Bỏ qua khoảng trắng
tools-compare-file = So sánh với tệp…
compare-file-failed = Không thể so sánh với { $name }: { $reason }
cli-help =
    Cách dùng:
      text3 [TỆP…]               mở tệp
      text3 TỆP:12:5             mở tệp tại một dòng và cột
      text3 --wait TỆP           đợi đến khi các tệp được đóng
      text3 -                    mở kết quả của chương trình khác
      text3 --diff TRÁI PHẢI     so sánh hai tệp cạnh nhau
      text3 --version            hiển thị phiên bản
      text3 --help               hiển thị trợ giúp này
    Dùng -- trước tên tệp bắt đầu bằng dấu gạch ngang.
input-too-large = Dữ liệu vào lớn hơn { $size } MB nên không được mở.
input-unreadable = Không thể đọc dữ liệu vào dưới dạng văn bản UTF-8 hoặc UTF-16.
cli-unknown-option = Tùy chọn không xác định { $option }.
cli-diff-needs-two = --diff cần hai tệp: text3 --diff TRÁI PHẢI
window-move-tab-left = Di chuyển thẻ sang trái
window-move-tab-right = Di chuyển thẻ sang phải
edit-skip-occurrence = Bỏ qua đến lần xuất hiện tiếp theo
edit-insert-at-cursors = Chèn văn bản hoặc số…
insert-at-cursors-hint = Văn bản, hoặc số như 1, 10+5, 001, 0x0A
insert-at-cursors-empty = Nhập văn bản, hoặc số bắt đầu với +bước hoặc -bước tùy chọn. Bắt đầu bằng dấu nháy đơn để chèn số dưới dạng văn bản.
insert-at-cursors-numbers = Chèn { $values } tại { $count ->
        [one] 1 con trỏ
       *[other] { $count } con trỏ
    }
insert-at-cursors-text = Chèn “{ $text }” tại { $count ->
        [one] 1 con trỏ
       *[other] { $count } con trỏ
    }
insert-at-cursors-below-zero = Dãy xuống dưới 0 ở con trỏ { $n }. Dùng bước nhỏ hơn.
insert-at-cursors-too-large = Dãy quá lớn ở con trỏ { $n }. Dùng giá trị đầu hoặc bước nhỏ hơn.
insert-at-cursors-nothing = Không có gì được chèn.
tools-play-macro-times = Phát macro nhiều lần…
macro-times-hint = Số lần
macro-times-note = Từ 1 đến { $max }
macro-times-invalid = Nhập một số từ 1 đến { $max }.
view-outline = Dàn ý
view-distraction-free = Chế độ tập trung
focus-mode-on = Chế độ tập trung. Nhấn Esc để thoát.
focus-mode-off = Đã tắt chế độ tập trung
view-log-follow = Theo dõi nhật ký
view-compare-ignore-whitespace = Bỏ qua khoảng trắng khi so sánh
outline-empty = Tài liệu này không có tiêu đề.
outline-close = Đóng dàn ý
folder-replace-placeholder = Thay bằng
folder-replace-name = Thay trong thư mục bằng
folder-replace-run = Thay thế trong tệp…
replace-files-title = Thay thế { $count ->
   *[other] { $count } kết quả khớp
    } trong { $files ->
   *[other] { $files } tệp
    }?
replace-files-body = Các tệp đang mở trong thẻ sẽ được thay đổi tại đó và có thể hoàn tác; hãy tự lưu các tệp này. Các tệp khác được lưu ngay, và nội dung trước đó được giữ trong lịch sử cục bộ nếu tính năng này đang bật. Tệp đã thay đổi trên đĩa trong lúc đó sẽ bị bỏ qua.
replace-files-confirm = { $files ->
    [one] Thay thế trong { $files } tệp
   *[other] Thay thế trong { $files } tệp
}
replace-files-no-history = Lịch sử cục bộ đang tắt, nên không thể khôi phục các tệp được lưu bây giờ.
replace-files-done = Đã thay thế { $count ->
   *[other] { $count } kết quả khớp
    } trong { $files ->
   *[other] { $files } tệp
    } (đang mở trong thẻ: { $open }, chưa lưu).
replace-files-failed = { $failed ->
   *[other] { $failed } tệp không được thay đổi; tệp đầu tiên:
    } { $first }
image-outside = Hình ảnh này nằm ngoài thư mục của tài liệu.
image-allow = Hiển thị hình ảnh từ thư mục này
cli-help-integration =
    Tích hợp với trình quản lý tệp (chỉ người dùng hiện tại):
      text3 --register            thêm Text³ vào "Mở bằng" (Linux, Windows)
      text3 --unregister          gỡ lại khỏi đó
      text3 --default-apps[=plain,markdown,code,data,web]
                                  đặt Text³ làm ứng dụng mặc định cho các tệp này
cli-registered = Đã thêm Text³ vào "Mở bằng". { $place }
cli-unregistered = Đã gỡ Text³ khỏi "Mở bằng".
cli-register-failed = Không thể thay đổi tích hợp với trình quản lý tệp: { $reason }
cli-register-macos = Trên macOS không cần đăng ký gì: khi Text³.app nằm trong thư mục Ứng dụng, Finder sẽ hiển thị nó trong "Mở bằng".
cli-register-store-windows = Phiên bản Microsoft Store không cần đăng ký: Windows hiển thị Text³ trong Mở bằng, và bạn chọn ứng dụng mặc định trong Cài đặt › Ứng dụng › Ứng dụng mặc định.
cli-default-apps-set = Text³ hiện mở các loại tệp này: { $types }
cli-default-apps-unknown = Nhóm loại tệp không xác định: { $group }. Các nhóm đã biết: plain, markdown, code, data, web.
setup-title = Thiết lập Text³
default-apps-title = Mở tệp bằng Text³
default-apps-body = Text³ có thể là ứng dụng mở các tệp này khi bạn nhấp đúp vào chúng. Bạn có thể thay đổi điều này sau trong Cài đặt › Chung.
default-apps-body-windows = Trên Windows, bạn tự chọn ứng dụng mặc định: Text³ mở Cài đặt › Ứng dụng mặc định, nơi bạn chọn Text³ cho từng loại tệp.
default-apps-unavailable = Bản Text³ này không thể thay đổi ứng dụng mặc định: đây là bản di động, hoặc trên macOS nó không được khởi động từ Text³.app.
# Do not translate xdg-mime and xdg-utils (program and package names).
default-apps-unavailable-xdg = Text³ không thể thay đổi ứng dụng mặc định: thiếu chương trình xdg-mime. Hãy cài đặt gói xdg-utils, rồi mở lại cửa sổ này.
default-apps-stopped = Tác vụ nền đã dừng.
default-apps-plain = Văn bản và nhật ký
default-apps-markdown = Markdown
default-apps-code = Mã nguồn và tập lệnh
default-apps-data = Dữ liệu và cấu hình
default-apps-web = Trang web và kiểu dáng
default-apps-is-default = đã là Text³
default-apps-apply = Đặt Text³ làm mặc định
default-apps-open-settings = Mở Cài đặt Windows
default-apps-not-now = Để sau
default-apps-close = Đóng
window-close = Đóng
default-apps-done = Text³ hiện mở các loại tệp đã chọn.
default-apps-settings-opened = Cài đặt Windows đang mở: chọn Text³ cho các loại tệp mà nó cần mở.
default-apps-failed = Không thể thay đổi ứng dụng mặc định: { $reason }
settings-default-apps = Ứng dụng mặc định
settings-default-apps-button = Chọn loại tệp…
settings-tab-general = Chung
settings-tab-editor = Trình soạn thảo
settings-tab-appearance = Giao diện
settings-shortcut-search = Tìm lệnh hoặc phím
settings-font = Phông chữ
settings-font-default = Phông đơn cách tích hợp
settings-font-filter = Lọc phông chữ
settings-font-none = Không có phông chữ phù hợp
settings-font-count = { $count } phông chữ
settings-font-loading = Đang tìm phông chữ đã cài đặt…
settings-font-missing = Không tìm thấy phông chữ { $font }; đang dùng phông chữ tích hợp.
language-auto = Tự động nhận diện
language-choose = Chọn ngôn ngữ cú pháp cho tab này
tools-xml-format = Định dạng XML
tools-save-macro = Lưu macro…
tools-play-saved-macro = Phát macro đã lưu…
tools-delete-saved-macro = Xóa macro đã lưu…
macro-save-hint = Tên macro
macro-save-note = Macro đã lưu có cùng tên sẽ bị thay thế.
macro-save-empty = Không có gì để lưu: hãy ghi một macro trước.
macro-saved = Đã lưu macro: { $name }
macro-deleted = Đã xóa macro: { $name }
macro-name-invalid = Nhập tên dài từ 1 đến { $max } ký tự trên một dòng.
macro-save-too-large = Macro này quá dài để lưu.
macro-save-full = Có thể lưu tối đa { $max } macro. Hãy xóa một macro trước.
macro-save-failed = Không thể lưu các macro: { $error }
macro-saved-hint = Nhập để lọc các macro đã lưu
macro-saved-none = Chưa có macro nào được lưu.
settings-shortcut-import-npp = Nhập từ Notepad++…
settings-shortcut-import-npp-hint = Chọn tệp shortcuts.xml của Notepad++. Trên Windows, tệp nằm ở %AppData%\Notepad++\shortcuts.xml.
settings-shortcut-import-npp-done = Đã nhập từ Notepad++: { $imported }. Đã bỏ qua: { $skipped }. Xung đột còn lại: { $conflicts }.
settings-shortcut-import-npp-failed = Không thể nhập { $name }: { $reason }
settings-shortcut-import-npp-too-large = Tệp lớn hơn 1 MiB.
settings-shortcut-import-npp-invalid = Tệp không phải là shortcuts.xml hợp lệ của Notepad++.
view-split-right = Chia sang phải
view-split-down = Chia xuống dưới
view-close-pane = Đóng ngăn
view-focus-next-pane = Chuyển đến ngăn tiếp theo
view-focus-prev-pane = Chuyển đến ngăn trước
view-focus-next-region = Chuyển đến vùng tiếp theo
view-focus-prev-region = Chuyển đến vùng trước
status-pane-limit = Đã đạt giới hạn số ngăn (tối đa { $max }).
a11y-csv-grid = Bảng CSV
a11y-log-lines = Các dòng nhật ký
a11y-grid-cell = Hàng { $row }, cột { $column }: { $name }
a11y-grid-cell-plain = Hàng { $row }, cột { $column }
a11y-grid-column-header = Tiêu đề cột { $column }
a11y-grid-row-header = Hàng { $row }
a11y-edit-field = Đang sửa: { $item }
a11y-json-tree = Cây JSON
a11y-xml-tree = Cây XML
a11y-yaml-tree = Cây YAML
a11y-tree-item = Cấp { $level }
a11y-tree-item-expanded = Cấp { $level }, đã mở rộng
a11y-tree-item-collapsed = Cấp { $level }, đã thu gọn
a11y-tree-object = Đối tượng, số mục: { $count }
a11y-tree-list = Danh sách, số phần tử: { $count }
a11y-tree-element = Phần tử { $name }
a11y-tree-attribute = Thuộc tính { $name }
a11y-tree-text = Văn bản
a11y-pane = Ngăn { $pane } trên { $count }: { $name }
a11y-pane-active = Ngăn { $pane } trên { $count }: { $name }, đang hoạt động
a11y-pane-editor = Trình soạn thảo văn bản, ngăn { $pane } trên { $count }: { $name }
a11y-mermaid-flowchart = Lưu đồ. Nút: { $nodes }, liên kết: { $links }.
a11y-mermaid-sequence = Sơ đồ tuần tự. Thành phần tham gia: { $participants }, thông điệp: { $messages }.
a11y-mermaid-state = Sơ đồ trạng thái. Trạng thái: { $states }, chuyển tiếp: { $transitions }.
a11y-mermaid-class = Sơ đồ lớp. Lớp: { $classes }, quan hệ: { $relations }.
a11y-mermaid-er = Sơ đồ thực thể quan hệ. Thực thể: { $entities }, quan hệ: { $relations }.
a11y-mermaid-gantt = Biểu đồ Gantt, { $title }. Phần: { $sections }, nhiệm vụ: { $tasks }, từ { $start } đến { $end }.
a11y-mermaid-gantt-untitled = Biểu đồ Gantt. Phần: { $sections }, nhiệm vụ: { $tasks }, từ { $start } đến { $end }.
preview-mermaid-gantt-excludes = Các ngày loại trừ bị bỏ qua; thời lượng tính theo ngày lịch.
a11y-mermaid-pie = Biểu đồ tròn, { $title }. { $list }.
a11y-mermaid-pie-untitled = Biểu đồ tròn. { $list }.
a11y-mermaid-journey = Hành trình người dùng, { $title }. Phần: { $sections }, nhiệm vụ: { $tasks }.
a11y-mermaid-journey-untitled = Hành trình người dùng. Phần: { $sections }, nhiệm vụ: { $tasks }.
preview-mermaid-journey-score = { $score }/5
a11y-mermaid-timeline = Dòng thời gian, { $title }. Giai đoạn: { $periods }, sự kiện: { $events }.
a11y-mermaid-timeline-untitled = Dòng thời gian. Giai đoạn: { $periods }, sự kiện: { $events }.
a11y-mermaid-mindmap = Sơ đồ tư duy, { $root }. Ý tưởng: { $ideas }.
a11y-mermaid-quadrant = Biểu đồ góc phần tư, { $title }. Điểm: { $list }.
a11y-mermaid-quadrant-untitled = Biểu đồ góc phần tư. Điểm: { $list }.
preview-mermaid-pie-ignored = Không hiển thị các phần có giá trị bằng 0 hoặc âm.
a11y-task-empty = Nhiệm vụ trống
a11y-shortcut-change = Đổi phím tắt cho { $command }
a11y-shortcut-change-current = Đổi phím tắt cho { $command }, hiện tại { $keys }
a11y-shortcut-reset = Đặt lại phím tắt cho { $command }
status-line-ending-choose = Đổi ký tự xuống dòng của tệp này
status-encoding-choose = Mở lại hoặc lưu với bảng mã khác
status-indent-choose = Thay đổi thụt lề của tệp này
status-position-choose = Đi tới dòng
a11y-settings-sections = Các mục cài đặt
a11y-tab-strip = Tệp đang mở
a11y-tab-unsaved = { $name }, có thay đổi chưa lưu
a11y-tab-log = { $name }, trình xem nhật ký, chỉ đọc
a11y-tab-compare = { $left } so với { $right }
migration-copied = Cài đặt và dữ liệu từ phiên bản trước đã được sao chép sang Text³. Các thư mục cũ vẫn được giữ nguyên.

# Character and word count (status bar)
# How one thousand is written with digit grouping: the characters between
# 1 and 000 separate groups of three digits.
number-thousand = 1{ "." }000
count-status = Ký tự: { $chars } · Từ: { $words }
count-status-selection = Ký tự: { $chars } / { $total-chars } · Từ: { $words } / { $total-words }
count-choose = Số ký tự, từ, dòng và byte
count-a11y-pending = Ký tự và từ: chưa đếm. Mở để đếm.
count-heading-selection = Vùng chọn
count-heading-document = Tài liệu
count-characters = Ký tự
count-characters-no-spaces = Ký tự (không tính khoảng trắng)
count-words = Từ
count-lines = Dòng
count-bytes = Byte ({ $encoding })
count-unencodable = Một số ký tự không thể lưu dưới dạng { $encoding }.
count-counting = Đang đếm…
settings-show-counts = Hiện số ký tự và số từ trên thanh trạng thái
view-folder-sidebar = Thanh bên thư mục
file-open-folder = Mở thư mục…
view-reveal-in-sidebar = Hiện tệp đang mở trong thanh bên
sidebar-refresh = Làm mới
sidebar-close = Đóng thanh bên thư mục
sidebar-name = Thanh bên thư mục: { $folder }
sidebar-name-empty = Thanh bên thư mục
sidebar-empty-title = Chưa mở thư mục nào
sidebar-empty-body = Mở một thư mục để xem các tệp của nó ở đây.
sidebar-loading = Đang tải…
sidebar-more = { $count ->
    [one] … và 1 mục khác
   *[other] … và { $count } mục khác
    }
sidebar-failed = Không đọc được thư mục này: { $reason }
sidebar-open = Mở
sidebar-open-other-pane = Mở trong khung còn lại
sidebar-new-file = Tệp mới
sidebar-new-folder = Thư mục mới
sidebar-rename = Đổi tên
sidebar-trash = Chuyển vào Thùng rác
sidebar-name-field = Tên
sidebar-trashed = Đã chuyển { $name } vào { $bin }
sidebar-bin-macos = Thùng rác
sidebar-bin-windows = Thùng rác
sidebar-bin-other = Thùng rác
sidebar-trash-title = Chuyển { $name } vào { $bin }?
sidebar-trash-body = Số mục bên trong: { $count }. Bạn có thể khôi phục từ { $bin }.
sidebar-err-exists = { $name } đã tồn tại ở đây.
sidebar-err-invalid = Tên không được để trống hoặc chứa \ : * ? { "\"" } < > |.
sidebar-err-outside = Vị trí đó nằm ngoài thư mục đang mở.
sidebar-err-rename = Không thể đổi tên { $name }: { $reason }. Chưa có gì thay đổi.
sidebar-err-create = Không thể tạo { $name }: { $reason }. Chưa có gì thay đổi.
sidebar-err-trash = Không thể chuyển { $name } vào { $bin }: { $reason }. Mục này chưa bị xóa.
sidebar-renamed = Đã đổi tên: { $name }
sidebar-created = Đã tạo: { $name }
file-rename = Đổi tên tệp
goto-anything-no-folder = Lưu tệp hoặc mở một thư mục để liệt kê các tệp.

language-open-folder = Mở thư mục định nghĩa ngôn ngữ
language-folder-failed = Không thể mở thư mục định nghĩa ngôn ngữ: { $reason }
language-loaded = Đã tải ngôn ngữ “{ $name }”.
language-error-line = { $file }, dòng { $line }: { $reason }
language-error-format = cần dạng khóa = giá trị
language-error-key = khóa không xác định “{ $key }”
language-error-value = “{ $key }” có giá trị không được phép
language-error-limit = “{ $key }” có hơn { $max } mục
language-error-name = { $file }: thiếu tên hoặc tên đã được ngôn ngữ khác sử dụng
language-error-size = { $file } lớn hơn { $max } KB
language-error-read = Không thể đọc { $file }: { $reason }
language-error-encoding = { $file } không phải văn bản UTF-8
language-error-too-many = Chưa đọc { $file }: chỉ đọc { $max } tệp ngôn ngữ đầu tiên
language-error-skipped = { $error }. Tệp này chưa được tải; các ngôn ngữ khác vẫn hoạt động. Hãy sửa rồi lưu lại.

language-pick-hint = Nhập để lọc các ngôn ngữ cú pháp
theme-error-line = { $file }, dòng { $line }: { $reason }
theme-error-format = cần dạng khóa = giá trị
theme-error-key = khóa không xác định “{ $key }”
theme-error-color = “{ $key }” không phải màu #RRGGBB
theme-error-style = “{ $key }” sau màu chỉ có thể là bold, italic hoặc underline
theme-error-name = { $file }: thiếu tên
theme-error-size = { $file } lớn hơn { $max } KB
theme-error-encoding = { $file } không phải văn bản UTF-8
theme-error-read = Không thể đọc { $file }: { $reason }
theme-error-too-many = Chưa đọc { $file }: chỉ đọc { $max } tệp chủ đề đầu tiên
theme-error-kept = { $error }. Chủ đề giữ nguyên giao diện hiện tại; hãy sửa tệp rồi lưu lại.
theme-file-missing = Tệp chủ đề bị thiếu hoặc trống. Chủ đề giữ nguyên giao diện hiện tại; hãy khôi phục tệp rồi lưu lại.
theme-contrast-low = Độ tương phản thấp: “{ $key }” trên “{ $background }” là { $ratio }:1. Nên đạt ít nhất { $needed }:1.

file-print = In…
file-export-pdf = Xuất dưới dạng PDF…
print-line-numbers = Số dòng
print-syntax-colors = Màu cú pháp
print-header-footer = Đầu trang và chân trang
print-range = Văn bản cần in
print-range-all = Toàn bộ văn bản
print-range-selection = Vùng chọn
print-markdown-label = Markdown:
print-markdown = Markdown
print-markdown-source = Mã nguồn
print-markdown-preview = Xem trước
print-page-of = Trang { $page }/{ $pages }
print-preparing = Đang chuẩn bị in { $name }
print-failed = Chưa in được { $name }. Văn bản của bạn không thay đổi.
print-quit-waiting = Text³ sẽ thoát khi { $name } đã được gửi tới máy in. Thoát lần nữa để thoát ngay.
print-quit-waiting-export = Text³ sẽ thoát khi { $pdf } đã được lưu. Thoát lần nữa để thoát ngay mà không lưu.
pdf-export-title = Xuất dưới dạng PDF
pdf-export-button = Xuất
pdf-export-selection = Chỉ vùng chọn
pdf-exporting = Đang xuất { $pdf }. Nhấn Esc để dừng.
pdf-exported = Đã xuất { $pdf }
pdf-export-failed = Không lưu được { $pdf }: { $reason }. Văn bản của bạn không thay đổi. Hãy chọn nơi khác rồi thử lại.
pdf-export-tab-closed = { $pdf } chưa được xuất: thẻ của nó đã bị đóng.
pdf-reason-denied = bạn không được lưu vào thư mục đó
pdf-reason-full = ổ đĩa đã đầy
pdf-reason-no-printer = máy in “Microsoft Print to PDF” bị tắt trong Tính năng Windows hoặc chưa được cài
pdf-reason-printer = máy in “Microsoft Print to PDF” báo lỗi với lệnh in
pdf-reason-other = hệ thống không ghi được tệp PDF
pdf-reason-open = tệp đó đang mở trong Text³
pdf-export-in-use = { $pdf } đang được ứng dụng khác dùng nên không bị thay thế. PDF mới là { $kept }.
pdf-export-appeared = Một tệp tên { $pdf } xuất hiện trong lúc xuất nên không bị thay thế. PDF mới là { $kept }.
goto-anything-moved = Phím tắt này giờ dùng để in. Đi tới bất cứ đâu là { $shortcut }.
macos-local-network-usage = Cho phép hộp thoại in tìm máy in trong mạng cục bộ của bạn. Text³ không dùng việc này cho mục đích nào khác.

# Toolbar (#548)
view-toolbar = Thanh công cụ
menu-show = Hiện hoặc ẩn
settings-tab-toolbar = Thanh công cụ
settings-toolbar-show = Hiện thanh công cụ
settings-toolbar-items = Mục trên thanh công cụ
settings-toolbar-move-up = Chuyển lên
settings-toolbar-move-down = Chuyển xuống
settings-toolbar-remove = Xóa
settings-toolbar-add-command = Thêm lệnh…
settings-toolbar-add-separator = Thêm dấu phân cách
settings-toolbar-reset = Khôi phục mặc định
settings-toolbar-hint = Lệnh được thêm sau mục đã chọn. Kéo các mục để sắp xếp lại.
settings-toolbar-separator = Dấu phân cách
settings-toolbar-empty = Thanh công cụ không có mục nào. Hãy thêm một lệnh hoặc khôi phục mặc định.
settings-toolbar-moved = { $command }, vị trí { $position } trên { $count }
toolbar-customize = Tùy chỉnh thanh công cụ…
toolbar-hide = Ẩn thanh công cụ
toolbar-remove-item = Xóa khỏi thanh công cụ
toolbar-more = Thêm lệnh của thanh công cụ
a11y-toolbar = Thanh công cụ
palette-add-to-toolbar = Chọn một lệnh để thêm vào thanh công cụ
palette-on-toolbar = Trên thanh công cụ

# Toolbar appearance (#780)
toolbar-display = Hiển thị
toolbar-icons-only = Chỉ biểu tượng
toolbar-icons-text = Biểu tượng và văn bản
toolbar-text-only = Chỉ văn bản
toolbar-icon-size = Kích thước biểu tượng
toolbar-icon-small = Nhỏ
toolbar-icon-large = Lớn
toolbar-change-icon = Đổi biểu tượng…
toolbar-reset-icon = Đặt lại biểu tượng

# Change marks against the committed version (#466)
tools-compare-committed = So sánh với phiên bản đã commit
compare-committed-label = Phiên bản đã commit
edit-next-change = Thay đổi tiếp theo
edit-prev-change = Thay đổi trước
edit-stage-change = Stage thay đổi
edit-discard-change = Hủy thay đổi
change-staged = Đã stage thay đổi { $index }/{ $total }.
change-staged-unsaved = Đã stage thay đổi { $index }/{ $total } từ văn bản trong trình soạn thảo (chưa lưu).
change-discarded = Đã hủy thay đổi { $index }/{ $total }.
change-already-staged = Thay đổi { $index } đã được stage.
change-none-here = Không có thay đổi tại vị trí con trỏ.
change-err-no-git = Không tìm thấy Git. Không có gì bị thay đổi.
change-err-locked = Git đang bận với thao tác khác (index.lock). Hãy thử lại sau giây lát.
change-err-conflict = Tệp này có xung đột hợp nhất. Hãy giải quyết chúng trước.
change-err-failed = Không thể stage thay đổi: { $reason }. Văn bản của bạn không đổi.
change-err-encoding = Chỉ có thể stage tệp UTF-8. Không có gì bị thay đổi.
settings-change-marks = Đánh dấu dòng đã thay đổi ở lề
change-added = Thay đổi { $index }/{ $total }, { $count ->
    [1] dòng { $first }
   *[other] dòng { $first } đến { $last }
    }, đã thêm
change-changed = Thay đổi { $index }/{ $total }, { $count ->
    [1] dòng { $first }
   *[other] dòng { $first } đến { $last }
    }, đã sửa
change-deleted = Thay đổi { $index }/{ $total }, đã xóa trước dòng { $line }
change-deleted-end = Thay đổi { $index }/{ $total }, đã xóa ở cuối
change-none = Không có thay đổi kể từ commit gần nhất.
change-not-committed = Tệp này không có phiên bản đã commit.
change-too-large = Tệp quá lớn để đánh dấu thay đổi.
compare-committed-unavailable = Không thể bắt đầu đọc phiên bản đã commit.
change-tip-added = Dòng đã thêm
change-tip-changed = Dòng đã sửa
change-tip-deleted = Các dòng đã xóa ở trên
settings-keymode = Chế độ phím
settings-keymode-standard = Tiêu chuẩn
settings-keymode-vim = Vim
view-vim-mode = Phím Vim
vim-mode-normal = BÌNH THƯỜNG
vim-mode-insert = CHÈN
vim-mode-visual = TRỰC QUAN
vim-mode-visual-line = TRỰC QUAN DÒNG
vim-announce-normal = Chế độ bình thường
vim-announce-insert = Chế độ chèn
vim-announce-visual = Chế độ trực quan
vim-announce-visual-line = Chế độ trực quan dòng
vim-too-large = Số lần đó sẽ tạo ra quá nhiều văn bản. Không có gì bị thay đổi.
vim-label-search = Tìm kiếm
vim-label-search-back = Tìm ngược
vim-label-command = Dòng lệnh
vim-not-found = Không tìm thấy mẫu: { $pattern }
vim-no-search = Chưa có lần tìm kiếm trước
vim-not-a-command = Không phải lệnh của Text³: { $text }

# Extension packages, data only (#942). A package is a folder in the
# extensions folder; “package” and “extension” mean that, not a software
# update or a spelling dictionary.
extensions-open-folder = Mở thư mục tiện ích mở rộng
extensions-folder-failed = Không thể mở thư mục tiện ích mở rộng: { $reason }
menu-extensions = Tiện ích mở rộng
extensions-install-folder = Cài tiện ích mở rộng từ thư mục…
extensions-install-file = Cài tiện ích mở rộng từ tệp…
extensions-file-filter = Tệp nén tiện ích mở rộng
extensions-manage = Quản lý tiện ích mở rộng…
extensions-use = Dùng tiện ích mở rộng
extensions-none = Chưa cài tiện ích mở rộng nào.
extension-not-loaded = Không được tải: { $reason }
extension-remove = Xóa…
extension-remove-name = Xóa “{ $name }”…
extension-install-title = Cài đặt “{ $name }”?
extension-replace-title = Thay thế “{ $name }”?
extension-install-version = Phiên bản { $version }
extension-install-author = Tác giả: { $author }
extension-install-description = Mô tả: { $description }
extension-install-contents = Ngôn ngữ: { $languages }, chủ đề: { $themes }, công thức: { $recipes }
extension-install-data-only = Chỉ chứa dữ liệu. Không chạy mã nào.
extension-install-hash = SHA-256
extension-replace-installed = Đã cài: phiên bản { $version }
extension-replace-new = Mới: phiên bản { $version }
extension-replace-note = Các tệp đã cài sẽ bị xóa.
extension-replace-unreadable = Không đọc được phiên bản đã cài.
extension-install-confirm = Cài đặt
extension-replace-confirm = Thay thế
extension-installed = Đã cài tiện ích mở rộng: { $name }
extension-preparing = Đang kiểm tra tiện ích mở rộng…
extension-same = Tiện ích mở rộng này đã được cài.
extension-install-failed = Chưa cài: { $reason }. Không có gì thay đổi.
extension-error-archive = tệp nén bị hỏng hoặc không đọc được
extension-error-entry = “{ $file }” có đường dẫn không được phép
extension-error-duplicate = “{ $file }” xuất hiện hai lần
extension-error-archive-size = tệp nén giải ra quá nhiều dữ liệu
extension-error-write = không ghi được các tệp
extension-error-changed = tiện ích đã cài đã thay đổi sau khi hộp thoại hiện ra
extension-error-read = không đọc được các tệp
extension-what-mb = MB
extension-error-package = { $package }: { $reason }
extension-error-manifest = package.toml bị thiếu hoặc không hợp lệ
extension-error-id = tên thư mục chỉ được dùng a-z, 0-9 và “-”, tối đa 32 ký tự
extension-error-file-id = tên tệp chỉ được dùng a-z, 0-9 và “-”, tối đa 32 ký tự
extension-error-limit = hơn { $max } { $what }
extension-what-packages = gói
extension-what-files = tệp
extension-error-link = “{ $file }” là một liên kết; liên kết không được theo
extension-error-recipe = { $file } không phải văn bản UTF-8 tối đa { $max } KB
extension-error-clash = “{ $name }” đã được dùng; mục này không được tải
extension-error-claimed = “{ $name }” dùng loại tệp mà một ngôn ngữ tích hợp đã xử lý; mục này không được tải
extension-error-more = và { $count } vấn đề nữa
extension-what-recipe-mb = MB tệp công thức

settings-icons = Biểu tượng
settings-icons-default = Text³ (mặc định)
icon-pack-error-size = Gói biểu tượng “{ $name }” lớn hơn { $max } KB; dùng biểu tượng tích hợp
icon-pack-error-encoding = Gói biểu tượng “{ $name }” không phải văn bản UTF-8; dùng biểu tượng tích hợp
icon-pack-error-read = Không đọc được gói biểu tượng “{ $name }”: { $reason }
icon-pack-skipped = Gói biểu tượng “{ $name }”: { $count } không dùng, thay bằng biểu tượng tích hợp. Vấn đề đầu tiên ở dòng { $line }: { $reason }
icon-pack-why-syntax = không hiểu
icon-pack-why-range = một số nằm ngoài khoảng -2 đến 18 (bán kính hình tròn 0,1 đến 10)
icon-pack-why-size = quá nhiều đoạn hoặc điểm
icon-pack-why-duplicate = biểu tượng được định nghĩa hai lần
icon-pack-why-many = chỉ đọc 200 biểu tượng đầu tiên

# Recipes (#956)
menu-recipes = Công thức
tools-run-recipe = Chạy công thức…
tools-open-recipes-folder = Mở thư mục công thức
recipe-palette-entry = Công thức: { $name }
recipe-pick-hint = Chọn công thức để chạy
recipe-pick-none = Chưa có công thức. Hãy đặt tệp .t3recipe.json vào thư mục công thức (Công cụ › Công thức › Mở thư mục công thức).
recipe-error-step-failed = Bước { $n } ({ $action }) không chạy được: { $reason }. Văn bản của bạn không bị thay đổi.
recipe-error-unknown-step = Công thức này dùng một hành động mà Text³ không có ({ $id }). Công thức không được chạy.
recipe-error-invalid = Tệp công thức này không hợp lệ. Văn bản của bạn không bị thay đổi.
recipe-cancelled = Đã hủy công thức. Văn bản của bạn không bị thay đổi.
recipe-done = Công thức đã xong. Số bước: { $count }. Hoàn tác sẽ khôi phục.
recipe-stale = Văn bản đã thay đổi khi công thức đang chạy. Văn bản của bạn không bị thay đổi.
recipe-reason-too-large = kết quả lớn hơn 64 MB
recipe-running = Đang chạy { $name }…
recipe-preview-title = Xem trước: { $name }
recipe-preview-confirm = Áp dụng công thức
recipe-folder-failed = Không thể mở thư mục công thức: { $reason }
recipe-loading = Đang tìm công thức…
recipe-error-crashed = Công thức dừng đột ngột. Văn bản của bạn không bị thay đổi.
recipe-example-tidy-lines = Dọn dẹp các dòng
recipe-example-unique-sorted = Dòng duy nhất đã sắp xếp
recipe-example-base64-json = Giải mã Base64 thành JSON dễ đọc
recipe-example-json-url = Rút gọn JSON cho URL
recipe-example-spaces-lf = Dấu cách và LF
recipe-example-label = { $name } (ví dụ)
tools-copy-example-recipe = Sao chép công thức ví dụ…
recipe-copy-hint = Chọn một ví dụ để sao chép
recipe-copied = Đã sao chép vào công thức của bạn: { $name }
recipe-copy-failed = Không thể sao chép ví dụ: { $reason }
tools-save-recipe = Lưu các thao tác vừa rồi thành công thức…
recipe-save-hint = Tên công thức
recipe-save-note = Các bước: { $steps }. Công thức trùng tên của bạn sẽ bị thay thế.
recipe-save-empty = Không có gì để lưu. Trước hết hãy dùng một thao tác trong Công cụ, chẳng hạn sắp xếp dòng.
recipe-save-too-long = Có thể lưu tối đa { $max } thao tác. Chưa lưu gì.
recipe-save-full = Có thể lưu tối đa { $max } công thức. Hãy xóa một công thức trước.
recipe-saved = Đã lưu công thức: { $name }
recipe-save-failed = Không thể lưu công thức: { $reason }
tools-new-recipe = Công thức mới…
tools-edit-recipe = Sửa công thức…
recipe-editor-title = Trình sửa công thức
recipe-edit-hint = Chọn công thức để sửa
recipe-steps = Các bước
recipe-add-step = Thêm bước…
recipe-no-steps = Chưa có bước nào. Hãy thêm một bước.
recipe-step-remove-empty = Xóa dòng trống
recipe-step-reverse = Đảo ngược thứ tự dòng
recipe-name-taken = Đã có công thức mang tên này.
settings-editor-example-recipes = Hiện công thức ví dụ
