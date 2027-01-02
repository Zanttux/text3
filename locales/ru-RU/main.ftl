# Machine translation by Claude (AI); review by a native speaker required before release.
app-name = Text³
menu-file = Файл
file-open = Открыть…
file-save = Сохранить
status-tabs = { $count ->
    [one] { $count } вкладка
    [few] { $count } вкладки
    [many] { $count } вкладок
   *[other] { $count } вкладки
    }
error-open = Не удалось открыть { $name }.
menu-edit = Правка
file-new = Новая вкладка
file-save-as = Сохранить как…
edit-undo = Отменить
edit-redo = Повторить
edit-select-all = Выделить всё
untitled = Без имени
window-title = { $dirty ->
    [yes] ● { $name } — Text³
   *[no] { $name } — Text³
    }
status-position = Стр { $line }, стлб { $column }
status-selections = { $count ->
    [one] { $count } выделение
    [few] { $count } выделения
    [many] { $count } выделений
   *[other] { $count } выделения
    }
status-saved = Сохранено: { $name }
encoding-utf8 = UTF-8
encoding-utf8-bom = UTF-8 с BOM
encoding-utf16le = UTF-16 LE
encoding-utf16be = UTF-16 BE
line-ending-lf = LF
line-ending-crlf = CRLF
line-ending-cr = CR
line-ending-mixed = Смешанные концы строк
editor-accessible-name = Текстовый редактор
button-save = Сохранить
button-dont-save = Не сохранять
button-cancel = Отмена
button-apply = Применить
button-ok = OK
button-overwrite = Перезаписать
button-save-as = Сохранить как…
dialog-unsaved-title = Сохранить изменения в { $name }?
dialog-unsaved-body = Если не сохранить изменения, они будут потеряны.
dialog-conflict-title = Файл { $name } изменён на диске
dialog-conflict-body = Другая программа изменила этот файл после того, как вы его открыли. Перезапись заменит эти изменения.
dialog-readonly-title = Файл { $name } доступен только для чтения
dialog-readonly-body = Сохраните копию под другим именем.
error-open-encoding = { $name } не является текстом в UTF-8 или UTF-16. Файл не открыт, поэтому его содержимое не изменено. Чтобы выбрать кодировку, используйте Файл > Открыть заново в кодировке.
error-save = Не удалось сохранить { $name }: { $reason }
menu-window = Окно
edit-cut = Вырезать
edit-copy = Копировать
edit-paste = Вставить
app-quit = Завершить Text³
app-hide = Скрыть Text³
app-hide-others = Скрыть остальные
app-show-all = Показать все
window-minimize = Свернуть
window-zoom = Изменить масштаб
status-recovered = Восстановлены несохранённые изменения из прошлого сеанса
status-recovery-failed = Не удалось сохранить резервную копию: { $reason }
status-hot-exit-failed = Не удалось сохранить несохранённые изменения до следующего запуска ({ $reason }); вместо этого будет задан вопрос.
status-hot-exit-too-large = { $name } слишком велик, чтобы сохранить его до следующего запуска; вместо этого будет задан вопрос.
end-session-saving = Сохранение несохранённых изменений до следующего запуска
quit-waiting-unsaved = Text³ закроется, когда несохранённые изменения будут сохранены до следующего запуска.
quit-waiting-history = Text³ закроется, когда { $name } окажется в локальной истории. Выйдите ещё раз, чтобы закрыть сейчас.
quit-waiting-history-clear = Text³ закроется, когда локальная история будет очищена. Выйдите ещё раз, чтобы закрыть сейчас.
status-restored-changed = { $name } изменился на диске после того, как ваши несохранённые изменения были запомнены. Ваш текст во вкладке; файл не тронут.
status-restored-missing = { $name } больше нет на диске. Несохранённый текст остаётся во вкладке; при сохранении файл будет создан заново.
edit-duplicate-line = Дублировать строку
edit-delete-line = Удалить строку
edit-join-lines = Объединить строки
edit-move-line-up = Переместить строку вверх
edit-move-line-down = Переместить строку вниз
file-close-tab = Закрыть вкладку
file-reopen-tab = Открыть закрытую вкладку
window-next-tab = Следующая вкладка
window-prev-tab = Предыдущая вкладка
tab-close = Закрыть вкладку
tab-missing-on-disk = Не найден на диске
tab-read-only = Только чтение
# Tooltip and accessible name of the arrow buttons at the left of the tab row.
# They scroll the row; they do not switch to another tab.
tabs-scroll-left = Прокрутить вкладки влево
tabs-scroll-right = Прокрутить вкладки вправо
edit-find = Найти…
edit-find-next = Найти далее
edit-find-prev = Найти ранее
edit-replace = Заменить…
find-placeholder = Найти
replace-placeholder = Заменить на
find-match-case = С учётом регистра
find-whole-word = Слово целиком
find-regex = Регулярное выражение
find-no-results = Нет результатов
find-count = { $total ->
    [one] { $total } совпадение
    [few] { $total } совпадения
    [many] { $total } совпадений
   *[other] { $total } совпадения
    }
find-count-current = { $current } из { $total }
find-prev = Предыдущее совпадение
find-next = Следующее совпадение
find-close = Закрыть поиск
folder-close = Закрыть поиск в папке
replace-one = Заменить
replace-all = Заменить все
status-replaced = { $count ->
    [one] Заменено { $count } совпадение
    [few] Заменено { $count } совпадения
    [many] Заменено { $count } совпадений
   *[other] Заменено { $count } совпадения
    }
