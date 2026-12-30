# Machine translation by Claude (AI); review by a native speaker required before release.
app-name = Text³
menu-file = 파일
file-open = 열기…
file-save = 저장
status-tabs = { $count ->
   *[other] 탭 { $count }개
    }
error-open = { $name }을(를) 열 수 없습니다.
menu-edit = 편집
file-new = 새 탭
file-save-as = 다른 이름으로 저장…
edit-undo = 실행 취소
edit-redo = 다시 실행
edit-select-all = 모두 선택
untitled = 제목 없음
window-title = { $dirty ->
    [yes] ● { $name } — Text³
   *[no] { $name } — Text³
    }
status-position = 줄 { $line }, 열 { $column }
status-selections = { $count ->
   *[other] 선택 영역 { $count }개
    }
status-saved = { $name } 저장됨
encoding-utf8 = UTF-8
encoding-utf8-bom = UTF-8 (BOM 포함)
encoding-utf16le = UTF-16 LE
encoding-utf16be = UTF-16 BE
line-ending-lf = LF
line-ending-crlf = CRLF
line-ending-cr = CR
line-ending-mixed = 혼합된 줄 끝
editor-accessible-name = 텍스트 편집기
button-save = 저장
button-dont-save = 저장 안 함
button-cancel = 취소
button-ok = 확인
button-overwrite = 덮어쓰기
button-save-as = 다른 이름으로 저장…
dialog-unsaved-title = { $name }의 변경 사항을 저장하시겠습니까?
dialog-unsaved-body = 저장하지 않으면 변경 사항이 손실됩니다.
dialog-conflict-title = 디스크에서 { $name }이(가) 변경됨
dialog-conflict-body = 파일을 연 후 다른 프로그램이 이 파일을 수정했습니다. 덮어쓰면 해당 변경 사항이 대체됩니다.
dialog-readonly-title = { $name }은(는) 읽기 전용입니다
dialog-readonly-body = 대신 다른 이름으로 사본을 저장하십시오.
error-open-encoding = { $name }은(는) UTF-8 또는 UTF-16 텍스트가 아닙니다. 파일을 열지 않았으므로 내용은 변경되지 않았습니다. 파일 > 인코딩 지정하여 다시 열기에서 인코딩을 선택하십시오.
error-save = { $name }을(를) 저장할 수 없습니다: { $reason }
menu-window = 윈도우
edit-cut = 잘라내기
edit-copy = 복사하기
edit-paste = 붙여넣기
app-quit = Text³ 종료
app-hide = Text³ 가리기
app-hide-others = 기타 가리기
app-show-all = 모두 보기
window-minimize = 최소화
window-zoom = 확대/축소
status-recovered = 지난 세션의 저장되지 않은 변경 사항을 복원했습니다
status-recovery-failed = 복구 사본을 저장할 수 없습니다: { $reason }
status-hot-exit-failed = 저장되지 않은 변경 사항을 다음 시작까지 보관할 수 없습니다({ $reason }). 대신 확인을 요청합니다.
status-hot-exit-too-large = { $name }은(는) 너무 커서 다음 시작까지 보관할 수 없습니다. 대신 확인을 요청합니다.
end-session-saving = 다음 실행을 위해 저장하지 않은 변경 내용을 보관하는 중
quit-waiting-unsaved = 저장하지 않은 변경 내용이 다음 실행을 위해 보관되면 Text³이 종료됩니다.
quit-waiting-history = { $name }이(가) 로컬 기록에 저장되면 Text³이 종료됩니다. 지금 종료하려면 다시 종료하세요.
quit-waiting-history-clear = 로컬 기록이 지워지면 Text³이 종료됩니다. 지금 종료하려면 다시 종료하세요.
status-restored-changed = 저장되지 않은 변경 사항을 보관한 후 { $name }이(가) 디스크에서 변경되었습니다. 텍스트는 탭에 있으며 파일은 건드리지 않았습니다.
status-restored-missing = { $name }이(가) 더 이상 디스크에 없습니다. 저장되지 않은 텍스트는 탭에 남아 있으며, 저장하면 파일이 다시 만들어집니다.
edit-duplicate-line = 줄 복제
edit-delete-line = 줄 삭제
edit-join-lines = 줄 합치기
edit-move-line-up = 줄을 위로 이동
edit-move-line-down = 줄을 아래로 이동
file-close-tab = 탭 닫기
file-reopen-tab = 닫은 탭 다시 열기
window-next-tab = 다음 탭
window-prev-tab = 이전 탭
tab-close = 탭 닫기
tab-missing-on-disk = 디스크에서 찾을 수 없음
tab-read-only = 읽기 전용
# Tooltip and accessible name of the arrow buttons at the left of the tab row.
# They scroll the row; they do not switch to another tab.
tabs-scroll-left = 탭을 왼쪽으로 스크롤
tabs-scroll-right = 탭을 오른쪽으로 스크롤
edit-find = 찾기…
edit-find-next = 다음 찾기
edit-find-prev = 이전 찾기
edit-replace = 바꾸기…
find-placeholder = 찾기
replace-placeholder = 바꿀 내용
find-match-case = 대소문자 구분
find-whole-word = 단어 단위로
find-regex = 정규 표현식
find-no-results = 결과 없음
find-count = { $total ->
   *[other] 일치 항목 { $total }개
    }
find-count-current = { $current } / { $total }
find-prev = 이전 일치 항목
find-next = 다음 일치 항목
find-close = 찾기 닫기
folder-close = 폴더 검색 닫기
replace-one = 바꾸기
replace-all = 모두 바꾸기
status-replaced = { $count ->
   *[other] 일치 항목 { $count }개를 바꿨습니다
    }
