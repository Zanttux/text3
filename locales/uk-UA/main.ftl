# Machine translation by Claude (AI); review by a native speaker required before release.
app-name = Text³
menu-file = Файл
file-open = Відкрити…
file-save = Зберегти
status-tabs = { $count ->
    [one] { $count } вкладка
    [few] { $count } вкладки
    [many] { $count } вкладок
   *[other] { $count } вкладки
    }
error-open = Не вдалося відкрити { $name }.
menu-edit = Редагування
file-new = Нова вкладка
file-save-as = Зберегти як…
edit-undo = Скасувати
edit-redo = Повторити
edit-select-all = Виділити все
untitled = Без назви
window-title = { $dirty ->
    [yes] ● { $name } — Text³
   *[no] { $name } — Text³
    }
status-position = Рядок { $line }, стовпець { $column }
status-selections = { $count ->
    [one] { $count } виділення
    [few] { $count } виділення
    [many] { $count } виділень
   *[other] { $count } виділення
    }
status-saved = Збережено: { $name }
encoding-utf8 = UTF-8
encoding-utf8-bom = UTF-8 з BOM
encoding-utf16le = UTF-16 LE
encoding-utf16be = UTF-16 BE
line-ending-lf = LF
line-ending-crlf = CRLF
line-ending-cr = CR
line-ending-mixed = Змішані закінчення рядків
editor-accessible-name = Текстовий редактор
button-save = Зберегти
button-dont-save = Не зберігати
button-cancel = Скасувати
button-apply = Застосувати
button-ok = OK
button-overwrite = Перезаписати
button-save-as = Зберегти як…
dialog-unsaved-title = Зберегти зміни в { $name }?
dialog-unsaved-body = Якщо не зберегти зміни, їх буде втрачено.
dialog-conflict-title = Файл { $name } змінено на диску
dialog-conflict-body = Інша програма змінила цей файл після того, як ви його відкрили. Перезапис замінить ці зміни.
dialog-readonly-title = Файл { $name } доступний лише для читання
dialog-readonly-body = Збережіть копію під іншою назвою.
error-open-encoding = { $name } не є текстом у UTF-8 чи UTF-16. Файл не відкрито, тому його вміст не змінено. Щоб вибрати кодування, скористайтеся Файл > Відкрити знову з кодуванням.
error-save = Не вдалося зберегти { $name }: { $reason }
menu-window = Вікно
edit-cut = Вирізати
edit-copy = Копіювати
edit-paste = Вставити
app-quit = Вийти з Text³
app-hide = Сховати Text³
app-hide-others = Сховати інші
app-show-all = Показати все
window-minimize = Згорнути
window-zoom = Масштабувати
status-recovered = Відновлено незбережені зміни з попереднього сеансу
status-recovery-failed = Не вдалося зберегти резервну копію: { $reason }
status-hot-exit-failed = Не вдалося зберегти незбережені зміни до наступного запуску ({ $reason }); натомість буде поставлено запитання.
status-hot-exit-too-large = { $name } завеликий, щоб зберегти його до наступного запуску; натомість буде поставлено запитання.
end-session-saving = Збереження незбережених змін до наступного запуску
quit-waiting-unsaved = Text³ закриється, коли незбережені зміни буде збережено до наступного запуску.
quit-waiting-history = Text³ закриється, коли { $name } потрапить до локальної історії. Вийдіть ще раз, щоб закрити зараз.
quit-waiting-history-clear = Text³ закриється, коли локальну історію буде очищено. Вийдіть ще раз, щоб закрити зараз.
status-restored-changed = { $name } змінився на диску після того, як ваші незбережені зміни були запам’ятовані. Ваш текст у вкладці; файл не змінено.
status-restored-missing = { $name } більше немає на диску. Незбережений текст залишається у вкладці; під час збереження файл буде створено знову.
edit-duplicate-line = Дублювати рядок
edit-delete-line = Видалити рядок
edit-join-lines = Об’єднати рядки
edit-move-line-up = Перемістити рядок вгору
edit-move-line-down = Перемістити рядок вниз
file-close-tab = Закрити вкладку
file-reopen-tab = Відкрити закриту вкладку
window-next-tab = Наступна вкладка
window-prev-tab = Попередня вкладка
tab-close = Закрити вкладку
tab-missing-on-disk = Не знайдено на диску
tab-read-only = Лише читання
# Tooltip and accessible name of the arrow buttons at the left of the tab row.
# They scroll the row; they do not switch to another tab.
tabs-scroll-left = Прокрутити вкладки ліворуч
tabs-scroll-right = Прокрутити вкладки праворуч
edit-find = Знайти…
edit-find-next = Знайти наступне
edit-find-prev = Знайти попереднє
edit-replace = Замінити…
find-placeholder = Знайти
replace-placeholder = Замінити на
find-match-case = З урахуванням регістру
find-whole-word = Ціле слово
find-regex = Регулярний вираз
find-no-results = Немає результатів
find-count = { $total ->
    [one] { $total } збіг
    [few] { $total } збіги
    [many] { $total } збігів
   *[other] { $total } збігу
    }
find-count-current = { $current } з { $total }
find-prev = Попередній збіг
find-next = Наступний збіг
find-close = Закрити пошук
folder-close = Закрити пошук у теці
replace-one = Замінити
replace-all = Замінити все
status-replaced = { $count ->
    [one] Замінено { $count } збіг
    [few] Замінено { $count } збіги
    [many] Замінено { $count } збігів
   *[other] Замінено { $count } збігу
    }