language-plain = Обычный текст
menu-view = Вид
app-settings = Настройки…
menu-zoom = Масштаб
view-zoom-in = Увеличить
view-zoom-out = Уменьшить
view-zoom-reset = Фактический размер
settings-title = Настройки
settings-font-size = Размер шрифта
settings-font-size-value = { $size } пт
settings-tab-width = Ширина табуляции
settings-insert-spaces = Вставлять пробелы при нажатии Tab
settings-theme = Тема
settings-theme-system = Как в системе
settings-theme-system-detail = Следует системным настройкам светлой, тёмной темы и высокой контрастности.
settings-theme-open-folder = Открыть папку тем
settings-theme-import = Импорт темы…
settings-theme-import-hint = Выберите .tmTheme из TextMate или цветовую тему VS Code (.json). Она один раз преобразуется в файл .theme в папке тем.
settings-theme-import-done = Импортировано как { $file }. Цветов: { $colours }. Неиспользованных настроек: { $dropped }.
settings-theme-import-failed = Не удалось импортировать { $name }: { $reason }
settings-theme-import-too-large = Файл больше 1 МиБ.
settings-theme-import-invalid = Файл не является ни .tmTheme из TextMate, ни цветовой темой VS Code.
settings-theme-import-no-colours = В теме нет цветов, которые может использовать Text³.
settings-theme-import-no-folder = Папки настроек нет.
# Settings › Appearance check box. The arrows scroll the row of open-file tabs sideways.
settings-tab-scroll-arrows = Показывать стрелки для прокрутки вкладок
settings-tab-scroll-arrows-detail = Стрелки появляются слева от вкладок, когда не все вкладки помещаются.
settings-theme-folder-failed = Не удалось открыть папку тем: { $reason }
settings-theme-light = Светлое
settings-theme-dark = Тёмное
settings-restore-session = Открывать файлы из прошлого сеанса
settings-hot-exit = Запоминать несохранённые изменения при выходе
settings-hot-exit-detail = Выход без вопросов о каждой несохранённой вкладке. Несохранённые и безымянные вкладки вернутся со своим текстом при следующем запуске, даже если открытие файлов из прошлого сеанса выключено. При закрытии отдельной вкладки вопрос по-прежнему задаётся.
settings-auto-save = Сохранять файлы автоматически
settings-auto-save-detail = Сохраняет файл, у которого уже есть имя, когда вы покидаете его вкладку или окно, а также после короткой паузы при вводе. Файл, изменённый на диске, никогда не заменяется.
settings-language = Язык
settings-language-system = Как в системе
settings-language-note = Смена языка вступит в силу после перезапуска Text³.
settings-save-failed = Не удалось сохранить настройки: { $reason }
tools-export-settings = Экспортировать настройки…
tools-import-settings = Импортировать настройки…
settings-file-filter = Настройки Text³
settings-exported = Настройки экспортированы.
settings-exported-macros = Настройки экспортированы. Макросы содержат текст, введённый при их записи.
settings-export-failed = Настройки не экспортированы: { $reason }
settings-import-failed = Настройки не импортированы: { $reason }
settings-import-other = файл повреждён или не является экспортированным файлом настроек
settings-import-newer = файл экспортирован более новой версией Text³
settings-import-macros-full = макросов стало бы слишком много
settings-import-same = Эти настройки уже используются.
settings-import-title = Импортировать настройки?
settings-import-button = Импортировать
settings-import-changes = Изменится настроек: { $count }
settings-import-change = { $name }: { $old } → { $new }
settings-import-more = и ещё { $count }
settings-import-shortcuts = Изменится сочетаний клавиш: { $count }
settings-import-themes = Темы: добавится { $added }, заменится { $replaced }
settings-import-languages = Языки: добавится { $added }, заменится { $replaced }
settings-import-recipes = Рецепты: добавится { $added }, заменится { $replaced }
settings-import-macros = Макросы: добавится { $added }, заменится { $replaced }
settings-import-note = Ничего не удаляется. Файл содержит только данные. Код не выполняется.
settings-import-backup = Текущие настройки сначала сохраняются в { $file }. Чтобы вернуться, импортируйте этот файл. Добавленные элементы останутся.
settings-import-no-backup = не удалось сначала сохранить текущие настройки: { $reason }
settings-import-left = { $reason }. Уже изменено: { $items }
settings-imported = Настройки импортированы.
settings-value-on = Вкл.
settings-value-off = Выкл.
view-command-palette = Палитра команд…
palette-placeholder = Введите команду
view-markdown-source = Исходный текст Markdown
view-markdown-split = Исходный текст и просмотр Markdown
view-markdown-preview = Просмотр Markdown
preview-too-large = Документ слишком большой для предварительного просмотра.
preview-mermaid-unsupported-type = Этот тип диаграмм не поддерживается; показан исходный текст.
preview-mermaid-unsupported-syntax = В диаграмме есть синтаксис, который нельзя нарисовать; показан исходный текст.
preview-mermaid-too-large = Диаграмма слишком велика для отрисовки; показан исходный текст.
menu-tools = Инструменты
menu-encoding = Кодировка
menu-format = Форматирование и проверка
menu-clean-lines = Сортировка и очистка строк
menu-case = Регистр букв
menu-convert = Преобразовать
menu-line-endings = Концы строк
menu-indentation = Отступы
menu-compare = Сравнение
menu-macros = Макросы
menu-folding = Сворачивание
menu-panes = Панели
menu-lines = Строки
menu-cursors = Несколько курсоров
menu-record-macro = Записать макрос
menu-stop-macro = Остановить запись макроса
menu-line-ending-lf = LF (Unix/macOS)
menu-line-ending-crlf = CRLF (Windows)
tools-json-validate = Проверить JSON
tools-json-format = Форматировать JSON
tools-json-minify = Сжать JSON
tools-sort-lines = Сортировать строки
tools-sort-lines-desc = Сортировать строки по убыванию
tools-sort-lines-natural = Сортировать строки в естественном порядке
tools-sort-lines-ignoring-case = Сортировать строки без учёта регистра
tools-unique-lines = Удалить повторяющиеся строки
tools-trim-trailing = Удалить пробелы в конце строк
tools-upper-case = Верхний регистр
tools-lower-case = Нижний регистр
tools-title-case = Каждое слово с заглавной
# The next five are written in the style they name, in every language.
tools-camel-case = camelCase
tools-pascal-case = PascalCase
tools-snake-case = snake_case
tools-kebab-case = kebab-case
tools-constant-case = CONSTANT_CASE
tools-base64-encode = Кодировать Base64
tools-base64-decode = Декодировать Base64
tools-url-encode = Кодировать URL
tools-url-decode = Декодировать URL
tools-timestamp-utc = Преобразовать метку времени (UTC)
tools-timestamp-local = Преобразовать метку времени (местное)
tools-uuid-insert = Вставить UUID
tools-base64-error = Недопустимый Base64: неожиданный символ в позиции { $position }
tools-base64-not-text = Декодированный Base64 не является текстом UTF-8
tools-url-error = Недопустимое процентное кодирование в позиции { $position }
tools-timestamp-error = Это не метка времени Unix и не дата ISO 8601
tools-convert-partial = { $count ->
    [one] Не удалось преобразовать 1 выделение; ничего не изменено
   *[other] Не удалось преобразовать выделения: { $count }; ничего не изменено
}
tools-too-large = Выделение слишком велико для преобразования (предел 10 МБ)
tools-timestamp-done = Преобразовано с использованием: { $zone }
tools-zone-local = местное время (UTC{ $offset })
tools-to-lf = Преобразовать концы строк в LF
tools-to-crlf = Преобразовать концы строк в CRLF
tools-indent-default = Отступы по умолчанию
tools-indent-spaces = Отступы пробелами
tools-indent-tabs = Отступы табуляцией
tools-indent-width-2 = Ширина табуляции: 2
tools-indent-width-4 = Ширина табуляции: 4
tools-indent-width-8 = Ширина табуляции: 8
tools-indent-to-spaces = Преобразовать отступы в пробелы
tools-indent-to-tabs = Преобразовать отступы в табуляцию
tools-indent-settings = Настройки отступов…
tools-choose-language = Выбрать язык синтаксиса…
tools-open-link = Открыть ссылку…
tools-json-valid = JSON корректен
tools-done = Готово. Команда «Отменить» вернёт изменения.
tools-no-change = Нечего изменять
tools-json-error = Некорректный JSON в строке { $line }, столбце { $column }: { $reason }
json-reason-unterminated-string = незакрытая строка
json-reason-invalid-u-escape = некорректная escape-последовательность \u
json-reason-invalid-escape = некорректная escape-последовательность
json-reason-control-character-in-string = управляющий символ в строке
json-reason-invalid-number = некорректное число
json-reason-unexpected-character = неожиданный символ
json-reason-unexpected-content-after-the-value = неожиданное содержимое после значения
json-reason-unexpected-comma = неожиданная запятая
json-reason-expected-a-string-key = ожидался строковый ключ
json-reason-expected = ожидалось ':'
json-reason-expected-or-a-closing-bracket = ожидалась ',' или закрывающая скобка
json-reason-expected-a-value = ожидалось значение
json-reason-empty-document = пустой документ
json-reason-unexpected-end-of-input = неожиданный конец данных
json-reason-too-deeply-nested-to-format = слишком глубокая вложенность для форматирования
tools-compare = Сравнить с…
compare-need-two = Откройте ещё одну вкладку для сравнения.
compare-pick-placeholder = Сравнить { $name } с
compare-count = { $count ->
    [0] Различий нет
    [one] { $count } изменение
    [few] { $count } изменения
    [many] { $count } изменений
   *[other] { $count } изменения
    }
compare-to-left = Скопировать это изменение влево
compare-to-right = Скопировать это изменение вправо
compare-stale = Документ изменился во время сравнения. Сравнение обновлено; повторите попытку.
view-structured = Структурированный вид (CSV, JSON, XML, YAML)
csv-delimiter = Разделитель
csv-delimiter-comma = Запятая
csv-delimiter-semicolon = Точка с запятой
csv-delimiter-tab = Табуляция
csv-delimiter-pipe = Вертикальная черта
csv-rows = { $count ->
    [one] { $count } строка
    [few] { $count } строки
    [many] { $count } строк
   *[other] { $count } строки
    }
csv-unterminated = Незакрытая кавычка, начиная со строки { $line }
csv-truncated = Показаны первые 200 000 строк
csv-edit-cell = Изменить ячейку
csv-insert-row-below = Вставить строку ниже
csv-delete-row = Удалить строку
csv-read-only = Файл только для чтения: таблицу нельзя изменить
json-more = … ещё { $count }
json-edit-value = Изменить значение
json-rename-key = Переименовать ключ
json-add-after = Добавить после
json-add-inside = Добавить внутрь
json-delete-node = Удалить
json-read-only = Файл только для чтения: дерево нельзя изменить
json-invalid-value = Недопустимое значение JSON
json-duplicate-key = В объекте уже есть ключ с таким именем
xml-edit-value = Изменить значение
xml-edit-text = Изменить текст
xml-rename = Переименовать
xml-add-attribute = Добавить атрибут
xml-add-child = Добавить дочерний элемент
xml-add-after = Добавить после
xml-delete = Удалить
xml-invalid-name = Недопустимое имя XML
xml-duplicate-attribute = У элемента уже есть атрибут с таким именем
xml-not-well-formed = Это изменение сделает XML недопустимым
yaml-not-preserved = Это изменение затронуло бы другие части YAML
yaml-key-too-long = Ключ может содержать не более 1024 символов
yaml-read-only-flow = Стиль flow (запись в скобках) пока нельзя редактировать в дереве
yaml-read-only-anchor = Значения с якорем (&) нельзя редактировать в дереве
yaml-read-only-tag = Значения с тегом (!) нельзя редактировать в дереве
yaml-read-only-alias = Псевдонимы (*) нельзя редактировать в дереве
yaml-read-only-block-scalar = Текстовые блоки (| или >) пока нельзя редактировать в дереве
yaml-read-only-complex-key = Составные ключи нельзя редактировать в дереве
yaml-read-only-document = В дереве можно редактировать только первый документ
yaml-read-only-layout = Эта запись делит строки с другим содержимым, поэтому её нельзя изменить здесь
yaml-read-only-only-child = Единственную запись нельзя удалить
dialog-open-link-title = Открыть эту ссылку в веб-браузере?
dialog-open-mail-title = Открыть этот адрес в почтовой программе?
dialog-open-link-host = Ведёт на: { $host }
button-open = Открыть
link-blocked = Ссылки такого типа не открываются из соображений безопасности.
open-link-none = У курсора нет веб-адреса или адреса почты.
link-not-found = Связанный файл не найден: { $target }
enc-windows-1252 = Западноевропейская
enc-iso-8859-15 = Западноевропейская
enc-windows-1250 = Центральноевропейская
enc-iso-8859-2 = Центральноевропейская
enc-windows-1251 = Кириллица
enc-koi8-r = Кириллица
enc-windows-1253 = Греческая
enc-windows-1254 = Турецкая
enc-windows-1255 = Иврит
enc-windows-1256 = Арабская
enc-windows-1257 = Балтийская
enc-windows-874 = Тайская
enc-shift_jis = Японская
enc-euc-jp = Японская
enc-gb18030 = Китайская упрощённая
enc-big5 = Китайская традиционная
enc-euc-kr = Корейская
file-reopen-encoding = Открыть заново в кодировке…
file-save-encoding = Сохранить в кодировке…
encoding-reopen-title = Открыть заново в кодировке
encoding-save-title = Сохранить в кодировке
encoding-not-exact = Эта кодировка не может открыть файл без его изменения: { $reason }
encoding-unencodable = «{ $character }» нельзя сохранить в кодировке { $encoding }. Выберите другую кодировку или измените текст; ничего не записано.
encoding-save-first = Сохраните или отмените изменения, прежде чем открывать файл в другой кодировке.
image-remote = Удалённые изображения не загружаются.
image-blocked = Показываются только изображения из папки этого документа.
image-unsupported = Неподдерживаемый формат изображения.
image-too-large = Изображение слишком большое для показа.
image-unreadable = Не удалось прочитать изображение.
settings-theme-high-contrast = Высокий контраст, тёмная
settings-theme-high-contrast-light = Высокий контраст, светлая
view-fold = Свернуть
view-unfold = Развернуть
view-unfold-all = Развернуть все
settings-shortcuts = Сочетания клавиш
settings-keymap-preset = Набор
settings-keymap-default = Text³
settings-keymap-notepadpp = Notepad++
settings-shortcut-change = Изменить
settings-shortcut-reset = Сбросить
settings-shortcut-press = Нажмите сочетание клавиш… (Esc — отмена)
settings-shortcut-moved = Сочетание перенесено с:
edit-find-in-folder = Найти в папке…
folder-search-placeholder = Найти в папке
folder-search-ignored = Искать в игнорируемых файлах
folder-search-ignored-detail = Ищет также в том, что указано в .gitignore, и в папках сборки, например target. Скрытые файлы по-прежнему пропускаются.
folder-search-ignored-count = Игнорируемые объекты без поиска: { $count }
folder-search-run = Искать
folder-search-stop = Остановить
folder-search-no-folder = Выбрать папку
folder-search-summary = { $count ->
    [one] { $count } совпадение
    [few] { $count } совпадения
    [many] { $count } совпадений
   *[other] { $count } совпадения
    } в { $files ->
    [one] { $files } файле
    [few] { $files } файлах
    [many] { $files } файлах
   *[other] { $files } файла
    }
