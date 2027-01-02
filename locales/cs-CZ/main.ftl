# Machine translation by Claude (AI); review by a native speaker required before release.
app-name = Text³
menu-file = Soubor
file-open = Otevřít…
file-save = Uložit
status-tabs = { $count ->
    [one] Jedna karta
    [few] { $count } karty
    [many] { $count } karty
   *[other] { $count } karet
    }
error-open = Soubor { $name } nelze otevřít.
menu-edit = Úpravy
file-new = Nová karta
file-save-as = Uložit jako…
edit-undo = Zpět
edit-redo = Znovu
edit-select-all = Vybrat vše
untitled = Bez názvu
window-title = { $dirty ->
    [yes] ● { $name } — Text³
   *[no] { $name } — Text³
    }
status-position = Ř. { $line }, sl. { $column }
status-selections = { $count ->
    [one] 1 výběr
    [few] { $count } výběry
    [many] { $count } výběru
   *[other] { $count } výběrů
    }
status-saved = Soubor { $name } uložen
encoding-utf8 = UTF-8
encoding-utf8-bom = UTF-8 s BOM
encoding-utf16le = UTF-16 LE
encoding-utf16be = UTF-16 BE
line-ending-lf = LF
line-ending-crlf = CRLF
line-ending-cr = CR
line-ending-mixed = Smíšené konce řádků
editor-accessible-name = Textový editor
button-save = Uložit
button-dont-save = Neukládat
button-cancel = Zrušit
button-apply = Použít
button-ok = OK
button-overwrite = Přepsat
button-save-as = Uložit jako…
dialog-unsaved-title = Uložit změny v souboru { $name }?
dialog-unsaved-body = Pokud změny neuložíte, budou ztraceny.
dialog-conflict-title = Soubor { $name } byl na disku změněn
dialog-conflict-body = Jiný program tento soubor upravil poté, co jste ho otevřeli. Přepsáním tyto změny nahradíte.
dialog-readonly-title = Soubor { $name } je jen pro čtení
dialog-readonly-body = Uložte místo toho kopii pod jiným názvem.
error-open-encoding = Soubor { $name } neobsahuje text v UTF-8 ani UTF-16. Nebyl otevřen, takže jeho obsah zůstal beze změny. Kódování zvolíte pomocí Soubor > Znovu otevřít s kódováním.
error-save = Soubor { $name } nelze uložit: { $reason }
menu-window = Okno
edit-cut = Vyjmout
edit-copy = Kopírovat
edit-paste = Vložit
app-quit = Ukončit Text³
app-hide = Skrýt Text³
app-hide-others = Skrýt ostatní
app-show-all = Zobrazit vše
window-minimize = Minimalizovat
window-zoom = Zvětšit
status-recovered = Neuložené změny z minulé relace byly obnoveny
status-recovery-failed = Nelze uložit záložní kopii: { $reason }
status-hot-exit-failed = Neuložené změny se nepodařilo uchovat pro další spuštění ({ $reason }); aplikace se místo toho zeptá.
status-hot-exit-too-large = { $name } je příliš velký na uchování pro další spuštění; aplikace se místo toho zeptá.
end-session-saving = Uchovávání neuložených změn pro příští spuštění
quit-waiting-unsaved = Text³ se ukončí, až budou neuložené změny uchovány pro příští spuštění.
quit-waiting-history = Text³ se ukončí, až bude { $name } v místní historii. Opětovným ukončením skončíte hned.
quit-waiting-history-clear = Text³ se ukončí, až bude místní historie vymazána. Opětovným ukončením skončíte hned.
status-restored-changed = { $name } se na disku změnil poté, co byly uchovány vaše neuložené změny. Váš text je v kartě; souboru se nic nestalo.
status-restored-missing = { $name } už na disku není. Jeho neuložený text zůstává v kartě; uložením se soubor vytvoří znovu.
edit-duplicate-line = Duplikovat řádek
edit-delete-line = Odstranit řádek
edit-join-lines = Spojit řádky
edit-move-line-up = Přesunout řádek nahoru
edit-move-line-down = Přesunout řádek dolů
file-close-tab = Zavřít kartu
file-reopen-tab = Znovu otevřít zavřenou kartu
window-next-tab = Další karta
window-prev-tab = Předchozí karta
tab-close = Zavřít kartu
tab-missing-on-disk = Na disku nenalezeno
tab-read-only = Jen pro čtení
# Tooltip and accessible name of the arrow buttons at the left of the tab row.
# They scroll the row; they do not switch to another tab.
tabs-scroll-left = Posunout karty doleva
tabs-scroll-right = Posunout karty doprava
edit-find = Najít…
edit-find-next = Najít další
edit-find-prev = Najít předchozí
edit-replace = Nahradit…
find-placeholder = Najít
replace-placeholder = Nahradit čím
find-match-case = Rozlišovat velikost písmen
find-whole-word = Celá slova
find-regex = Regulární výraz
find-no-results = Žádné výsledky
find-count = { $total ->
    [one] 1 shoda
    [few] { $total } shody
    [many] { $total } shody
   *[other] { $total } shod
    }
find-count-current = { $current } z { $total }
find-prev = Předchozí shoda
find-next = Další shoda
find-close = Zavřít hledání
folder-close = Zavřít hledání ve složce
replace-one = Nahradit
replace-all = Nahradit vše
status-replaced = { $count ->
    [one] Nahrazena 1 shoda
    [few] Nahrazeny { $count } shody
    [many] Nahrazeno { $count } shody
   *[other] Nahrazeno { $count } shod
    }