language-plain = Звичайний текст
menu-view = Вигляд
app-settings = Налаштування…
menu-zoom = Масштаб
view-zoom-in = Збільшити
view-zoom-out = Зменшити
view-zoom-reset = Фактичний розмір
settings-title = Налаштування
settings-font-size = Розмір шрифту
settings-font-size-value = { $size } пт
settings-tab-width = Ширина табуляції
settings-insert-spaces = Вставляти пробіли при натисканні Tab
settings-theme = Тема
settings-theme-system = Як у системі
settings-theme-system-detail = Відповідає системним налаштуванням світлої, темної теми та високої контрастності.
settings-theme-open-folder = Відкрити теку тем
settings-theme-import = Імпорт теми…
settings-theme-import-hint = Виберіть .tmTheme із TextMate або кольорову тему VS Code (.json). Її один раз перетворять на файл .theme у теці тем.
settings-theme-import-done = Імпортовано як { $file }. Кольорів: { $colours }. Невикористаних налаштувань: { $dropped }.
settings-theme-import-failed = Не вдалося імпортувати { $name }: { $reason }
settings-theme-import-too-large = Файл більший за 1 МіБ.
settings-theme-import-invalid = Файл не є ні .tmTheme із TextMate, ні кольоровою темою VS Code.
settings-theme-import-no-colours = У темі немає кольорів, які може використати Text³.
settings-theme-import-no-folder = Теки налаштувань немає.
# Settings › Appearance check box. The arrows scroll the row of open-file tabs sideways.
settings-tab-scroll-arrows = Показувати стрілки для прокручування вкладок
settings-tab-scroll-arrows-detail = Стрілки з’являються ліворуч від вкладок, коли не всі вкладки вміщуються.
settings-theme-folder-failed = Не вдалося відкрити теку тем: { $reason }
settings-theme-light = Світле
settings-theme-dark = Темне
settings-restore-session = Відкривати файли з попереднього сеансу
settings-hot-exit = Запам’ятовувати незбережені зміни під час виходу
settings-hot-exit-detail = Вихід без запитань про кожну незбережену вкладку. Незбережені та безіменні вкладки повернуться зі своїм текстом під час наступного запуску, навіть якщо відкриття файлів із попереднього сеансу вимкнено. Під час закриття окремої вкладки запитання й надалі ставиться.
settings-auto-save = Зберігати файли автоматично
settings-auto-save-detail = Зберігає файл, який уже має назву, коли ви залишаєте його вкладку або вікно, а також після короткої паузи під час введення. Файл, змінений на диску, ніколи не замінюється.
settings-language = Мова
settings-language-system = Як у системі
settings-language-note = Зміна мови набуде чинності після перезапуску Text³.
settings-save-failed = Не вдалося зберегти налаштування: { $reason }
tools-export-settings = Експортувати налаштування…
tools-import-settings = Імпортувати налаштування…
settings-file-filter = Налаштування Text³
settings-exported = Налаштування експортовано.
settings-exported-macros = Налаштування експортовано. Макроси містять текст, введений під час їх запису.
settings-export-failed = Налаштування не експортовано: { $reason }
settings-import-failed = Налаштування не імпортовано: { $reason }
settings-import-other = файл пошкоджено або це не експортований файл налаштувань
settings-import-newer = файл експортовано новішою версією Text³
settings-import-macros-full = макросів стало б забагато
settings-import-same = Ці налаштування вже використовуються.
settings-import-title = Імпортувати налаштування?
settings-import-button = Імпортувати
settings-import-changes = Зміниться налаштувань: { $count }
settings-import-change = { $name }: { $old } → { $new }
settings-import-more = і ще { $count }
settings-import-shortcuts = Зміниться сполучень клавіш: { $count }
settings-import-themes = Теми: додається { $added }, замінюється { $replaced }
settings-import-languages = Мови: додається { $added }, замінюється { $replaced }
settings-import-recipes = Рецепти: додається { $added }, замінюється { $replaced }
settings-import-macros = Макроси: додається { $added }, замінюється { $replaced }
settings-import-note = Нічого не видаляється. Файл містить лише дані. Код не виконується.
settings-import-backup = Поточні налаштування спершу зберігаються у { $file }. Щоб повернутися, імпортуйте цей файл. Додані елементи залишаться.
settings-import-no-backup = не вдалося спершу зберегти поточні налаштування: { $reason }
settings-import-left = { $reason }. Уже змінено: { $items }
settings-imported = Налаштування імпортовано.
settings-value-on = Увімк.
settings-value-off = Вимк.
view-command-palette = Палітра команд…
palette-placeholder = Введіть команду
view-markdown-source = Вихідний текст Markdown
view-markdown-split = Вихідний текст і перегляд Markdown
view-markdown-preview = Перегляд Markdown
preview-too-large = Документ завеликий для попереднього перегляду.
preview-mermaid-unsupported-type = Цей тип діаграм не підтримується; показано вихідний текст.
preview-mermaid-unsupported-syntax = Діаграма містить синтаксис, який неможливо намалювати; показано вихідний текст.
preview-mermaid-too-large = Діаграма завелика для відображення; показано вихідний текст.
menu-tools = Інструменти
menu-encoding = Кодування
menu-format = Форматування й перевірка
menu-clean-lines = Сортування й очищення рядків
menu-case = Регістр літер
menu-convert = Перетворити
menu-line-endings = Кінці рядків
menu-indentation = Відступи
menu-compare = Порівняння
menu-macros = Макроси
menu-folding = Згортання
menu-panes = Панелі
menu-lines = Рядки
menu-cursors = Кілька курсорів
menu-record-macro = Записати макрос
menu-stop-macro = Зупинити запис макросу
menu-line-ending-lf = LF (Unix/macOS)
menu-line-ending-crlf = CRLF (Windows)
tools-json-validate = Перевірити JSON
tools-json-format = Форматувати JSON
tools-json-minify = Стиснути JSON
tools-sort-lines = Сортувати рядки
tools-sort-lines-desc = Сортувати рядки за спаданням
tools-sort-lines-natural = Сортувати рядки в природному порядку
tools-sort-lines-ignoring-case = Сортувати рядки без урахування регістру
tools-unique-lines = Видалити повторювані рядки
tools-trim-trailing = Видалити пробіли в кінці рядків
tools-upper-case = Верхній регістр
tools-lower-case = Нижній регістр
tools-title-case = Кожне слово з великої
# The next five are written in the style they name, in every language.
tools-camel-case = camelCase
tools-pascal-case = PascalCase
tools-snake-case = snake_case
tools-kebab-case = kebab-case
tools-constant-case = CONSTANT_CASE
tools-base64-encode = Кодувати Base64
tools-base64-decode = Декодувати Base64
tools-url-encode = Кодувати URL
tools-url-decode = Декодувати URL
tools-timestamp-utc = Перетворити мітку часу (UTC)
tools-timestamp-local = Перетворити мітку часу (місцевий)
tools-uuid-insert = Вставити UUID
tools-base64-error = Недійсний Base64: неочікуваний символ на позиції { $position }
tools-base64-not-text = Декодований Base64 не є текстом UTF-8
tools-url-error = Недійсне відсоткове кодування на позиції { $position }
tools-timestamp-error = Це не мітка часу Unix і не дата ISO 8601
tools-convert-partial = { $count ->
    [one] Не вдалося перетворити 1 виділення; нічого не змінено
   *[other] Не вдалося перетворити виділення: { $count }; нічого не змінено
}
tools-too-large = Виділення завелике для перетворення (ліміт 10 МБ)
tools-timestamp-done = Перетворено з використанням: { $zone }
tools-zone-local = місцевий час (UTC{ $offset })
tools-to-lf = Перетворити закінчення рядків на LF
tools-to-crlf = Перетворити закінчення рядків на CRLF
tools-indent-default = Типові відступи
tools-indent-spaces = Відступи пробілами
tools-indent-tabs = Відступи табуляцією
tools-indent-width-2 = Ширина табуляції: 2
tools-indent-width-4 = Ширина табуляції: 4
tools-indent-width-8 = Ширина табуляції: 8
tools-indent-to-spaces = Перетворити відступи на пробіли
tools-indent-to-tabs = Перетворити відступи на табуляцію
tools-indent-settings = Налаштування відступів…
tools-choose-language = Вибрати мову синтаксису…
tools-open-link = Відкрити посилання…
tools-json-valid = JSON коректний
tools-done = Готово. Команда «Скасувати» поверне зміни.
tools-no-change = Нічого змінювати
tools-json-error = Некоректний JSON у рядку { $line }, стовпці { $column }: { $reason }
json-reason-unterminated-string = незакритий рядок
json-reason-invalid-u-escape = некоректна escape-послідовність \u
json-reason-invalid-escape = некоректна escape-послідовність
json-reason-control-character-in-string = керівний символ у рядку
json-reason-invalid-number = некоректне число
json-reason-unexpected-character = неочікуваний символ
json-reason-unexpected-content-after-the-value = неочікуваний вміст після значення
json-reason-unexpected-comma = неочікувана кома
json-reason-expected-a-string-key = очікувався рядковий ключ
json-reason-expected = очікувалося ':'
json-reason-expected-or-a-closing-bracket = очікувалася ',' або закривна дужка
json-reason-expected-a-value = очікувалося значення
json-reason-empty-document = порожній документ
json-reason-unexpected-end-of-input = неочікуваний кінець даних
json-reason-too-deeply-nested-to-format = надто глибока вкладеність для форматування
tools-compare = Порівняти з…
compare-need-two = Відкрийте ще одну вкладку для порівняння.
compare-pick-placeholder = Порівняти { $name } з
compare-count = { $count ->
    [0] Відмінностей немає
    [one] { $count } зміна
    [few] { $count } зміни
    [many] { $count } змін
   *[other] { $count } зміни
    }
compare-to-left = Скопіювати цю зміну ліворуч
compare-to-right = Скопіювати цю зміну праворуч
compare-stale = Документ змінився під час порівняння. Порівняння оновлено; спробуйте ще раз.
view-structured = Структурований вигляд (CSV, JSON, XML, YAML)
csv-delimiter = Роздільник
csv-delimiter-comma = Кома
csv-delimiter-semicolon = Крапка з комою
csv-delimiter-tab = Табуляція
csv-delimiter-pipe = Вертикальна риска
csv-rows = { $count ->
    [one] { $count } рядок
    [few] { $count } рядки
    [many] { $count } рядків
   *[other] { $count } рядка
    }
csv-unterminated = Незакрита лапка, починаючи з рядка { $line }
csv-truncated = Показано перші 200 000 рядків
csv-edit-cell = Редагувати клітинку
csv-insert-row-below = Вставити рядок нижче
csv-delete-row = Видалити рядок
csv-read-only = Файл лише для читання: таблицю не можна редагувати
json-more = … ще { $count }
json-edit-value = Редагувати значення
json-rename-key = Перейменувати ключ
json-add-after = Додати після
json-add-inside = Додати всередину
json-delete-node = Видалити
json-read-only = Файл лише для читання: дерево не можна редагувати
json-invalid-value = Неприпустиме значення JSON
json-duplicate-key = В об’єкті вже є ключ із такою назвою
xml-edit-value = Редагувати значення
xml-edit-text = Редагувати текст
xml-rename = Перейменувати
xml-add-attribute = Додати атрибут
xml-add-child = Додати дочірній елемент
xml-add-after = Додати після
xml-delete = Видалити
xml-invalid-name = Неприпустиме ім’я XML
xml-duplicate-attribute = Елемент уже має атрибут із такою назвою
xml-not-well-formed = Ця зміна зробить XML неприпустимим
yaml-not-preserved = Ця зміна зачепила б інші частини YAML
yaml-key-too-long = Ключ може містити не більше 1024 символів
yaml-read-only-flow = Стиль flow (запис у дужках) поки не можна редагувати в дереві
yaml-read-only-anchor = Значення з якорем (&) не можна редагувати в дереві
yaml-read-only-tag = Значення з тегом (!) не можна редагувати в дереві
yaml-read-only-alias = Псевдоніми (*) не можна редагувати в дереві
yaml-read-only-block-scalar = Текстові блоки (| або >) поки не можна редагувати в дереві
yaml-read-only-complex-key = Складені ключі не можна редагувати в дереві
yaml-read-only-document = У дереві можна редагувати лише перший документ
yaml-read-only-layout = Цей запис ділить рядки з іншим вмістом, тому його не можна змінити тут
yaml-read-only-only-child = Єдиний запис не можна видалити
dialog-open-link-title = Відкрити це посилання у веббраузері?
dialog-open-mail-title = Відкрити цю адресу в поштовій програмі?
dialog-open-link-host = Веде на: { $host }
button-open = Відкрити
link-blocked = Посилання такого типу не відкриваються з міркувань безпеки.
open-link-none = Біля курсора немає вебадреси чи адреси пошти.
link-not-found = Пов’язаний файл не знайдено: { $target }
enc-windows-1252 = Західноєвропейське
enc-iso-8859-15 = Західноєвропейське
enc-windows-1250 = Центральноєвропейське
enc-iso-8859-2 = Центральноєвропейське
enc-windows-1251 = Кирилиця
enc-koi8-r = Кирилиця
enc-windows-1253 = Грецьке
enc-windows-1254 = Турецьке
enc-windows-1255 = Іврит
enc-windows-1256 = Арабське
enc-windows-1257 = Балтійське
enc-windows-874 = Тайське
enc-shift_jis = Японське
enc-euc-jp = Японське
enc-gb18030 = Китайське спрощене
enc-big5 = Китайське традиційне
enc-euc-kr = Корейське
file-reopen-encoding = Відкрити знову з кодуванням…
file-save-encoding = Зберегти з кодуванням…
encoding-reopen-title = Відкрити знову з кодуванням
encoding-save-title = Зберегти з кодуванням
encoding-not-exact = Це кодування не може відкрити файл без його зміни: { $reason }
encoding-unencodable = «{ $character }» неможливо зберегти в кодуванні { $encoding }. Виберіть інше кодування або змініть текст; нічого не записано.
encoding-save-first = Збережіть або скасуйте зміни, перш ніж відкривати файл з іншим кодуванням.
image-remote = Віддалені зображення не завантажуються.
image-blocked = Показуються лише зображення з теки цього документа.
image-unsupported = Непідтримуваний формат зображення.
image-too-large = Зображення завелике для показу.
image-unreadable = Не вдалося прочитати зображення.
settings-theme-high-contrast = Висока контрастність, темна
settings-theme-high-contrast-light = Висока контрастність, світла
view-fold = Згорнути
view-unfold = Розгорнути
view-unfold-all = Розгорнути все
settings-shortcuts = Сполучення клавіш
settings-keymap-preset = Набір
settings-keymap-default = Text³
settings-keymap-notepadpp = Notepad++
settings-shortcut-change = Змінити
settings-shortcut-reset = Скинути
settings-shortcut-press = Натисніть сполучення клавіш… (Esc — скасувати)
settings-shortcut-moved = Сполучення перенесено з:
edit-find-in-folder = Знайти в теці…
folder-search-placeholder = Знайти в теці
folder-search-ignored = Шукати в ігнорованих файлах
folder-search-ignored-detail = Шукає також у тому, що вказано в .gitignore, і в теках збірки, як-от target. Приховані файли й далі пропускаються.
folder-search-ignored-count = Ігноровані об’єкти без пошуку: { $count }
folder-search-run = Шукати
folder-search-stop = Зупинити
folder-search-no-folder = Вибрати теку
folder-search-summary = { $count ->
    [one] { $count } збіг
    [few] { $count } збіги
    [many] { $count } збігів
   *[other] { $count } збігу
    } у { $files ->
    [one] { $files } файлі
    [few] { $files } файлах
    [many] { $files } файлах
   *[other] { $files } файла
    }