app-check-updates = Проверить обновления…
update-checking = Проверка обновлений…
update-up-to-date = Text³ { $version } — новейшая версия.
update-no-releases = Выпуски Text³ ещё не опубликованы.
update-failed = Не удалось проверить обновления: { $reason }
update-invalid = неожиданный ответ
update-available-title = Доступна версия Text³ { $version }
update-available-body = Откройте страницу загрузки, чтобы получить её. Text³ ничего не загружает и не устанавливает самостоятельно.
update-open-page = Открыть страницу загрузки
update-later = Позже
settings-check-updates = Проверять обновления
settings-check-updates-detail = Раз в день запрашивает у github.com самую новую сборку этого канала. Больше ничего не отправляется.
first-run-check-updates = Проверять обновления раз в день
first-run-check-updates-detail = Запрашивает у github.com последний выпуск. Больше ничего не отправляется. Это можно изменить позже в разделе Настройки › Общие.
first-run-check-updates-nightly-detail = Ищет ночные сборки, которые создаются после каждого изменения и не тестируются как выпуски. Раз в день обращается к github.com. Больше ничего не отправляется. Это можно изменить позже в разделе Настройки › Общие.
settings-updates-off = Выкл.
settings-updates-stable = Стабильные выпуски
settings-updates-nightly = Ночные сборки
settings-updates-nightly-detail = Ночные сборки создаются после каждого изменения и не тестируются как выпуски. Раз в день обращается к github.com. Больше ничего не отправляется.
update-status-available = Доступна версия Text³ { $version }
update-status-nightly = Доступна более новая ночная сборка ({ $date })
update-nightly-title = Доступна более новая ночная сборка
update-nightly-body = Собрано { $date }. Откройте страницу загрузки, чтобы получить её. Text³ ничего не загружает и не устанавливает самостоятельно.
file-local-history = Локальная история…
menu-local-history = Локальная история
file-clear-history = Очистить локальную историю…
history-title = Локальная история файла { $name }
history-open = Открыть
history-restore = Восстановить
history-empty = Сохранённых версий пока нет. При каждом сохранении сохраняется копия.
history-unreadable = Не удалось прочитать эту версию.
history-just-now = Только что
history-minutes-ago = { $count ->
    [one] { $count } минуту назад
    [few] { $count } минуты назад
    [many] { $count } минут назад
   *[other] { $count } минуты назад
    }
history-hours-ago = { $count ->
    [one] { $count } час назад
    [few] { $count } часа назад
    [many] { $count } часов назад
   *[other] { $count } часа назад
    }
history-days-ago = { $count ->
    [one] { $count } день назад
    [few] { $count } дня назад
    [many] { $count } дней назад
   *[other] { $count } дня назад
    }
history-purge-title = Удалить всю локальную историю?
history-purge-body = Сохранённые копии всех файлов будут удалены с этого компьютера. Сами файлы не изменятся.
history-purge-confirm = Удалить историю
history-purged = Локальная история удалена.
settings-local-history = Хранить локальную историю сохранённых файлов
settings-local-history-detail = Хранит до 50 версий каждого файла в течение 30 дней, только на этом компьютере.
file-open-log = Открыть в просмотрщике журналов…
log-lines = { $count ->
    [one] { $count } строка
    [few] { $count } строки
    [many] { $count } строк
   *[other] { $count } строки
    }
log-indexing = Чтение… { $percent } %
log-matches = { $count ->
    [one] { $count } совпадающая строка
    [few] { $count } совпадающие строки
    [many] { $count } совпадающих строк
   *[other] { $count } совпадающей строки
    }
log-filter-hint = Фильтр строк
log-bad-pattern = Недопустимый шаблон
log-follow = Следить
log-opened-large = Файл { $name } слишком большой, поэтому он открыт только для чтения в просмотрщике журналов.
tab-pin = Закрепить вкладку
tab-unpin = Открепить вкладку
edit-add-cursor-above = Добавить курсор выше
edit-add-cursor-below = Добавить курсор ниже
edit-add-cursors-to-line-ends = Добавить курсоры в концы строк
view-word-wrap = Перенос по словам
view-check-spelling = Проверять орфографию
menu-go-to = Переход
edit-next-spelling-error = Следующая ошибка
edit-prev-spelling-error = Предыдущая ошибка
spell-no-suggestions = Нет вариантов
spell-add = Добавить в словарь
spell-ignore = Пропускать в этом документе
spell-no-errors = Орфографических ошибок нет.
spell-dictionary-add-failed = Не удалось добавить слово: { $error }. Сохранённые слова не изменены. Проверьте файл личного словаря и повторите попытку.
spell-search-paused = Поиск орфографических ошибок ещё не завершён. Нажмите { $shortcut } ещё раз, чтобы продолжить.
spell-search-paused-no-shortcut = Поиск орфографических ошибок ещё не завершён. Выберите «{ $command }» ещё раз, чтобы продолжить.
spell-misspelled = Ошибка: { $word }. Варианты: { $suggestions }.
spell-misspelled-no-suggestions = Ошибка: { $word }. Вариантов нет.
spell-needs-dictionary = Для проверки орфографии нужен словарь Hunspell. Установите словарь для своего языка (например hunspell-ru).
spell-needs-windows-language = Для проверки орфографии нужен язык Windows с проверкой правописания. Добавьте его в Параметры › Время и язык › Язык и регион.
spell-unavailable = Проверка орфографии пока недоступна в этой системе.
settings-spelling-language = Язык орфографии
settings-spelling-match = Автоматически (ваши языки)
view-minimap = Мини-карта
view-invisible-characters = Невидимые символы
status-invisibles-on = Невидимые символы показаны.
status-invisibles-off = Невидимые символы скрыты.
view-indent-guides = Линии отступов
status-indent-guides-on = Линии отступов показаны.
status-indent-guides-off = Линии отступов скрыты.
view-column-guide = Линия столбца
status-wrap-on = Длинные строки теперь переносятся по ширине окна.
status-wrap-off = Длинные строки больше не переносятся.
settings-word-wrap = Переносить длинные строки
settings-minimap = Показывать мини-карту
settings-invisibles = Показывать невидимые символы
settings-indent-guides = Показывать линии отступов
settings-indent-guides-detail = В файлах кода, конфигурации и данных.
settings-color-swatches = Показывать образцы цветов
settings-column-guide = Показывать линию столбца
settings-guide-column = Столбец линии
settings-suggest-words = Предлагать слова при вводе кода
settings-suggest-words-detail = После трёх букв показывает подходящие слова из открытых вкладок и ключевые слова языка. В Markdown и обычном тексте используйте «Дополнить слово» в меню «Правка».
settings-close-pairs = Автоматически закрывать скобки и кавычки
settings-close-pairs-detail = В файлах кода, конфигурации и данных. Также закрывает теги HTML и XML. Если выделен текст, введённая скобка или кавычка заключает его в себя.
settings-mark-word = Отмечать другие вхождения выделенного слова
edit-go-to-line = Перейти к строке…
edit-go-to-heading = Перейти к заголовку…
edit-go-to-matching-bracket = Перейти к парной скобке
edit-select-inside-brackets = Выделить содержимое скобок
bracket-no-match = Парная скобка не найдена.
goto-line-hint = Строка или строка:столбец
goto-line-note = { $count ->
    [one] В документе { $count } строка.
    [few] В документе { $count } строки.
    [many] В документе { $count } строк.
   *[other] В документе { $count } строки.
    }