language-plain = Prostý text
menu-view = Zobrazení
app-settings = Nastavení…
menu-zoom = Lupa
view-zoom-in = Přiblížit
view-zoom-out = Oddálit
view-zoom-reset = Skutečná velikost
settings-title = Nastavení
settings-font-size = Velikost písma
settings-font-size-value = { $size } pt
settings-tab-width = Šířka tabulátoru
settings-insert-spaces = Při stisku Tab vkládat mezery
settings-theme = Motiv
settings-theme-system = Podle systému
settings-theme-system-detail = Řídí se systémovým nastavením světlého, tmavého a vysokého kontrastu.
settings-theme-open-folder = Otevřít složku motivů
settings-theme-import = Importovat motiv…
settings-theme-import-hint = Vyberte TextMate .tmTheme nebo barevný motiv VS Code (.json). Jednou se převede na soubor .theme ve složce motivů.
settings-theme-import-done = Importováno jako { $file }. Barvy: { $colours }. Nepoužitá nastavení: { $dropped }.
settings-theme-import-failed = Soubor { $name } se nepodařilo importovat: { $reason }
settings-theme-import-too-large = Soubor je větší než 1 MiB.
settings-theme-import-invalid = Soubor není TextMate .tmTheme ani barevný motiv VS Code.
settings-theme-import-no-colours = Motiv neobsahuje žádné barvy, které Text³ umí použít.
settings-theme-import-no-folder = Složka nastavení neexistuje.
# Settings › Appearance check box. The arrows scroll the row of open-file tabs sideways.
settings-tab-scroll-arrows = Zobrazit šipky pro posouvání karet
settings-tab-scroll-arrows-detail = Šipky se zobrazí vlevo od karet, když se nevejdou všechny karty.
settings-theme-folder-failed = Složku motivů nelze otevřít: { $reason }
settings-theme-light = Světlý
settings-theme-dark = Tmavý
settings-restore-session = Znovu otevřít soubory z minulé relace
settings-hot-exit = Pamatovat si neuložené změny při ukončení
settings-hot-exit-detail = Při ukončení se aplikace nebude ptát na každou neuloženou kartu. Neuložené karty i karty bez názvu se při dalším spuštění vrátí i s textem, i když je znovuotevírání souborů z minulé relace vypnuté. Při zavření jednotlivé karty se aplikace stále zeptá.
settings-auto-save = Ukládat soubory automaticky
settings-auto-save-detail = Uloží soubor, který už má název, když opustíte jeho kartu nebo okno a po krátké pauze v psaní. Soubor změněný na disku se nikdy nenahradí.
settings-language = Jazyk
settings-language-system = Podle systému
settings-language-note = Změna jazyka se projeví po restartu aplikace Text³.
settings-save-failed = Nastavení nelze uložit: { $reason }
tools-export-settings = Exportovat nastavení…
tools-import-settings = Importovat nastavení…
settings-file-filter = Nastavení Text³
settings-exported = Nastavení exportováno.
settings-exported-macros = Nastavení exportováno. Makra obsahují text napsaný při jejich nahrávání.
settings-export-failed = Nastavení nebylo exportováno: { $reason }
settings-import-failed = Nastavení nebylo importováno: { $reason }
settings-import-other = soubor je poškozený nebo to není exportovaný soubor nastavení
settings-import-newer = soubor byl exportován z novější verze Text³
settings-import-macros-full = maker by bylo příliš mnoho
settings-import-same = Tato nastavení se už používají.
settings-import-title = Importovat nastavení?
settings-import-button = Importovat
settings-import-changes = Změněná nastavení: { $count }
settings-import-change = { $name }: { $old } → { $new }
settings-import-more = a další: { $count }
settings-import-shortcuts = Změněné zkratky: { $count }
settings-import-themes = Motivy: přidáno { $added }, nahrazeno { $replaced }
settings-import-languages = Jazyky: přidáno { $added }, nahrazeno { $replaced }
settings-import-recipes = Recepty: přidáno { $added }, nahrazeno { $replaced }
settings-import-macros = Makra: přidáno { $added }, nahrazeno { $replaced }
settings-import-note = Nic se neodstraní. Obsahuje pouze data. Nespouští se žádný kód.
settings-import-backup = Současná nastavení se nejprve uloží jako { $file }. Chcete-li se vrátit, importujte tento soubor. Přidané položky zůstanou.
settings-import-no-backup = současná nastavení nebylo možné předem uložit: { $reason }
settings-import-left = { $reason }. Již změněno: { $items }
settings-imported = Nastavení importováno.
settings-value-on = Zapnuto
settings-value-off = Vypnuto
view-command-palette = Paleta příkazů…
palette-placeholder = Zadejte příkaz
view-markdown-source = Zdroj Markdown
view-markdown-split = Zdroj a náhled Markdown
view-markdown-preview = Náhled Markdown
preview-too-large = Tento dokument je pro náhled příliš velký.
preview-mermaid-unsupported-type = Typ diagramu není podporován; zobrazuje se zdroj.
preview-mermaid-unsupported-syntax = Diagram používá syntaxi, kterou nelze vykreslit; zobrazuje se zdroj.
preview-mermaid-too-large = Diagram je příliš velký na vykreslení; zobrazuje se zdroj.
menu-tools = Nástroje
menu-encoding = Kódování
menu-format = Formátovat a ověřit
menu-clean-lines = Seřadit a vyčistit řádky
menu-case = Změnit velikost písmen
menu-convert = Převést
menu-line-endings = Konce řádků
menu-indentation = Odsazení
menu-compare = Porovnat
menu-macros = Makra
menu-folding = Sbalování
menu-panes = Panely
menu-lines = Řádky
menu-cursors = Více kurzorů
menu-record-macro = Nahrát makro
menu-stop-macro = Zastavit nahrávání makra
menu-line-ending-lf = LF (Unix/macOS)
menu-line-ending-crlf = CRLF (Windows)
tools-json-validate = Ověřit JSON
tools-json-format = Formátovat JSON
tools-json-minify = Minifikovat JSON
tools-sort-lines = Seřadit řádky
tools-sort-lines-desc = Seřadit řádky sestupně
tools-sort-lines-natural = Seřadit řádky v přirozeném pořadí
tools-sort-lines-ignoring-case = Seřadit řádky bez ohledu na velikost písmen
tools-unique-lines = Odstranit duplicitní řádky
tools-trim-trailing = Odstranit koncové mezery
tools-upper-case = Velká písmena
tools-lower-case = Malá písmena
tools-title-case = Velká počáteční písmena
# The next five are written in the style they name, in every language.
tools-camel-case = camelCase
tools-pascal-case = PascalCase
tools-snake-case = snake_case
tools-kebab-case = kebab-case
tools-constant-case = CONSTANT_CASE
tools-base64-encode = Kódovat Base64
tools-base64-decode = Dekódovat Base64
tools-url-encode = Kódovat URL
tools-url-decode = Dekódovat URL
tools-timestamp-utc = Převést časové razítko (UTC)
tools-timestamp-local = Převést časové razítko (místní)
tools-uuid-insert = Vložit UUID
tools-base64-error = Neplatné Base64: neočekávaný znak na pozici { $position }
tools-base64-not-text = Dekódované Base64 není platný text UTF-8
tools-url-error = Neplatné procentní kódování na pozici { $position }
tools-timestamp-error = Není to časové razítko Unix ani datum ISO 8601
tools-convert-partial = { $count ->
    [one] 1 výběr nelze převést; nic se nezměnilo
   *[other] Výběry nelze převést ({ $count }); nic se nezměnilo
}
tools-too-large = Výběr je příliš velký pro převod (limit 10 MB)
tools-timestamp-done = Převedeno pomocí { $zone }
tools-zone-local = místní čas (UTC{ $offset })
tools-to-lf = Převést konce řádků na LF
tools-to-crlf = Převést konce řádků na CRLF
tools-indent-default = Použít výchozí odsazení
tools-indent-spaces = Odsazovat mezerami
tools-indent-tabs = Odsazovat tabulátory
tools-indent-width-2 = Šířka tabulátoru: 2
tools-indent-width-4 = Šířka tabulátoru: 4
tools-indent-width-8 = Šířka tabulátoru: 8
tools-indent-to-spaces = Převést odsazení na mezery
tools-indent-to-tabs = Převést odsazení na tabulátory
tools-indent-settings = Nastavení odsazení…
tools-choose-language = Vybrat jazyk syntaxe…
tools-open-link = Otevřít odkaz…
tools-json-valid = JSON je platný
tools-done = Hotovo. Akci lze vrátit příkazem Zpět.
tools-no-change = Není co měnit
tools-json-error = Neplatný JSON na řádku { $line }, sloupci { $column }: { $reason }
json-reason-unterminated-string = neukončený řetězec
json-reason-invalid-u-escape = neplatná sekvence \u
json-reason-invalid-escape = neplatná escape sekvence
json-reason-control-character-in-string = řídicí znak v řetězci
json-reason-invalid-number = neplatné číslo
json-reason-unexpected-character = neočekávaný znak
json-reason-unexpected-content-after-the-value = neočekávaný obsah za hodnotou
json-reason-unexpected-comma = neočekávaná čárka
json-reason-expected-a-string-key = očekáván řetězcový klíč
json-reason-expected = očekáváno ':'
json-reason-expected-or-a-closing-bracket = očekávána ',' nebo uzavírací závorka
json-reason-expected-a-value = očekávána hodnota
json-reason-empty-document = prázdný dokument
json-reason-unexpected-end-of-input = neočekávaný konec vstupu
json-reason-too-deeply-nested-to-format = příliš hluboké vnoření pro formátování
tools-compare = Porovnat s…
compare-need-two = Otevřete další kartu k porovnání.
compare-pick-placeholder = Porovnat { $name } s
compare-count = { $count ->
    [0] Žádné rozdíly
    [one] 1 změna
    [few] { $count } změny
    [many] { $count } změny
   *[other] { $count } změn
    }
compare-to-left = Zkopírovat tuto změnu doleva
compare-to-right = Zkopírovat tuto změnu doprava
compare-stale = Během porovnání se dokument změnil. Porovnání bylo obnoveno; zkuste to znovu.
view-structured = Strukturované zobrazení (CSV, JSON, XML, YAML)
csv-delimiter = Oddělovač
csv-delimiter-comma = Čárka
csv-delimiter-semicolon = Středník
csv-delimiter-tab = Tabulátor
csv-delimiter-pipe = Svislá čára
csv-rows = { $count ->
    [one] 1 řádek
    [few] { $count } řádky
    [many] { $count } řádku
   *[other] { $count } řádků
    }
csv-unterminated = Neukončené uvozovky začínající na řádku { $line }
csv-truncated = Zobrazuje se prvních 200 000 řádků
csv-edit-cell = Upravit buňku
csv-insert-row-below = Vložit řádek pod
csv-delete-row = Odstranit řádek
csv-read-only = Soubor jen pro čtení: mřížku nelze upravovat
json-more = … a { $count } dalších
json-edit-value = Upravit hodnotu
json-rename-key = Přejmenovat klíč
json-add-after = Přidat za
json-add-inside = Přidat dovnitř
json-delete-node = Odstranit
json-read-only = Soubor jen pro čtení: strom nelze upravovat
json-invalid-value = Neplatná hodnota JSON
json-duplicate-key = Objekt už má klíč s tímto názvem
xml-edit-value = Upravit hodnotu
xml-edit-text = Upravit text
xml-rename = Přejmenovat
xml-add-attribute = Přidat atribut
xml-add-child = Přidat podřízený prvek
xml-add-after = Přidat za
xml-delete = Odstranit
xml-invalid-name = Neplatný název XML
xml-duplicate-attribute = Prvek už má atribut s tímto názvem
xml-not-well-formed = Tato změna by z XML udělala neplatný dokument
yaml-not-preserved = Tato změna by upravila i jiné části YAML
yaml-key-too-long = Klíč může mít nejvýše 1024 znaků
yaml-read-only-flow = Styl flow (zapsaný v závorkách) zatím nelze ve stromu upravovat
yaml-read-only-anchor = Hodnoty s kotvou (&) nelze ve stromu upravovat
yaml-read-only-tag = Hodnoty se značkou (!) nelze ve stromu upravovat
yaml-read-only-alias = Aliasy (*) nelze ve stromu upravovat
yaml-read-only-block-scalar = Bloky textu (| nebo >) zatím nelze ve stromu upravovat
yaml-read-only-complex-key = Složené klíče nelze ve stromu upravovat
yaml-read-only-document = Ve stromu lze upravovat jen první dokument
yaml-read-only-layout = Tato položka sdílí řádky s jiným obsahem, a proto ji zde nelze změnit
yaml-read-only-only-child = Jedinou položku nelze odstranit
dialog-open-link-title = Otevřít tento odkaz ve webovém prohlížeči?
dialog-open-mail-title = Otevřít tuto adresu v poštovním programu?
dialog-open-link-host = Vede na: { $host }
button-open = Otevřít
link-blocked = Tento druh odkazu se z bezpečnostních důvodů neotevírá.
open-link-none = U kurzoru není žádná webová ani e-mailová adresa.
link-not-found = Odkazovaný soubor nebyl nalezen: { $target }
enc-windows-1252 = Západoevropské
enc-iso-8859-15 = Západoevropské
enc-windows-1250 = Středoevropské
enc-iso-8859-2 = Středoevropské
enc-windows-1251 = Cyrilice
enc-koi8-r = Cyrilice
enc-windows-1253 = Řecké
enc-windows-1254 = Turecké
enc-windows-1255 = Hebrejské
enc-windows-1256 = Arabské
enc-windows-1257 = Baltské
enc-windows-874 = Thajské
enc-shift_jis = Japonské
enc-euc-jp = Japonské
enc-gb18030 = Čínské zjednodušené
enc-big5 = Čínské tradiční
enc-euc-kr = Korejské
file-reopen-encoding = Znovu otevřít s kódováním…
file-save-encoding = Uložit s kódováním…
encoding-reopen-title = Znovu otevřít s kódováním
encoding-save-title = Uložit s kódováním
encoding-not-exact = Toto kódování nedokáže soubor otevřít beze změny: { $reason }
encoding-unencodable = Znak „{ $character }“ nelze uložit v kódování { $encoding }. Zvolte jiné kódování nebo upravte text; nic nebylo zapsáno.
encoding-save-first = Před opětovným otevřením s jiným kódováním změny uložte nebo vraťte zpět.
image-remote = Vzdálené obrázky se nenačítají.
image-blocked = Zobrazují se pouze obrázky ze složky tohoto dokumentu.
image-unsupported = Nepodporovaný formát obrázku.
image-too-large = Obrázek je příliš velký na zobrazení.
image-unreadable = Obrázek nelze načíst.
settings-theme-high-contrast = Vysoký kontrast, tmavý
settings-theme-high-contrast-light = Vysoký kontrast, světlý
view-fold = Sbalit
view-unfold = Rozbalit
view-unfold-all = Rozbalit vše
settings-shortcuts = Klávesové zkratky
settings-keymap-preset = Předvolba
settings-keymap-default = Text³
settings-keymap-notepadpp = Notepad++
settings-shortcut-change = Změnit
settings-shortcut-reset = Obnovit výchozí
settings-shortcut-press = Stiskněte zkratku… (Esc zruší)
settings-shortcut-moved = Zkratka přesunuta z:
edit-find-in-folder = Najít ve složce…
folder-search-placeholder = Najít ve složce
folder-search-ignored = Hledat i v ignorovaných souborech
folder-search-ignored-detail = Prohledá také to, co uvádí .gitignore, a složky sestavení, například target. Skryté soubory se stále vynechávají.
folder-search-ignored-count = Neprohledané ignorované položky: { $count }
folder-search-run = Hledat
folder-search-stop = Zastavit
folder-search-no-folder = Vybrat složku
folder-search-summary = { $count ->
    [one] 1 shoda
    [few] { $count } shody
    [many] { $count } shody
   *[other] { $count } shod
    } v { $files ->
    [one] 1 souboru
    [few] { $files } souborech
    [many] { $files } souboru
   *[other] { $files } souborech
    }