app-check-updates = Перевірити оновлення…
update-checking = Перевірка оновлень…
update-up-to-date = Text³ { $version } — найновіша версія.
update-no-releases = Випуски Text³ ще не опубліковано.
update-failed = Не вдалося перевірити оновлення: { $reason }
update-invalid = неочікувана відповідь
update-available-title = Доступна версія Text³ { $version }
update-available-body = Відкрийте сторінку завантаження, щоб отримати її. Text³ нічого не завантажує й не встановлює самостійно.
update-open-page = Відкрити сторінку завантаження
update-later = Пізніше
settings-check-updates = Перевіряти оновлення
settings-check-updates-detail = Раз на день запитує в github.com найновішу збірку цього каналу. Більше нічого не надсилається.
first-run-check-updates = Перевіряти оновлення раз на день
first-run-check-updates-detail = Запитує в github.com останній випуск. Більше нічого не надсилається. Це можна змінити пізніше в Налаштування › Загальні.
first-run-check-updates-nightly-detail = Шукає нічні збірки, які створюються після кожної зміни й не тестуються як випуски. Раз на день звертається до github.com. Більше нічого не надсилається. Це можна змінити пізніше в Налаштування › Загальні.
settings-updates-off = Вимк.
settings-updates-stable = Стабільні випуски
settings-updates-nightly = Нічні збірки
settings-updates-nightly-detail = Нічні збірки створюються після кожної зміни й не тестуються як випуски. Раз на день звертається до github.com. Більше нічого не надсилається.
update-status-available = Доступна версія Text³ { $version }
update-status-nightly = Доступна новіша нічна збірка ({ $date })
update-nightly-title = Доступна новіша нічна збірка
update-nightly-body = Зібрано { $date }. Відкрийте сторінку завантаження, щоб отримати її. Text³ нічого не завантажує й не встановлює самостійно.
file-local-history = Локальна історія…
menu-local-history = Локальна історія
file-clear-history = Очистити локальну історію…
history-title = Локальна історія файлу { $name }
history-open = Відкрити
history-restore = Відновити
history-empty = Збережених версій ще немає. Під час кожного збереження зберігається копія.
history-unreadable = Не вдалося прочитати цю версію.
history-just-now = Щойно
history-minutes-ago = { $count ->
    [one] { $count } хвилину тому
    [few] { $count } хвилини тому
    [many] { $count } хвилин тому
   *[other] { $count } хвилини тому
    }
history-hours-ago = { $count ->
    [one] { $count } годину тому
    [few] { $count } години тому
    [many] { $count } годин тому
   *[other] { $count } години тому
    }
history-days-ago = { $count ->
    [one] { $count } день тому
    [few] { $count } дні тому
    [many] { $count } днів тому
   *[other] { $count } дня тому
    }
history-purge-title = Видалити всю локальну історію?
history-purge-body = Збережені копії всіх файлів буде видалено з цього комп’ютера. Самі файли не змінюються.
history-purge-confirm = Видалити історію
history-purged = Локальну історію видалено.
settings-local-history = Зберігати локальну історію збережених файлів
settings-local-history-detail = Зберігає до 50 версій кожного файлу протягом 30 днів, лише на цьому комп’ютері.
file-open-log = Відкрити в переглядачі журналів…
log-lines = { $count ->
    [one] { $count } рядок
    [few] { $count } рядки
    [many] { $count } рядків
   *[other] { $count } рядка
    }
log-indexing = Читання… { $percent } %
log-matches = { $count ->
    [one] { $count } відповідний рядок
    [few] { $count } відповідні рядки
    [many] { $count } відповідних рядків
   *[other] { $count } відповідного рядка
    }
log-filter-hint = Фільтрувати рядки
log-bad-pattern = Неприпустимий шаблон
log-follow = Стежити
log-opened-large = Файл { $name } завеликий, тому його відкрито лише для читання в переглядачі журналів.
tab-pin = Закріпити вкладку
tab-unpin = Відкріпити вкладку
edit-add-cursor-above = Додати курсор вище
edit-add-cursor-below = Додати курсор нижче
edit-add-cursors-to-line-ends = Додати курсори в кінці рядків
view-word-wrap = Перенесення слів
view-check-spelling = Перевіряти правопис
menu-go-to = Перехід
edit-next-spelling-error = Наступна помилка
edit-prev-spelling-error = Попередня помилка
spell-no-suggestions = Немає варіантів
spell-add = Додати до словника
spell-ignore = Пропускати в цьому документі
spell-no-errors = Помилок правопису немає.
spell-dictionary-add-failed = Не вдалося додати слово: { $error }. Збережені слова не змінилися. Перевірте файл особистого словника й повторіть спробу.
spell-search-paused = Пошук помилок правопису ще триває. Натисніть { $shortcut } ще раз, щоб продовжити.
spell-search-paused-no-shortcut = Пошук помилок правопису ще триває. Виберіть «{ $command }» ще раз, щоб продовжити.
spell-misspelled = Помилка: { $word }. Варіанти: { $suggestions }.
spell-misspelled-no-suggestions = Помилка: { $word }. Варіантів немає.
spell-needs-dictionary = Для перевірки правопису потрібен словник Hunspell. Установіть словник для своєї мови (наприклад hunspell-uk).
spell-needs-windows-language = Для перевірки орфографії потрібна мова Windows з перевіркою правопису. Додайте її в Настройки › Час і мова › Мова та регіон.
spell-unavailable = Перевірка правопису поки недоступна в цій системі.
settings-spelling-language = Мова правопису
settings-spelling-match = Автоматично (ваші мови)
view-minimap = Мінікарта
view-invisible-characters = Невидимі символи
status-invisibles-on = Невидимі символи показано.
status-invisibles-off = Невидимі символи приховано.
view-indent-guides = Лінії відступів
status-indent-guides-on = Лінії відступів показано.
status-indent-guides-off = Лінії відступів приховано.
view-column-guide = Лінія стовпця
status-wrap-on = Довгі рядки тепер переносяться за шириною вікна.
status-wrap-off = Довгі рядки більше не переносяться.
settings-word-wrap = Переносити довгі рядки
settings-minimap = Показувати мінікарту
settings-invisibles = Показувати невидимі символи
settings-indent-guides = Показувати лінії відступів
settings-indent-guides-detail = У файлах коду, конфігурації та даних.
settings-color-swatches = Показувати зразки кольорів
settings-column-guide = Показувати лінію стовпця
settings-guide-column = Стовпець лінії
settings-suggest-words = Пропонувати слова під час введення коду
settings-suggest-words-detail = Після трьох літер показує відповідні слова з відкритих вкладок і ключові слова мови. У Markdown і звичайному тексті використовуйте «Доповнити слово» в меню «Редагування».
settings-close-pairs = Автоматично закривати дужки й лапки
settings-close-pairs-detail = У файлах коду, конфігурації та даних. Також закриває теги HTML і XML. Якщо виділено текст, уведена дужка або лапка обрамляє його.
settings-mark-word = Позначати інші входження виділеного слова
edit-go-to-line = Перейти до рядка…
edit-go-to-heading = Перейти до заголовка…
edit-go-to-matching-bracket = Перейти до парної дужки
edit-select-inside-brackets = Виділити вміст дужок
bracket-no-match = Парну дужку не знайдено.
goto-line-hint = Рядок або рядок:стовпець
goto-line-note = { $count ->
    [one] У документі { $count } рядок.
    [few] У документі { $count } рядки.
    [many] У документі { $count } рядків.
   *[other] У документі { $count } рядка.
    }