language-plain = 일반 텍스트
menu-view = 보기
app-settings = 설정…
menu-zoom = 확대/축소
view-zoom-in = 확대
view-zoom-out = 축소
view-zoom-reset = 실제 크기
settings-title = 설정
settings-font-size = 글꼴 크기
settings-font-size-value = { $size } pt
settings-tab-width = 탭 너비
settings-insert-spaces = Tab 키를 누르면 공백 삽입
settings-theme = 테마
settings-theme-system = 시스템 설정 따르기
settings-theme-system-detail = 시스템의 밝게, 어둡게, 고대비 설정을 따릅니다.
settings-theme-open-folder = 테마 폴더 열기
settings-theme-import = 테마 가져오기…
settings-theme-import-hint = TextMate .tmTheme 또는 VS Code 색 테마(.json)를 선택하세요. 테마 폴더에 .theme 파일로 한 번 변환됩니다.
settings-theme-import-done = { $file }(으)로 가져왔습니다. 색: { $colours }. 사용하지 않은 설정: { $dropped }.
settings-theme-import-failed = { $name }을(를) 가져올 수 없습니다: { $reason }
settings-theme-import-too-large = 파일이 1 MiB보다 큽니다.
settings-theme-import-invalid = TextMate .tmTheme도 VS Code 색 테마도 아닙니다.
settings-theme-import-no-colours = Text³에서 쓸 수 있는 색이 테마에 없습니다.
settings-theme-import-no-folder = 설정 폴더가 없습니다.
# Settings › Appearance check box. The arrows scroll the row of open-file tabs sideways.
settings-tab-scroll-arrows = 탭을 스크롤하는 화살표 표시
settings-tab-scroll-arrows-detail = 모든 탭이 들어가지 않으면 탭 왼쪽에 화살표가 나타납니다.
settings-theme-folder-failed = 테마 폴더를 열 수 없습니다: { $reason }
settings-theme-light = 라이트
settings-theme-dark = 다크
settings-restore-session = 지난 세션의 파일 다시 열기
settings-hot-exit = 종료할 때 저장되지 않은 변경 사항 기억
settings-hot-exit-detail = 저장되지 않은 탭마다 묻지 않고 종료합니다. 저장되지 않은 탭과 제목 없는 탭은 지난 세션의 파일 다시 열기가 꺼져 있어도 다음 시작 시 텍스트와 함께 돌아옵니다. 탭 하나를 닫을 때는 계속 묻습니다.
settings-auto-save = 파일 자동 저장
settings-auto-save-detail = 이미 이름이 있는 파일을 탭이나 창을 벗어날 때와 입력을 잠시 멈춘 후에 저장합니다. 디스크에서 변경된 파일은 절대 바꾸지 않습니다.
settings-language = 언어
settings-language-system = 시스템 설정 따르기
settings-language-note = 언어 변경은 Text³ 앱을 다시 시작한 후 적용됩니다.
settings-save-failed = 설정을 저장할 수 없습니다: { $reason }
tools-export-settings = 설정 내보내기…
tools-import-settings = 설정 가져오기…
settings-file-filter = Text³ 설정
settings-exported = 설정을 내보냈습니다.
settings-exported-macros = 설정을 내보냈습니다. 매크로에는 기록하는 동안 입력한 텍스트가 포함됩니다.
settings-export-failed = 설정을 내보내지 못함: { $reason }
settings-import-failed = 설정을 가져오지 못함: { $reason }
settings-import-other = 파일이 손상되었거나 내보낸 설정 파일이 아닙니다
settings-import-newer = Text³의 최신 버전에서 내보낸 파일입니다
settings-import-macros-full = 매크로가 너무 많아집니다
settings-import-same = 이미 사용 중인 설정입니다.
settings-import-title = 설정을 가져올까요?
settings-import-button = 가져오기
settings-import-changes = 변경되는 설정: { $count }
settings-import-change = { $name }: { $old } → { $new }
settings-import-more = 외 { $count }개
settings-import-shortcuts = 변경되는 단축키: { $count }
settings-import-themes = 테마: { $added }개 추가, { $replaced }개 교체
settings-import-languages = 언어: { $added }개 추가, { $replaced }개 교체
settings-import-recipes = 레시피: { $added }개 추가, { $replaced }개 교체
settings-import-macros = 매크로: { $added }개 추가, { $replaced }개 교체
settings-import-note = 아무것도 삭제되지 않습니다. 데이터만 들어 있으며 코드는 실행되지 않습니다.
settings-import-backup = 현재 설정을 먼저 { $file }(으)로 저장합니다. 되돌리려면 그 파일을 가져오세요. 추가된 항목은 남습니다.
settings-import-no-backup = 현재 설정을 먼저 저장하지 못함: { $reason }
settings-import-left = { $reason }. 이미 변경됨: { $items }
settings-imported = 설정을 가져왔습니다.
settings-value-on = 켬
settings-value-off = 끔
view-command-palette = 명령 팔레트…
palette-placeholder = 명령 입력
view-markdown-source = Markdown 소스
view-markdown-split = Markdown 소스 및 미리보기
view-markdown-preview = Markdown 미리보기
preview-too-large = 이 문서는 너무 커서 미리 볼 수 없습니다.
preview-mermaid-unsupported-type = 지원하지 않는 다이어그램 유형입니다. 소스를 표시합니다.
preview-mermaid-unsupported-syntax = 다이어그램에 그릴 수 없는 구문이 있습니다. 소스를 표시합니다.
preview-mermaid-too-large = 다이어그램이 너무 커서 그릴 수 없습니다. 소스를 표시합니다.
menu-tools = 도구
menu-encoding = 인코딩
menu-format = 서식 및 검사
menu-clean-lines = 줄 정렬 및 정리
menu-case = 대소문자 변환
menu-convert = 변환
menu-line-endings = 줄 끝
menu-indentation = 들여쓰기
menu-compare = 비교
menu-macros = 매크로
menu-folding = 접기
menu-panes = 창 분할
menu-lines = 줄
menu-cursors = 다중 커서
menu-record-macro = 매크로 기록
menu-stop-macro = 매크로 기록 중지
menu-line-ending-lf = LF (Unix/macOS)
menu-line-ending-crlf = CRLF (Windows)
tools-json-validate = JSON 검사
tools-json-format = JSON 서식 지정
tools-json-minify = JSON 축소
tools-sort-lines = 줄 정렬
tools-sort-lines-desc = 줄 내림차순 정렬
tools-sort-lines-natural = 줄을 자연 순서로 정렬
tools-sort-lines-ignoring-case = 대소문자 구분 없이 줄 정렬
tools-unique-lines = 중복 줄 제거
tools-trim-trailing = 줄 끝 공백 제거
tools-upper-case = 대문자로
tools-lower-case = 소문자로
tools-title-case = 단어 첫 글자를 대문자로
# The next five are written in the style they name, in every language.
tools-camel-case = camelCase
tools-pascal-case = PascalCase
tools-snake-case = snake_case
tools-kebab-case = kebab-case
tools-constant-case = CONSTANT_CASE
tools-base64-encode = Base64 인코딩
tools-base64-decode = Base64 디코딩
tools-url-encode = URL 인코딩
tools-url-decode = URL 디코딩
tools-timestamp-utc = 타임스탬프 변환 (UTC)
tools-timestamp-local = 타임스탬프 변환 (로컬)
tools-uuid-insert = UUID 삽입
tools-base64-error = 잘못된 Base64: { $position }번째 위치에 예상치 못한 문자가 있습니다
tools-base64-not-text = 디코딩된 Base64가 올바른 UTF-8 텍스트가 아닙니다
tools-url-error = { $position }번째 위치의 퍼센트 인코딩이 올바르지 않습니다
tools-timestamp-error = Unix 타임스탬프도 ISO 8601 날짜도 아닙니다
tools-convert-partial = { $count ->
   *[other] 선택 영역 { $count }개를 변환할 수 없습니다. 아무것도 변경되지 않았습니다
}
tools-too-large = 선택 영역이 너무 커서 변환할 수 없습니다 (한도 10MB)
tools-timestamp-done = { $zone } 기준으로 변환했습니다
tools-zone-local = 현지 시간 (UTC{ $offset })
tools-to-lf = 줄 끝을 LF로 변환
tools-to-crlf = 줄 끝을 CRLF로 변환
tools-indent-default = 기본 들여쓰기 사용
tools-indent-spaces = 공백으로 들여쓰기
tools-indent-tabs = 탭으로 들여쓰기
tools-indent-width-2 = 탭 너비: 2
tools-indent-width-4 = 탭 너비: 4
tools-indent-width-8 = 탭 너비: 8
tools-indent-to-spaces = 들여쓰기를 공백으로 변환
tools-indent-to-tabs = 들여쓰기를 탭으로 변환
tools-indent-settings = 들여쓰기 설정…
tools-choose-language = 구문 언어 선택…
tools-json-valid = 유효한 JSON입니다
tools-done = 완료되었습니다. 실행 취소로 되돌릴 수 있습니다.
tools-no-change = 변경할 내용 없음
tools-json-error = 잘못된 JSON, { $line }줄 { $column }열: { $reason }
json-reason-unterminated-string = 종료되지 않은 문자열
json-reason-invalid-u-escape = 잘못된 \u 이스케이프
json-reason-invalid-escape = 잘못된 이스케이프
json-reason-control-character-in-string = 문자열에 제어 문자가 있음
json-reason-invalid-number = 잘못된 숫자
json-reason-unexpected-character = 예기치 않은 문자
json-reason-unexpected-content-after-the-value = 값 뒤에 예기치 않은 내용이 있음
json-reason-unexpected-comma = 예기치 않은 쉼표
json-reason-expected-a-string-key = 문자열 키가 필요함
json-reason-expected = ':'이(가) 필요함
json-reason-expected-or-a-closing-bracket = ',' 또는 닫는 괄호가 필요함
json-reason-expected-a-value = 값이 필요함
json-reason-empty-document = 빈 문서
json-reason-unexpected-end-of-input = 입력이 예기치 않게 끝남
json-reason-too-deeply-nested-to-format = 중첩이 너무 깊어 서식을 지정할 수 없음
tools-compare = 비교 대상…
compare-need-two = 비교할 다른 탭을 여십시오.
compare-pick-placeholder = { $name }과(와) 비교할 대상
compare-count = { $count ->
    [0] 차이 없음
   *[other] 변경 사항 { $count }개
    }
compare-to-left = 이 변경 사항을 왼쪽으로 복사
compare-to-right = 이 변경 사항을 오른쪽으로 복사
compare-stale = 비교 중에 문서가 변경되었습니다. 비교를 새로 고쳤으니 다시 시도하십시오.
view-structured = 구조화된 보기 (CSV, JSON, XML, YAML)
csv-delimiter = 구분 기호
csv-delimiter-comma = 쉼표
csv-delimiter-semicolon = 세미콜론
csv-delimiter-tab = 탭
csv-delimiter-pipe = 세로 막대
csv-rows = { $count ->
   *[other] { $count }행
    }