app-check-updates = Zkontrolovat aktualizace…
update-checking = Kontrolují se aktualizace…
update-up-to-date = Text³ { $version } je nejnovější verze.
update-no-releases = Zatím nebyla zveřejněna žádná vydání aplikace Text³.
update-failed = Aktualizace nelze zkontrolovat: { $reason }
update-invalid = neočekávaná odpověď
update-available-title = Je k dispozici Text³ { $version }
update-available-body = Otevřete stránku ke stažení a získejte jej. Text³ sám nic nestahuje ani neinstaluje.
update-open-page = Otevřít stránku ke stažení
update-later = Později
settings-check-updates = Kontrolovat aktualizace
settings-check-updates-detail = Jednou denně zjišťuje na github.com nejnovější sestavení v tomto kanálu. Nic dalšího se neodesílá.
first-run-check-updates = Kontrolovat aktualizace jednou denně
first-run-check-updates-detail = Zjišťuje na github.com nejnovější vydání. Nic dalšího se neodesílá. Později to můžete změnit v Nastavení › Obecné.
first-run-check-updates-nightly-detail = Hledá noční sestavení, která vznikají z každé změny a nejsou testována jako vydání. Jednou denně se ptá github.com. Nic dalšího se neodesílá. Později to můžete změnit v Nastavení › Obecné.
settings-updates-off = Vypnuto
settings-updates-stable = Stabilní vydání
settings-updates-nightly = Noční sestavení
settings-updates-nightly-detail = Noční sestavení vznikají z každé změny a nejsou testována jako vydání. Jednou denně se ptá github.com. Nic dalšího se neodesílá.
update-status-available = Je k dispozici Text³ { $version }
update-status-nightly = Je k dispozici novější noční sestavení ({ $date })
update-nightly-title = Je k dispozici novější noční sestavení
update-nightly-body = Sestaveno { $date }. Otevřete stránku ke stažení a získejte jej. Text³ sám nic nestahuje ani neinstaluje.
file-local-history = Místní historie…
menu-local-history = Místní historie
file-clear-history = Vymazat místní historii…
history-title = Místní historie souboru { $name }
history-open = Otevřít
history-restore = Obnovit
history-empty = Zatím nejsou uloženy žádné verze. Při každém uložení se uchová kopie.
history-unreadable = Tuto verzi nelze přečíst.
history-just-now = Právě teď
history-minutes-ago = { $count ->
    [one] před 1 minutou
    [few] před { $count } minutami
    [many] před { $count } minutami
   *[other] před { $count } minutami
    }
history-hours-ago = { $count ->
    [one] před 1 hodinou
    [few] před { $count } hodinami
    [many] před { $count } hodinami
   *[other] před { $count } hodinami
    }
history-days-ago = { $count ->
    [one] před 1 dnem
    [few] před { $count } dny
    [many] před { $count } dny
   *[other] před { $count } dny
    }
history-purge-title = Odstranit celou místní historii?
history-purge-body = Uložené kopie všech souborů budou z tohoto počítače odstraněny. Samotné soubory se nezmění.
history-purge-confirm = Odstranit historii
history-purged = Místní historie byla odstraněna.
settings-local-history = Uchovávat místní historii uložených souborů
settings-local-history-detail = Uchovává až 50 verzí každého souboru po dobu 30 dnů, pouze na tomto počítači.
file-open-log = Otevřít v prohlížeči protokolů…
log-lines = { $count ->
    [one] 1 řádek
    [few] { $count } řádky
    [many] { $count } řádku
   *[other] { $count } řádků
    }
log-indexing = Načítání… { $percent } %
log-matches = { $count ->
    [one] 1 odpovídající řádek
    [few] { $count } odpovídající řádky
    [many] { $count } odpovídajícího řádku
   *[other] { $count } odpovídajících řádků
    }
log-filter-hint = Filtrovat řádky
log-bad-pattern = Neplatný vzor
log-follow = Sledovat
log-opened-large = Soubor { $name } je velký, proto byl otevřen jen pro čtení v prohlížeči protokolů.
tab-pin = Připnout kartu
tab-unpin = Odepnout kartu
edit-add-cursor-above = Přidat kurzor nad
edit-add-cursor-below = Přidat kurzor pod
edit-add-cursors-to-line-ends = Přidat kurzory na konce řádků
view-word-wrap = Zalamování řádků
view-check-spelling = Kontrolovat pravopis
menu-go-to = Přejít
edit-next-spelling-error = Další pravopisná chyba
edit-prev-spelling-error = Předchozí pravopisná chyba
spell-no-suggestions = Žádné návrhy
spell-add = Přidat do slovníku
spell-ignore = Ignorovat v tomto dokumentu
spell-no-errors = Žádné pravopisné chyby.
spell-dictionary-add-failed = Slovo se nepodařilo přidat: { $error }. Uložená slova zůstala beze změny. Zkontrolujte soubor osobního slovníku a zkuste to znovu.
spell-search-paused = Hledání pravopisných chyb ještě neskončilo. Pokračujte dalším stisknutím { $shortcut }.
spell-search-paused-no-shortcut = Hledání pravopisných chyb ještě neskončilo. Pokračujte dalším výběrem příkazu { $command }.
spell-misspelled = Chyba: { $word }. Návrhy: { $suggestions }.
spell-misspelled-no-suggestions = Chyba: { $word }. Žádné návrhy.
spell-needs-dictionary = Kontrola pravopisu potřebuje slovník Hunspell. Nainstalujte slovník pro svůj jazyk (například hunspell-cs).
spell-needs-windows-language = Kontrola pravopisu potřebuje jazyk Windows s pravopisem. Přidejte ho v Nastavení › Čas a jazyk › Jazyk a oblast.
spell-unavailable = Kontrola pravopisu zatím v tomto systému není k dispozici.
settings-spelling-language = Jazyk pravopisu
settings-spelling-match = Automaticky (vaše jazyky)
view-minimap = Minimapa
view-invisible-characters = Neviditelné znaky
status-invisibles-on = Neviditelné znaky jsou zobrazeny.
status-invisibles-off = Neviditelné znaky jsou skryty.
view-indent-guides = Vodítka odsazení
status-indent-guides-on = Vodítka odsazení jsou zobrazena.
status-indent-guides-off = Vodítka odsazení jsou skryta.
view-column-guide = Vodítko sloupce
status-wrap-on = Dlouhé řádky se nyní zalamují podle šířky okna.
status-wrap-off = Dlouhé řádky se již nezalamují.
settings-word-wrap = Zalamovat dlouhé řádky
settings-minimap = Zobrazit minimapu
settings-invisibles = Zobrazit neviditelné znaky
settings-indent-guides = Zobrazit vodítka odsazení
settings-indent-guides-detail = V kódu, konfiguračních a datových souborech.
settings-color-swatches = Zobrazit vzorky barev
settings-column-guide = Zobrazit vodítko sloupce
settings-guide-column = Sloupec vodítka
settings-suggest-words = Navrhovat slova při psaní kódu
settings-suggest-words-detail = Po třech písmenech zobrazí odpovídající slova z otevřených karet a klíčová slova jazyka. V Markdownu a prostém textu použijte Dokončit slovo v nabídce Úpravy.
settings-close-pairs = Automaticky uzavírat závorky a uvozovky
settings-close-pairs-detail = V kódu, konfiguračních a datových souborech. Uzavírá také značky HTML a XML. Když je vybraný text, napsaná závorka nebo uvozovka ho obklopí.
settings-mark-word = Označit další výskyty vybraného slova
edit-go-to-line = Přejít na řádek…
edit-go-to-heading = Přejít na nadpis…
edit-go-to-matching-bracket = Přejít na odpovídající závorku
edit-select-inside-brackets = Vybrat obsah mezi závorkami
bracket-no-match = Odpovídající závorka nebyla nalezena.
goto-line-hint = Řádek nebo řádek:sloupec
goto-line-note = { $count ->
    [one] Dokument má 1 řádek.
    [few] Dokument má { $count } řádky.
    [many] Dokument má { $count } řádku.
   *[other] Dokument má { $count } řádků.
    }