goto-line-invalid = Введіть номер рядка, за потреби з :стовпець.
goto-heading-hint = Введіть текст для фільтрування заголовків
goto-heading-none = У цьому документі немає заголовків.
edit-goto-anything = Перейти до будь-чого…
goto-anything-hint = Назва файлу або :рядок, @символ, #текст
goto-anything-line = Перейти до рядка { $line }
goto-anything-open = відкрито
goto-anything-scanning = Пошук файлів у { $folder }…
goto-anything-scanned = Файлів у { $folder }: { $count }
goto-anything-ignored = Ігноровані об’єкти поза списком: { $count }
goto-anything-limit = Показано лише перші файли з { $folder } (не більше { $max }).
folder-search-no-access = Немає доступу до { $folder }. Виберіть папку, щоб шукати в ній.
folder-access-message = Виберіть { $folder }, щоб надати Text³ доступ до її файлів.
goto-anything-no-access = Немає доступу до { $folder }. Виберіть папку, щоб показати її файли.
folder-choose = Вибрати папку…
goto-anything-symbols-none = У цьому документі немає символів.
goto-anything-matches-none = У цьому документі немає збігів.
format-xml = XML
format-yaml = YAML
tools-tree-error = Некоректний { $format } у рядку { $line }, стовпці { $column }: { $reason }
edit-select-next-occurrence = Виділити наступне входження
tools-record-macro = Почати або зупинити запис макросу
tools-play-macro = Відтворити макрос
macro-recording = Записується макрос
macro-recorded = { $count ->
    [one] Макрос записано: { $count } крок.
    [few] Макрос записано: { $count } кроки.
    [many] Макрос записано: { $count } кроків.
   *[other] Макрос записано: { $count } кроку.
    }
tools-compare-saved = Порівняти зі збереженою версією
tools-compare-clipboard = Порівняти з буфером обміну
compare-saved-label = { $name } (на диску)
compare-clipboard-label = Буфер обміну
compare-saved-failed = Не вдалося прочитати збережений файл: { $reason }
compare-clipboard-empty = У буфері обміну немає тексту для порівняння.
error-save-disk-full = Файл { $name } не збережено: диск заповнений. Файл на диску не змінено, а ваш текст досі тут. Звільніть місце або скористайтеся командою «Зберегти як», щоб зберегти файл в іншому місці.
error-save-permission = Файл { $name } не збережено: у вас немає дозволу на запис у це місце. Файл на диску не змінено. Скористайтеся командою «Зберегти як», щоб зберегти файл в іншому місці.
error-save-read-only-volume = Файл { $name } не збережено: диск доступний лише для читання. Файл на диску не змінено. Скористайтеся командою «Зберегти як», щоб зберегти файл в іншому місці.
auto-save-refused = Не збережено автоматично: { $reason }
auto-save-changed = змінено на диску
auto-save-read-only = лише для читання
auto-save-disk-full = диск заповнено
auto-save-permission = немає дозволу на запис
auto-save-missing = більше немає на диску
auto-save-encoding = у { $encoding } немає одного із символів
disk-reloaded = Файл { $name } змінено на диску й завантажено заново. Команда «Скасувати» поверне все назад.
disk-changed = Змінено на диску
disk-unreadable = Не вдалося прочитати з диска
disk-gone = Більше немає на диску
disk-keep = Залишити мою версію
replace-preview-title = { $count ->
    [one] Замінити { $count } збіг?
    [few] Замінити { $count } збіги?
    [many] Замінити { $count } збігів?
   *[other] Замінити { $count } збігу?
    }
replace-preview-confirm = { $count ->
    [one] Замінити { $count }
    [few] Замінити { $count }
    [many] Замінити { $count }
   *[other] Замінити { $count }
    }
replace-preview-more = Показано лише перші 200 змінених рядків.
replace-preview-stale = Документ змінився; нічого не замінено. Виконайте «Замінити все» ще раз.
encoding-detected = Відкрито в кодуванні { $encoding } (визначено за вмістом файлу).
encoding-suggested = Запропоновано за вмістом файлу: { $encoding }. Перед відкриттям перевірте попередній перегляд.
app-about = Про Text³
menu-help = Довідка
app-help = Довідка Text³
app-keyboard-shortcuts = Сполучення клавіш
app-report-problem = Повідомити про проблему
about-version = Версія { $version }
about-license = Вільне ПЗ з відкритим кодом за ліцензією Mozilla Public License 2.0.
about-ai = Розробляється за допомогою ШІ (Claude від Anthropic) під керівництвом супровідника.
about-notices = Сторонні компоненти та їхні ліцензії перелічено у файлі THIRD_PARTY_NOTICES, що входить до кожного випуску.
about-source = Вихідний код і задачі на GitHub
about-privacy = Політика конфіденційності
about-sponsor = Підтримати Text³ на GitHub
about-support = Text³ безкоштовний, працює без інтернету, не показує реклами й не стежить за вами. Розробку фінансує спонсорство.
about-support-store = Text³ безкоштовний і працює без інтернету, без реклами та стеження.
about-star = Поставити зірку Text³ на GitHub
support-title = Підтримати Text³
support-sponsor = Спонсорувати на GitHub
support-star = Поставити зірку на GitHub
support-thanks = Дякуємо, що користуєтеся Text³.
support-done = Готово
support-dont-show = Більше не показувати
settings-support-note = Показувати нагадування про підтримку після оновлень
support-link-hint = Відкриває github.com у браузері
# The optional support purchase of the store builds. "Support" means backing
# the project, not technical help; do not write "donate". $price is the
# store's own price text, such as "4.99 €".
app-support = Підтримати Text³…
support-once = Покупка на підтримку — це разовий платіж. Вона необов’язкова й нічого не відкриває.
support-buy = Підтримати на { $price }
support-loading = Отримання цін із крамниці.
support-unreachable = Не вдалося зв’язатися з крамницею.
support-retry = Спробувати знову
support-disabled = Покупки на цьому пристрої вимкнено.
support-working = Очікування крамниці.
support-pending = Очікування схвалення.
support-failed = Покупка не відбулася.
support-bought = Дякуємо за підтримку.
tools-xml-validate = Перевірити XML
tools-yaml-validate = Перевірити YAML
tools-markup-valid = { $format } коректний
file-open-recent = Відкрити недавні…
file-save-all = Зберегти все
file-revert = Повернути збережену версію
recent-hint = Введіть текст, щоб відфільтрувати недавні файли
recent-none = Недавніх файлів поки немає.
revert-title = Скасувати зміни у файлі { $name }?
revert-body = Файл буде повторно завантажено з диска. Команда «Скасувати» поверне ваші зміни.
revert-confirm = Скасувати й перезавантажити
revert-done = Файл { $name } повторно завантажено з диска.
status-saved-all = { $count ->
    [0] Нічого зберігати.
    [one] Збережено { $count } файл.
    [few] Збережено { $count } файли.
    [many] Збережено { $count } файлів.
   *[other] Збережено { $count } файлу.
    }
edit-toggle-comment = Закоментувати/розкоментувати рядки
edit-complete-word = Доповнити слово
menu-bookmarks = Закладки
edit-toggle-bookmark = Перемкнути закладку
edit-next-bookmark = Наступна закладка
edit-prev-bookmark = Попередня закладка
edit-go-to-bookmark = Перейти до закладки…
edit-clear-bookmarks = Видалити закладки
bookmark-added = Закладку додано в рядку { $line }.
bookmark-removed = Закладку прибрано з рядка { $line }.
bookmark-wrapped-first = Перехід до першої закладки.
bookmark-wrapped-last = Перехід до останньої закладки.
bookmark-none = У цьому документі немає закладок.
bookmark-cleared = Закладки видалено.
bookmark-hint = Введіть текст, щоб відфільтрувати закладки
bookmark-line = Рядок { $line }
menu-markdown = Markdown
edit-md-bold = Жирний
edit-md-italic = Курсив
edit-md-code = Код у рядку
edit-md-link = Посилання
edit-md-heading = Заголовок
edit-md-bullet = Маркований список
edit-md-numbered = Нумерований список
edit-md-task = Список завдань
edit-md-quote = Цитата
md-heading-level = Заголовок рівня { $level }.
md-heading-removed = Заголовок прибрано.
edit-indent = Збільшити відступ рядків
edit-outdent = Зменшити відступ рядків
comment-unsupported = Цей тип файлів не підтримує рядкові коментарі.
completion-list = Підказки
completion-count = { $count ->
    [one] { $count } підказка
    [few] { $count } підказки
    [many] { $count } підказок
   *[other] { $count } підказки
    }