csv-unterminated = { $line }번째 줄에서 시작된 따옴표가 닫히지 않음
csv-truncated = 처음 200,000행 표시 중
csv-edit-cell = 셀 편집
csv-insert-row-below = 아래에 행 삽입
csv-delete-row = 행 삭제
csv-read-only = 읽기 전용 파일: 그리드를 편집할 수 없습니다
json-more = … { $count }개 더
json-edit-value = 값 편집
json-rename-key = 키 이름 바꾸기
json-add-after = 뒤에 추가
json-add-inside = 안에 추가
json-delete-node = 삭제
json-read-only = 읽기 전용 파일: 트리를 편집할 수 없습니다
json-invalid-value = 유효한 JSON 값이 아닙니다
json-duplicate-key = 객체에 같은 이름의 키가 이미 있습니다
xml-edit-value = 값 편집
xml-edit-text = 텍스트 편집
xml-rename = 이름 바꾸기
xml-add-attribute = 속성 추가
xml-add-child = 하위 요소 추가
xml-add-after = 뒤에 추가
xml-delete = 삭제
xml-invalid-name = 유효한 XML 이름이 아닙니다
xml-duplicate-attribute = 요소에 같은 이름의 속성이 이미 있습니다
xml-not-well-formed = 이 변경으로 XML이 유효하지 않게 됩니다
yaml-not-preserved = 이 변경은 YAML의 다른 부분도 바꾸게 됩니다
yaml-key-too-long = 키는 최대 1024자까지 가능합니다
yaml-read-only-flow = 플로 스타일(괄호 안에 작성)은 아직 트리에서 편집할 수 없습니다
yaml-read-only-anchor = 앵커(&)가 있는 값은 트리에서 편집할 수 없습니다
yaml-read-only-tag = 태그(!)가 있는 값은 트리에서 편집할 수 없습니다
yaml-read-only-alias = 별칭(*)은 트리에서 편집할 수 없습니다
yaml-read-only-block-scalar = 텍스트 블록(| 또는 >)은 아직 트리에서 편집할 수 없습니다
yaml-read-only-complex-key = 복합 키는 트리에서 편집할 수 없습니다
yaml-read-only-document = 트리에서는 첫 번째 문서만 편집할 수 있습니다
yaml-read-only-layout = 이 항목은 다른 내용과 줄을 공유하므로 여기서 변경할 수 없습니다
yaml-read-only-only-child = 유일한 항목은 제거할 수 없습니다
dialog-open-link-title = 웹 브라우저에서 이 링크를 여시겠습니까?
button-open = 열기
link-blocked = 안전을 위해 이 종류의 링크는 열지 않습니다.
link-not-found = 링크된 파일을 찾을 수 없음: { $target }
enc-windows-1252 = 서유럽어
enc-iso-8859-15 = 서유럽어
enc-windows-1250 = 중앙 유럽어
enc-iso-8859-2 = 중앙 유럽어
enc-windows-1251 = 키릴 자모
enc-koi8-r = 키릴 자모
enc-windows-1253 = 그리스어
enc-windows-1254 = 터키어
enc-windows-1255 = 히브리어
enc-windows-1256 = 아랍어
enc-windows-1257 = 발트어
enc-windows-874 = 태국어
enc-shift_jis = 일본어
enc-euc-jp = 일본어
enc-gb18030 = 중국어 간체
enc-big5 = 중국어 번체
enc-euc-kr = 한국어
file-reopen-encoding = 인코딩 지정하여 다시 열기…
file-save-encoding = 인코딩 지정하여 저장…
encoding-reopen-title = 인코딩 지정하여 다시 열기
encoding-save-title = 인코딩 지정하여 저장
encoding-not-exact = 이 인코딩으로는 파일을 변경하지 않고 열 수 없습니다: { $reason }
encoding-unencodable = “{ $character }”은(는) { $encoding }(으)로 저장할 수 없습니다. 다른 인코딩을 선택하거나 텍스트를 변경하십시오. 아무것도 기록되지 않았습니다.
encoding-save-first = 다른 인코딩으로 다시 열기 전에 변경 사항을 저장하거나 실행 취소하십시오.
image-remote = 원격 이미지는 불러오지 않습니다.
image-blocked = 이 문서의 폴더에 있는 이미지만 표시됩니다.
image-unsupported = 지원되지 않는 이미지 형식입니다.
image-too-large = 이미지가 너무 커서 표시할 수 없습니다.
image-unreadable = 이미지를 읽을 수 없습니다.
settings-theme-high-contrast = 고대비 어둡게
settings-theme-high-contrast-light = 고대비 밝게
view-fold = 접기
view-unfold = 펼치기
view-unfold-all = 모두 펼치기
settings-shortcuts = 키보드 단축키
settings-keymap-preset = 사전 설정
settings-keymap-default = Text³
settings-keymap-notepadpp = Notepad++
settings-shortcut-change = 변경
settings-shortcut-reset = 재설정
settings-shortcut-press = 단축키를 누르십시오… (Esc로 취소)
settings-shortcut-moved = 단축키를 다음에서 이동함:
edit-find-in-folder = 폴더에서 찾기…
folder-search-placeholder = 폴더에서 찾기
folder-search-ignored = 무시된 파일도 검색
folder-search-ignored-detail = .gitignore에 적힌 항목과 target 같은 빌드 폴더도 검색합니다. 숨김 파일은 계속 건너뜁니다.
folder-search-ignored-count = 검색하지 않은 무시된 항목: { $count }개
folder-search-run = 검색
folder-search-stop = 중지
folder-search-no-folder = 폴더 선택
folder-search-summary = { $files ->
   *[other] 파일 { $files }개에서
    } { $count ->
   *[other] 일치 항목 { $count }개
    }
app-check-updates = 업데이트 확인…
update-checking = 업데이트 확인 중…
update-up-to-date = Text³ { $version }이(가) 최신 버전입니다.
update-no-releases = 아직 게시된 Text³ 릴리스가 없습니다.
update-failed = 업데이트를 확인할 수 없음: { $reason }
update-invalid = 예기치 않은 응답
update-available-title = Text³ { $version } 사용 가능
update-available-body = 다운로드 페이지를 열어 받으세요. Text³ 앱은 스스로 아무것도 다운로드하거나 설치하지 않습니다.
update-open-page = 다운로드 페이지 열기
update-later = 나중에
settings-check-updates = 업데이트 확인
settings-check-updates-detail = 하루에 한 번 github.com에 이 채널의 최신 빌드를 요청합니다. 그 외에는 아무것도 전송하지 않습니다.
first-run-check-updates = 하루에 한 번 업데이트 확인
first-run-check-updates-detail = github.com에 최신 릴리스를 요청합니다. 그 외에는 아무것도 전송하지 않습니다. 나중에 설정 › 일반에서 바꿀 수 있습니다.
first-run-check-updates-nightly-detail = 나이틀리 빌드를 확인합니다. 나이틀리 빌드는 변경될 때마다 만들어지며 릴리스처럼 테스트되지 않습니다. 하루에 한 번 github.com에 요청합니다. 그 외에는 아무것도 전송하지 않습니다. 나중에 설정 › 일반에서 바꿀 수 있습니다.
settings-updates-off = 끔
settings-updates-stable = 안정 릴리스
settings-updates-nightly = 나이틀리 빌드
settings-updates-nightly-detail = 나이틀리 빌드는 변경될 때마다 만들어지며 릴리스처럼 테스트되지 않습니다. 하루에 한 번 github.com에 요청합니다. 그 외에는 아무것도 전송하지 않습니다.
update-status-available = Text³ { $version } 사용 가능
update-status-nightly = 새 나이틀리 빌드가 있습니다({ $date })
update-nightly-title = 새 나이틀리 빌드가 있습니다
update-nightly-body = { $date }에 빌드되었습니다. 다운로드 페이지를 열어 받으세요. Text³ 앱은 스스로 아무것도 다운로드하거나 설치하지 않습니다.
file-local-history = 로컬 기록…
menu-local-history = 로컬 기록
file-clear-history = 로컬 기록 지우기…
history-title = { $name }의 로컬 기록
history-open = 열기
history-restore = 복원
history-empty = 저장된 버전이 아직 없습니다. 저장할 때마다 사본이 보관됩니다.
history-unreadable = 이 버전을 읽을 수 없습니다.
history-just-now = 방금
history-minutes-ago = { $count ->
   *[other] { $count }분 전
    }
history-hours-ago = { $count ->
   *[other] { $count }시간 전
    }
history-days-ago = { $count ->
   *[other] { $count }일 전
    }
history-purge-title = 로컬 기록을 모두 삭제하시겠습니까?
history-purge-body = 모든 파일의 저장된 사본이 이 컴퓨터에서 제거됩니다. 파일 자체는 변경되지 않습니다.
history-purge-confirm = 기록 삭제
history-purged = 로컬 기록을 삭제했습니다.
settings-local-history = 저장된 파일의 로컬 기록 보관
settings-local-history-detail = 파일당 최대 50개 버전을 30일 동안 이 컴퓨터에만 보관합니다.
file-open-log = 로그 뷰어에서 열기…
log-lines = { $count ->
   *[other] { $count }줄
    }
log-indexing = 읽는 중… { $percent }%
log-matches = { $count ->
   *[other] 일치하는 줄 { $count }개
    }