goto-line-invalid = Zadejte číslo řádku, případně následované :sloupec.
goto-heading-hint = Psaním filtrujte nadpisy
goto-heading-none = Tento dokument nemá žádné nadpisy.
edit-goto-anything = Přejít kamkoli…
goto-anything-hint = Název souboru, nebo :řádek, @symbol, #text
goto-anything-line = Přejít na řádek { $line }
goto-anything-open = otevřeno
goto-anything-scanning = Načítají se soubory ve složce { $folder }…
goto-anything-scanned = Soubory ve složce { $folder }: { $count }
goto-anything-ignored = Neuvedené ignorované položky: { $count }
goto-anything-limit = Zobrazuje se jen prvních { $max } souborů ve složce { $folder }.
folder-search-no-access = Žádný přístup ke složce { $folder }. Vyberte ji, aby v ní šlo hledat.
folder-access-message = Vyberte { $folder }, aby měl Text³ přístup k jejím souborům.
goto-anything-no-access = Žádný přístup ke složce { $folder }. Vyberte ji, aby se zobrazily její soubory.
folder-choose = Vybrat složku…
goto-anything-symbols-none = V tomto dokumentu nejsou žádné symboly.
goto-anything-matches-none = V tomto dokumentu nebyla nalezena žádná shoda.
format-xml = XML
format-yaml = YAML
tools-tree-error = Neplatný { $format } na řádku { $line }, sloupci { $column }: { $reason }
edit-select-next-occurrence = Vybrat další výskyt
tools-record-macro = Spustit nebo zastavit záznam makra
tools-play-macro = Přehrát makro
macro-recording = Nahrává se makro
macro-recorded = { $count ->
    [one] Makro zaznamenáno: 1 krok.
    [few] Makro zaznamenáno: { $count } kroky.
    [many] Makro zaznamenáno: { $count } kroku.
   *[other] Makro zaznamenáno: { $count } kroků.
    }
tools-compare-saved = Porovnat s uloženou verzí
tools-compare-clipboard = Porovnat se schránkou
compare-saved-label = { $name } (na disku)
compare-clipboard-label = Schránka
compare-saved-failed = Uložený soubor nelze přečíst: { $reason }
compare-clipboard-empty = Schránka neobsahuje žádný text k porovnání.
error-save-disk-full = Soubor { $name } nebyl uložen: disk je plný. Soubor na disku se nezměnil a váš text je stále zde. Uvolněte místo nebo jej pomocí Uložit jako uložte jinam.
error-save-permission = Soubor { $name } nebyl uložen: nemáte oprávnění do tohoto umístění zapisovat. Soubor na disku se nezměnil. Pomocí Uložit jako jej uložte jinam.
error-save-read-only-volume = Soubor { $name } nebyl uložen: disk je pouze pro čtení. Soubor na disku se nezměnil. Pomocí Uložit jako jej uložte jinam.
auto-save-refused = Automaticky neuloženo: { $reason }
auto-save-changed = změněn na disku
auto-save-read-only = jen pro čtení
auto-save-disk-full = plný disk
auto-save-permission = chybí oprávnění k zápisu
auto-save-missing = už není na disku
auto-save-encoding = { $encoding } neobsahuje některý znak
disk-reloaded = Soubor { $name } se na disku změnil a byl znovu načten. Příkaz Zpět to vrátí.
disk-changed = Změněn na disku
disk-unreadable = Nelze přečíst z disku
disk-gone = Už není na disku
disk-keep = Ponechat mou verzi
replace-preview-title = { $count ->
    [one] Nahradit 1 shodu?
    [few] Nahradit { $count } shody?
    [many] Nahradit { $count } shody?
   *[other] Nahradit { $count } shod?
    }
replace-preview-confirm = { $count ->
    [one] Nahradit 1
    [few] Nahradit { $count }
    [many] Nahradit { $count }
   *[other] Nahradit { $count }
    }
replace-preview-more = Zobrazeno je pouze prvních 200 změněných řádků.
replace-preview-stale = Dokument se změnil, nic nebylo nahrazeno. Spusťte znovu Nahradit vše.
encoding-detected = Otevřeno v kódování { $encoding } (zjištěno z obsahu souboru).
encoding-suggested = Navrženo podle obsahu souboru: { $encoding }. Před otevřením zkontrolujte náhled.
app-about = O aplikaci Text³
menu-help = Nápověda
app-help = Nápověda k Text³
app-keyboard-shortcuts = Klávesové zkratky
app-report-problem = Nahlásit problém
about-version = Verze { $version }
about-license = Svobodný a otevřený software pod licencí Mozilla Public License 2.0.
about-ai = Vyvíjeno s pomocí AI (Claude od Anthropic) pod vedením správce projektu.
about-notices = Komponenty třetích stran a jejich licence jsou uvedeny v souboru THIRD_PARTY_NOTICES, který je součástí každého vydání.
about-source = Zdrojový kód a hlášení chyb na GitHubu
about-privacy = Zásady ochrany osobních údajů
about-sponsor = Podpořit Text³ na GitHubu
about-support = Text³ je zdarma, funguje offline a neobsahuje reklamy ani sledování. Vývoj je financován sponzorstvím.
about-support-store = Text³ je zdarma a funguje offline, bez reklam a sledování.
about-star = Dát Text³ hvězdičku na GitHubu
support-title = Podpořte Text³
support-sponsor = Sponzorovat na GitHubu
support-star = Dát hvězdičku na GitHubu
support-thanks = Děkujeme, že používáte Text³.
support-done = Hotovo
support-dont-show = Už nezobrazovat
settings-support-note = Zobrazovat výzvu k podpoře po aktualizacích
support-link-hint = Otevře github.com v prohlížeči
# The optional support purchase of the store builds. "Support" means backing
# the project, not technical help; do not write "donate". $price is the
# store's own price text, such as "4.99 €".
app-support = Podpořit Text³…
support-once = Podpůrný nákup je jednorázová platba. Je dobrovolný a nic neodemyká.
support-buy = Podpořit částkou { $price }
support-loading = Načítání cen z obchodu.
support-unreachable = Obchod se nepodařilo kontaktovat.
support-retry = Zkusit znovu
support-disabled = Nákupy jsou na tomto zařízení vypnuté.
support-working = Čeká se na obchod.
support-pending = Čeká se na schválení.
support-failed = Nákup se nezdařil.
support-bought = Děkujeme za podporu.
tools-xml-validate = Ověřit XML
tools-yaml-validate = Ověřit YAML
tools-markup-valid = { $format } je platný
file-open-recent = Otevřít nedávné…
file-save-all = Uložit vše
file-revert = Vrátit k uloženému
recent-hint = Pište pro filtrování nedávných souborů
recent-none = Zatím žádné nedávné soubory.
revert-title = Zahodit změny v souboru { $name }?
revert-body = Soubor bude znovu načten z disku. Příkaz Zpět vrátí vaše změny.
revert-confirm = Zahodit a znovu načíst
revert-done = Soubor { $name } byl znovu načten z disku.
status-saved-all = { $count ->
    [0] Není co uložit.
    [one] Uložen 1 soubor.
    [few] Uloženy { $count } soubory.
    [many] Uloženo { $count } souboru.
   *[other] Uloženo { $count } souborů.
    }
edit-toggle-comment = Přepnout řádkový komentář
edit-complete-word = Dokončit slovo
menu-bookmarks = Záložky
edit-toggle-bookmark = Přepnout záložku
edit-next-bookmark = Další záložka
edit-prev-bookmark = Předchozí záložka
edit-go-to-bookmark = Přejít na záložku…
edit-clear-bookmarks = Vymazat záložky
bookmark-added = Záložka přidána na řádek { $line }.
bookmark-removed = Záložka odebrána z řádku { $line }.
bookmark-wrapped-first = Pokračuje se od první záložky.
bookmark-wrapped-last = Pokračuje se od poslední záložky.
bookmark-none = Tento dokument nemá žádné záložky.
bookmark-cleared = Záložky vymazány.
bookmark-hint = Pište pro filtrování záložek
bookmark-line = Řádek { $line }
menu-markdown = Markdown
edit-md-bold = Tučné
edit-md-italic = Kurzíva
edit-md-code = Kód v textu
edit-md-link = Odkaz
edit-md-heading = Nadpis
edit-md-bullet = Odrážkový seznam
edit-md-numbered = Číslovaný seznam
edit-md-task = Seznam úkolů
edit-md-quote = Citace
md-heading-level = Nadpis úrovně { $level }.
md-heading-removed = Nadpis odstraněn.
edit-indent = Odsadit řádky
edit-outdent = Zrušit odsazení řádků
comment-unsupported = Tento typ souboru nemá řádkové komentáře.
completion-list = Návrhy
completion-count = { $count ->
    [one] Jeden návrh
    [few] { $count } návrhy
    [many] { $count } návrhu
   *[other] { $count } návrhů
    }
completion-none = Žádné návrhy
tab-close-others = Zavřít ostatní karty
tab-close-all = Zavřít všechny karty
file-copy-path = Kopírovat cestu k souboru
file-reveal-macos = Zobrazit ve Finderu
file-reveal-windows = Zobrazit v Průzkumníkovi
file-reveal-other = Zobrazit ve správci souborů
status-path-copied = Cesta k souboru byla zkopírována.
tabs-kept-unsaved = { $count ->
    [one] 1 karta s neuloženými změnami zůstala otevřená.
    [few] { $count } karty s neuloženými změnami zůstaly otevřené.
    [many] { $count } karty s neuloženými změnami zůstalo otevřených.
   *[other] { $count } karet s neuloženými změnami zůstalo otevřených.
    }