goto-line-invalid = Введите номер строки, при необходимости с :столбец.
goto-heading-hint = Введите текст для фильтрации заголовков
goto-heading-none = В этом документе нет заголовков.
edit-goto-anything = Перейти к чему угодно…
goto-anything-hint = Имя файла или :строка, @символ, #текст
goto-anything-line = Перейти к строке { $line }
goto-anything-open = открыт
goto-anything-scanning = Поиск файлов в { $folder }…
goto-anything-scanned = Файлов в { $folder }: { $count }
goto-anything-ignored = Игнорируемые объекты вне списка: { $count }
goto-anything-limit = Показаны только первые файлы из { $folder } (не более { $max }).
folder-search-no-access = Нет доступа к { $folder }. Выберите папку, чтобы искать в ней.
folder-access-message = Выберите { $folder }, чтобы дать Text³ доступ к её файлам.
goto-anything-no-access = Нет доступа к { $folder }. Выберите папку, чтобы показать её файлы.
folder-choose = Выбрать папку…
goto-anything-symbols-none = В этом документе нет символов.
goto-anything-matches-none = В этом документе нет совпадений.
format-xml = XML
format-yaml = YAML
tools-tree-error = Некорректный { $format } в строке { $line }, столбце { $column }: { $reason }
edit-select-next-occurrence = Выделить следующее вхождение
tools-record-macro = Начать или остановить запись макроса
tools-play-macro = Воспроизвести макрос
macro-recording = Идёт запись макроса
macro-recorded = { $count ->
    [one] Макрос записан: { $count } шаг.
    [few] Макрос записан: { $count } шага.
    [many] Макрос записан: { $count } шагов.
   *[other] Макрос записан: { $count } шага.
    }
tools-compare-saved = Сравнить с сохранённой версией
tools-compare-clipboard = Сравнить с буфером обмена
compare-saved-label = { $name } (на диске)
compare-clipboard-label = Буфер обмена
compare-saved-failed = Не удалось прочитать сохранённый файл: { $reason }
compare-clipboard-empty = В буфере обмена нет текста для сравнения.
error-save-disk-full = Файл { $name } не сохранён: диск заполнен. Файл на диске не изменён, а ваш текст по-прежнему здесь. Освободите место или используйте команду «Сохранить как», чтобы сохранить файл в другом месте.
error-save-permission = Файл { $name } не сохранён: у вас нет прав на запись в это место. Файл на диске не изменён. Используйте команду «Сохранить как», чтобы сохранить файл в другом месте.
error-save-read-only-volume = Файл { $name } не сохранён: диск доступен только для чтения. Файл на диске не изменён. Используйте команду «Сохранить как», чтобы сохранить файл в другом месте.
auto-save-refused = Не сохранено автоматически: { $reason }
auto-save-changed = изменён на диске
auto-save-read-only = только для чтения
auto-save-disk-full = диск заполнен
auto-save-permission = нет прав на запись
auto-save-missing = больше нет на диске
auto-save-encoding = в { $encoding } нет одного из символов
disk-reloaded = Файл { $name } изменён на диске и загружен заново. Команда «Отменить» вернёт всё назад.
disk-changed = Изменён на диске
disk-unreadable = Не удалось прочитать с диска
disk-gone = Больше нет на диске
disk-keep = Оставить мою версию
replace-preview-title = { $count ->
    [one] Заменить { $count } совпадение?
    [few] Заменить { $count } совпадения?
    [many] Заменить { $count } совпадений?
   *[other] Заменить { $count } совпадения?
    }
replace-preview-confirm = { $count ->
    [one] Заменить { $count }
    [few] Заменить { $count }
    [many] Заменить { $count }
   *[other] Заменить { $count }
    }
replace-preview-more = Показаны только первые 200 изменяемых строк.
replace-preview-stale = Документ изменился; ничего не заменено. Выполните «Заменить все» ещё раз.
encoding-detected = Открыто в кодировке { $encoding } (определено по содержимому файла).
encoding-suggested = Предложено по содержимому файла: { $encoding }. Перед открытием проверьте предпросмотр.
app-about = О программе Text³
menu-help = Справка
app-help = Справка Text³
app-keyboard-shortcuts = Сочетания клавиш
app-report-problem = Сообщить о проблеме
about-version = Версия { $version }
about-license = Свободное ПО с открытым исходным кодом под лицензией Mozilla Public License 2.0.
about-ai = Разрабатывается с помощью ИИ (Claude от Anthropic) под руководством сопровождающего.
about-notices = Сторонние компоненты и их лицензии перечислены в файле THIRD_PARTY_NOTICES, входящем в каждый выпуск.
about-source = Исходный код и задачи на GitHub
about-privacy = Политика конфиденциальности
about-sponsor = Поддержать Text³ на GitHub
about-support = Text³ бесплатен, работает без интернета, не показывает рекламу и не следит за вами. Разработка финансируется спонсорством.
about-support-store = Text³ бесплатен и работает без интернета, без рекламы и слежки.
about-star = Поставить звезду Text³ на GitHub
support-title = Поддержать Text³
support-sponsor = Спонсировать на GitHub
support-star = Поставить звезду на GitHub
support-thanks = Спасибо, что пользуетесь Text³.
support-done = Готово
support-dont-show = Больше не показывать
settings-support-note = Показывать напоминание о поддержке после обновлений
support-link-hint = Открывает github.com в браузере
# The optional support purchase of the store builds. "Support" means backing
# the project, not technical help; do not write "donate". $price is the
# store's own price text, such as "4.99 €".
app-support = Поддержать Text³…
support-once = Покупка в поддержку — это разовый платёж. Она необязательна и ничего не открывает.
support-buy = Поддержать на { $price }
support-loading = Получение цен из магазина.
support-unreachable = Не удалось связаться с магазином.
support-retry = Повторить
support-disabled = Покупки на этом устройстве отключены.
support-working = Ожидание магазина.
support-pending = Ожидание одобрения.
support-failed = Покупка не состоялась.
support-bought = Спасибо за поддержку.
tools-xml-validate = Проверить XML
tools-yaml-validate = Проверить YAML
tools-markup-valid = { $format } корректен
file-open-recent = Открыть недавние…
file-save-all = Сохранить все
file-revert = Вернуть сохранённую версию
recent-hint = Введите текст для фильтрации недавних файлов
recent-none = Недавних файлов пока нет.
revert-title = Отменить изменения в файле { $name }?
revert-body = Файл будет заново загружен с диска. Команда «Отменить» вернёт ваши изменения.
revert-confirm = Отменить и перезагрузить
revert-done = Файл { $name } заново загружен с диска.
status-saved-all = { $count ->
    [0] Нечего сохранять.
    [one] Сохранён { $count } файл.
    [few] Сохранено { $count } файла.
    [many] Сохранено { $count } файлов.
   *[other] Сохранено { $count } файла.
    }
edit-toggle-comment = Закомментировать/раскомментировать строки
edit-complete-word = Дополнить слово
menu-bookmarks = Закладки
edit-toggle-bookmark = Переключить закладку
edit-next-bookmark = Следующая закладка
edit-prev-bookmark = Предыдущая закладка
edit-go-to-bookmark = Перейти к закладке…
edit-clear-bookmarks = Удалить закладки
bookmark-added = Закладка добавлена в строке { $line }.
bookmark-removed = Закладка удалена из строки { $line }.
bookmark-wrapped-first = Переход к первой закладке.
bookmark-wrapped-last = Переход к последней закладке.
bookmark-none = В этом документе нет закладок.
bookmark-cleared = Закладки удалены.
bookmark-hint = Введите текст, чтобы отфильтровать закладки
bookmark-line = Строка { $line }
menu-markdown = Markdown
edit-md-bold = Жирный
edit-md-italic = Курсив
edit-md-code = Код в строке
edit-md-link = Ссылка
edit-md-heading = Заголовок
edit-md-bullet = Маркированный список
edit-md-numbered = Нумерованный список
edit-md-task = Список задач
edit-md-quote = Цитата
md-heading-level = Заголовок уровня { $level }.
md-heading-removed = Заголовок удалён.
edit-indent = Увеличить отступ строк
edit-outdent = Уменьшить отступ строк
comment-unsupported = Этот тип файлов не поддерживает строчные комментарии.
completion-list = Подсказки
completion-count = { $count ->
    [one] { $count } подсказка
    [few] { $count } подсказки
    [many] { $count } подсказок
   *[other] { $count } подсказки
    }