completion-none = Немає підказок
tab-close-others = Закрити інші вкладки
tab-close-all = Закрити всі вкладки
file-copy-path = Копіювати шлях до файлу
file-reveal-macos = Показати у Finder
file-reveal-windows = Показати у Провіднику
file-reveal-other = Показати у файловому менеджері
status-path-copied = Шлях до файлу скопійовано.
tabs-kept-unsaved = { $count ->
    [one] { $count } вкладку з незбереженими змінами залишено відкритою.
    [few] { $count } вкладки з незбереженими змінами залишено відкритими.
    [many] { $count } вкладок з незбереженими змінами залишено відкритими.
   *[other] { $count } вкладки з незбереженими змінами залишено відкритими.
    }
status-indent-tabs = Табуляція
status-indent-spaces = Пробіли: { $count }
find-searching = Пошук…
compare-ignore-whitespace = Ігнорувати пробіли
tools-compare-file = Порівняти з файлом…
compare-file-failed = Не вдалося порівняти з { $name }: { $reason }
cli-help =
    Використання:
      text3 [ФАЙЛ…]                 відкрити файли
      text3 ФАЙЛ:12:5               відкрити файл на рядку та стовпці
      text3 --wait ФАЙЛ             чекати, доки файли не буде закрито
      text3 -                       відкрити вивід іншої програми
      text3 --diff ЛІВИЙ ПРАВИЙ     порівняти два файли поруч
      text3 --version               показати версію
      text3 --help                  показати цю довідку
    Використовуйте -- перед назвами файлів, що починаються з дефіса.
input-too-large = Вхідні дані більші за { $size } МБ, тому їх не відкрито.
input-unreadable = Не вдалося прочитати вхідні дані як текст UTF-8 або UTF-16.
cli-unknown-option = Невідомий параметр { $option }.
cli-diff-needs-two = Для --diff потрібні два файли: text3 --diff ЛІВИЙ ПРАВИЙ
window-move-tab-left = Перемістити вкладку ліворуч
window-move-tab-right = Перемістити вкладку праворуч
edit-skip-occurrence = Перейти до наступного входження
edit-select-all-occurrences = Виділити всі входження
too-many-cursors = Потрібно було б понад 10 000 курсорів. Нічого не виділено.
no-word-at-cursor = Біля курсора немає слова.
edit-insert-at-cursors = Вставити текст або числа…
insert-at-cursors-hint = Текст або числа, як-от 1, 10+5, 001, 0x0A
insert-at-cursors-empty = Введіть текст або початкове число з необовʼязковим +кроком чи -кроком. Почніть з апострофа, щоб вставити число як текст.
insert-at-cursors-numbers = Вставить { $values } у { $count ->
        [one] 1 курсор
       *[other] курсорів: { $count }
    }
insert-at-cursors-text = Вставить «{ $text }» у { $count ->
        [one] 1 курсор
       *[other] курсорів: { $count }
    }
insert-at-cursors-below-zero = Послідовність опускається нижче 0 у курсорі { $n }. Зменште крок.
insert-at-cursors-too-large = Послідовність завелика у курсорі { $n }. Зменште початок або крок.
insert-at-cursors-nothing = Нічого не вставлено.
tools-play-macro-times = Відтворити макрос кілька разів…
macro-times-hint = Кількість повторів
macro-times-note = Від 1 до { $max }
macro-times-invalid = Введіть число від 1 до { $max }.
view-outline = Структура
view-distraction-free = Режим без відволікань
focus-mode-on = Режим без відволікань. Натисніть Esc, щоб вийти.
focus-mode-off = Режим без відволікань вимкнено
view-log-follow = Стежити за журналом
view-compare-ignore-whitespace = Ігнорувати пробіли при порівнянні
outline-empty = У цьому документі немає заголовків.
outline-close = Закрити структуру
folder-replace-placeholder = Замінити на
folder-replace-name = Замінити в теці на
folder-replace-run = Замінити у файлах…
replace-files-title = Замінити { $count ->
    [one] { $count } збіг
    [few] { $count } збіги
    [many] { $count } збігів
   *[other] { $count } збігу
    } у { $files ->
    [one] { $files } файлі
    [few] { $files } файлах
    [many] { $files } файлах
   *[other] { $files } файла
    }?
replace-files-body = Файли, відкриті у вкладці, змінюються там, і зміну можна скасувати; збережіть їх самостійно. Інші файли зберігаються одразу, а їхній попередній вміст зберігається в локальній історії, якщо її ввімкнено. Файл, який тим часом змінився на диску, пропускається.
replace-files-confirm = { $files ->
    [one] Замінити в { $files } файлі
    [few] Замінити в { $files } файлах
    [many] Замінити в { $files } файлах
   *[other] Замінити в { $files } файла
}
replace-files-no-history = Локальну історію вимкнено, тож файли, збережені зараз, не можна буде відновити.
replace-files-done = { $count ->
    [one] Замінено { $count } збіг
    [few] Замінено { $count } збіги
    [many] Замінено { $count } збігів
   *[other] Замінено { $count } збігу
    } у { $files ->
    [one] { $files } файлі
    [few] { $files } файлах
    [many] { $files } файлах
   *[other] { $files } файла
    } (відкрито у вкладках: { $open }, не збережено).
replace-files-failed = { $failed ->
    [one] { $failed } файл не змінено:
    [few] { $failed } файли не змінено; перший:
    [many] { $failed } файлів не змінено; перший:
   *[other] { $failed } файла не змінено; перший:
    } { $first }
image-outside = Це зображення розташоване поза текою документа.
image-allow = Показати зображення з цієї теки
cli-help-integration =
    Інтеграція з файловим менеджером (лише для поточного користувача):
      text3 --register            додати Text³ до «Відкрити за допомогою» (Linux, Windows)
      text3 --unregister          знову вилучити його
      text3 --default-apps[=plain,markdown,code,data,web]
                                  зробити Text³ типовим застосунком для цих файлів
cli-registered = Text³ додано до «Відкрити за допомогою». { $place }
cli-unregistered = Text³ вилучено з «Відкрити за допомогою».
cli-register-failed = Не вдалося змінити інтеграцію з файловим менеджером: { $reason }
cli-register-macos = У macOS нічого реєструвати не потрібно: щойно Text³.app опиниться в папці «Програми», Finder запропонує його в меню «Відкрити за допомогою».
cli-register-store-windows = Версії з Microsoft Store реєстрація не потрібна: Windows пропонує Text³ у меню «Відкрити за допомогою», а програми за замовчуванням вибираються в Настройки › Програми › Програми за замовчуванням.
cli-default-apps-set = Text³ тепер відкриває ці типи файлів: { $types }
cli-default-apps-unknown = Невідома група типів файлів: { $group }. Відомі групи: plain, markdown, code, data, web.
setup-title = Налаштування Text³
default-apps-title = Відкривати файли в Text³
default-apps-body = Text³ може бути застосунком, що відкриває ці файли подвійним клацанням. Це можна змінити пізніше в Налаштування › Загальні.
default-apps-body-windows = У Windows застосунки за замовчуванням ви обираєте самі: Text³ відкриє Параметри › Застосунки за замовчуванням, де ви оберете Text³ для кожного типу файлів.
default-apps-unavailable = Ця копія Text³ не може змінювати застосунки за замовчуванням: це портативна копія або в macOS її запущено не з Text³.app.
# Do not translate xdg-mime and xdg-utils (program and package names).
default-apps-unavailable-xdg = Text³ не може змінити типові програми: відсутня програма xdg-mime. Установіть пакет xdg-utils і знову відкрийте це вікно.
default-apps-stopped = Фонове завдання зупинилося.
default-apps-plain = Текст і журнали
default-apps-markdown = Markdown
default-apps-code = Вихідний код і скрипти
default-apps-data = Дані та конфігурація
default-apps-web = Вебсторінки та стилі
default-apps-is-default = уже Text³
default-apps-apply = Зробити Text³ типовим
default-apps-open-settings = Відкрити параметри Windows
default-apps-not-now = Не зараз
default-apps-close = Закрити
window-close = Закрити
default-apps-done = Text³ тепер відкриває вибрані типи файлів.
default-apps-settings-opened = Параметри Windows відкрито: оберіть Text³ для типів файлів, які він має відкривати.
default-apps-failed = Не вдалося змінити застосунки за замовчуванням: { $reason }
settings-default-apps = Застосунки за замовчуванням
settings-default-apps-button = Вибрати типи файлів…
settings-tab-general = Загальні
settings-tab-editor = Редактор
settings-tab-appearance = Оформлення
settings-shortcut-search = Пошук команд або клавіш
settings-font = Шрифт
settings-font-default = Вбудований моноширинний
settings-font-filter = Фільтр шрифтів
settings-font-none = Немає відповідних шрифтів
settings-font-count = { $count ->
    [one] { $count } шрифт
    [few] { $count } шрифти
    [many] { $count } шрифтів
   *[other] { $count } шрифту
    }