status-indent-tabs = Tabulátory
status-indent-spaces = Mezery: { $count }
find-searching = Hledání…
compare-ignore-whitespace = Ignorovat mezery
tools-compare-file = Porovnat se souborem…
compare-file-failed = Nelze porovnat se souborem { $name }: { $reason }
cli-help =
    Použití:
      text3 [SOUBOR…]             otevřít soubory
      text3 SOUBOR:12:5           otevřít soubor na řádku a sloupci
      text3 --wait SOUBOR         počkat, dokud se soubory nezavřou
      text3 -                     otevřít výstup jiného programu
      text3 --diff LEVÝ PRAVÝ     porovnat dva soubory vedle sebe
      text3 --version             zobrazit verzi
      text3 --help                zobrazit tuto nápovědu
    Před názvy souborů začínajícími pomlčkou použijte --.
input-too-large = Vstup je větší než { $size } MB a nebyl otevřen.
input-unreadable = Vstup se nepodařilo přečíst jako text UTF-8 nebo UTF-16.
cli-unknown-option = Neznámá volba { $option }.
cli-diff-needs-two = --diff vyžaduje dva soubory: text3 --diff LEVÝ PRAVÝ
window-move-tab-left = Přesunout kartu doleva
window-move-tab-right = Přesunout kartu doprava
edit-skip-occurrence = Přeskočit na další výskyt
edit-select-all-occurrences = Vybrat všechny výskyty
too-many-cursors = Bylo by potřeba více než 10 000 kurzorů. Nic nebylo vybráno.
no-word-at-cursor = U kurzoru není žádné slovo.
edit-insert-at-cursors = Vložit text nebo čísla…
insert-at-cursors-hint = Text nebo čísla jako 1, 10+5, 001, 0x0A
insert-at-cursors-empty = Napište text nebo počáteční číslo s volitelným +krokem nebo -krokem. Začněte apostrofem, chcete-li vložit číslo jako text.
insert-at-cursors-numbers = Vloží { $values } na { $count ->
        [one] 1 kurzor
       *[other] { $count } kurzorů
    }
insert-at-cursors-text = Vloží „{ $text }“ na { $count ->
        [one] 1 kurzor
       *[other] { $count } kurzorů
    }
insert-at-cursors-below-zero = Řada klesne pod 0 u kurzoru { $n }. Použijte menší krok.
insert-at-cursors-too-large = Řada je u kurzoru { $n } příliš velká. Použijte menší začátek nebo krok.
insert-at-cursors-nothing = Nic nebylo vloženo.
tools-play-macro-times = Přehrát makro vícekrát…
macro-times-hint = Počet opakování
macro-times-note = Od 1 do { $max }
macro-times-invalid = Zadejte číslo od 1 do { $max }.
view-outline = Osnova
view-distraction-free = Režim bez rušení
focus-mode-on = Režim bez rušení. Ukončíte klávesou Esc.
focus-mode-off = Režim bez rušení vypnut
view-log-follow = Sledovat protokol
view-compare-ignore-whitespace = Ignorovat mezery při porovnání
outline-empty = V tomto dokumentu nejsou žádné nadpisy.
outline-close = Zavřít osnovu
folder-replace-placeholder = Nahradit čím
folder-replace-name = Nahradit ve složce čím
folder-replace-run = Nahradit v souborech…
replace-files-title = Nahradit { $count ->
    [one] 1 shodu
    [few] { $count } shody
    [many] { $count } shody
   *[other] { $count } shod
    } v { $files ->
    [one] 1 souboru
    [few] { $files } souborech
    [many] { $files } souboru
   *[other] { $files } souborech
    }?
replace-files-body = Soubory otevřené na kartě se změní přímo tam a změnu lze vrátit zpět; uložte je sami. Ostatní soubory se uloží hned a jejich předchozí obsah se uchová v místní historii, pokud je zapnutá. Soubor, který se mezitím změnil na disku, se přeskočí.
replace-files-confirm = { $files ->
    [one] Nahradit v { $files } souboru
    [few] Nahradit ve { $files } souborech
    [many] Nahradit v { $files } souborech
   *[other] Nahradit v { $files } souborech
}
replace-files-no-history = Místní historie je vypnutá, nyní uložené soubory nelze obnovit.
replace-files-done = { $count ->
    [one] Nahrazena 1 shoda
    [few] Nahrazeny { $count } shody
    [many] Nahrazeno { $count } shody
   *[other] Nahrazeno { $count } shod
    } v { $files ->
    [one] 1 souboru
    [few] { $files } souborech
    [many] { $files } souboru
   *[other] { $files } souborech
    } (otevřeno na kartách: { $open }, neuloženo).
replace-files-failed = { $failed ->
    [one] 1 soubor nebyl změněn:
    [few] { $failed } soubory nebyly změněny; první:
    [many] { $failed } souboru nebylo změněno; první:
   *[other] { $failed } souborů nebylo změněno; první:
    } { $first }
image-outside = Tento obrázek je mimo složku dokumentu.
image-allow = Zobrazit obrázky z této složky
cli-help-integration =
    Integrace se správcem souborů (jen pro aktuálního uživatele):
      text3 --register            přidat Text³ do nabídky „Otevřít v aplikaci“ (Linux, Windows)
      text3 --unregister          znovu jej odebrat
      text3 --default-apps[=plain,markdown,code,data,web]
                                  nastavit Text³ jako výchozí aplikaci pro tyto soubory
cli-registered = Text³ byl přidán do nabídky „Otevřít v aplikaci“. { $place }
cli-unregistered = Text³ byl odebrán z nabídky „Otevřít v aplikaci“.
cli-register-failed = Integraci se správcem souborů nebylo možné změnit: { $reason }
cli-register-macos = V macOS není potřeba nic registrovat: jakmile je Text³.app ve složce Aplikace, Finder jej nabídne v nabídce „Otevřít v aplikaci“.
cli-register-store-windows = Verze z Microsoft Storu nepotřebuje registraci: Windows nabízí Text³ v nabídce „Otevřít v programu“ a výchozí aplikace se volí v Nastavení › Aplikace › Výchozí aplikace.
cli-default-apps-set = Text³ nyní otevírá tyto typy souborů: { $types }
cli-default-apps-unknown = Neznámá skupina typů souborů: { $group }. Známé skupiny: plain, markdown, code, data, web.
setup-title = Nastavit Text³
default-apps-title = Otevírat soubory v Text³
default-apps-body = Text³ může být aplikace, která tyto soubory otevře po dvojitém kliknutí. Později to můžete změnit v Nastavení › Obecné.
default-apps-body-windows = Ve Windows si výchozí aplikace volíte sami: Text³ otevře Nastavení › Výchozí aplikace, kde vyberete Text³ pro každý typ souboru.
default-apps-unavailable = Tato kopie Text³ nemůže měnit výchozí aplikace: je to přenosná kopie, nebo v macOS nebyla spuštěna z Text³.app.
# Do not translate xdg-mime and xdg-utils (program and package names).
default-apps-unavailable-xdg = Text³ nemůže změnit výchozí aplikace: chybí program xdg-mime. Nainstalujte balíček xdg-utils a pak toto okno otevřete znovu.
default-apps-stopped = Úloha na pozadí se zastavila.
default-apps-plain = Text a protokoly
default-apps-markdown = Markdown
default-apps-code = Zdrojový kód a skripty
default-apps-data = Data a konfigurace
default-apps-web = Webové stránky a styly
default-apps-is-default = již Text³
default-apps-apply = Nastavit Text³ jako výchozí
default-apps-open-settings = Otevřít Nastavení Windows
default-apps-not-now = Teď ne
default-apps-close = Zavřít
window-close = Zavřít
default-apps-done = Text³ nyní otevírá vybrané typy souborů.
default-apps-settings-opened = Nastavení Windows je otevřené: vyberte Text³ pro typy souborů, které má otevírat.
default-apps-failed = Výchozí aplikace se nepodařilo změnit: { $reason }
settings-default-apps = Výchozí aplikace
settings-default-apps-button = Vybrat typy souborů…
settings-tab-general = Obecné
settings-tab-editor = Editor
settings-tab-appearance = Vzhled
settings-shortcut-search = Hledat příkazy nebo klávesy
settings-font = Písmo
settings-font-default = Vestavěné neproporcionální
settings-font-filter = Filtrovat písma
settings-font-none = Žádná odpovídající písma
settings-font-count = { $count ->
    [one] { $count } písmo
    [few] { $count } písma
    [many] { $count } písma
   *[other] { $count } písem
    }