log-filter-hint = 줄 필터
log-bad-pattern = 잘못된 패턴
log-follow = 따라가기
log-opened-large = { $name }은(는) 크기가 커서 로그 뷰어에서 읽기 전용으로 열렸습니다.
tab-pin = 탭 고정
tab-unpin = 탭 고정 해제
edit-add-cursor-above = 위에 커서 추가
edit-add-cursor-below = 아래에 커서 추가
view-word-wrap = 자동 줄 바꿈
view-check-spelling = 맞춤법 검사
menu-go-to = 이동
edit-next-spelling-error = 다음 맞춤법 오류
edit-prev-spelling-error = 이전 맞춤법 오류
spell-no-suggestions = 추천 단어 없음
spell-add = 사전에 추가
spell-ignore = 이 문서에서 무시
spell-no-errors = 맞춤법 오류가 없습니다.
spell-dictionary-add-failed = 단어를 추가할 수 없습니다: { $error }. 저장된 단어는 변경되지 않았습니다. 개인 사전 파일을 확인한 후 다시 시도하세요.
spell-search-paused = 맞춤법 오류를 아직 찾는 중입니다. 계속하려면 { $shortcut }을(를) 다시 누르세요.
spell-search-paused-no-shortcut = 맞춤법 오류를 아직 찾는 중입니다. 계속하려면 { $command }을(를) 다시 선택하세요.
spell-misspelled = 맞춤법 오류: { $word }. 추천: { $suggestions }.
spell-misspelled-no-suggestions = 맞춤법 오류: { $word }. 추천 단어 없음.
spell-needs-dictionary = 맞춤법 검사에는 Hunspell 사전이 필요합니다. 사용하는 언어의 사전을 설치하세요(예: hunspell-ko).
spell-needs-windows-language = 맞춤법 검사에는 맞춤법을 지원하는 Windows 언어가 필요합니다. 설정 › 시간 및 언어 › 언어 및 지역에서 추가하세요.
spell-unavailable = 이 시스템에서는 아직 맞춤법 검사를 사용할 수 없습니다.
settings-spelling-language = 맞춤법 언어
settings-spelling-match = 자동(사용자의 언어)
view-minimap = 미니맵
view-invisible-characters = 보이지 않는 문자
status-invisibles-on = 보이지 않는 문자를 표시합니다.
status-invisibles-off = 보이지 않는 문자를 숨겼습니다.
view-indent-guides = 들여쓰기 안내선
status-indent-guides-on = 들여쓰기 안내선을 표시합니다.
status-indent-guides-off = 들여쓰기 안내선을 숨겼습니다.
view-column-guide = 열 안내선
status-wrap-on = 이제 긴 줄이 창 너비에 맞춰 줄 바꿈됩니다.
status-wrap-off = 이제 긴 줄이 줄 바꿈되지 않습니다.
settings-word-wrap = 긴 줄 자동 줄 바꿈
settings-minimap = 미니맵 표시
settings-invisibles = 보이지 않는 문자 표시
settings-indent-guides = 들여쓰기 안내선 표시
settings-indent-guides-detail = 코드, 설정, 데이터 파일에서 작동합니다.
settings-color-swatches = 색상 견본 표시
settings-column-guide = 열 안내선 표시
settings-guide-column = 안내선 열
settings-suggest-words = 코드 입력 중 단어 제안
settings-suggest-words-detail = 세 글자를 입력하면 열린 탭의 일치하는 단어와 언어 키워드를 보여 줍니다. Markdown과 일반 텍스트에서는 편집 메뉴의 단어 완성을 사용하세요.
settings-close-pairs = 괄호와 따옴표 자동으로 닫기
settings-close-pairs-detail = 코드, 설정, 데이터 파일에서 작동합니다. HTML 및 XML 태그도 닫습니다. 텍스트를 선택하고 괄호나 따옴표를 입력하면 텍스트를 감쌉니다.
settings-mark-word = 선택한 단어의 다른 위치 표시
edit-go-to-line = 줄로 이동…
edit-go-to-heading = 제목으로 이동…
goto-line-hint = 줄 또는 줄:열
goto-line-note = { $count ->
   *[other] 문서에 { $count }개의 줄이 있습니다.
    }
goto-line-invalid = 줄 번호를 입력하세요. 필요하면 뒤에 :열을 붙이세요.
goto-heading-hint = 입력하여 제목 필터링
goto-heading-none = 이 문서에는 제목이 없습니다.
edit-goto-anything = 어디로든 이동…
goto-anything-hint = 파일 이름, 또는 :줄, @기호, #텍스트
goto-anything-line = { $line }번 줄로 이동
goto-anything-open = 열림
goto-anything-scanning = { $folder }의 파일을 나열하는 중…
goto-anything-scanned = { $folder }의 파일: { $count }개
goto-anything-ignored = 표시하지 않은 무시된 항목: { $count }개
goto-anything-limit = { $folder }의 처음 { $max }개 파일만 표시됩니다.
folder-search-no-access = { $folder }에 접근할 수 없습니다. 검색하려면 폴더를 선택하세요.
folder-access-message = { $folder }을(를) 선택하면 Text³가 해당 파일에 접근할 수 있습니다.
goto-anything-no-access = { $folder }에 접근할 수 없습니다. 파일 목록을 보려면 폴더를 선택하세요.
folder-choose = 폴더 선택…
goto-anything-symbols-none = 이 문서에는 기호가 없습니다.
goto-anything-matches-none = 이 문서에 일치하는 항목이 없습니다.
format-xml = XML
format-yaml = YAML
tools-tree-error = 잘못된 { $format }, { $line }줄 { $column }열: { $reason }
edit-select-next-occurrence = 다음 항목 선택
tools-record-macro = 매크로 기록 시작/중지
tools-play-macro = 매크로 재생
macro-recording = 매크로 기록 중
macro-recorded = { $count ->
   *[other] 매크로 기록됨: { $count }단계.
    }
tools-compare-saved = 저장된 버전과 비교
tools-compare-clipboard = 클립보드와 비교
compare-saved-label = { $name } (디스크)
compare-clipboard-label = 클립보드
compare-saved-failed = 저장된 파일을 읽을 수 없습니다: { $reason }
compare-clipboard-empty = 클립보드에 비교할 텍스트가 없습니다.
error-save-disk-full = { $name }을(를) 저장하지 못했습니다: 디스크가 가득 찼습니다. 디스크의 파일은 변경되지 않았으며 텍스트는 그대로 남아 있습니다. 공간을 확보하거나 다른 이름으로 저장을 사용해 다른 위치에 저장하세요.
error-save-permission = { $name }을(를) 저장하지 못했습니다: 해당 위치에 쓸 권한이 없습니다. 디스크의 파일은 변경되지 않았습니다. 다른 이름으로 저장을 사용해 다른 위치에 저장하세요.
error-save-read-only-volume = { $name }을(를) 저장하지 못했습니다: 디스크가 읽기 전용입니다. 디스크의 파일은 변경되지 않았습니다. 다른 이름으로 저장을 사용해 다른 위치에 저장하세요.
auto-save-refused = 자동 저장되지 않음: { $reason }
auto-save-changed = 디스크에서 변경됨
auto-save-read-only = 읽기 전용
auto-save-disk-full = 디스크 공간 부족
auto-save-permission = 쓰기 권한 없음
auto-save-missing = 디스크에 더 이상 없음
auto-save-encoding = { $encoding }에 없는 문자가 있음
replace-preview-title = { $count ->
   *[other] 일치 항목 { $count }개를 바꿀까요?
    }
replace-preview-confirm = { $count ->
   *[other] { $count }개 바꾸기
    }
replace-preview-more = 변경되는 처음 200줄만 표시됩니다.
replace-preview-stale = 문서가 변경되어 아무것도 바꾸지 않았습니다. 모두 바꾸기를 다시 실행하세요.
encoding-detected = { $encoding }(으)로 열었습니다(파일 내용에서 감지됨).
encoding-suggested = 파일 내용으로 추천된 인코딩: { $encoding }. 열기 전에 미리 보기를 확인하세요.
app-about = Text³ 정보
menu-help = 도움말
app-help = Text³ 도움말
app-keyboard-shortcuts = 키보드 단축키
app-report-problem = 문제 신고
about-version = 버전 { $version }
about-license = Mozilla Public License 2.0에 따른 자유 오픈 소스 소프트웨어입니다.
about-ai = 메인테이너의 지휘 아래 AI(Anthropic의 Claude)의 도움으로 개발되었습니다.
about-notices = 타사 구성 요소와 해당 라이선스는 모든 릴리스에 포함된 THIRD_PARTY_NOTICES에 나와 있습니다.
about-source = GitHub의 소스 코드 및 이슈
about-privacy = 개인정보 처리방침
about-sponsor = GitHub에서 Text³ 후원하기
about-support = Text³는 무료이며 오프라인에서 작동하고 광고나 추적이 없습니다. 개발은 후원으로 운영됩니다.
about-support-store = Text³는 무료이며 오프라인에서 작동하고 광고나 추적이 없습니다.
about-star = GitHub에서 Text³에 별표 주기
support-title = Text³ 후원하기
support-sponsor = GitHub에서 후원하기
support-star = GitHub에서 별표 주기
support-thanks = Text³를 사용해 주셔서 감사합니다.
support-done = 완료
support-dont-show = 다시 표시하지 않음
settings-support-note = 업데이트 후 후원 안내 표시
support-link-hint = 브라우저에서 github.com을 엽니다
tools-xml-validate = XML 검사
tools-yaml-validate = YAML 검사
tools-markup-valid = 유효한 { $format }입니다
file-open-recent = 최근 항목 열기…
file-save-all = 모두 저장
file-revert = 저장된 상태로 되돌리기
recent-hint = 입력하여 최근 파일 필터링
recent-none = 아직 최근 파일이 없습니다.
revert-title = { $name }의 변경 사항을 버리시겠습니까?
revert-body = 파일을 디스크에서 다시 불러옵니다. 저장하지 않은 변경 사항은 사라지며 실행 취소할 수 없습니다.
revert-confirm = 버리고 다시 불러오기
revert-done = 디스크에서 { $name }을(를) 다시 불러왔습니다.
status-saved-all = { $count ->
    [0] 저장할 항목이 없습니다.
   *[other] 파일 { $count }개를 저장했습니다.
    }
edit-toggle-comment = 줄 주석 전환
edit-complete-word = 단어 완성
menu-bookmarks = 책갈피
edit-toggle-bookmark = 책갈피 전환
edit-next-bookmark = 다음 책갈피
edit-prev-bookmark = 이전 책갈피
edit-go-to-bookmark = 책갈피로 이동…
edit-clear-bookmarks = 책갈피 지우기
bookmark-added = { $line }번째 줄에 책갈피를 추가했습니다.
bookmark-removed = { $line }번째 줄의 책갈피를 없앴습니다.
bookmark-wrapped-first = 첫 책갈피로 돌아갔습니다.
bookmark-wrapped-last = 마지막 책갈피로 돌아갔습니다.
bookmark-none = 이 문서에는 책갈피가 없습니다.
bookmark-cleared = 책갈피를 지웠습니다.
bookmark-hint = 입력하여 책갈피 필터
bookmark-line = { $line }번째 줄
menu-markdown = Markdown
edit-md-bold = 굵게
edit-md-italic = 기울임꼴
edit-md-code = 인라인 코드
edit-md-link = 링크
edit-md-heading = 제목
edit-md-bullet = 글머리 기호 목록
edit-md-numbered = 번호 매기기 목록
edit-md-task = 작업 목록
edit-md-quote = 인용
md-heading-level = 제목 수준 { $level }.
md-heading-removed = 제목을 없앴습니다.
edit-indent = 줄 들여쓰기
edit-outdent = 줄 내어쓰기
comment-unsupported = 이 파일 형식에는 줄 주석이 없습니다.
completion-list = 제안
completion-count = { $count ->
   *[other] 제안 { $count }개
    }