settings-font-loading = Пошук встановлених шрифтів…
settings-font-missing = Шрифт { $font } не знайдено; використовується вбудований шрифт.
language-auto = Визначати автоматично
language-choose = Вибрати мову синтаксису цієї вкладки
tools-xml-format = Форматувати XML
tools-save-macro = Зберегти макрос…
tools-play-saved-macro = Відтворити збережений макрос…
tools-delete-saved-macro = Видалити збережений макрос…
macro-save-hint = Назва макросу
macro-save-note = Збережений макрос із такою самою назвою буде замінено.
macro-save-empty = Нічого зберігати: спочатку запишіть макрос.
macro-saved = Макрос збережено: { $name }
macro-deleted = Макрос видалено: { $name }
macro-name-invalid = Введіть назву довжиною від 1 до { $max } символів в одному рядку.
macro-save-too-large = Цей макрос задовгий для збереження.
macro-save-full = Можна зберегти не більше ніж { $max } макросів. Спочатку видаліть один.
macro-save-failed = Не вдалося зберегти макроси: { $error }
macro-saved-hint = Введіть текст, щоб відфільтрувати збережені макроси
macro-saved-none = Збережених макросів поки немає.
settings-shortcut-import-npp = Імпорт із Notepad++…
settings-shortcut-import-npp-hint = Виберіть файл shortcuts.xml з Notepad++. У Windows він розташований у %AppData%\Notepad++\shortcuts.xml.
settings-shortcut-import-npp-done = Імпортовано з Notepad++: { $imported }. Пропущено: { $skipped }. Залишилося конфліктів: { $conflicts }.
settings-shortcut-import-npp-failed = Не вдалося імпортувати { $name }: { $reason }
settings-shortcut-import-npp-too-large = Файл більший за 1 МіБ.
settings-shortcut-import-npp-invalid = Файл не є коректним shortcuts.xml з Notepad++.
view-split-right = Розділити праворуч
view-split-down = Розділити донизу
view-close-pane = Закрити область
view-focus-next-pane = Наступна область
view-focus-prev-pane = Попередня область
view-focus-next-region = Наступна частина вікна
view-focus-prev-region = Попередня частина вікна
status-pane-limit = Досягнуто межі кількості областей (не більше { $max }).
a11y-csv-grid = Таблиця CSV
a11y-log-lines = Рядки журналу
a11y-grid-cell = Рядок { $row }, стовпець { $column }: { $name }
a11y-grid-cell-plain = Рядок { $row }, стовпець { $column }
a11y-grid-column-header = Заголовок стовпця { $column }
a11y-grid-row-header = Рядок { $row }
a11y-edit-field = Редагування: { $item }
a11y-json-tree = Дерево JSON
a11y-xml-tree = Дерево XML
a11y-yaml-tree = Дерево YAML
a11y-tree-item = Рівень { $level }
a11y-tree-item-expanded = Рівень { $level }, розгорнуто
a11y-tree-item-collapsed = Рівень { $level }, згорнуто
a11y-tree-object = Об’єкт, записів: { $count }
a11y-tree-list = Список, елементів: { $count }
a11y-tree-element = Елемент { $name }
a11y-tree-attribute = Атрибут { $name }
a11y-tree-text = Текст
a11y-pane = Область { $pane } з { $count }: { $name }
a11y-pane-active = Область { $pane } з { $count }: { $name }, активна
a11y-pane-editor = Текстовий редактор, область { $pane } з { $count }: { $name }
a11y-mermaid-flowchart = Блок-схема. Вузлів: { $nodes }, зв’язків: { $links }.
a11y-mermaid-sequence = Діаграма послідовності. Учасників: { $participants }, повідомлень: { $messages }.
a11y-mermaid-state = Діаграма станів. Станів: { $states }, переходів: { $transitions }.
a11y-mermaid-class = Діаграма класів. Класів: { $classes }, зв’язків: { $relations }.
a11y-mermaid-er = ER-діаграма. Сутностей: { $entities }, звʼязків: { $relations }.
a11y-mermaid-gantt = Діаграма Ганта, { $title }. Розділів: { $sections }, завдань: { $tasks }, з { $start } до { $end }.
a11y-mermaid-gantt-untitled = Діаграма Ганта. Розділів: { $sections }, завдань: { $tasks }, з { $start } до { $end }.
preview-mermaid-gantt-excludes = Виключені дні не враховуються; тривалість рахується в календарних днях.
a11y-mermaid-pie = Кругова діаграма, { $title }. { $list }.
a11y-mermaid-pie-untitled = Кругова діаграма. { $list }.
a11y-mermaid-journey = Шлях користувача, { $title }. Розділів: { $sections }, завдань: { $tasks }.
a11y-mermaid-journey-untitled = Шлях користувача. Розділів: { $sections }, завдань: { $tasks }.
preview-mermaid-journey-score = { $score }/5
a11y-mermaid-timeline = Часова шкала, { $title }. Періоди: { $periods }, події: { $events }.
a11y-mermaid-timeline-untitled = Часова шкала. Періоди: { $periods }, події: { $events }.
a11y-mermaid-mindmap = Інтелект-карта, { $root }. Ідеї: { $ideas }.
a11y-mermaid-quadrant = Квадрантна діаграма, { $title }. Точки: { $list }.
a11y-mermaid-quadrant-untitled = Квадрантна діаграма. Точки: { $list }.
preview-mermaid-pie-ignored = Сектори з нульовими або відʼємними значеннями не показано.
a11y-task-empty = Порожнє завдання
a11y-shortcut-change = Змінити сполучення клавіш для «{ $command }»
a11y-shortcut-change-current = Змінити сполучення клавіш для «{ $command }», зараз { $keys }
a11y-shortcut-reset = Скинути сполучення клавіш для «{ $command }»
status-line-ending-choose = Змінити кінці рядків цього файлу
status-encoding-choose = Відкрити знову або зберегти в іншому кодуванні
status-indent-choose = Змінити відступи в цьому файлі
status-position-choose = Перейти до рядка
a11y-settings-sections = Розділи налаштувань
a11y-tab-strip = Відкриті файли
a11y-tab-unsaved = { $name }, є незбережені зміни
a11y-tab-log = { $name }, перегляд журналу, лише читання
a11y-tab-compare = { $left } порівняно з { $right }
migration-copied = Налаштування та дані з попередньої версії скопійовано до Text³. Старі теки залишилися без змін.

# Character and word count (status bar)
# How one thousand is written with digit grouping: the characters between
# 1 and 000 separate groups of three digits.
number-thousand = 1{ "\u00A0" }000
count-status = Символи: { $chars } · Слова: { $words }
count-status-selection = Символи: { $chars } з { $total-chars } · Слова: { $words } з { $total-words }
count-choose = Кількість символів, слів, рядків і байтів
count-a11y-pending = Символи й слова: ще не підраховано. Відкрийте, щоб підрахувати.
count-heading-selection = Виділення
count-heading-document = Документ
count-characters = Символи
count-characters-no-spaces = Символи (без пробілів)
count-words = Слова
count-lines = Рядки
count-bytes = Байти ({ $encoding })
count-unencodable = Деякі символи не можна зберегти в кодуванні { $encoding }.
count-counting = Підрахунок…
settings-show-counts = Показувати кількість символів і слів у рядку стану
view-folder-sidebar = Бічна панель теки
file-open-folder = Відкрити теку…
view-reveal-in-sidebar = Показати активний файл на бічній панелі
sidebar-refresh = Оновити
sidebar-close = Закрити бічну панель теки
sidebar-name = Бічна панель теки: { $folder }
sidebar-name-empty = Бічна панель теки
sidebar-empty-title = Теку не відкрито
sidebar-empty-body = Відкрийте теку, щоб побачити тут її файли.
sidebar-loading = Завантаження…
sidebar-more = { $count ->
    [one] … і ще 1
   *[other] … і ще { $count }
    }
sidebar-failed = Не вдалося прочитати теку: { $reason }
sidebar-open = Відкрити
sidebar-open-other-pane = Відкрити в іншій панелі
sidebar-new-file = Новий файл
sidebar-new-folder = Нова тека
sidebar-rename = Перейменувати
sidebar-trash = Перемістити в смітник
sidebar-name-field = Назва
sidebar-trashed = Переміщено в { $bin ->
   *[other] смітник
    }: { $name }
sidebar-bin-macos = смітник
sidebar-bin-windows = смітник
sidebar-bin-other = смітник
sidebar-trash-title = Перемістити «{ $name }» у { $bin ->
   *[other] смітник
    }?
sidebar-trash-body = Елементів усередині: { $count }. Її можна відновити зі { $bin ->
   *[other] смітник
    }а.
sidebar-err-exists = { $name } уже існує тут.
sidebar-err-invalid = Назва не може бути порожньою або містити \ : * ? { "\"" } < > |.
sidebar-err-outside = Це поза відкритою текою.
sidebar-err-rename = Не вдалося перейменувати { $name }: { $reason }. Нічого не змінено.
sidebar-err-create = Не вдалося створити { $name }: { $reason }. Нічого не змінено.
sidebar-err-trash = Не вдалося перемістити { $name } у { $bin ->
   *[other] смітник
    }: { $reason }. Елемент не видалено.
sidebar-renamed = Перейменовано: { $name }
sidebar-created = Створено: { $name }
file-rename = Перейменувати файл
goto-anything-no-folder = Збережіть файл або відкрийте теку, щоб побачити її файли.

language-open-folder = Відкрити теку визначень мов
language-folder-failed = Не вдалося відкрити теку визначень мов: { $reason }
language-loaded = Мову «{ $name }» завантажено.
language-error-line = { $file }, рядок { $line }: { $reason }
language-error-format = очікується ключ = значення
language-error-key = невідомий ключ «{ $key }»
language-error-value = «{ $key }» має недопустиме значення
language-error-limit = «{ $key }» має понад { $max } елементів
language-error-name = { $file }: назва відсутня або вже використовується іншою мовою
language-error-size = { $file } більший за { $max } КБ
language-error-read = Не вдалося прочитати { $file }: { $reason }
language-error-encoding = { $file } — не текст у UTF-8
language-error-too-many = { $file } не прочитано: читаються лише перші { $max } файлів мов
language-error-skipped = { $error }. Цей файл не завантажено; інші мови й далі працюють. Виправте його та збережіть знову.