settings-font-loading = Hledání nainstalovaných písem…
settings-font-missing = Písmo { $font } nebylo nalezeno; používá se vestavěné písmo.
language-auto = Rozpoznat automaticky
language-choose = Vyberte jazyk syntaxe této karty
tools-xml-format = Formátovat XML
tools-save-macro = Uložit makro…
tools-play-saved-macro = Přehrát uložené makro…
tools-delete-saved-macro = Smazat uložené makro…
macro-save-hint = Název makra
macro-save-note = Uložené makro se stejným názvem bude nahrazeno.
macro-save-empty = Není co uložit: nejprve nahrajte makro.
macro-saved = Makro uloženo: { $name }
macro-deleted = Makro smazáno: { $name }
macro-name-invalid = Zadejte název o délce 1 až { $max } znaků na jednom řádku.
macro-save-too-large = Toto makro je příliš dlouhé na uložení.
macro-save-full = Lze uložit nejvýše { $max } maker. Nejprve některé smažte.
macro-save-failed = Makra se nepodařilo uložit: { $error }
macro-saved-hint = Pište pro filtrování uložených maker
macro-saved-none = Zatím žádná uložená makra.
settings-shortcut-import-npp = Importovat z Notepad++…
settings-shortcut-import-npp-hint = Vyberte soubor shortcuts.xml z Notepad++. Ve Windows je v %AppData%\Notepad++\shortcuts.xml.
settings-shortcut-import-npp-done = Importováno z Notepad++: { $imported }. Přeskočeno: { $skipped }. Zbývající konflikty: { $conflicts }.
settings-shortcut-import-npp-failed = Soubor { $name } nelze importovat: { $reason }
settings-shortcut-import-npp-too-large = Soubor je větší než 1 MiB.
settings-shortcut-import-npp-invalid = Soubor není platný shortcuts.xml z Notepad++.
view-split-right = Rozdělit vpravo
view-split-down = Rozdělit dolů
view-close-pane = Zavřít podokno
view-focus-next-pane = Přejít na další podokno
view-focus-prev-pane = Přejít na předchozí podokno
view-focus-next-region = Přejít na další oblast
view-focus-prev-region = Přejít na předchozí oblast
status-pane-limit = Bylo dosaženo limitu podoken (nejvýše { $max }).
a11y-csv-grid = Tabulka CSV
a11y-log-lines = Řádky protokolu
a11y-grid-cell = Řádek { $row }, sloupec { $column }: { $name }
a11y-grid-cell-plain = Řádek { $row }, sloupec { $column }
a11y-grid-column-header = Záhlaví sloupce { $column }
a11y-grid-row-header = Řádek { $row }
a11y-edit-field = Úprava: { $item }
a11y-json-tree = Strom JSON
a11y-xml-tree = Strom XML
a11y-yaml-tree = Strom YAML
a11y-tree-item = Úroveň { $level }
a11y-tree-item-expanded = Úroveň { $level }, rozbaleno
a11y-tree-item-collapsed = Úroveň { $level }, sbaleno
a11y-tree-object = Objekt, položek: { $count }
a11y-tree-list = Seznam, prvků: { $count }
a11y-tree-element = Prvek { $name }
a11y-tree-attribute = Atribut { $name }
a11y-tree-text = Text
a11y-pane = Podokno { $pane } z { $count }: { $name }
a11y-pane-active = Podokno { $pane } z { $count }: { $name }, aktivní
a11y-pane-editor = Textový editor, podokno { $pane } z { $count }: { $name }
a11y-mermaid-flowchart = Vývojový diagram. Uzlů: { $nodes }, spojení: { $links }.
a11y-mermaid-sequence = Sekvenční diagram. Účastníků: { $participants }, zpráv: { $messages }.
a11y-mermaid-state = Stavový diagram. Stavů: { $states }, přechodů: { $transitions }.
a11y-mermaid-class = Diagram tříd. Tříd: { $classes }, vztahů: { $relations }.
a11y-mermaid-er = ER diagram. Entity: { $entities }, vztahy: { $relations }.
a11y-mermaid-gantt = Ganttův diagram, { $title }. Oddíly: { $sections }, úkoly: { $tasks }, od { $start } do { $end }.
a11y-mermaid-gantt-untitled = Ganttův diagram. Oddíly: { $sections }, úkoly: { $tasks }, od { $start } do { $end }.
preview-mermaid-gantt-excludes = Vyloučené dny se ignorují; doby trvání počítají kalendářní dny.
a11y-mermaid-pie = Výsečový graf, { $title }. { $list }.
a11y-mermaid-pie-untitled = Výsečový graf. { $list }.
a11y-mermaid-journey = Cesta uživatele, { $title }. Oddíly: { $sections }, úkoly: { $tasks }.
a11y-mermaid-journey-untitled = Cesta uživatele. Oddíly: { $sections }, úkoly: { $tasks }.
preview-mermaid-journey-score = { $score }/5
a11y-mermaid-timeline = Časová osa, { $title }. Období: { $periods }, události: { $events }.
a11y-mermaid-timeline-untitled = Časová osa. Období: { $periods }, události: { $events }.
a11y-mermaid-mindmap = Myšlenková mapa, { $root }. Nápady: { $ideas }.
a11y-mermaid-quadrant = Kvadrantový graf, { $title }. Body: { $list }.
a11y-mermaid-quadrant-untitled = Kvadrantový graf. Body: { $list }.
preview-mermaid-pie-ignored = Výseče s nulovou nebo zápornou hodnotou se nezobrazují.
a11y-task-empty = Prázdný úkol
a11y-shortcut-change = Změnit klávesovou zkratku pro { $command }
a11y-shortcut-change-current = Změnit klávesovou zkratku pro { $command }, nyní { $keys }
a11y-shortcut-reset = Obnovit klávesovou zkratku pro { $command }
status-line-ending-choose = Změnit konce řádků tohoto souboru
status-encoding-choose = Znovu otevřít nebo uložit s jiným kódováním
status-indent-choose = Změnit odsazení tohoto souboru
status-position-choose = Přejít na řádek
a11y-settings-sections = Oddíly nastavení
a11y-tab-strip = Otevřené soubory
a11y-tab-unsaved = { $name }, neuložené změny
a11y-tab-log = { $name }, prohlížeč protokolu, jen pro čtení
a11y-tab-compare = { $left } porovnáno s { $right }
migration-copied = Nastavení a data z dřívější verze byla zkopírována do Text³. Původní složky zůstaly beze změny.

# Character and word count (status bar)
# How one thousand is written with digit grouping: the characters between
# 1 and 000 separate groups of three digits.
number-thousand = 1{ "\u00A0" }000
count-status = Znaky: { $chars } · Slova: { $words }
count-status-selection = Znaky: { $chars } z { $total-chars } · Slova: { $words } z { $total-words }
count-choose = Počet znaků, slov, řádků a bajtů
count-a11y-pending = Znaky a slova zatím nespočítány. Otevřete pro výpočet.
count-heading-selection = Výběr
count-heading-document = Dokument
count-characters = Znaky
count-characters-no-spaces = Znaky (bez mezer)
count-words = Slova
count-lines = Řádky
count-bytes = Bajty ({ $encoding })
count-unencodable = Některé znaky nelze uložit v kódování { $encoding }.
count-counting = Počítání…
settings-show-counts = Zobrazovat počet znaků a slov ve stavovém řádku
view-folder-sidebar = Postranní panel složky
file-open-folder = Otevřít složku…
view-reveal-in-sidebar = Ukázat aktivní soubor v postranním panelu
sidebar-refresh = Obnovit
sidebar-close = Zavřít postranní panel složky
sidebar-name = Postranní panel složky: { $folder }
sidebar-name-empty = Postranní panel složky
sidebar-empty-title = Žádná složka není otevřena
sidebar-empty-body = Otevřete složku a uvidíte zde její soubory.
sidebar-loading = Načítání…
sidebar-more = { $count ->
    [one] … a 1 další
   *[other] … a { $count } dalších
    }
sidebar-failed = Složku nelze přečíst: { $reason }
sidebar-open = Otevřít
sidebar-open-other-pane = Otevřít v druhém podokně
sidebar-new-file = Nový soubor
sidebar-new-folder = Nová složka
sidebar-rename = Přejmenovat
sidebar-trash = Přesunout do koše
sidebar-name-field = Název
sidebar-trashed = Přesunuto do { $bin ->
   *[other] koše
    }: { $name }
sidebar-bin-macos = Koš
sidebar-bin-windows = Koš
sidebar-bin-other = Koš
sidebar-trash-title = Přesunout { $name } do { $bin ->
   *[other] koše
    }?
sidebar-trash-body = Položek uvnitř: { $count }. Můžete ji obnovit z { $bin ->
   *[other] koše
    }.
sidebar-err-exists = { $name } tu už existuje.
sidebar-err-invalid = Název nesmí být prázdný ani obsahovat \ : * ? { "\"" } < > |.
sidebar-err-outside = Toto je mimo otevřenou složku.
sidebar-err-rename = Nelze přejmenovat { $name }: { $reason }. Nic se nezměnilo.
sidebar-err-create = Nelze vytvořit { $name }: { $reason }. Nic se nezměnilo.
sidebar-err-trash = { $name } nelze přesunout do { $bin ->
   *[other] koše
    }: { $reason }. Nebylo smazáno.
sidebar-renamed = Přejmenováno: { $name }
sidebar-created = Vytvořeno: { $name }
file-rename = Přejmenovat soubor
goto-anything-no-folder = Uložte soubor nebo otevřete složku, abyste viděli její soubory.

language-open-folder = Otevřít složku definic jazyků
language-folder-failed = Složku definic jazyků nelze otevřít: { $reason }
language-loaded = Jazyk „{ $name }“ byl načten.
language-error-line = { $file }, řádek { $line }: { $reason }
language-error-format = očekáváno klíč = hodnota
language-error-key = neznámý klíč „{ $key }“
language-error-value = „{ $key }“ má nepovolenou hodnotu
language-error-limit = „{ $key }“ má více než { $max } položek
language-error-name = { $file }: název chybí nebo jej již používá jiný jazyk
language-error-size = { $file } je větší než { $max } KB
language-error-read = { $file } nelze přečíst: { $reason }
language-error-encoding = { $file } není text v kódování UTF-8
language-error-too-many = { $file } nebyl načten: čte se jen prvních { $max } souborů jazyků
language-error-skipped = { $error }. Tento soubor nebyl načten; ostatní jazyky fungují dál. Opravte jej a uložte znovu.