completion-none = Нет подсказок
tab-close-others = Закрыть другие вкладки
tab-close-all = Закрыть все вкладки
file-copy-path = Копировать путь к файлу
file-reveal-macos = Показать в Finder
file-reveal-windows = Показать в проводнике
file-reveal-other = Показать в файловом менеджере
status-path-copied = Путь к файлу скопирован.
tabs-kept-unsaved = { $count ->
    [one] { $count } вкладка с несохранёнными изменениями осталась открытой.
    [few] { $count } вкладки с несохранёнными изменениями остались открытыми.
    [many] { $count } вкладок с несохранёнными изменениями остались открытыми.
   *[other] { $count } вкладки с несохранёнными изменениями остались открытыми.
    }
status-indent-tabs = Табуляция
status-indent-spaces = Пробелы: { $count }
find-searching = Поиск…
compare-ignore-whitespace = Игнорировать пробелы
tools-compare-file = Сравнить с файлом…
compare-file-failed = Не удалось сравнить с { $name }: { $reason }
cli-help =
    Использование:
      text3 [ФАЙЛ…]                 открыть файлы
      text3 ФАЙЛ:12:5               открыть файл на строке и столбце
      text3 --wait ФАЙЛ             ждать, пока файлы не будут закрыты
      text3 -                       открыть вывод другой программы
      text3 --diff ЛЕВЫЙ ПРАВЫЙ     сравнить два файла бок о бок
      text3 --version               показать версию
      text3 --help                  показать эту справку
    Используйте -- перед именами файлов, начинающимися с дефиса.
input-too-large = Входные данные больше { $size } МБ и не были открыты.
input-unreadable = Не удалось прочитать входные данные как текст UTF-8 или UTF-16.
cli-unknown-option = Неизвестный параметр { $option }.
cli-diff-needs-two = Для --diff нужны два файла: text3 --diff ЛЕВЫЙ ПРАВЫЙ
window-move-tab-left = Переместить вкладку влево
window-move-tab-right = Переместить вкладку вправо
edit-skip-occurrence = Перейти к следующему вхождению
edit-select-all-occurrences = Выделить все вхождения
too-many-cursors = Потребовалось бы более 10 000 курсоров. Ничего не выделено.
no-word-at-cursor = У курсора нет слова.
edit-insert-at-cursors = Вставить текст или числа…
insert-at-cursors-hint = Текст или числа, например 1, 10+5, 001, 0x0A
insert-at-cursors-empty = Введите текст или начальное число с необязательным +шагом или -шагом. Начните с апострофа, чтобы вставить число как текст.
insert-at-cursors-numbers = Вставит { $values } в { $count ->
        [one] 1 курсор
       *[other] курсоров: { $count }
    }
insert-at-cursors-text = Вставит «{ $text }» в { $count ->
        [one] 1 курсор
       *[other] курсоров: { $count }
    }
insert-at-cursors-below-zero = Последовательность уходит ниже 0 у курсора { $n }. Уменьшите шаг.
insert-at-cursors-too-large = Последовательность слишком велика у курсора { $n }. Уменьшите начало или шаг.
insert-at-cursors-nothing = Ничего не вставлено.
tools-play-macro-times = Воспроизвести макрос несколько раз…
macro-times-hint = Количество повторов
macro-times-note = От 1 до { $max }
macro-times-invalid = Введите число от 1 до { $max }.
view-outline = Структура
view-distraction-free = Режим без отвлечений
focus-mode-on = Режим без отвлечений. Нажмите Esc, чтобы выйти.
focus-mode-off = Режим без отвлечений выключен
view-log-follow = Следить за журналом
view-compare-ignore-whitespace = Игнорировать пробелы при сравнении
outline-empty = В этом документе нет заголовков.
outline-close = Закрыть структуру
folder-replace-placeholder = Заменить на
folder-replace-name = Заменить в папке на
folder-replace-run = Заменить в файлах…
replace-files-title = Заменить { $count ->
    [one] { $count } совпадение
    [few] { $count } совпадения
    [many] { $count } совпадений
   *[other] { $count } совпадения
    } в { $files ->
    [one] { $files } файле
    [few] { $files } файлах
    [many] { $files } файлах
   *[other] { $files } файла
    }?
replace-files-body = Файлы, открытые во вкладке, изменяются там, и изменение можно отменить; сохраните их сами. Остальные файлы сохраняются сразу, а их прежнее содержимое остаётся в локальной истории, если она включена. Файл, который за это время изменился на диске, пропускается.
replace-files-confirm = { $files ->
    [one] Заменить в { $files } файле
    [few] Заменить в { $files } файлах
    [many] Заменить в { $files } файлах
   *[other] Заменить в { $files } файла
}
replace-files-no-history = Локальная история выключена, поэтому сохраняемые сейчас файлы нельзя будет восстановить.
replace-files-done = { $count ->
    [one] Заменено { $count } совпадение
    [few] Заменено { $count } совпадения
    [many] Заменено { $count } совпадений
   *[other] Заменено { $count } совпадения
    } в { $files ->
    [one] { $files } файле
    [few] { $files } файлах
    [many] { $files } файлах
   *[other] { $files } файла
    } (открыто во вкладках: { $open }, не сохранено).
replace-files-failed = { $failed ->
    [one] { $failed } файл не изменён:
    [few] { $failed } файла не изменены; первый:
    [many] { $failed } файлов не изменены; первый:
   *[other] { $failed } файла не изменены; первый:
    } { $first }
image-outside = Это изображение находится вне папки документа.
image-allow = Показать изображения из этой папки
cli-help-integration =
    Интеграция с файловым менеджером (только для текущего пользователя):
      text3 --register            добавить Text³ в «Открыть с помощью» (Linux, Windows)
      text3 --unregister          снова удалить его
      text3 --default-apps[=plain,markdown,code,data,web]
                                  сделать Text³ приложением по умолчанию для этих файлов
cli-registered = Text³ добавлен в «Открыть с помощью». { $place }
cli-unregistered = Text³ удалён из «Открыть с помощью».
cli-register-failed = Не удалось изменить интеграцию с файловым менеджером: { $reason }
cli-register-macos = В macOS ничего регистрировать не нужно: как только Text³.app окажется в папке «Программы», Finder предложит его в меню «Открыть с помощью».
cli-register-store-windows = Версии из Microsoft Store регистрация не нужна: Windows предлагает Text³ в меню «Открыть с помощью», а приложения по умолчанию выбираются в разделе Параметры › Приложения › Приложения по умолчанию.
cli-default-apps-set = Text³ теперь открывает эти типы файлов: { $types }
cli-default-apps-unknown = Неизвестная группа типов файлов: { $group }. Известные группы: plain, markdown, code, data, web.
setup-title = Настройка Text³
default-apps-title = Открывать файлы в Text³
default-apps-body = Text³ может быть приложением, которое открывает эти файлы по двойному щелчку. Это можно изменить позже в разделе Настройки › Общие.
default-apps-body-windows = В Windows приложения по умолчанию выбираете вы сами: Text³ откроет Параметры › Приложения по умолчанию, где вы выберете Text³ для каждого типа файлов.
default-apps-unavailable = Эта копия Text³ не может менять приложения по умолчанию: это портативная копия или в macOS она запущена не из Text³.app.
# Do not translate xdg-mime and xdg-utils (program and package names).
default-apps-unavailable-xdg = Text³ не может изменить приложения по умолчанию: отсутствует программа xdg-mime. Установите пакет xdg-utils и снова откройте это окно.
default-apps-stopped = Фоновая задача остановилась.
default-apps-plain = Текст и журналы
default-apps-markdown = Markdown
default-apps-code = Исходный код и скрипты
default-apps-data = Данные и конфигурация
default-apps-web = Веб-страницы и стили
default-apps-is-default = уже Text³
default-apps-apply = Сделать Text³ приложением по умолчанию
default-apps-open-settings = Открыть параметры Windows
default-apps-not-now = Не сейчас
default-apps-close = Закрыть
window-close = Закрыть
default-apps-done = Text³ теперь открывает выбранные типы файлов.
default-apps-settings-opened = Параметры Windows открыты: выберите Text³ для типов файлов, которые он должен открывать.
default-apps-failed = Не удалось изменить приложения по умолчанию: { $reason }
settings-default-apps = Приложения по умолчанию
settings-default-apps-button = Выбрать типы файлов…
settings-tab-general = Общие
settings-tab-editor = Редактор
settings-tab-appearance = Оформление
settings-shortcut-search = Поиск команд или клавиш
settings-font = Шрифт
settings-font-default = Встроенный моноширинный
settings-font-filter = Фильтр шрифтов
settings-font-none = Нет подходящих шрифтов
settings-font-count = { $count ->
    [one] { $count } шрифт
    [few] { $count } шрифта
    [many] { $count } шрифтов
   *[other] { $count } шрифта
    }