language-pick-hint = Введіть текст, щоб відфільтрувати мови синтаксису
theme-error-line = { $file }, рядок { $line }: { $reason }
theme-error-format = очікується ключ = значення
theme-error-key = невідомий ключ «{ $key }»
theme-error-color = «{ $key }» — не колір у форматі #RRGGBB
theme-error-style = «{ $key }» після кольору допускає лише bold, italic або underline
theme-error-name = { $file }: назва відсутня
theme-error-size = { $file } більший за { $max } КБ
theme-error-encoding = { $file } — не текст у UTF-8
theme-error-read = Не вдалося прочитати { $file }: { $reason }
theme-error-too-many = { $file } не прочитано: читаються лише перші { $max } файлів тем
theme-error-kept = { $error }. Тема зберігає поточний вигляд; виправте файл і збережіть знову.
theme-file-missing = Файл теми відсутній або порожній. Тема зберігає поточний вигляд; відновіть файл і збережіть його.
theme-contrast-low = Низький контраст: «{ $key }» на «{ $background }» — { $ratio }:1. Рекомендовано щонайменше { $needed }:1.

file-print = Друк…
file-export-pdf = Експортувати як PDF…
print-line-numbers = Номери рядків
print-syntax-colors = Кольори синтаксису
print-header-footer = Колонтитули
print-range = Текст для друку
print-range-all = Увесь текст
print-range-selection = Виділення
print-markdown-label = Markdown:
print-markdown = Markdown
print-markdown-source = Вихідний текст
print-markdown-preview = Перегляд
print-page-of = Сторінка { $page } з { $pages }
print-preparing = Підготовка { $name } до друку
print-failed = { $name } не надруковано. Ваш текст не змінено.
print-quit-waiting = Text³ закриється, щойно { $name } буде надіслано на принтер. Вийдіть ще раз, щоб закрити зараз.
print-quit-waiting-export = Text³ закриється, щойно { $pdf } буде збережено. Вийдіть ще раз, щоб закрити зараз без нього.
pdf-export-title = Експортувати як PDF
pdf-export-button = Експортувати
pdf-export-selection = Лише виділене
pdf-exporting = Експорт { $pdf }. Натисніть Esc, щоб зупинити.
pdf-exported = { $pdf } експортовано
pdf-export-failed = { $pdf } не збережено: { $reason }. Ваш текст не змінено. Виберіть інше місце й спробуйте ще раз.
pdf-export-tab-closed = { $pdf } не експортовано: його вкладку закрито.
pdf-reason-denied = до цієї папки не можна зберігати
pdf-reason-full = диск заповнено
pdf-reason-no-printer = принтер «Microsoft Print to PDF» вимкнено в компонентах Windows або не встановлено
pdf-reason-printer = принтер «Microsoft Print to PDF» повідомив про проблему із завданням
pdf-reason-other = системі не вдалося записати PDF
pdf-reason-open = цей файл відкрито в Text³
pdf-export-in-use = { $pdf } використовує інша програма, тому його не замінено. Новий PDF — { $kept }.
pdf-export-appeared = Під час експорту з’явився файл { $pdf }, тому його не замінено. Новий PDF — { $kept }.
goto-anything-moved = Це сполучення клавіш тепер друкує. «Перейти до будь-чого» — { $shortcut }.
macos-local-network-usage = Дає змогу вікну друку знаходити принтери у вашій локальній мережі. Text³ більше ні для чого цього не використовує.

# Toolbar (#548)
view-toolbar = Панель інструментів
menu-show = Показати
settings-tab-toolbar = Панель інструментів
settings-toolbar-show = Показувати панель інструментів
settings-toolbar-items = Елементи панелі інструментів
settings-toolbar-move-up = Вгору
settings-toolbar-move-down = Вниз
settings-toolbar-remove = Вилучити
settings-toolbar-add-command = Додати команду…
settings-toolbar-add-separator = Додати роздільник
settings-toolbar-reset = Відновити типові
settings-toolbar-hint = Команди додаються після вибраного елемента. Перетягуйте елементи, щоб змінити порядок.
settings-toolbar-separator = Роздільник
settings-toolbar-empty = На панелі інструментів немає елементів. Додайте команду або відновіть типовий набір.
settings-toolbar-moved = { $command }, позиція { $position } з { $count }
toolbar-customize = Налаштувати панель інструментів…
toolbar-hide = Сховати панель інструментів
toolbar-remove-item = Вилучити з панелі інструментів
toolbar-more = Інші команди панелі інструментів
a11y-toolbar = Панель інструментів
palette-add-to-toolbar = Виберіть команду для додавання на панель інструментів
palette-on-toolbar = На панелі інструментів

# Toolbar appearance (#780)
toolbar-display = Показувати
toolbar-icons-only = Лише піктограми
toolbar-icons-text = Піктограми й текст
toolbar-text-only = Лише текст
toolbar-icon-size = Розмір піктограм
toolbar-icon-small = Малий
toolbar-icon-large = Великий
toolbar-change-icon = Змінити піктограму…
toolbar-reset-icon = Скинути піктограму

# Change marks against the committed version (#466)
tools-compare-committed = Порівняти із закоміченою версією
compare-committed-label = Закомічена версія
edit-next-change = Наступна зміна
edit-prev-change = Попередня зміна
edit-stage-change = Додати зміну до індексу
edit-discard-change = Скасувати зміну
change-staged = Зміну { $index } з { $total } додано до індексу.
change-staged-unsaved = Зміну { $index } з { $total } додано до індексу з тексту в редакторі (ще не збережено).
change-discarded = Зміну { $index } з { $total } скасовано.
change-already-staged = Зміна { $index } уже в індексі.
change-none-here = Біля курсора немає зміни.
change-err-no-git = Git не знайдено. Нічого не змінено.
change-err-locked = Git зайнятий іншою операцією (index.lock). Спробуйте ще раз за мить.
change-err-conflict = У цьому файлі є конфлікти злиття. Спершу розв’яжіть їх.
change-err-failed = Не вдалося додати зміну до індексу: { $reason }. Ваш текст не змінено.
change-err-encoding = До індексу можна додавати лише файли UTF-8. Нічого не змінено.
settings-change-marks = Позначати змінені рядки на полях
change-added = Зміна { $index } з { $total }, { $count ->
    [1] рядок { $first }
   *[other] рядки { $first }–{ $last }
    }, додано
change-changed = Зміна { $index } з { $total }, { $count ->
    [1] рядок { $first }
   *[other] рядки { $first }–{ $last }
    }, змінено
change-deleted = Зміна { $index } з { $total }, видалено перед рядком { $line }
change-deleted-end = Зміна { $index } з { $total }, видалено в кінці
change-none = Немає змін з останнього коміту.
change-not-committed = Цей файл не має закоміченої версії.
change-too-large = Файл завеликий для позначок змін.
compare-committed-unavailable = Не вдалося почати читання зафіксованої версії.
change-tip-added = Доданий рядок
change-tip-changed = Змінений рядок
change-tip-deleted = Видалені рядки вище
settings-keymode = Режим клавіш
settings-keymode-standard = Стандартний
settings-keymode-vim = Vim
view-vim-mode = Клавіші Vim
vim-mode-normal = ЗВИЧАЙНИЙ
vim-mode-insert = ВСТАВКА
vim-mode-visual = ВИДІЛЕННЯ
vim-mode-visual-line = ВИДІЛЕННЯ РЯДКІВ
vim-announce-normal = Звичайний режим
vim-announce-insert = Режим вставки
vim-announce-visual = Режим виділення
vim-announce-visual-line = Режим виділення рядків
vim-too-large = Таке число створить забагато тексту. Нічого не змінено.
vim-label-search = Пошук
vim-label-search-back = Пошук назад
vim-label-command = Командний рядок
vim-not-found = Шаблон не знайдено: { $pattern }
vim-no-search = Немає попереднього пошуку
vim-not-a-command = Це не команда Text³: { $text }
vim-press-esc = Нічого не змінено. Натисніть Esc, щоб продовжити.
vim-macro-not-kept = Макрос { $name } не записано: мишу, меню й пошук не можна відтворити.
vim-macro-none-yet = Немає макросу для повтору.
vim-macro-missing = Макросу { $name } немає.
vim-macro-ended = Макрос зупинено: він виконувався надто довго або створив забагато тексту. Скасування поверне все назад.