language-pick-hint = Pište pro filtrování jazyků syntaxe
theme-error-line = { $file }, řádek { $line }: { $reason }
theme-error-format = očekáváno klíč = hodnota
theme-error-key = neznámý klíč „{ $key }“
theme-error-color = „{ $key }“ není barva ve formátu #RRGGBB
theme-error-style = „{ $key }“ smí mít za barvou jen bold, italic nebo underline
theme-error-name = { $file }: název chybí
theme-error-size = { $file } je větší než { $max } KB
theme-error-encoding = { $file } není text v kódování UTF-8
theme-error-read = { $file } nelze přečíst: { $reason }
theme-error-too-many = { $file } nebyl načten: čte se jen prvních { $max } souborů motivů
theme-error-kept = { $error }. Motiv si ponechává dosavadní vzhled; opravte soubor a uložte znovu.
theme-file-missing = Soubor motivu chybí nebo je prázdný. Motiv si ponechává dosavadní vzhled; obnovte soubor a uložte jej.
theme-contrast-low = Nízký kontrast: „{ $key }“ na „{ $background }“ má { $ratio }:1. Doporučuje se alespoň { $needed }:1.

file-print = Tisk…
file-export-pdf = Exportovat do PDF…
print-line-numbers = Čísla řádků
print-syntax-colors = Barvy syntaxe
print-header-footer = Záhlaví a zápatí
print-range = Text k tisku
print-range-all = Celý text
print-range-selection = Výběr
print-markdown-label = Markdown:
print-markdown = Markdown
print-markdown-source = Zdroj
print-markdown-preview = Náhled
print-page-of = Strana { $page } z { $pages }
print-preparing = Příprava { $name } k tisku
print-failed = { $name } nebyl vytištěn. Váš text se nezměnil.
print-quit-waiting = Text³ se ukončí, až bude { $name } odeslán na tiskárnu. Opětovným ukončením skončíte hned.
print-quit-waiting-export = Text³ se ukončí, až bude { $pdf } uložen. Opětovným ukončením skončíte hned bez něj.
pdf-export-title = Exportovat do PDF
pdf-export-button = Exportovat
pdf-export-selection = Pouze výběr
pdf-exporting = Exportuje se { $pdf }. Stisknutím Esc export zastavíte.
pdf-exported = Exportováno: { $pdf }
pdf-export-failed = { $pdf } nebyl uložen: { $reason }. Váš text se nezměnil. Vyberte jiné místo a zkuste to znovu.
pdf-export-tab-closed = { $pdf } nebyl exportován: jeho karta byla zavřena.
pdf-reason-denied = do této složky nemůžete ukládat
pdf-reason-full = disk je plný
pdf-reason-no-printer = tiskárna „Microsoft Print to PDF“ je vypnutá ve Funkcích systému Windows nebo není nainstalována
pdf-reason-printer = tiskárna „Microsoft Print to PDF“ ohlásila problém s úlohou
pdf-reason-other = systém nemohl PDF zapsat
pdf-reason-open = tento soubor je otevřený v Text³
pdf-export-in-use = { $pdf } používá jiná aplikace, proto nebyl nahrazen. Nové PDF je { $kept }.
pdf-export-appeared = Během exportu se objevil soubor { $pdf }, proto nebyl nahrazen. Nové PDF je { $kept }.
goto-anything-moved = Tato zkratka nyní tiskne. Přejít kamkoli je { $shortcut }.
macos-local-network-usage = Umožňuje dialogu tisku najít tiskárny ve vaší místní síti. Text³ to k ničemu jinému nepoužívá.

# Toolbar (#548)
view-toolbar = Panel nástrojů
menu-show = Zobrazit
settings-tab-toolbar = Panel nástrojů
settings-toolbar-show = Zobrazit panel nástrojů
settings-toolbar-items = Položky panelu nástrojů
settings-toolbar-move-up = Přesunout nahoru
settings-toolbar-move-down = Přesunout dolů
settings-toolbar-remove = Odebrat
settings-toolbar-add-command = Přidat příkaz…
settings-toolbar-add-separator = Přidat oddělovač
settings-toolbar-reset = Obnovit výchozí
settings-toolbar-hint = Příkazy se přidávají za vybranou položku. Pořadí změníte přetažením položek.
settings-toolbar-separator = Oddělovač
settings-toolbar-empty = Panel nástrojů nemá žádné položky. Přidejte příkaz nebo obnovte výchozí nastavení.
settings-toolbar-moved = { $command }, pozice { $position } z { $count }
toolbar-customize = Přizpůsobit panel nástrojů…
toolbar-hide = Skrýt panel nástrojů
toolbar-remove-item = Odebrat z panelu nástrojů
toolbar-more = Další příkazy panelu nástrojů
a11y-toolbar = Panel nástrojů
palette-add-to-toolbar = Vyberte příkaz, který chcete přidat na panel nástrojů
palette-on-toolbar = Na panelu nástrojů

# Toolbar appearance (#780)
toolbar-display = Zobrazit
toolbar-icons-only = Pouze ikony
toolbar-icons-text = Ikony a text
toolbar-text-only = Pouze text
toolbar-icon-size = Velikost ikon
toolbar-icon-small = Malé
toolbar-icon-large = Velké
toolbar-change-icon = Změnit ikonu…
toolbar-reset-icon = Obnovit ikonu

# Change marks against the committed version (#466)
tools-compare-committed = Porovnat s verzí v commitu
compare-committed-label = Verze v commitu
edit-next-change = Další změna
edit-prev-change = Předchozí změna
edit-stage-change = Připravit změnu k zapsání
edit-discard-change = Zahodit změnu
change-staged = Změna { $index } z { $total } připravena k zapsání.
change-staged-unsaved = Změna { $index } z { $total } připravena z textu v editoru (zatím neuloženo).
change-discarded = Změna { $index } z { $total } zahozena.
change-already-staged = Změna { $index } je už připravena k zapsání.
change-none-here = U kurzoru není žádná změna.
change-err-no-git = Git nebyl nalezen. Nic se nezměnilo.
change-err-locked = Git je zaneprázdněn jinou operací (index.lock). Zkuste to za chvíli znovu.
change-err-conflict = Tento soubor má konflikty při slučování. Nejprve je vyřešte.
change-err-failed = Změnu se nepodařilo připravit: { $reason }. Váš text zůstal beze změny.
change-err-encoding = Připravit lze jen soubory UTF-8. Nic se nezměnilo.
settings-change-marks = Označovat změněné řádky v okraji
change-added = Změna { $index } z { $total }, { $count ->
    [1] řádek { $first }
   *[other] řádky { $first } až { $last }
    }, přidáno
change-changed = Změna { $index } z { $total }, { $count ->
    [1] řádek { $first }
   *[other] řádky { $first } až { $last }
    }, změněno
change-deleted = Změna { $index } z { $total }, smazáno před řádkem { $line }
change-deleted-end = Změna { $index } z { $total }, smazáno na konci
change-none = Od posledního commitu žádné změny.
change-not-committed = Tento soubor nemá verzi v commitu.
change-too-large = Soubor je pro značky změn příliš velký.
compare-committed-unavailable = Čtení potvrzené verze se nepodařilo spustit.
change-tip-added = Přidaný řádek
change-tip-changed = Změněný řádek
change-tip-deleted = Smazané řádky výše
settings-keymode = Režim kláves
settings-keymode-standard = Standardní
settings-keymode-vim = Vim
view-vim-mode = Klávesy Vim
vim-mode-normal = NORMAL
vim-mode-insert = VKLÁDÁNÍ
vim-mode-visual = VÝBĚR
vim-mode-visual-line = VÝBĚR ŘÁDKŮ
vim-announce-normal = Normální režim
vim-announce-insert = Režim vkládání
vim-announce-visual = Režim výběru
vim-announce-visual-line = Režim výběru řádků
vim-too-large = Takový počet by vytvořil příliš mnoho textu. Nic se nezměnilo.
vim-label-search = Hledat
vim-label-search-back = Hledat zpět
vim-label-command = Příkazový řádek
vim-not-found = Vzor nenalezen: { $pattern }
vim-no-search = Žádné předchozí hledání
vim-not-a-command = Toto není příkaz Text³: { $text }
vim-press-esc = Nic se nezměnilo. Pokračujte stisknutím klávesy Esc.
vim-macro-not-kept = Makro { $name } se nenahrálo: myš, nabídky a hledání nelze přehrát.
vim-macro-none-yet = Žádné makro k zopakování.
vim-macro-missing = Makro { $name } neexistuje.
vim-macro-ended = Makro bylo zastaveno: běželo příliš dlouho nebo vytvořilo příliš mnoho textu. Zpět vrátí všechno.