settings-font-loading = Поиск установленных шрифтов…
settings-font-missing = Шрифт { $font } не найден; используется встроенный шрифт.
language-auto = Определять автоматически
language-choose = Выбрать язык синтаксиса этой вкладки
tools-xml-format = Форматировать XML
tools-save-macro = Сохранить макрос…
tools-play-saved-macro = Воспроизвести сохранённый макрос…
tools-delete-saved-macro = Удалить сохранённый макрос…
macro-save-hint = Имя макроса
macro-save-note = Сохранённый макрос с таким же именем будет заменён.
macro-save-empty = Нечего сохранять: сначала запишите макрос.
macro-saved = Макрос сохранён: { $name }
macro-deleted = Макрос удалён: { $name }
macro-name-invalid = Введите имя длиной от 1 до { $max } символов в одной строке.
macro-save-too-large = Этот макрос слишком длинный для сохранения.
macro-save-full = Можно сохранить не более { $max } макросов. Сначала удалите один.
macro-save-failed = Не удалось сохранить макросы: { $error }
macro-saved-hint = Введите текст для фильтрации сохранённых макросов
macro-saved-none = Сохранённых макросов пока нет.
settings-shortcut-import-npp = Импорт из Notepad++…
settings-shortcut-import-npp-hint = Выберите файл shortcuts.xml из Notepad++. В Windows он находится в %AppData%\Notepad++\shortcuts.xml.
settings-shortcut-import-npp-done = Импортировано из Notepad++: { $imported }. Пропущено: { $skipped }. Осталось конфликтов: { $conflicts }.
settings-shortcut-import-npp-failed = Не удалось импортировать { $name }: { $reason }
settings-shortcut-import-npp-too-large = Файл больше 1 МиБ.
settings-shortcut-import-npp-invalid = Файл не является корректным shortcuts.xml из Notepad++.
view-split-right = Разделить вправо
view-split-down = Разделить вниз
view-close-pane = Закрыть область
view-focus-next-pane = Следующая область
view-focus-prev-pane = Предыдущая область
view-focus-next-region = Следующая часть окна
view-focus-prev-region = Предыдущая часть окна
status-pane-limit = Достигнут предел числа областей (не более { $max }).
a11y-csv-grid = Таблица CSV
a11y-log-lines = Строки журнала
a11y-grid-cell = Строка { $row }, столбец { $column }: { $name }
a11y-grid-cell-plain = Строка { $row }, столбец { $column }
a11y-grid-column-header = Заголовок столбца { $column }
a11y-grid-row-header = Строка { $row }
a11y-edit-field = Редактирование: { $item }
a11y-json-tree = Дерево JSON
a11y-xml-tree = Дерево XML
a11y-yaml-tree = Дерево YAML
a11y-tree-item = Уровень { $level }
a11y-tree-item-expanded = Уровень { $level }, развёрнуто
a11y-tree-item-collapsed = Уровень { $level }, свёрнуто
a11y-tree-object = Объект, записей: { $count }
a11y-tree-list = Список, элементов: { $count }
a11y-tree-element = Элемент { $name }
a11y-tree-attribute = Атрибут { $name }
a11y-tree-text = Текст
a11y-pane = Область { $pane } из { $count }: { $name }
a11y-pane-active = Область { $pane } из { $count }: { $name }, активна
a11y-pane-editor = Текстовый редактор, область { $pane } из { $count }: { $name }
a11y-mermaid-flowchart = Блок-схема. Узлов: { $nodes }, связей: { $links }.
a11y-mermaid-sequence = Диаграмма последовательности. Участников: { $participants }, сообщений: { $messages }.
a11y-mermaid-state = Диаграмма состояний. Состояний: { $states }, переходов: { $transitions }.
a11y-mermaid-class = Диаграмма классов. Классов: { $classes }, связей: { $relations }.
a11y-mermaid-er = ER-диаграмма. Сущностей: { $entities }, связей: { $relations }.
a11y-mermaid-gantt = Диаграмма Ганта, { $title }. Разделов: { $sections }, задач: { $tasks }, с { $start } по { $end }.
a11y-mermaid-gantt-untitled = Диаграмма Ганта. Разделов: { $sections }, задач: { $tasks }, с { $start } по { $end }.
preview-mermaid-gantt-excludes = Исключённые дни не учитываются; длительность считается в календарных днях.
a11y-mermaid-pie = Круговая диаграмма, { $title }. { $list }.
a11y-mermaid-pie-untitled = Круговая диаграмма. { $list }.
a11y-mermaid-journey = Путь пользователя, { $title }. Разделов: { $sections }, задач: { $tasks }.
a11y-mermaid-journey-untitled = Путь пользователя. Разделов: { $sections }, задач: { $tasks }.
preview-mermaid-journey-score = { $score }/5
a11y-mermaid-timeline = Временная шкала, { $title }. Периоды: { $periods }, события: { $events }.
a11y-mermaid-timeline-untitled = Временная шкала. Периоды: { $periods }, события: { $events }.
a11y-mermaid-mindmap = Интеллект-карта, { $root }. Идеи: { $ideas }.
a11y-mermaid-quadrant = Квадрантная диаграмма, { $title }. Точки: { $list }.
a11y-mermaid-quadrant-untitled = Квадрантная диаграмма. Точки: { $list }.
preview-mermaid-pie-ignored = Секторы с нулевыми или отрицательными значениями не показаны.
a11y-task-empty = Пустая задача
a11y-shortcut-change = Изменить сочетание клавиш для «{ $command }»
a11y-shortcut-change-current = Изменить сочетание клавиш для «{ $command }», сейчас { $keys }
a11y-shortcut-reset = Сбросить сочетание клавиш для «{ $command }»
status-line-ending-choose = Изменить концы строк этого файла
status-encoding-choose = Открыть заново или сохранить в другой кодировке
status-indent-choose = Изменить отступы в этом файле
status-position-choose = Перейти к строке
a11y-settings-sections = Разделы настроек
a11y-tab-strip = Открытые файлы
a11y-tab-unsaved = { $name }, есть несохранённые изменения
a11y-tab-log = { $name }, просмотр журнала, только чтение
a11y-tab-compare = { $left } в сравнении с { $right }
migration-copied = Настройки и данные из предыдущей версии скопированы в Text³. Старые папки остались без изменений.

# Character and word count (status bar)
# How one thousand is written with digit grouping: the characters between
# 1 and 000 separate groups of three digits.
number-thousand = 1{ "\u00A0" }000
count-status = Символы: { $chars } · Слова: { $words }
count-status-selection = Символы: { $chars } из { $total-chars } · Слова: { $words } из { $total-words }
count-choose = Число символов, слов, строк и байтов
count-a11y-pending = Символы и слова: ещё не подсчитаны. Откройте, чтобы подсчитать.
count-heading-selection = Выделение
count-heading-document = Документ
count-characters = Символы
count-characters-no-spaces = Символы (без пробелов)
count-words = Слова
count-lines = Строки
count-bytes = Байты ({ $encoding })
count-unencodable = Некоторые символы нельзя сохранить в кодировке { $encoding }.
count-counting = Подсчёт…
settings-show-counts = Показывать число символов и слов в строке состояния
view-folder-sidebar = Боковая панель папки
file-open-folder = Открыть папку…
view-reveal-in-sidebar = Показать активный файл на боковой панели
sidebar-refresh = Обновить
sidebar-close = Закрыть боковую панель папки
sidebar-name = Боковая панель папки: { $folder }
sidebar-name-empty = Боковая панель папки
sidebar-empty-title = Папка не открыта
sidebar-empty-body = Откройте папку, чтобы увидеть здесь её файлы.
sidebar-loading = Загрузка…
sidebar-more = { $count ->
    [one] … и ещё 1
   *[other] … и ещё { $count }
    }
sidebar-failed = Не удалось прочитать папку: { $reason }
sidebar-open = Открыть
sidebar-open-other-pane = Открыть в другой панели
sidebar-new-file = Новый файл
sidebar-new-folder = Новая папка
sidebar-rename = Переименовать
sidebar-trash = Переместить в корзину
sidebar-name-field = Имя
sidebar-trashed = Перемещено в { $bin ->
   *[other] корзину
    }: { $name }
sidebar-bin-macos = корзину
sidebar-bin-windows = корзину
sidebar-bin-other = корзину
sidebar-trash-title = Переместить «{ $name }» в { $bin ->
   *[other] корзину
    }?
sidebar-trash-body = Элементов внутри: { $count }. Её можно восстановить из { $bin ->
   *[other] корзины
    }.
sidebar-err-exists = { $name } уже существует здесь.
sidebar-err-invalid = Имя не может быть пустым или содержать \ : * ? { "\"" } < > |.
sidebar-err-outside = Это за пределами открытой папки.
sidebar-err-rename = Не удалось переименовать { $name }: { $reason }. Ничего не изменено.
sidebar-err-create = Не удалось создать { $name }: { $reason }. Ничего не изменено.
sidebar-err-trash = Не удалось переместить { $name } в { $bin ->
   *[other] корзину
    }: { $reason }. Элемент не удалён.
sidebar-renamed = Переименовано: { $name }
sidebar-created = Создано: { $name }
file-rename = Переименовать файл
goto-anything-no-folder = Сохраните файл или откройте папку, чтобы увидеть её файлы.

language-open-folder = Открыть папку определений языков
language-folder-failed = Не удалось открыть папку определений языков: { $reason }
language-loaded = Язык «{ $name }» загружен.
language-error-line = { $file }, строка { $line }: { $reason }
language-error-format = ожидается ключ = значение
language-error-key = неизвестный ключ «{ $key }»
language-error-value = у «{ $key }» недопустимое значение
language-error-limit = у «{ $key }» больше { $max } элементов
language-error-name = { $file }: имя не указано или уже используется другим языком
language-error-size = { $file } больше { $max } КБ
language-error-read = Не удалось прочитать { $file }: { $reason }
language-error-encoding = { $file } — не текст в UTF-8
language-error-too-many = { $file } не прочитан: читаются только первые { $max } файлов языков
language-error-skipped = { $error }. Этот файл не загружен; остальные языки по-прежнему работают. Исправьте его и сохраните снова.