# Extension packages, data only (#942). A package is a folder in the
# extensions folder; “package” and “extension” mean that, not a software
# update or a spelling dictionary.
extensions-open-folder = Відкрити теку розширень
extensions-folder-failed = Не вдалося відкрити теку розширень: { $reason }
menu-extensions = Розширення
extensions-install-folder = Установити розширення з теки…
extensions-install-file = Установити розширення з файлу…
extensions-file-filter = Архів розширення
extensions-manage = Керувати розширеннями…
extensions-use = Використовувати розширення
extensions-none = Розширення не встановлено.
extension-not-loaded = Не завантажено: { $reason }
extension-remove = Вилучити…
extension-remove-name = Вилучити «{ $name }»…
extension-install-title = Установити «{ $name }»?
extension-replace-title = Замінити «{ $name }»?
extension-install-version = Версія { $version }
extension-install-author = Автор: { $author }
extension-install-description = Опис: { $description }
extension-install-contents = Мови: { $languages }, теми: { $themes }, рецепти: { $recipes }
extension-install-data-only = Містить лише дані. Код не виконується.
extension-install-commands = Команди: { $names }
extension-command-name = «{ $name }»
extension-code-unavailable = Ця версія Text³ не виконує код розширень, тому команди розширення недоступні.
extension-install-hash = SHA-256
extension-replace-installed = Установлено: версія { $version }
extension-replace-new = Нове: версія { $version }
extension-replace-note = Установлені файли буде вилучено.
extension-replace-unreadable = Установлену версію неможливо прочитати.
extension-install-confirm = Установити
extension-replace-confirm = Замінити
extension-installed = Розширення встановлено: { $name }
extension-preparing = Перевірка розширення…
extension-same = Це розширення вже встановлено.
extension-install-failed = Не встановлено: { $reason }. Нічого не змінено.
extension-error-archive = архів пошкоджений або не читається
extension-error-entry = «{ $file }»: недозволений шлях
extension-error-duplicate = «{ $file }» трапляється двічі
extension-error-archive-size = архів розпаковується в завеликий обсяг даних
extension-error-write = не вдалося записати файли
extension-error-changed = установлене розширення змінилося після показу діалогового вікна
extension-error-read = не вдалося прочитати файли
extension-what-mb = МБ
extension-error-package = { $package }: { $reason }
extension-error-manifest = package.toml відсутній або недійсний
extension-error-id = назва теки може містити лише a-z, 0-9 і «-», не більше 32 символів
extension-error-file-id = назва файлу може містити лише a-z, 0-9 і «-», не більше 32 символів
extension-error-limit = понад { $max } { $what }
extension-what-packages = пакетів
extension-what-files = файлів
extension-error-link = «{ $file }» — посилання; посилання не відкриваються
extension-error-recipe = { $file } не є текстом UTF-8 розміром не більше { $max } КБ
extension-error-module = файл { $file } відсутній або більший за { $max } МБ
extension-error-wasm = { $file } не є модулем WebAssembly
extension-error-api = package.toml потребує «api», якого немає в цій версії Text³
extension-error-commands = для команд потрібні «api = 1», ключі від «command.1» до «command.16» з назвою від 1 до 40 символів без лапок у кожному та файл { $file }
extension-error-clash = «{ $name }» уже використовується; цей не завантажено
extension-error-claimed = «{ $name }» використовує типи файлів, які вже обробляє вбудована мова; цей не завантажено
extension-error-more = і ще проблем: { $count }
tools-run-extension-command = Виконати команду розширення…
extension-command-entry = Розширення «{ $package }»: { $command }
extension-command-hint = Виберіть команду розширення
extension-command-none = Немає команд розширень. Встановіть розширення, у якому вони є.
extension-command-done = { $name }: виконано.
extension-command-failed = { $name }: не виконано: { $reason }. Ваш текст не змінено.
extension-command-message = { $name }: нічого не змінено. Повідомлення розширення: { $message }
extension-command-stale = Поки виконувалася команда { $name }, змінилася вкладка або текст. Ваш текст не змінено.
extension-command-dialog = Коли команда { $name } завершилася, було відкрите діалогове вікно. Ваш текст не змінено.
extension-reason-limit = потрібно більше часу або пам’яті, ніж дозволено розширенню
extension-reason-input = текст більший за { $max } МБ
extension-reason-result = результат завеликий
extension-reason-code = не вдалося виконати код
extension-reason-changed = файли змінилися; виберіть команду ще раз
extension-reason-encoding = цей файл не в UTF-8
extension-reason-cancelled = команду скасовано
extension-reason-gone = розширення вимкнено або вилучено
extension-turned-off = Розширення «{ $name }» вимкнено після трьох перевищень обмеження. Увімкнути його можна в «Налаштування › Розширення».
extension-install-code = Містить код: { $count ->
        [one] { $count } текстова команда
        [few] { $count } текстові команди
        [many] { $count } текстових команд
       *[other] { $count } текстової команди
    }. Код отримує лише текст, для якого ви його запускаєте, і кілька відомостей про нього (мова, кінець рядка, ширина табуляції). Він не має доступу до ваших файлів і мережі.
extension-what-recipe-mb = МБ файлів рецептів

settings-icons = Значки
settings-icons-default = Text³ (типово)
icon-pack-error-size = Набір значків «{ $name }» більший за { $max } КБ; використовуються вбудовані значки
icon-pack-error-encoding = Набір значків «{ $name }» не є текстом UTF-8; використовуються вбудовані значки
icon-pack-error-read = Не вдалося прочитати набір значків «{ $name }»: { $reason }
icon-pack-skipped = Набір значків «{ $name }»: не використано { $count }, замість них малюються вбудовані значки. Перша проблема в рядку { $line }: { $reason }
icon-pack-why-syntax = не зрозуміло
icon-pack-why-range = число поза діапазоном від -2 до 18 (радіус кола від 0,1 до 10)
icon-pack-why-size = забагато сегментів або точок
icon-pack-why-duplicate = значок визначено двічі
icon-pack-why-many = читаються лише перші 200 значків

# Recipes (#956)
menu-recipes = Рецепти
tools-run-recipe = Запустити рецепт…
tools-open-recipes-folder = Відкрити теку рецептів
recipe-palette-entry = Рецепт: { $name }
recipe-pick-hint = Виберіть рецепт для запуску
recipe-pick-none = Рецептів поки немає. Покладіть файли .t3recipe.json у теку рецептів (Інструменти › Рецепти › Відкрити теку рецептів).
recipe-error-step-failed = Крок { $n } ({ $action }) не виконано: { $reason }. Ваш текст не змінено.
recipe-error-unknown-step = Цей рецепт використовує дію, якої немає в Text³ ({ $id }). Його не запущено.
recipe-error-invalid = Цей файл рецепта недійсний. Ваш текст не змінено.
recipe-cancelled = Рецепт скасовано. Ваш текст не змінено.
recipe-done = Рецепт виконано. Кроків: { $count }. «Скасувати» поверне текст.
recipe-stale = Текст змінився під час виконання рецепта. Ваш текст не змінено.
recipe-reason-too-large = результат більший за 64 МБ
recipe-running = Виконується { $name }…
recipe-preview-title = Попередній перегляд: { $name }
recipe-preview-confirm = Застосувати рецепт
recipe-folder-failed = Не вдалося відкрити теку рецептів: { $reason }
recipe-loading = Пошук рецептів…
recipe-error-crashed = Рецепт несподівано зупинився. Ваш текст не змінено.
recipe-example-tidy-lines = Підчистити рядки
recipe-example-unique-sorted = Унікальні відсортовані рядки
recipe-example-base64-json = Декодувати Base64 у читабельний JSON
recipe-example-json-url = Стиснути JSON для URL
recipe-example-spaces-lf = Пробіли та LF
recipe-example-label = { $name } (приклад)
tools-copy-example-recipe = Копіювати приклад рецепта…
recipe-copy-hint = Виберіть приклад для копіювання
recipe-copied = Скопійовано до ваших рецептів: { $name }
recipe-copy-failed = Не вдалося скопіювати приклад: { $reason }
tools-save-recipe = Зберегти останні дії як рецепт…
recipe-save-hint = Назва рецепта
recipe-save-note = Кроки: { $steps }. Ваш рецепт із такою самою назвою буде замінено.
recipe-save-empty = Нічого зберігати. Спочатку виконайте дію з меню «Інструменти», наприклад сортування рядків.
recipe-save-too-long = Можна зберегти не більше ніж { $max } дій. Нічого не збережено.
recipe-save-full = Можна зберегти не більше ніж { $max } рецептів. Спочатку видаліть один.
recipe-saved = Рецепт збережено: { $name }
recipe-save-failed = Не вдалося зберегти рецепт: { $reason }
tools-new-recipe = Новий рецепт…
tools-edit-recipe = Редагувати рецепт…
recipe-editor-title = Редактор рецептів
recipe-edit-hint = Виберіть рецепт для редагування
recipe-steps = Кроки
recipe-add-step = Додати крок…
recipe-no-steps = Кроків ще немає. Додайте крок.
recipe-step-remove-empty = Видалити порожні рядки
recipe-step-reverse = Обернути порядок рядків
recipe-name-taken = Рецепт із такою назвою вже є.
settings-editor-example-recipes = Показувати приклади рецептів
save-cut-title = Збереження { $name } не завершилося
save-cut-incomplete = Файл може бути неповним.
save-cut-missing = Файлу більше немає на диску.
save-cut-unchecked = Text³ зараз не може прочитати файл, тому він може бути неповним.
save-cut-kept = Text³ зберіг копію тексту, який був у файлі до цього збереження ({ $date }).
save-cut-newer = Ваш новіший незбережений текст також відновлено, у вкладці цього файлу.
save-cut-stays = Копія залишається, доки ви її не видалите.
save-cut-bad-copy = Text³ не може прочитати копію попереднього тексту.
save-cut-open = Відкрити старий текст
save-cut-later = Пізніше
save-cut-delete = Видалити старий текст
save-cut-tab = { $name } (старий текст)
save-cut-conflict-body = Останнє збереження цього файлу не завершилося. Перезапис замінить його теперішній вміст.
save-cut-delete-failed = Не вдалося видалити старий текст: { $reason }
error-file-dialog-unavailable = Не знайдено діалогового вікна вибору файлу. Установіть xdg-desktop-portal-gtk або zenity; ваші зміни залишаються відкритими.