# Extension packages, data only (#942). A package is a folder in the
# extensions folder; “package” and “extension” mean that, not a software
# update or a spelling dictionary.
extensions-open-folder = Otevřít složku rozšíření
extensions-folder-failed = Složku rozšíření se nepodařilo otevřít: { $reason }
menu-extensions = Rozšíření
extensions-install-folder = Instalovat rozšíření ze složky…
extensions-install-file = Instalovat rozšíření ze souboru…
extensions-file-filter = Archiv rozšíření
extensions-manage = Spravovat rozšíření…
extensions-use = Používat rozšíření
extensions-none = Nejsou nainstalována žádná rozšíření.
extension-not-loaded = Nenačteno: { $reason }
extension-remove = Odebrat…
extension-remove-name = Odebrat „{ $name }“…
extension-install-title = Instalovat „{ $name }“?
extension-replace-title = Nahradit „{ $name }“?
extension-install-version = Verze { $version }
extension-install-author = Autor: { $author }
extension-install-description = Popis: { $description }
extension-install-contents = Jazyky: { $languages }, motivy: { $themes }, recepty: { $recipes }
extension-install-data-only = Obsahuje pouze data. Žádný kód se nespouští.
extension-install-commands = Příkazy: { $names }
extension-command-name = „{ $name }“
extension-code-unavailable = Tato verze Text³ nespouští kód rozšíření, takže jeho příkazy nejsou k dispozici.
extension-install-hash = SHA-256
extension-replace-installed = Nainstalováno: verze { $version }
extension-replace-new = Nové: verze { $version }
extension-replace-note = Nainstalované soubory budou odstraněny.
extension-replace-unreadable = Nainstalovanou verzi nelze přečíst.
extension-install-confirm = Instalovat
extension-replace-confirm = Nahradit
extension-installed = Rozšíření nainstalováno: { $name }
extension-preparing = Kontrola rozšíření…
extension-same = Toto rozšíření už je nainstalováno.
extension-install-failed = Nenainstalováno: { $reason }. Nic se nezměnilo.
extension-error-archive = archiv je poškozený nebo ho nelze přečíst
extension-error-entry = „{ $file }“ má nepovolenou cestu
extension-error-duplicate = „{ $file }“ se vyskytuje dvakrát
extension-error-archive-size = archiv se rozbalí na příliš mnoho dat
extension-error-write = soubory se nepodařilo zapsat
extension-error-changed = nainstalované rozšíření se po zobrazení dialogu změnilo
extension-error-read = soubory se nepodařilo přečíst
extension-what-mb = MB
extension-error-package = { $package }: { $reason }
extension-error-manifest = package.toml chybí nebo je neplatný
extension-error-id = název složky smí obsahovat jen a-z, 0-9 a „-“, nejvýše 32 znaků
extension-error-file-id = název souboru smí obsahovat jen a-z, 0-9 a „-“, nejvýše 32 znaků
extension-error-limit = více než { $max } { $what }
extension-what-packages = balíčků
extension-what-files = souborů
extension-error-link = „{ $file }“ je odkaz; odkazy se nenásledují
extension-error-recipe = { $file } není text UTF-8 o velikosti nejvýše { $max } KB
extension-error-module = { $file } chybí nebo je větší než { $max } MB
extension-error-wasm = { $file } není modul WebAssembly
extension-error-api = package.toml požaduje „api“, které tato verze Text³ nemá
extension-error-commands = příkazy vyžadují „api = 1“, klíče „command.1“ až „command.16“, každý s názvem o 1 až 40 znacích bez uvozovek, a soubor { $file }
extension-error-clash = „{ $name }“ se už používá; tento nebyl načten
extension-error-claimed = „{ $name }“ používá typy souborů, které už zpracovává vestavěný jazyk; tento nebyl načten
extension-error-more = a dalších problémů: { $count }
tools-run-extension-command = Spustit příkaz rozšíření…
extension-command-entry = Rozšíření „{ $package }“: { $command }
extension-command-hint = Zvolte příkaz rozšíření
extension-command-none = Žádné příkazy rozšíření. Nainstalujte rozšíření, které je má.
extension-command-done = { $name } – dokončeno.
extension-command-failed = { $name } – příkaz neproběhl: { $reason }. Váš text nebyl změněn.
extension-command-message = { $name } – beze změny. Zpráva rozšíření: { $message }
extension-command-stale = Během běhu příkazu { $name } se změnila karta nebo text. Váš text nebyl změněn.
extension-command-dialog = Když příkaz { $name } skončil, bylo otevřené dialogové okno. Váš text nebyl změněn.
extension-reason-limit = potřebuje více času nebo paměti, než smí rozšíření použít
extension-reason-input = text je větší než { $max } MB
extension-reason-result = výsledek je příliš velký
extension-reason-code = jeho kód se nepodařilo spustit
extension-reason-changed = jeho soubory se změnily; zvolte ho znovu
extension-reason-encoding = tento soubor není v UTF-8
extension-reason-cancelled = byl zrušen
extension-reason-gone = rozšíření bylo vypnuto nebo odebráno
extension-turned-off = Rozšíření „{ $name }“ bylo vypnuto, protože třikrát narazilo na limit. Zapnout ho můžete v Nastavení › Rozšíření.
extension-install-code = Obsahuje kód: { $count ->
        [one] 1 textový příkaz
        [few] { $count } textové příkazy
       *[other] { $count } textových příkazů
    }. Kód dostane jen text, na kterém ho spustíte, a několik údajů o něm (jazyk, konce řádků, šířku tabulátoru). Nemá přístup k vašim souborům ani k síti.
extension-what-recipe-mb = MB souborů receptů

settings-icons = Ikony
settings-icons-default = Text³ (výchozí)
icon-pack-error-size = Sada ikon „{ $name }“ je větší než { $max } KB; použijí se vestavěné ikony
icon-pack-error-encoding = Sada ikon „{ $name }“ není text UTF-8; použijí se vestavěné ikony
icon-pack-error-read = Sadu ikon „{ $name }“ se nepodařilo přečíst: { $reason }
icon-pack-skipped = Sada ikon „{ $name }“: { $count } nepoužito, místo nich se kreslí vestavěné ikony. První problém na řádku { $line }: { $reason }
icon-pack-why-syntax = nerozumím
icon-pack-why-range = číslo je mimo rozsah -2 až 18 (poloměr kruhu 0,1 až 10)
icon-pack-why-size = příliš mnoho úseček nebo bodů
icon-pack-why-duplicate = ikona je definována dvakrát
icon-pack-why-many = čte se jen prvních 200 ikon

# Recipes (#956)
menu-recipes = Recepty
tools-run-recipe = Spustit recept…
tools-open-recipes-folder = Otevřít složku receptů
recipe-palette-entry = Recept: { $name }
recipe-pick-hint = Vyberte recept ke spuštění
recipe-pick-none = Zatím žádné recepty. Vložte soubory .t3recipe.json do složky receptů (Nástroje › Recepty › Otevřít složku receptů).
recipe-error-step-failed = Krok { $n } ({ $action }) se nepodařilo provést: { $reason }. Váš text nebyl změněn.
recipe-error-unknown-step = Tento recept používá akci, kterou Text³ nezná ({ $id }). Nebyl spuštěn.
recipe-error-invalid = Tento soubor receptu není platný. Váš text nebyl změněn.
recipe-cancelled = Recept byl zrušen. Váš text nebyl změněn.
recipe-done = Recept dokončen. Kroky: { $count }. Zpět jej vrátí.
recipe-stale = Text se změnil během běhu receptu. Váš text nebyl změněn.
recipe-reason-too-large = výsledek je větší než 64 MB
recipe-running = Spouští se { $name }…
recipe-preview-title = Náhled: { $name }
recipe-preview-confirm = Použít recept
recipe-folder-failed = Složku receptů se nepodařilo otevřít: { $reason }
recipe-loading = Hledání receptů…
recipe-error-crashed = Recept se nečekaně zastavil. Váš text nebyl změněn.
recipe-example-tidy-lines = Uklidit řádky
recipe-example-unique-sorted = Jedinečné seřazené řádky
recipe-example-base64-json = Dekódovat Base64 na čitelný JSON
recipe-example-json-url = Minifikovat JSON pro URL
recipe-example-spaces-lf = Mezery a LF
recipe-example-label = { $name } (ukázka)
tools-copy-example-recipe = Zkopírovat ukázkový recept…
recipe-copy-hint = Vyberte ukázku ke zkopírování
recipe-copied = Zkopírováno do vašich receptů: { $name }
recipe-copy-failed = Ukázku se nepodařilo zkopírovat: { $reason }
tools-save-recipe = Uložit poslední akce jako recept…
recipe-save-hint = Název receptu
recipe-save-note = Kroky: { $steps }. Váš recept se stejným názvem bude nahrazen.
recipe-save-empty = Není co uložit. Nejprve použijte některou akci z nabídky Nástroje, například Seřadit řádky.
recipe-save-too-long = Uložit lze nejvýše { $max } akcí. Nic nebylo uloženo.
recipe-save-full = Lze uložit nejvýše { $max } receptů. Nejprve některý smažte.
recipe-saved = Recept uložen: { $name }
recipe-save-failed = Recept se nepodařilo uložit: { $reason }
tools-new-recipe = Nový recept…
tools-edit-recipe = Upravit recept…
recipe-editor-title = Editor receptů
recipe-edit-hint = Vyberte recept k úpravě
recipe-steps = Kroky
recipe-add-step = Přidat krok…
recipe-no-steps = Zatím žádné kroky. Přidejte krok.
recipe-step-remove-empty = Odstranit prázdné řádky
recipe-step-reverse = Obrátit pořadí řádků
recipe-name-taken = Recept s tímto názvem už existuje.
settings-editor-example-recipes = Zobrazovat ukázkové recepty
save-cut-title = Uložení souboru { $name } se nedokončilo
save-cut-incomplete = Soubor může být neúplný.
save-cut-missing = Soubor už na disku není.
save-cut-unchecked = Text³ teď nemůže soubor přečíst, takže může být neúplný.
save-cut-kept = Text³ uchoval kopii textu, který soubor obsahoval před tímto uložením ({ $date }).
save-cut-newer = Váš novější neuložený text je také obnoven v kartě tohoto souboru.
save-cut-stays = Kopie zůstane, dokud ji neodstraníte.
save-cut-bad-copy = Text³ nemůže přečíst kopii dřívějšího textu.
save-cut-open = Otevřít starý text
save-cut-later = Později
save-cut-delete = Odstranit starý text
save-cut-tab = { $name } (starý text)
save-cut-conflict-body = Poslední uložení tohoto souboru se nedokončilo. Přepsáním nahradíte jeho současný obsah.
save-cut-delete-failed = Starý text se nepodařilo odstranit: { $reason }
error-file-dialog-unavailable = Nebyl nalezen dialog pro výběr souboru. Nainstalujte xdg-desktop-portal-gtk nebo zenity; vaše úpravy zůstávají otevřené.