language-pick-hint = Введите текст для фильтрации языков синтаксиса
theme-error-line = { $file }, строка { $line }: { $reason }
theme-error-format = ожидается ключ = значение
theme-error-key = неизвестный ключ «{ $key }»
theme-error-color = «{ $key }» — не цвет в формате #RRGGBB
theme-error-style = «{ $key }» после цвета допускает только bold, italic или underline
theme-error-name = { $file }: имя не указано
theme-error-size = { $file } больше { $max } КБ
theme-error-encoding = { $file } — не текст в UTF-8
theme-error-read = Не удалось прочитать { $file }: { $reason }
theme-error-too-many = { $file } не прочитан: читаются только первые { $max } файлов тем
theme-error-kept = { $error }. Тема сохраняет текущий вид; исправьте файл и сохраните снова.
theme-file-missing = Файл темы отсутствует или пуст. Тема сохраняет текущий вид; восстановите файл и сохраните его.
theme-contrast-low = Низкий контраст: «{ $key }» на «{ $background }» — { $ratio }:1. Рекомендуется не менее { $needed }:1.

file-print = Печать…
file-export-pdf = Экспорт в PDF…
print-line-numbers = Номера строк
print-syntax-colors = Цвета синтаксиса
print-header-footer = Колонтитулы
print-range = Текст для печати
print-range-all = Весь текст
print-range-selection = Выделение
print-markdown-label = Markdown:
print-markdown = Markdown
print-markdown-source = Исходный текст
print-markdown-preview = Просмотр
print-page-of = Страница { $page } из { $pages }
print-preparing = Подготовка { $name } к печати
print-failed = { $name } не напечатан. Ваш текст не изменился.
print-quit-waiting = Text³ закроется, когда { $name } будет отправлен на принтер. Выйдите ещё раз, чтобы закрыть сейчас.
print-quit-waiting-export = Text³ закроется, когда { $pdf } будет сохранён. Выйдите ещё раз, чтобы закрыть сейчас без него.
pdf-export-title = Экспорт в PDF
pdf-export-button = Экспортировать
pdf-export-selection = Только выделенное
pdf-exporting = Экспорт { $pdf }. Нажмите Esc, чтобы остановить.
pdf-exported = { $pdf } экспортирован
pdf-export-failed = { $pdf } не сохранён: { $reason }. Ваш текст не изменён. Выберите другое место и попробуйте снова.
pdf-export-tab-closed = { $pdf } не экспортирован: его вкладка была закрыта.
pdf-reason-denied = в эту папку нельзя сохранять
pdf-reason-full = диск заполнен
pdf-reason-no-printer = принтер «Microsoft Print to PDF» отключён в компонентах Windows или не установлен
pdf-reason-printer = принтер «Microsoft Print to PDF» сообщил о проблеме с заданием
pdf-reason-other = системе не удалось записать PDF
pdf-reason-open = этот файл открыт в Text³
pdf-export-in-use = { $pdf } используется другим приложением, поэтому он не заменён. Новый PDF — { $kept }.
pdf-export-appeared = Во время экспорта появился файл { $pdf }, поэтому он не заменён. Новый PDF — { $kept }.
goto-anything-moved = Это сочетание клавиш теперь печатает. «Перейти к чему угодно» — { $shortcut }.
macos-local-network-usage = Позволяет окну печати находить принтеры в вашей локальной сети. Text³ больше ни для чего это не использует.

# Toolbar (#548)
view-toolbar = Панель инструментов
menu-show = Показать
settings-tab-toolbar = Панель инструментов
settings-toolbar-show = Показывать панель инструментов
settings-toolbar-items = Элементы панели инструментов
settings-toolbar-move-up = Вверх
settings-toolbar-move-down = Вниз
settings-toolbar-remove = Удалить
settings-toolbar-add-command = Добавить команду…
settings-toolbar-add-separator = Добавить разделитель
settings-toolbar-reset = Восстановить по умолчанию
settings-toolbar-hint = Команды добавляются после выбранного элемента. Перетаскивайте элементы, чтобы изменить порядок.
settings-toolbar-separator = Разделитель
settings-toolbar-empty = На панели инструментов нет элементов. Добавьте команду или восстановите набор по умолчанию.
settings-toolbar-moved = { $command }, позиция { $position } из { $count }
toolbar-customize = Настроить панель инструментов…
toolbar-hide = Скрыть панель инструментов
toolbar-remove-item = Убрать с панели инструментов
toolbar-more = Другие команды панели инструментов
a11y-toolbar = Панель инструментов
palette-add-to-toolbar = Выберите команду для добавления на панель инструментов
palette-on-toolbar = На панели инструментов

# Toolbar appearance (#780)
toolbar-display = Показывать
toolbar-icons-only = Только значки
toolbar-icons-text = Значки и текст
toolbar-text-only = Только текст
toolbar-icon-size = Размер значков
toolbar-icon-small = Маленький
toolbar-icon-large = Большой
toolbar-change-icon = Изменить значок…
toolbar-reset-icon = Сбросить значок

# Change marks against the committed version (#466)
tools-compare-committed = Сравнить с закоммиченной версией
compare-committed-label = Закоммиченная версия
edit-next-change = Следующее изменение
edit-prev-change = Предыдущее изменение
edit-stage-change = Добавить изменение в индекс
edit-discard-change = Отменить изменение
change-staged = Изменение { $index } из { $total } добавлено в индекс.
change-staged-unsaved = Изменение { $index } из { $total } добавлено в индекс из текста в редакторе (ещё не сохранён).
change-discarded = Изменение { $index } из { $total } отменено.
change-already-staged = Изменение { $index } уже в индексе.
change-none-here = У курсора нет изменения.
change-err-no-git = Git не найден. Ничего не изменено.
change-err-locked = Git занят другой операцией (index.lock). Повторите попытку чуть позже.
change-err-conflict = В этом файле есть конфликты слияния. Сначала разрешите их.
change-err-failed = Не удалось добавить изменение в индекс: { $reason }. Ваш текст не изменён.
change-err-encoding = В индекс можно добавлять только файлы UTF-8. Ничего не изменено.
settings-change-marks = Отмечать изменённые строки на полях
change-added = Изменение { $index } из { $total }, { $count ->
    [1] строка { $first }
   *[other] строки { $first }–{ $last }
    }, добавлено
change-changed = Изменение { $index } из { $total }, { $count ->
    [1] строка { $first }
   *[other] строки { $first }–{ $last }
    }, изменено
change-deleted = Изменение { $index } из { $total }, удалено перед строкой { $line }
change-deleted-end = Изменение { $index } из { $total }, удалено в конце
change-none = Нет изменений с последнего коммита.
change-not-committed = У этого файла нет закоммиченной версии.
change-too-large = Файл слишком велик для отметок изменений.
compare-committed-unavailable = Не удалось начать чтение зафиксированной версии.
change-tip-added = Добавленная строка
change-tip-changed = Изменённая строка
change-tip-deleted = Удалённые строки выше
settings-keymode = Режим клавиш
settings-keymode-standard = Стандартный
settings-keymode-vim = Vim
view-vim-mode = Клавиши Vim
vim-mode-normal = ОБЫЧНЫЙ
vim-mode-insert = ВСТАВКА
vim-mode-visual = ВЫДЕЛЕНИЕ
vim-mode-visual-line = ВЫДЕЛЕНИЕ СТРОК
vim-announce-normal = Обычный режим
vim-announce-insert = Режим вставки
vim-announce-visual = Режим выделения
vim-announce-visual-line = Режим выделения строк
vim-too-large = Такое число создаст слишком много текста. Ничего не изменено.
vim-label-search = Поиск
vim-label-search-back = Поиск назад
vim-label-command = Командная строка
vim-not-found = Шаблон не найден: { $pattern }
vim-no-search = Нет предыдущего поиска
vim-not-a-command = Это не команда Text³: { $text }
vim-press-esc = Ничего не изменено. Нажмите Esc, чтобы продолжить.
vim-macro-not-kept = Макрос { $name } не записан: мышь, меню и поиск нельзя воспроизвести.
vim-macro-none-yet = Нет макроса для повтора.
vim-macro-missing = Макроса { $name } нет.
vim-macro-ended = Макрос остановлен: он выполнялся слишком долго или создал слишком много текста. Отмена вернёт всё назад.