completion-none = 제안 없음
tab-close-others = 다른 탭 닫기
tab-close-all = 모든 탭 닫기
file-copy-path = 파일 경로 복사
file-reveal-macos = Finder에서 보기
file-reveal-windows = 파일 탐색기에서 보기
file-reveal-other = 파일 관리자에서 보기
status-path-copied = 파일 경로를 복사했습니다.
tabs-kept-unsaved = { $count ->
   *[other] 저장하지 않은 변경 사항이 있는 탭 { $count }개를 열어 두었습니다.
    }
status-indent-tabs = 탭
status-indent-spaces = 공백: { $count }
find-searching = 검색 중…
compare-ignore-whitespace = 공백 무시
tools-compare-file = 파일과 비교…
compare-file-failed = { $name }와(과) 비교할 수 없습니다: { $reason }
cli-help =
    사용법:
      text3 [파일…]                파일 열기
      text3 파일:12:5              파일을 지정한 줄과 열에서 열기
      text3 --wait 파일            파일이 닫힐 때까지 기다리기
      text3 -                      다른 프로그램의 출력 열기
      text3 --diff 왼쪽 오른쪽     두 파일을 나란히 비교
      text3 --version              버전 표시
      text3 --help                 이 도움말 표시
    대시로 시작하는 파일 이름 앞에는 --를 사용하세요.
input-too-large = 입력이 { $size }MB보다 커서 열지 않았습니다.
input-unreadable = 입력을 UTF-8 또는 UTF-16 텍스트로 읽을 수 없습니다.
cli-unknown-option = 알 수 없는 옵션 { $option }.
cli-diff-needs-two = --diff에는 두 파일이 필요합니다: text3 --diff 왼쪽 오른쪽
window-move-tab-left = 탭을 왼쪽으로 이동
window-move-tab-right = 탭을 오른쪽으로 이동
edit-skip-occurrence = 다음 항목으로 건너뛰기
edit-insert-at-cursors = 텍스트 또는 숫자 삽입…
insert-at-cursors-hint = 텍스트, 또는 1, 10+5, 001, 0x0A 같은 숫자
insert-at-cursors-empty = 텍스트를 입력하거나 시작 숫자와 선택적인 +간격 또는 -간격을 입력하세요. 숫자를 텍스트로 넣으려면 아포스트로피로 시작하세요.
insert-at-cursors-numbers = { $count ->
        [one] 커서 1개
       *[other] 커서 { $count }개
    }에 { $values } 삽입
insert-at-cursors-text = { $count ->
        [one] 커서 1개
       *[other] 커서 { $count }개
    }에 “{ $text }” 삽입
insert-at-cursors-below-zero = 커서 { $n }에서 수열이 0 아래로 내려갑니다. 간격을 줄이세요.
insert-at-cursors-too-large = 커서 { $n }에서 수열이 너무 커집니다. 시작값이나 간격을 줄이세요.
insert-at-cursors-nothing = 아무것도 삽입되지 않았습니다.
tools-play-macro-times = 매크로 여러 번 재생…
macro-times-hint = 반복 횟수
macro-times-note = 1~{ $max }
macro-times-invalid = 1~{ $max } 사이의 숫자를 입력하세요.
view-outline = 개요
view-distraction-free = 집중 모드
focus-mode-on = 집중 모드입니다. Esc 키를 눌러 나갑니다.
focus-mode-off = 집중 모드 끔
view-log-follow = 로그 따라가기
view-compare-ignore-whitespace = 비교에서 공백 무시
outline-empty = 이 문서에는 제목이 없습니다.
outline-close = 개요 닫기
folder-replace-placeholder = 바꿀 내용
folder-replace-name = 폴더에서 바꿀 내용
folder-replace-run = 파일에서 바꾸기…
replace-files-title = { $files ->
   *[other] 파일 { $files }개에서
    } { $count ->
   *[other] 일치 항목 { $count }개를
    } 바꿀까요?
replace-files-body = 탭에서 열린 파일은 탭에서 변경되며 실행 취소할 수 있습니다. 이 파일은 직접 저장하세요. 다른 파일은 지금 저장되며, 로컬 기록이 켜져 있으면 이전 내용이 로컬 기록에 보관됩니다. 그동안 디스크에서 변경된 파일은 건너뜁니다.
replace-files-confirm = { $files ->
    [one] 파일 { $files }개에서 바꾸기
   *[other] 파일 { $files }개에서 바꾸기
}
replace-files-no-history = 로컬 기록이 꺼져 있어 지금 저장되는 파일은 복원할 수 없습니다.
replace-files-done = { $files ->
   *[other] 파일 { $files }개에서
    } { $count ->
   *[other] 일치 항목 { $count }개를
    } 바꿨습니다(탭에서 열림: { $open }개, 저장 안 됨).
replace-files-failed = { $failed ->
   *[other] 파일 { $failed }개를 변경하지 못했습니다. 첫 번째 파일:
    } { $first }
image-outside = 이 이미지는 문서의 폴더 밖에 있습니다.
image-allow = 이 폴더의 이미지 표시
cli-help-integration =
    파일 관리자 통합 (현재 사용자만):
      text3 --register            "연결 프로그램"에 Text³ 추가 (Linux, Windows)
      text3 --unregister          다시 제거
      text3 --default-apps[=plain,markdown,code,data,web]
                                  이 파일들의 기본 앱을 Text³ 앱으로 설정