# Extension packages, data only (#942). A package is a folder in the
# extensions folder; “package” and “extension” mean that, not a software
# update or a spelling dictionary.
extensions-open-folder = Открыть папку расширений
extensions-folder-failed = Не удалось открыть папку расширений: { $reason }
menu-extensions = Расширения
extensions-install-folder = Установить расширение из папки…
extensions-install-file = Установить расширение из файла…
extensions-file-filter = Архив расширения
extensions-manage = Управление расширениями…
extensions-use = Использовать расширения
extensions-none = Расширения не установлены.
extension-not-loaded = Не загружено: { $reason }
extension-remove = Удалить…
extension-remove-name = Удалить «{ $name }»…
extension-install-title = Установить «{ $name }»?
extension-replace-title = Заменить «{ $name }»?
extension-install-version = Версия { $version }
extension-install-author = Автор: { $author }
extension-install-description = Описание: { $description }
extension-install-contents = Языки: { $languages }, темы: { $themes }, рецепты: { $recipes }
extension-install-data-only = Содержит только данные. Код не выполняется.
extension-install-commands = Команды: { $names }
extension-command-name = «{ $name }»
extension-code-unavailable = Эта версия Text³ не выполняет код расширений, поэтому команды расширения недоступны.
extension-install-hash = SHA-256
extension-replace-installed = Установлено: версия { $version }
extension-replace-new = Новое: версия { $version }
extension-replace-note = Установленные файлы будут удалены.
extension-replace-unreadable = Установленную версию невозможно прочитать.
extension-install-confirm = Установить
extension-replace-confirm = Заменить
extension-installed = Расширение установлено: { $name }
extension-preparing = Проверка расширения…
extension-same = Это расширение уже установлено.
extension-install-failed = Не установлено: { $reason }. Ничего не изменено.
extension-error-archive = архив повреждён или не читается
extension-error-entry = «{ $file }»: недопустимый путь
extension-error-duplicate = «{ $file }» встречается дважды
extension-error-archive-size = архив распаковывается в слишком большой объём данных
extension-error-write = не удалось записать файлы
extension-error-changed = установленное расширение изменилось после показа диалогового окна
extension-error-read = не удалось прочитать файлы
extension-what-mb = МБ
extension-error-package = { $package }: { $reason }
extension-error-manifest = package.toml отсутствует или недействителен
extension-error-id = имя папки может содержать только a-z, 0-9 и «-», не более 32 символов
extension-error-file-id = имя файла может содержать только a-z, 0-9 и «-», не более 32 символов
extension-error-limit = больше { $max } { $what }
extension-what-packages = пакетов
extension-what-files = файлов
extension-error-link = «{ $file }» — ссылка; ссылки не открываются
extension-error-recipe = { $file } не является текстом UTF-8 размером не более { $max } КБ
extension-error-module = файл { $file } отсутствует или больше { $max } МБ
extension-error-wasm = { $file } не является модулем WebAssembly
extension-error-api = package.toml запрашивает «api», которого нет в этой версии Text³
extension-error-commands = для команд нужны «api = 1», ключи от «command.1» до «command.16» с названием от 1 до 40 символов без кавычек у каждого и файл { $file }
extension-error-clash = «{ $name }» уже используется; этот не загружен
extension-error-claimed = «{ $name }» использует типы файлов, которые уже обрабатывает встроенный язык; этот не загружен
extension-error-more = и ещё проблем: { $count }
tools-run-extension-command = Выполнить команду расширения…
extension-command-entry = Расширение «{ $package }»: { $command }
extension-command-hint = Выберите команду расширения
extension-command-none = Нет команд расширений. Установите расширение, в котором они есть.
extension-command-done = { $name }: выполнено.
extension-command-failed = { $name }: не выполнено: { $reason }. Ваш текст не изменён.
extension-command-message = { $name }: изменений нет. Сообщение расширения: { $message }
extension-command-stale = Пока выполнялась команда { $name }, сменилась вкладка или изменился текст. Ваш текст не изменён.
extension-command-dialog = Когда команда { $name } завершилась, был открыт диалог. Ваш текст не изменён.
extension-reason-limit = требуется больше времени или памяти, чем разрешено расширению
extension-reason-input = текст больше { $max } МБ
extension-reason-result = результат слишком большой
extension-reason-code = не удалось выполнить код
extension-reason-changed = файлы изменились; выберите команду снова
extension-reason-encoding = этот файл не в UTF-8
extension-reason-cancelled = команда отменена
extension-reason-gone = расширение отключено или удалено
extension-turned-off = Расширение «{ $name }» отключено после трёх превышений ограничения. Включить его можно в «Настройки › Расширения».
extension-install-code = Содержит код: { $count ->
        [one] { $count } текстовая команда
        [few] { $count } текстовые команды
        [many] { $count } текстовых команд
       *[other] { $count } текстовой команды
    }. Код получает только текст, для которого вы его запускаете, и несколько сведений о нём (язык, конец строки, ширина табуляции). У него нет доступа к вашим файлам и сети.
extension-what-recipe-mb = МБ файлов рецептов

settings-icons = Значки
settings-icons-default = Text³ (по умолчанию)
icon-pack-error-size = Набор значков «{ $name }» больше { $max } КБ; используются встроенные значки
icon-pack-error-encoding = Набор значков «{ $name }» не является текстом UTF-8; используются встроенные значки
icon-pack-error-read = Не удалось прочитать набор значков «{ $name }»: { $reason }
icon-pack-skipped = Набор значков «{ $name }»: не используется { $count }, вместо них рисуются встроенные значки. Первая проблема в строке { $line }: { $reason }
icon-pack-why-syntax = не понято
icon-pack-why-range = число вне диапазона от -2 до 18 (радиус круга от 0,1 до 10)
icon-pack-why-size = слишком много сегментов или точек
icon-pack-why-duplicate = значок определён дважды
icon-pack-why-many = читаются только первые 200 значков

# Recipes (#956)
menu-recipes = Рецепты
tools-run-recipe = Запустить рецепт…
tools-open-recipes-folder = Открыть папку рецептов
recipe-palette-entry = Рецепт: { $name }
recipe-pick-hint = Выберите рецепт для запуска
recipe-pick-none = Рецептов пока нет. Положите файлы .t3recipe.json в папку рецептов (Инструменты › Рецепты › Открыть папку рецептов).
recipe-error-step-failed = Шаг { $n } ({ $action }) не выполнен: { $reason }. Ваш текст не изменён.
recipe-error-unknown-step = Этот рецепт использует действие, которого нет в Text³ ({ $id }). Он не был запущен.
recipe-error-invalid = Этот файл рецепта недействителен. Ваш текст не изменён.
recipe-cancelled = Рецепт отменён. Ваш текст не изменён.
recipe-done = Рецепт выполнен. Шагов: { $count }. «Отменить» вернёт текст.
recipe-stale = Текст изменился во время выполнения рецепта. Ваш текст не изменён.
recipe-reason-too-large = результат больше 64 МБ
recipe-running = Выполняется { $name }…
recipe-preview-title = Предпросмотр: { $name }
recipe-preview-confirm = Применить рецепт
recipe-folder-failed = Не удалось открыть папку рецептов: { $reason }
recipe-loading = Поиск рецептов…
recipe-error-crashed = Рецепт неожиданно остановился. Ваш текст не изменён.
recipe-example-tidy-lines = Подчистить строки
recipe-example-unique-sorted = Уникальные отсортированные строки
recipe-example-base64-json = Декодировать Base64 в читаемый JSON
recipe-example-json-url = Сжать JSON для URL
recipe-example-spaces-lf = Пробелы и LF
recipe-example-label = { $name } (пример)
tools-copy-example-recipe = Копировать пример рецепта…
recipe-copy-hint = Выберите пример для копирования
recipe-copied = Скопировано в ваши рецепты: { $name }
recipe-copy-failed = Не удалось скопировать пример: { $reason }
tools-save-recipe = Сохранить последние действия как рецепт…
recipe-save-hint = Название рецепта
recipe-save-note = Шаги: { $steps }. Ваш рецепт с таким же названием будет заменён.
recipe-save-empty = Нечего сохранять. Сначала выполните действие из меню «Инструменты», например сортировку строк.
recipe-save-too-long = Можно сохранить не более { $max } действий. Ничего не сохранено.
recipe-save-full = Можно сохранить не более { $max } рецептов. Сначала удалите один.
recipe-saved = Рецепт сохранён: { $name }
recipe-save-failed = Не удалось сохранить рецепт: { $reason }
tools-new-recipe = Новый рецепт…
tools-edit-recipe = Изменить рецепт…
recipe-editor-title = Редактор рецептов
recipe-edit-hint = Выберите рецепт для изменения
recipe-steps = Шаги
recipe-add-step = Добавить шаг…
recipe-no-steps = Шагов пока нет. Добавьте шаг.
recipe-step-remove-empty = Удалить пустые строки
recipe-step-reverse = Обратить порядок строк
recipe-name-taken = Рецепт с таким названием уже есть.
settings-editor-example-recipes = Показывать примеры рецептов
save-cut-title = Сохранение { $name } не завершилось
save-cut-incomplete = Файл может быть неполным.
save-cut-missing = Файла больше нет на диске.
save-cut-unchecked = Text³ сейчас не может прочитать файл, поэтому он может быть неполным.
save-cut-kept = Text³ сохранил копию текста, который был в файле до этого сохранения ({ $date }).
save-cut-newer = Ваш более новый несохранённый текст тоже восстановлен, во вкладке этого файла.
save-cut-stays = Копия остаётся, пока вы её не удалите.
save-cut-bad-copy = Text³ не может прочитать копию прежнего текста.
save-cut-open = Открыть старый текст
save-cut-later = Позже
save-cut-delete = Удалить старый текст
save-cut-tab = { $name } (старый текст)
save-cut-conflict-body = Последнее сохранение этого файла не завершилось. Перезапись заменит его нынешнее содержимое.
save-cut-delete-failed = Не удалось удалить старый текст: { $reason }
error-file-dialog-unavailable = Не найдено диалоговое окно выбора файла. Установите xdg-desktop-portal-gtk или zenity; ваши изменения остаются открытыми.