cli-registered = Text³ 앱을 "연결 프로그램"에 추가했습니다. { $place }
cli-unregistered = Text³ 앱을 "연결 프로그램"에서 제거했습니다.
cli-register-failed = 파일 관리자 통합을 변경할 수 없습니다: { $reason }
cli-register-macos = macOS에서는 등록할 필요가 없습니다. Text³.app이 응용 프로그램 폴더에 있으면 Finder가 "연결 프로그램"에 표시합니다.
cli-register-store-windows = Microsoft Store 버전은 등록할 필요가 없습니다. Windows가 [연결 프로그램]에 Text³를 표시하며, 기본 앱은 설정 › 앱 › 기본 앱에서 선택합니다.
cli-default-apps-set = 이제 Text³ 앱이 다음 파일 형식을 엽니다: { $types }
cli-default-apps-unknown = 알 수 없는 파일 형식 그룹: { $group }. 사용 가능한 그룹: plain, markdown, code, data, web.
setup-title = Text³ 설정
default-apps-title = Text³ 앱으로 파일 열기
default-apps-body = 이 파일들을 두 번 클릭할 때 여는 앱을 Text³ 앱으로 할 수 있습니다. 나중에 설정 › 일반에서 바꿀 수 있습니다.
default-apps-body-windows = Windows에서는 기본 앱을 직접 선택합니다. Text³ 앱이 설정 › 기본 앱을 열면 파일 형식마다 Text³ 앱을 선택하세요.
default-apps-unavailable = 이 Text³ 사본은 기본 앱을 바꿀 수 없습니다. 휴대용 사본이거나 macOS에서 Text³.app으로 실행하지 않았습니다.
# Do not translate xdg-mime and xdg-utils (program and package names).
default-apps-unavailable-xdg = Text³에서 기본 앱을 변경할 수 없습니다: xdg-mime 프로그램이 없습니다. xdg-utils 패키지를 설치한 다음 이 창을 다시 여세요.
default-apps-stopped = 백그라운드 작업이 중지되었습니다.
default-apps-plain = 텍스트 및 로그
default-apps-markdown = Markdown
default-apps-code = 소스 코드 및 스크립트
default-apps-data = 데이터 및 구성
default-apps-web = 웹 페이지 및 스타일
default-apps-is-default = 이미 Text³
default-apps-apply = Text³ 앱을 기본으로 설정
default-apps-open-settings = Windows 설정 열기
default-apps-not-now = 나중에
default-apps-close = 닫기
window-close = 닫기
default-apps-done = 이제 Text³ 앱이 선택한 파일 형식을 엽니다.
default-apps-settings-opened = Windows 설정이 열려 있습니다. Text³ 앱이 열어야 할 파일 형식에 Text³ 앱을 선택하세요.
default-apps-failed = 기본 앱을 바꾸지 못했습니다: { $reason }
settings-default-apps = 기본 앱
settings-default-apps-button = 파일 형식 선택…
settings-tab-general = 일반
settings-tab-editor = 편집기
settings-tab-appearance = 모양
settings-shortcut-search = 명령 또는 키 검색
settings-font = 글꼴
settings-font-default = 내장 고정폭 글꼴
settings-font-filter = 글꼴 필터
settings-font-none = 일치하는 글꼴이 없습니다
settings-font-count = 글꼴 { $count }개
settings-font-loading = 설치된 글꼴을 찾는 중…
settings-font-missing = { $font } 글꼴을 찾을 수 없어 내장 글꼴을 사용합니다.
language-auto = 자동 감지
language-choose = 이 탭의 구문 언어 선택
tools-xml-format = XML 서식 지정
tools-save-macro = 매크로 저장…
tools-play-saved-macro = 저장된 매크로 재생…
tools-delete-saved-macro = 저장된 매크로 삭제…
macro-save-hint = 매크로 이름
macro-save-note = 같은 이름의 저장된 매크로는 대체됩니다.
macro-save-empty = 저장할 내용이 없습니다. 먼저 매크로를 기록하세요.
macro-saved = 매크로 저장됨: { $name }
macro-deleted = 매크로 삭제됨: { $name }
macro-name-invalid = 한 줄에 1~{ $max }자의 이름을 입력하세요.
macro-save-too-large = 이 매크로는 너무 길어서 저장할 수 없습니다.
macro-save-full = 매크로는 최대 { $max }개까지 저장할 수 있습니다. 먼저 하나를 삭제하세요.
macro-save-failed = 매크로를 저장할 수 없습니다: { $error }
macro-saved-hint = 입력하여 저장된 매크로 필터링
macro-saved-none = 아직 저장된 매크로가 없습니다.
settings-shortcut-import-npp = Notepad++에서 가져오기…
settings-shortcut-import-npp-hint = Notepad++의 shortcuts.xml을 선택하세요. Windows에서는 %AppData%\Notepad++\shortcuts.xml에 있습니다.
settings-shortcut-import-npp-done = Notepad++에서 가져옴: { $imported }. 건너뜀: { $skipped }. 남은 충돌: { $conflicts }.
settings-shortcut-import-npp-failed = { $name }을(를) 가져올 수 없습니다: { $reason }
settings-shortcut-import-npp-too-large = 파일이 1MiB보다 큽니다.
settings-shortcut-import-npp-invalid = 유효한 Notepad++ shortcuts.xml 파일이 아닙니다.
view-split-right = 오른쪽으로 분할
view-split-down = 아래로 분할
view-close-pane = 창 닫기
view-focus-next-pane = 다음 창으로 포커스
view-focus-prev-pane = 이전 창으로 포커스
view-focus-next-region = 다음 영역으로 포커스
view-focus-prev-region = 이전 영역으로 포커스
status-pane-limit = 창 개수 한도에 도달했습니다(최대 { $max }개).
a11y-csv-grid = CSV 표
a11y-log-lines = 로그 줄
a11y-grid-cell = { $row }행, { $column }열: { $name }
a11y-grid-cell-plain = { $row }행, { $column }열
a11y-grid-column-header = { $column }열 머리글
a11y-grid-row-header = { $row }행
a11y-edit-field = 편집 중: { $item }
a11y-json-tree = JSON 트리
a11y-xml-tree = XML 트리
a11y-yaml-tree = YAML 트리
a11y-tree-item = 수준 { $level }
a11y-tree-item-expanded = 수준 { $level }, 펼침
a11y-tree-item-collapsed = 수준 { $level }, 접힘
a11y-tree-object = 객체, 항목 수: { $count }
a11y-tree-list = 목록, 요소 수: { $count }
a11y-tree-element = 요소 { $name }
a11y-tree-attribute = 속성 { $name }
a11y-tree-text = 텍스트
a11y-pane = 창 { $pane }/{ $count }: { $name }
a11y-pane-active = 창 { $pane }/{ $count }: { $name }, 활성
a11y-pane-editor = 텍스트 편집기, 창 { $pane }/{ $count }: { $name }
a11y-mermaid-flowchart = 순서도. 노드: { $nodes }, 연결: { $links }.
a11y-mermaid-sequence = 시퀀스 다이어그램. 참여자: { $participants }, 메시지: { $messages }.
a11y-mermaid-state = 상태 다이어그램. 상태: { $states }, 전이: { $transitions }.
a11y-mermaid-class = 클래스 다이어그램. 클래스: { $classes }, 관계: { $relations }.
a11y-mermaid-er = ER 다이어그램. 엔터티: { $entities }, 관계: { $relations }.
a11y-mermaid-gantt = 간트 차트, { $title }. 섹션: { $sections }, 작업: { $tasks }, { $start }부터 { $end }까지.
a11y-mermaid-gantt-untitled = 간트 차트. 섹션: { $sections }, 작업: { $tasks }, { $start }부터 { $end }까지.
preview-mermaid-gantt-excludes = 제외일은 무시되며 기간은 달력 일수로 셉니다.
a11y-mermaid-pie = 원형 차트, { $title }. { $list }.
a11y-mermaid-pie-untitled = 원형 차트. { $list }.
a11y-mermaid-journey = 사용자 여정, { $title }. 섹션: { $sections }, 작업: { $tasks }.
a11y-mermaid-journey-untitled = 사용자 여정. 섹션: { $sections }, 작업: { $tasks }.
preview-mermaid-journey-score = { $score }/5
a11y-mermaid-timeline = 타임라인, { $title }. 기간: { $periods }, 이벤트: { $events }.
a11y-mermaid-timeline-untitled = 타임라인. 기간: { $periods }, 이벤트: { $events }.
a11y-mermaid-mindmap = 마인드맵, { $root }. 아이디어: { $ideas }.
a11y-mermaid-quadrant = 사분면 차트, { $title }. 점: { $list }.
a11y-mermaid-quadrant-untitled = 사분면 차트. 점: { $list }.
preview-mermaid-pie-ignored = 0 또는 음수 값인 조각은 표시되지 않습니다.
a11y-task-empty = 빈 작업
a11y-shortcut-change = { $command } 단축키 변경
a11y-shortcut-change-current = { $command } 단축키 변경, 현재 { $keys }
a11y-shortcut-reset = { $command } 단축키 초기화
status-line-ending-choose = 이 파일의 줄 끝 변경
status-encoding-choose = 다른 인코딩으로 다시 열기 또는 저장
status-indent-choose = 이 파일의 들여쓰기 변경
status-position-choose = 줄로 이동
a11y-settings-sections = 설정 섹션
a11y-tab-strip = 열린 파일
a11y-tab-unsaved = { $name }, 저장되지 않은 변경 사항
a11y-tab-log = { $name }, 로그 뷰어, 읽기 전용
a11y-tab-compare = { $left }와(과) { $right } 비교
migration-copied = 이전 버전의 설정과 데이터를 Text³ 앱으로 복사했습니다. 이전 폴더는 변경되지 않았습니다.

# Character and word count (status bar)
# How one thousand is written with digit grouping: the characters between
# 1 and 000 separate groups of three digits.
number-thousand = 1{ "," }000
count-status = 문자: { $chars } · 단어: { $words }
count-status-selection = 문자: { $chars } / { $total-chars } · 단어: { $words } / { $total-words }
count-choose = 문자, 단어, 줄, 바이트 수
count-a11y-pending = 문자와 단어: 아직 세지 않았습니다. 열면 셉니다.
count-heading-selection = 선택 영역
count-heading-document = 문서
count-characters = 문자
count-characters-no-spaces = 문자 (공백 제외)
count-words = 단어
count-lines = 줄
count-bytes = 바이트 ({ $encoding })
count-unencodable = 일부 문자는 { $encoding }(으)로 저장할 수 없습니다.
count-counting = 세는 중…
settings-show-counts = 상태 표시줄에 문자 및 단어 수 표시
view-folder-sidebar = 폴더 사이드바
file-open-folder = 폴더 열기…
view-reveal-in-sidebar = 사이드바에서 활성 파일 표시
sidebar-refresh = 새로 고침
sidebar-close = 폴더 사이드바 닫기
sidebar-name = 폴더 사이드바: { $folder }
sidebar-name-empty = 폴더 사이드바
sidebar-empty-title = 열린 폴더 없음
sidebar-empty-body = 폴더를 열면 여기에 파일이 표시됩니다.
sidebar-loading = 불러오는 중…
sidebar-more = { $count ->
    [one] … 외 1개
   *[other] … 외 { $count }개
    }
sidebar-failed = 이 폴더를 읽을 수 없습니다: { $reason }
sidebar-open = 열기
sidebar-open-other-pane = 다른 창에서 열기
sidebar-new-file = 새 파일
sidebar-new-folder = 새 폴더
sidebar-rename = 이름 바꾸기
sidebar-trash = 휴지통으로 이동
sidebar-name-field = 이름
sidebar-trashed = { $name }: { $bin }(으)로 이동했습니다
sidebar-bin-macos = 휴지통
sidebar-bin-windows = 휴지통
sidebar-bin-other = 휴지통
sidebar-trash-title = { $name }을(를) { $bin }(으)로 이동할까요?
sidebar-trash-body = 들어 있는 항목: { $count }개. { $bin }에서 복원할 수 있습니다.
sidebar-err-exists = { $name }이(가) 이미 여기에 있습니다.
sidebar-err-invalid = 이름은 비워 둘 수 없으며 \ : * ? { "\"" } < > | 문자를 포함할 수 없습니다.
sidebar-err-outside = 열려 있는 폴더 바깥입니다.
sidebar-err-rename = { $name }의 이름을 바꿀 수 없습니다: { $reason }. 변경된 내용이 없습니다.
sidebar-err-create = { $name }을(를) 만들 수 없습니다: { $reason }. 변경된 내용이 없습니다.
sidebar-err-trash = { $name }을(를) { $bin }(으)로 이동할 수 없습니다: { $reason }. 삭제되지 않았습니다.
sidebar-renamed = 이름 바꿈: { $name }
sidebar-created = 만듦: { $name }
file-rename = 파일 이름 바꾸기
goto-anything-no-folder = 파일을 저장하거나 폴더를 열면 파일 목록이 표시됩니다.

language-open-folder = 언어 정의 폴더 열기
language-folder-failed = 언어 정의 폴더를 열 수 없습니다: { $reason }
language-loaded = 언어 “{ $name }”을(를) 불러왔습니다.
language-error-line = { $file }, { $line }행: { $reason }
language-error-format = 키 = 값 형식이 필요합니다
language-error-key = 알 수 없는 키 “{ $key }”
language-error-value = “{ $key }”에 허용되지 않는 값이 있습니다
language-error-limit = “{ $key }” 항목이 { $max }개를 넘습니다
language-error-name = { $file }: 이름이 없거나 다른 언어가 이미 사용 중입니다
language-error-size = { $file }의 크기가 { $max }KB를 넘습니다
language-error-read = { $file }을(를) 읽을 수 없습니다: { $reason }
language-error-encoding = { $file }은(는) UTF-8 텍스트가 아닙니다
language-error-too-many = { $file }을(를) 읽지 않았습니다: 처음 { $max }개의 언어 파일만 읽습니다
language-error-skipped = { $error }. 이 파일은 불러오지 않았습니다. 다른 언어는 계속 작동합니다. 수정한 뒤 다시 저장하세요.

language-pick-hint = 입력하여 구문 언어 필터링
theme-error-line = { $file }, { $line }행: { $reason }
theme-error-format = 키 = 값 형식이 필요합니다
theme-error-key = 알 수 없는 키 “{ $key }”
theme-error-color = “{ $key }”은(는) #RRGGBB 색이 아닙니다
theme-error-style = “{ $key }”에는 색 뒤에 bold, italic, underline만 쓸 수 있습니다
theme-error-name = { $file }: 이름이 없습니다
theme-error-size = { $file }의 크기가 { $max }KB를 넘습니다
theme-error-encoding = { $file }은(는) UTF-8 텍스트가 아닙니다
theme-error-read = { $file }을(를) 읽을 수 없습니다: { $reason }
theme-error-too-many = { $file }을(를) 읽지 않았습니다: 처음 { $max }개의 테마 파일만 읽습니다
theme-error-kept = { $error }. 테마는 현재 모양을 유지합니다. 파일을 수정한 뒤 다시 저장하세요.
theme-file-missing = 테마 파일이 없거나 비어 있습니다. 테마는 현재 모양을 유지합니다. 파일을 복원한 뒤 저장하세요.
theme-contrast-low = 낮은 대비: “{ $background }” 위의 “{ $key }” 대비가 { $ratio }:1입니다. { $needed }:1 이상을 권장합니다.

file-print = 프린트…
file-export-pdf = PDF로 내보내기…
print-line-numbers = 줄 번호
print-syntax-colors = 구문 색상
print-header-footer = 머리글 및 바닥글
print-range = 인쇄할 텍스트
print-range-all = 모든 텍스트
print-range-selection = 선택 영역
print-markdown-label = Markdown:
print-markdown = Markdown
print-markdown-source = 소스
print-markdown-preview = 미리보기
print-page-of = { $page }/{ $pages } 페이지
print-preparing = { $name } 프린트 준비 중
print-failed = { $name }을(를) 프린트하지 못했습니다. 텍스트는 변경되지 않았습니다.
print-quit-waiting = { $name }이(가) 프린터로 전송되면 Text³이 종료됩니다. 지금 종료하려면 다시 종료하세요.
print-quit-waiting-export = { $pdf }이(가) 저장되면 Text³이 종료됩니다. 저장하지 않고 지금 종료하려면 다시 종료하세요.
pdf-export-title = PDF로 내보내기
pdf-export-button = 내보내기
pdf-export-selection = 선택 영역만
pdf-exporting = { $pdf } 내보내는 중. 중지하려면 Esc를 누르세요.
pdf-exported = { $pdf }을(를) 내보냈습니다
pdf-export-failed = { $pdf }이(가) 저장되지 않았습니다: { $reason }. 텍스트는 변경되지 않았습니다. 다른 위치를 선택하고 다시 시도하세요.
pdf-export-tab-closed = { $pdf }을(를) 내보내지 않았습니다: 탭이 닫혔습니다.
pdf-reason-denied = 해당 폴더에 저장할 수 없습니다
pdf-reason-full = 디스크가 가득 찼습니다
pdf-reason-no-printer = “Microsoft Print to PDF” 프린터가 Windows 기능에서 꺼져 있거나 설치되어 있지 않습니다
pdf-reason-printer = “Microsoft Print to PDF” 프린터가 작업에 문제가 있다고 알렸습니다
pdf-reason-other = 시스템이 PDF를 쓸 수 없습니다
pdf-reason-open = 그 파일은 Text³에서 열려 있습니다
pdf-export-in-use = { $pdf }을(를) 다른 앱이 사용 중이어서 바꾸지 않았습니다. 새 PDF는 { $kept }입니다.
pdf-export-appeared = 내보내는 동안 { $pdf } 파일이 나타나서 바꾸지 않았습니다. 새 PDF는 { $kept }입니다.
goto-anything-moved = 이 단축키는 이제 프린트합니다. 어디로든 이동은 { $shortcut }입니다.
macos-local-network-usage = 프린트 대화상자가 로컬 네트워크의 프린터를 찾을 수 있게 합니다. Text³는 다른 용도로 사용하지 않습니다.

# Toolbar (#548)
view-toolbar = 도구 모음
menu-show = 표시
settings-tab-toolbar = 도구 모음
settings-toolbar-show = 도구 모음 표시
settings-toolbar-items = 도구 모음 항목
settings-toolbar-move-up = 위로 이동
settings-toolbar-move-down = 아래로 이동
settings-toolbar-remove = 제거
settings-toolbar-add-command = 명령 추가…
settings-toolbar-add-separator = 구분선 추가
settings-toolbar-reset = 기본값으로 재설정
settings-toolbar-hint = 명령은 선택한 항목 뒤에 추가됩니다. 항목을 끌어서 순서를 바꿀 수 있습니다.
settings-toolbar-separator = 구분선
settings-toolbar-empty = 도구 모음에 항목이 없습니다. 명령을 추가하거나 기본값으로 재설정하세요.
settings-toolbar-moved = { $command }, { $count }개 중 { $position }번째
toolbar-customize = 도구 모음 사용자 지정…
toolbar-hide = 도구 모음 숨기기
toolbar-remove-item = 도구 모음에서 제거
toolbar-more = 기타 도구 모음 명령
a11y-toolbar = 도구 모음
palette-add-to-toolbar = 도구 모음에 추가할 명령 선택
palette-on-toolbar = 도구 모음에 있음

# Toolbar appearance (#780)
toolbar-display = 표시
toolbar-icons-only = 아이콘만
toolbar-icons-text = 아이콘과 텍스트
toolbar-text-only = 텍스트만
toolbar-icon-size = 아이콘 크기
toolbar-icon-small = 작게
toolbar-icon-large = 크게
toolbar-change-icon = 아이콘 변경…
toolbar-reset-icon = 아이콘 초기화

# Change marks against the committed version (#466)
tools-compare-committed = 커밋된 버전과 비교
compare-committed-label = 커밋된 버전
edit-next-change = 다음 변경
edit-prev-change = 이전 변경
edit-stage-change = 변경 사항 스테이지
edit-discard-change = 변경 사항 취소
change-staged = 변경 { $index }/{ $total }을(를) 스테이지했습니다.
change-staged-unsaved = 편집기의 텍스트에서 변경 { $index }/{ $total }을(를) 스테이지했습니다(아직 저장되지 않음).
change-discarded = 변경 { $index }/{ $total }을(를) 취소했습니다.
change-already-staged = 변경 { $index }은(는) 이미 스테이지되어 있습니다.
change-none-here = 캐럿 위치에 변경 사항이 없습니다.
change-err-no-git = Git을 찾을 수 없습니다. 아무것도 변경되지 않았습니다.
change-err-locked = Git이 다른 작업 중입니다(index.lock). 잠시 후 다시 시도하세요.
change-err-conflict = 이 파일에는 병합 충돌이 있습니다. 먼저 해결하세요.
change-err-failed = 변경 사항을 스테이지할 수 없습니다: { $reason }. 텍스트는 그대로입니다.
change-err-encoding = UTF-8 파일만 스테이지할 수 있습니다. 아무것도 변경되지 않았습니다.
settings-change-marks = 변경된 줄을 여백에 표시
change-added = 변경 { $index }/{ $total }, { $count ->
    [1] { $first }행
   *[other] { $first }~{ $last }행
    }, 추가됨
change-changed = 변경 { $index }/{ $total }, { $count ->
    [1] { $first }행
   *[other] { $first }~{ $last }행
    }, 변경됨
change-deleted = 변경 { $index }/{ $total }, { $line }행 앞에서 삭제됨
change-deleted-end = 변경 { $index }/{ $total }, 끝에서 삭제됨
change-none = 마지막 커밋 이후 변경 사항이 없습니다.
change-not-committed = 이 파일에는 커밋된 버전이 없습니다.
change-too-large = 파일이 너무 커서 변경 표시를 할 수 없습니다.
compare-committed-unavailable = 커밋된 버전 읽기를 시작할 수 없습니다.
change-tip-added = 추가된 줄
change-tip-changed = 변경된 줄
change-tip-deleted = 위에서 삭제된 줄
settings-keymode = 키 모드
settings-keymode-standard = 표준
settings-keymode-vim = Vim
view-vim-mode = Vim 키
vim-mode-normal = 노멀
vim-mode-insert = 삽입
vim-mode-visual = 비주얼
vim-mode-visual-line = 비주얼 줄
vim-announce-normal = 노멀 모드
vim-announce-insert = 삽입 모드
vim-announce-visual = 비주얼 모드
vim-announce-visual-line = 비주얼 줄 모드
vim-too-large = 그 횟수는 텍스트를 너무 많이 만듭니다. 아무것도 변경되지 않았습니다.
vim-label-search = 검색
vim-label-search-back = 역방향 검색
vim-label-command = 명령줄
vim-not-found = 패턴을 찾을 수 없습니다: { $pattern }
vim-no-search = 이전 검색이 없습니다
vim-not-a-command = Text³ 명령이 아닙니다: { $text }

# Extension packages, data only (#942). A package is a folder in the
# extensions folder; “package” and “extension” mean that, not a software
# update or a spelling dictionary.
extensions-open-folder = 확장 폴더 열기
extensions-folder-failed = 확장 폴더를 열 수 없습니다: { $reason }
menu-extensions = 확장
extensions-install-folder = 폴더에서 확장 설치…
extensions-install-file = 파일에서 확장 설치…
extensions-file-filter = 확장 압축 파일
extensions-manage = 확장 관리…
extensions-use = 확장 사용
extensions-none = 설치된 확장이 없습니다.
extension-not-loaded = 불러오지 않음: { $reason }
extension-remove = 제거…
extension-remove-name = “{ $name }” 제거…
extension-install-title = “{ $name }”을(를) 설치할까요?
extension-replace-title = “{ $name }”을(를) 바꿀까요?
extension-install-version = 버전 { $version }
extension-install-author = 작성자: { $author }
extension-install-description = 설명: { $description }
extension-install-contents = 언어: { $languages }, 테마: { $themes }, 레시피: { $recipes }
extension-install-data-only = 데이터만 들어 있습니다. 코드는 실행되지 않습니다.
extension-install-hash = SHA-256
extension-replace-installed = 설치됨: 버전 { $version }
extension-replace-new = 새 항목: 버전 { $version }
extension-replace-note = 설치된 파일은 제거됩니다.
extension-replace-unreadable = 설치된 버전을 읽을 수 없습니다.
extension-install-confirm = 설치
extension-replace-confirm = 바꾸기
extension-installed = 확장을 설치했습니다: { $name }
extension-preparing = 확장을 확인하는 중…
extension-same = 이 확장은 이미 설치되어 있습니다.
extension-install-failed = 설치하지 않았습니다: { $reason }. 변경된 것은 없습니다.
extension-error-archive = 압축 파일이 손상되었거나 읽을 수 없습니다
extension-error-entry = “{ $file }”의 경로는 허용되지 않습니다
extension-error-duplicate = “{ $file }”이(가) 두 번 나옵니다
extension-error-archive-size = 압축을 풀면 데이터가 너무 많습니다
extension-error-write = 파일을 쓸 수 없습니다
extension-error-changed = 대화 상자가 표시된 후 설치된 확장이 변경되었습니다
extension-error-read = 파일을 읽을 수 없습니다
extension-what-mb = MB
extension-error-package = { $package }: { $reason }
extension-error-manifest = package.toml이 없거나 올바르지 않습니다
extension-error-id = 폴더 이름에는 a-z, 0-9, “-”만 쓸 수 있으며 최대 32자입니다
extension-error-file-id = 파일 이름에는 a-z, 0-9, “-”만 쓸 수 있으며 최대 32자입니다
extension-error-limit = { $max }개를 넘는 { $what }
extension-what-packages = 패키지
extension-what-files = 파일
extension-error-link = “{ $file }”은(는) 링크입니다. 링크는 따라가지 않습니다
extension-error-recipe = { $file }은(는) { $max }KB 이하의 UTF-8 텍스트가 아닙니다
extension-error-clash = “{ $name }”은(는) 이미 사용 중입니다. 이 항목은 불러오지 않았습니다
extension-error-claimed = “{ $name }”은(는) 기본 제공 언어가 이미 처리하는 파일 형식을 사용합니다. 이 항목은 불러오지 않았습니다
extension-error-more = 외 { $count }개의 문제
extension-what-recipe-mb = MB의 레시피 파일

settings-icons = 아이콘
settings-icons-default = Text³(기본값)
icon-pack-error-size = 아이콘 팩 “{ $name }”이(가) { $max }KB보다 큽니다. 내장 아이콘을 사용합니다
icon-pack-error-encoding = 아이콘 팩 “{ $name }”이(가) UTF-8 텍스트가 아닙니다. 내장 아이콘을 사용합니다
icon-pack-error-read = 아이콘 팩 “{ $name }”을(를) 읽을 수 없습니다: { $reason }
icon-pack-skipped = 아이콘 팩 “{ $name }”: { $count }개는 사용되지 않고 내장 아이콘이 그려집니다. 첫 문제는 { $line }번째 줄: { $reason }
icon-pack-why-syntax = 이해할 수 없음
icon-pack-why-range = 숫자가 -2에서 18 범위를 벗어났습니다(원 반지름은 0.1에서 10)
icon-pack-why-size = 선분 또는 점이 너무 많음
icon-pack-why-duplicate = 아이콘이 두 번 정의됨
icon-pack-why-many = 처음 200개 아이콘만 읽습니다

# Recipes (#956)
menu-recipes = 레시피
tools-run-recipe = 레시피 실행…
tools-open-recipes-folder = 레시피 폴더 열기
recipe-palette-entry = 레시피: { $name }
recipe-pick-hint = 실행할 레시피를 선택하세요
recipe-pick-none = 레시피가 아직 없습니다. .t3recipe.json 파일을 레시피 폴더에 넣으세요(도구 › 레시피 › 레시피 폴더 열기).
recipe-error-step-failed = { $n }단계({ $action })를 실행할 수 없습니다: { $reason }. 텍스트는 변경되지 않았습니다.
recipe-error-unknown-step = 이 레시피는 Text³에 없는 동작({ $id })을 사용합니다. 실행되지 않았습니다.
recipe-error-invalid = 이 레시피 파일은 올바르지 않습니다. 텍스트는 변경되지 않았습니다.
recipe-cancelled = 레시피가 취소되었습니다. 텍스트는 변경되지 않았습니다.
recipe-done = 레시피가 완료되었습니다. 단계 수: { $count }. 실행 취소하면 되돌립니다.
recipe-stale = 레시피가 실행되는 동안 텍스트가 바뀌었습니다. 텍스트는 변경되지 않았습니다.
recipe-reason-too-large = 결과가 64MB보다 큽니다
recipe-running = { $name } 실행 중…
recipe-preview-title = 미리 보기: { $name }
recipe-preview-confirm = 레시피 적용
recipe-folder-failed = 레시피 폴더를 열 수 없습니다: { $reason }
recipe-loading = 레시피 찾는 중…
recipe-error-crashed = 레시피가 예기치 않게 중단되었습니다. 텍스트는 변경되지 않았습니다.
recipe-example-tidy-lines = 줄 정리
recipe-example-unique-sorted = 중복 없이 정렬한 줄
recipe-example-base64-json = Base64를 읽기 쉬운 JSON으로 디코딩
recipe-example-json-url = URL용으로 JSON 축소
recipe-example-spaces-lf = 공백과 LF
recipe-example-label = { $name }(예제)
tools-copy-example-recipe = 예제 레시피 복사…
recipe-copy-hint = 복사할 예제를 선택하세요
recipe-copied = 내 레시피에 복사했습니다: { $name }
recipe-copy-failed = 예제를 복사할 수 없습니다: { $reason }
tools-save-recipe = 최근 작업을 레시피로 저장…
recipe-save-hint = 레시피 이름
recipe-save-note = 단계: { $steps }. 이름이 같은 내 레시피는 바뀝니다.
recipe-save-empty = 저장할 내용이 없습니다. 먼저 줄 정렬 같은 도구 작업을 사용하세요.
recipe-save-too-long = 작업은 최대 { $max }개까지 저장할 수 있습니다. 아무것도 저장하지 않았습니다.
recipe-save-full = 레시피는 최대 { $max }개까지 저장할 수 있습니다. 먼저 하나를 삭제하세요.
recipe-saved = 레시피 저장됨: { $name }
recipe-save-failed = 레시피를 저장할 수 없습니다: { $reason }
tools-new-recipe = 새 레시피…
tools-edit-recipe = 레시피 편집…
recipe-editor-title = 레시피 편집기
recipe-edit-hint = 편집할 레시피를 선택하세요
recipe-steps = 단계
recipe-add-step = 단계 추가…
recipe-no-steps = 아직 단계가 없습니다. 단계를 추가하세요.
recipe-step-remove-empty = 빈 줄 제거
recipe-step-reverse = 줄 순서 뒤집기
recipe-name-taken = 이 이름의 레시피가 이미 있습니다.
settings-editor-example-recipes = 예제 레시피 표시
