# Machine translation by Claude (AI); review by a native speaker required before release.
app-name = Text³
menu-file = Fájl
file-open = Megnyitás…
file-save = Mentés
status-tabs = { $count ->
    [one] Egy lap
   *[other] { $count } lap
    }
error-open = Nem sikerült megnyitni: { $name }.
menu-edit = Szerkesztés
file-new = Új lap
file-save-as = Mentés másként…
edit-undo = Visszavonás
edit-redo = Ismétlés
edit-select-all = Összes kijelölése
untitled = Névtelen
window-title = { $dirty ->
    [yes] ● { $name } — Text³
   *[no] { $name } — Text³
    }
status-position = Sor { $line }, oszlop { $column }
status-selections = { $count ->
    [one] 1 kijelölés
   *[other] { $count } kijelölés
    }
status-saved = Mentve: { $name }
encoding-utf8 = UTF-8
encoding-utf8-bom = UTF-8 BOM-mal
encoding-utf16le = UTF-16 LE
encoding-utf16be = UTF-16 BE
line-ending-lf = LF
line-ending-crlf = CRLF
line-ending-cr = CR
line-ending-mixed = Vegyes sorvégek
editor-accessible-name = Szövegszerkesztő
button-save = Mentés
button-dont-save = Nincs mentés
button-cancel = Mégse
button-apply = Alkalmaz
button-ok = OK
button-overwrite = Felülírás
button-save-as = Mentés másként…
dialog-unsaved-title = Menti a(z) { $name } módosításait?
dialog-unsaved-body = Ha nem menti, a módosítások elvesznek.
dialog-conflict-title = A(z) { $name } megváltozott a lemezen
dialog-conflict-body = Egy másik program módosította ezt a fájlt, miután megnyitotta. A felülírás ezeket a módosításokat lecseréli.
dialog-readonly-title = A(z) { $name } csak olvasható
dialog-readonly-body = Mentsen inkább egy másolatot más néven.
error-open-encoding = A(z) { $name } nem UTF-8 vagy UTF-16 szöveg. Nem lett megnyitva, így a tartalma változatlan. A kódolás kiválasztásához használja a Fájl > Újranyitás kódolással menüpontot.
error-save = Nem sikerült menteni: { $name }: { $reason }
menu-window = Ablak
edit-cut = Kivágás
edit-copy = Másolás
edit-paste = Beillesztés
app-quit = Kilépés a Text³ programból
app-hide = Text³ elrejtése
app-hide-others = Többi elrejtése
app-show-all = Összes megjelenítése
window-minimize = Kis méret
window-zoom = Nagyítás
status-recovered = Az előző munkamenet nem mentett módosításai visszaállítva
status-recovery-failed = Nem sikerült helyreállítási másolatot menteni: { $reason }
status-hot-exit-failed = A nem mentett módosításokat nem sikerült megőrizni a következő indításig ({ $reason }), ezért rákérdez.
status-hot-exit-too-large = { $name } túl nagy ahhoz, hogy a következő indításig megőrizze, ezért rákérdez.
end-session-saving = A nem mentett módosítások megőrzése a következő indításhoz
quit-waiting-unsaved = A Text³ kilép, amint a nem mentett módosításai megmaradnak a következő indításhoz.
quit-waiting-history = A Text³ kilép, amint a(z) { $name } bekerül a helyi előzményekbe. Lépjen ki újra az azonnali kilépéshez.
quit-waiting-history-clear = A Text³ kilép, amint a helyi előzmények törlődtek. Lépjen ki újra az azonnali kilépéshez.
status-restored-changed = { $name } megváltozott a lemezen, miután a nem mentett módosításait megőrizte. A szöveg a lapon van; a fájlhoz nem nyúlt.
status-restored-missing = { $name } már nincs a lemezen. A nem mentett szövege a lapon maradt; mentéskor a fájl újra létrejön.
edit-duplicate-line = Sor megkettőzése
edit-delete-line = Sor törlése
edit-join-lines = Sorok összefűzése
edit-move-line-up = Sor mozgatása fel
edit-move-line-down = Sor mozgatása le
file-close-tab = Lap bezárása
file-reopen-tab = Bezárt lap újranyitása
window-next-tab = Következő lap
window-prev-tab = Előző lap
tab-close = Lap bezárása
tab-missing-on-disk = Nem található a lemezen
tab-read-only = Csak olvasható
# Tooltip and accessible name of the arrow buttons at the left of the tab row.
# They scroll the row; they do not switch to another tab.
tabs-scroll-left = Lapok görgetése balra
tabs-scroll-right = Lapok görgetése jobbra
edit-find = Keresés…
edit-find-next = Következő keresése
edit-find-prev = Előző keresése
edit-replace = Csere…
find-placeholder = Keresés
replace-placeholder = Csere erre
find-match-case = Kis- és nagybetűk
find-whole-word = Teljes szó
find-regex = Reguláris kifejezés
find-no-results = Nincs találat
find-count = { $total ->
    [one] 1 találat
   *[other] { $total } találat
    }
find-count-current = { $current } / { $total }
find-prev = Előző találat
find-next = Következő találat
find-close = Keresés bezárása
folder-close = Mappakeresés bezárása
replace-one = Csere
replace-all = Összes cseréje
status-replaced = { $count ->
    [one] 1 találat lecserélve
   *[other] { $count } találat lecserélve
    }
language-plain = Egyszerű szöveg
menu-view = Nézet
app-settings = Beállítások…
menu-zoom = Nagyítás
view-zoom-in = Nagyítás
view-zoom-out = Kicsinyítés
view-zoom-reset = Eredeti méret
settings-title = Beállítások
settings-font-size = Betűméret
settings-font-size-value = { $size } pt
settings-tab-width = Tabulátor szélessége
settings-insert-spaces = Szóközök beszúrása a Tab lenyomásakor
settings-theme = Téma
settings-theme-system = Rendszerbeállítás szerint
settings-theme-system-detail = A rendszer világos, sötét és nagy kontrasztú beállítását követi.
settings-theme-open-folder = Témák mappájának megnyitása
settings-theme-import = Téma importálása…
settings-theme-import-hint = Válasszon egy TextMate .tmTheme fájlt vagy egy VS Code színtémát (.json). Egyszer .theme fájllá alakul a témák mappájában.
settings-theme-import-done = Importálva ezen a néven: { $file }. Színek: { $colours }. Fel nem használt beállítások: { $dropped }.
settings-theme-import-failed = Nem sikerült importálni: { $name }: { $reason }
settings-theme-import-too-large = A fájl nagyobb 1 MiB-nál.
settings-theme-import-invalid = A fájl nem TextMate .tmTheme és nem VS Code színtéma.
settings-theme-import-no-colours = A témában nincs olyan szín, amelyet a Text³ használni tud.
settings-theme-import-no-folder = Nincs beállítások mappa.
# Settings › Appearance check box. The arrows scroll the row of open-file tabs sideways.
settings-tab-scroll-arrows = Nyilak megjelenítése a lapok görgetéséhez
settings-tab-scroll-arrows-detail = A nyilak a lapoktól balra jelennek meg, ha nem fér el minden lap.
settings-theme-folder-failed = A témák mappája nem nyitható meg: { $reason }
settings-theme-light = Világos
settings-theme-dark = Sötét
settings-restore-session = Az előző munkamenet fájljainak újranyitása
settings-hot-exit = Nem mentett módosítások megőrzése kilépéskor
settings-hot-exit-detail = Kilépés anélkül, hogy minden nem mentett lapra rákérdezne. A nem mentett és a névtelen lapok a következő indításkor a szövegükkel együtt visszatérnek, akkor is, ha az előző munkamenet fájljainak újranyitása ki van kapcsolva. Egyetlen lap bezárásakor továbbra is rákérdez.
settings-auto-save = Fájlok automatikus mentése
settings-auto-save-detail = Menti a már elnevezett fájlt, amikor elhagyja a lapját vagy az ablakot, valamint a gépelés rövid szünete után. A lemezen megváltozott fájlt soha nem cseréli le.
settings-language = Nyelv
settings-language-system = Rendszerbeállítás szerint
settings-language-note = A nyelv módosítása a Text³ újraindítása után lép életbe.
settings-save-failed = Nem sikerült menteni a beállításokat: { $reason }
tools-export-settings = Beállítások exportálása…
tools-import-settings = Beállítások importálása…
settings-file-filter = Text³-beállítások
settings-exported = A beállítások exportálva.
settings-exported-macros = A beállítások exportálva. A makrók tartalmazzák a felvételük közben beírt szöveget.
settings-export-failed = A beállítások nem lettek exportálva: { $reason }
settings-import-failed = A beállítások nem lettek importálva: { $reason }
settings-import-other = a fájl sérült, vagy nem exportált beállításfájl
settings-import-newer = a fájlt a Text³ újabb verziója exportálta
settings-import-macros-full = túl sok makró lenne
settings-import-same = Ezek a beállítások már használatban vannak.
settings-import-title = Importálja a beállításokat?
settings-import-button = Importálás
settings-import-changes = Változó beállítások: { $count }
settings-import-change = { $name }: { $old } → { $new }
settings-import-more = és még { $count }
settings-import-shortcuts = Változó gyorsbillentyűk: { $count }
settings-import-themes = Témák: { $added } új, { $replaced } lecserélve
settings-import-languages = Nyelvek: { $added } új, { $replaced } lecserélve
settings-import-recipes = Receptek: { $added } új, { $replaced } lecserélve
settings-import-macros = Makrók: { $added } új, { $replaced } lecserélve
settings-import-note = Semmi sem törlődik. Csak adatokat tartalmaz. Nem fut kód.
settings-import-backup = A jelenlegi beállítások előbb ide lesznek mentve: { $file }. A visszatéréshez importálja azt a fájlt. A hozzáadott elemek megmaradnak.
settings-import-no-backup = a jelenlegi beállításokat nem sikerült előbb menteni: { $reason }
settings-import-left = { $reason }. Már megváltozott: { $items }
settings-imported = A beállítások importálva.
settings-value-on = Be
settings-value-off = Ki
view-command-palette = Parancspaletta…
palette-placeholder = Írjon be egy parancsot
view-markdown-source = Markdown forrás
view-markdown-split = Markdown forrás és előnézet
view-markdown-preview = Markdown előnézet
preview-too-large = Ez a dokumentum túl nagy az előnézethez.
preview-mermaid-unsupported-type = A diagramtípus nem támogatott; a forrás látható.
preview-mermaid-unsupported-syntax = A diagram olyan szintaxist használ, amely nem rajzolható meg; a forrás látható.
preview-mermaid-too-large = A diagram túl nagy a megrajzoláshoz; a forrás látható.
menu-tools = Eszközök
menu-encoding = Kódolás
menu-format = Formázás és ellenőrzés
menu-clean-lines = Sorok rendezése és tisztítása
menu-case = Kis- és nagybetűk
menu-convert = Átalakítás
menu-line-endings = Sorvégek
menu-indentation = Behúzás
menu-compare = Összehasonlítás
menu-macros = Makrók
menu-folding = Összecsukás
menu-panes = Panelek
menu-lines = Sorok
menu-cursors = Több kurzor
menu-record-macro = Makró rögzítése
menu-stop-macro = Makrórögzítés leállítása
menu-line-ending-lf = LF (Unix/macOS)
menu-line-ending-crlf = CRLF (Windows)
tools-json-validate = JSON ellenőrzése
tools-json-format = JSON formázása
tools-json-minify = JSON tömörítése
tools-sort-lines = Sorok rendezése
tools-sort-lines-desc = Sorok rendezése csökkenő sorrendben
tools-sort-lines-natural = Sorok rendezése természetes sorrendben
tools-sort-lines-ignoring-case = Sorok rendezése a kis- és nagybetűk megkülönböztetése nélkül
tools-unique-lines = Ismétlődő sorok eltávolítása
tools-trim-trailing = Sorvégi szóközök eltávolítása
tools-upper-case = Nagybetűs
tools-lower-case = Kisbetűs
tools-title-case = Nagy kezdőbetűk
# The next five are written in the style they name, in every language.
tools-camel-case = camelCase
tools-pascal-case = PascalCase
tools-snake-case = snake_case
tools-kebab-case = kebab-case
tools-constant-case = CONSTANT_CASE
tools-base64-encode = Base64 kódolás
tools-base64-decode = Base64 dekódolás
tools-url-encode = URL-kódolás
tools-url-decode = URL-dekódolás
tools-timestamp-utc = Időbélyeg átalakítása (UTC)
tools-timestamp-local = Időbélyeg átalakítása (helyi)
tools-uuid-insert = UUID beszúrása
tools-base64-error = Érvénytelen Base64: váratlan karakter a(z) { $position }. pozícióban
tools-base64-not-text = A dekódolt Base64 nem érvényes UTF-8 szöveg
tools-url-error = Érvénytelen százalékkódolás a(z) { $position }. pozícióban
tools-timestamp-error = Nem Unix-időbélyeg és nem ISO 8601 dátum
tools-convert-partial = { $count ->
    [one] 1 kijelölést nem sikerült átalakítani; semmi sem változott
   *[other] { $count } kijelölést nem sikerült átalakítani; semmi sem változott
}
tools-too-large = A kijelölés túl nagy az átalakításhoz (korlát: 10 MB)
tools-timestamp-done = Átalakítva a következővel: { $zone }
tools-zone-local = helyi idő (UTC{ $offset })
tools-to-lf = Sorvégek átalakítása LF-re
tools-to-crlf = Sorvégek átalakítása CRLF-re
tools-indent-default = Alapértelmezett behúzás
tools-indent-spaces = Behúzás szóközökkel
tools-indent-tabs = Behúzás tabulátorokkal
tools-indent-width-2 = Tabulátor szélessége: 2
tools-indent-width-4 = Tabulátor szélessége: 4
tools-indent-width-8 = Tabulátor szélessége: 8
tools-indent-to-spaces = Behúzás átalakítása szóközökké
tools-indent-to-tabs = Behúzás átalakítása tabulátorokká
tools-indent-settings = Behúzás beállításai…
tools-choose-language = Szintaxisnyelv kiválasztása…
tools-open-link = Hivatkozás megnyitása…
tools-json-valid = A JSON érvényes
tools-done = Kész. A Visszavonás visszaállítja.
tools-no-change = Nincs mit módosítani
tools-json-error = Érvénytelen JSON a(z) { $line }. sor { $column }. oszlopában: { $reason }
json-reason-unterminated-string = lezáratlan karakterlánc
json-reason-invalid-u-escape = érvénytelen \u escape-szekvencia
json-reason-invalid-escape = érvénytelen escape-szekvencia
json-reason-control-character-in-string = vezérlőkarakter a karakterláncban
json-reason-invalid-number = érvénytelen szám
json-reason-unexpected-character = váratlan karakter
json-reason-unexpected-content-after-the-value = váratlan tartalom az érték után
json-reason-unexpected-comma = váratlan vessző
json-reason-expected-a-string-key = karakterlánc kulcs várható
json-reason-expected = ':' várható
json-reason-expected-or-a-closing-bracket = ',' vagy záró zárójel várható
json-reason-expected-a-value = érték várható
json-reason-empty-document = üres dokumentum
json-reason-unexpected-end-of-input = a bemenet váratlanul véget ért
json-reason-too-deeply-nested-to-format = túl mélyen egymásba ágyazott a formázáshoz
tools-compare = Összehasonlítás ezzel…
compare-need-two = Nyisson meg egy másik lapot az összehasonlításhoz.
compare-pick-placeholder = { $name } összehasonlítása ezzel:
compare-count = { $count ->
    [0] Nincs eltérés
    [one] 1 módosítás
   *[other] { $count } módosítás
    }
compare-to-left = Módosítás másolása balra
compare-to-right = Módosítás másolása jobbra
compare-stale = Egy dokumentum megváltozott az összehasonlítás közben. Az összehasonlítás frissült; próbálja újra.
view-structured = Strukturált nézet (CSV, JSON, XML, YAML)
csv-delimiter = Elválasztó
csv-delimiter-comma = Vessző
csv-delimiter-semicolon = Pontosvessző
csv-delimiter-tab = Tabulátor
csv-delimiter-pipe = Függőleges vonal
csv-rows = { $count ->
    [one] 1 sor
   *[other] { $count } sor
    }
csv-unterminated = Lezáratlan idézőjel a(z) { $line }. sortól kezdve
csv-truncated = Az első 200 000 sor látható
csv-edit-cell = Cella szerkesztése
csv-insert-row-below = Sor beszúrása alá
csv-delete-row = Sor törlése
csv-read-only = Írásvédett fájl: a rács nem szerkeszthető
json-more = … még { $count }
json-edit-value = Érték szerkesztése
json-rename-key = Kulcs átnevezése
json-add-after = Hozzáadás utána
json-add-inside = Hozzáadás bele
json-delete-node = Törlés
json-read-only = Írásvédett fájl: a fa nem szerkeszthető
json-invalid-value = Nem érvényes JSON-érték
json-duplicate-key = Az objektumban már van ilyen nevű kulcs
xml-edit-value = Érték szerkesztése
xml-edit-text = Szöveg szerkesztése
xml-rename = Átnevezés
xml-add-attribute = Attribútum hozzáadása
xml-add-child = Gyermekelem hozzáadása
xml-add-after = Hozzáadás utána
xml-delete = Törlés
xml-invalid-name = Nem érvényes XML-név
xml-duplicate-attribute = Az elemnek már van ilyen nevű attribútuma
xml-not-well-formed = Ez a módosítás érvénytelenné tenné az XML-t
yaml-not-preserved = Ez a módosítás a YAML más részeit is megváltoztatná
yaml-key-too-long = Egy kulcs legfeljebb 1024 karakter hosszú lehet
yaml-read-only-flow = A flow stílus (zárójelek között írva) még nem szerkeszthető a fában
yaml-read-only-anchor = A horgonnyal (&) ellátott értékek nem szerkeszthetők a fában
yaml-read-only-tag = A címkével (!) ellátott értékek nem szerkeszthetők a fában
yaml-read-only-alias = Az aliasok (*) nem szerkeszthetők a fában
yaml-read-only-block-scalar = A szövegblokkok (| vagy >) még nem szerkeszthetők a fában
yaml-read-only-complex-key = Az összetett kulcsok nem szerkeszthetők a fában
yaml-read-only-document = A fában csak az első dokumentum szerkeszthető
yaml-read-only-layout = Ez a bejegyzés más tartalommal osztozik a sorain, ezért itt nem módosítható
yaml-read-only-only-child = Az egyetlen bejegyzés nem távolítható el
dialog-open-link-title = Megnyitja ezt a hivatkozást a webböngészőben?
dialog-open-mail-title = Megnyitja ezt a címet a levelezőprogramban?
dialog-open-link-host = Ide vezet: { $host }
button-open = Megnyitás
link-blocked = Biztonsági okokból az ilyen típusú hivatkozások nem nyílnak meg.
open-link-none = Nincs webes vagy e-mail-cím a kurzornál.
link-not-found = A hivatkozott fájl nem található: { $target }
enc-windows-1252 = Nyugat-európai
enc-iso-8859-15 = Nyugat-európai
enc-windows-1250 = Közép-európai
enc-iso-8859-2 = Közép-európai
enc-windows-1251 = Cirill
enc-koi8-r = Cirill
enc-windows-1253 = Görög
enc-windows-1254 = Török
enc-windows-1255 = Héber
enc-windows-1256 = Arab
enc-windows-1257 = Balti
enc-windows-874 = Thai
enc-shift_jis = Japán
enc-euc-jp = Japán
enc-gb18030 = Kínai, egyszerűsített
enc-big5 = Kínai, hagyományos
enc-euc-kr = Koreai
file-reopen-encoding = Újranyitás kódolással…
file-save-encoding = Mentés kódolással…
encoding-reopen-title = Újranyitás kódolással
encoding-save-title = Mentés kódolással
encoding-not-exact = Ez a kódolás nem tudja módosítás nélkül megnyitni a fájlt: { $reason }
encoding-unencodable = A(z) „{ $character }” nem menthető { $encoding } kódolással. Válasszon másik kódolást, vagy módosítsa a szöveget; semmi sem lett kiírva.
encoding-save-first = Mentse vagy vonja vissza a módosításokat, mielőtt más kódolással nyitja meg újra.
image-remote = A távoli képek nem töltődnek be.
image-blocked = Csak a dokumentum mappájában lévő képek jelennek meg.
image-unsupported = Nem támogatott képformátum.
image-too-large = A kép túl nagy a megjelenítéshez.
image-unreadable = A kép nem olvasható.
settings-theme-high-contrast = Nagy kontraszt, sötét
settings-theme-high-contrast-light = Nagy kontraszt, világos
view-fold = Összecsukás
view-unfold = Kibontás
view-unfold-all = Összes kibontása
settings-shortcuts = Billentyűparancsok
settings-keymap-preset = Előbeállítás
settings-keymap-default = Text³
settings-keymap-notepadpp = Notepad++
settings-shortcut-change = Módosítás
settings-shortcut-reset = Visszaállítás
settings-shortcut-press = Nyomja le a billentyűparancsot… (Esc: mégse)
settings-shortcut-moved = Billentyűparancs áthelyezve innen:
edit-find-in-folder = Keresés mappában…
folder-search-placeholder = Keresés a mappában
folder-search-ignored = Keresés a mellőzött fájlokban is
folder-search-ignored-detail = A .gitignore által megnevezett elemekben és a buildmappákban, például a target mappában is keres. A rejtett fájlok továbbra is kimaradnak.
folder-search-ignored-count = Át nem kutatott mellőzött elemek: { $count }
folder-search-run = Keresés
folder-search-stop = Leállítás
folder-search-no-folder = Mappa kiválasztása
folder-search-summary = { $count ->
    [one] 1 találat
   *[other] { $count } találat
    } { $files ->
    [one] 1 fájlban
   *[other] { $files } fájlban
    }
app-check-updates = Frissítések keresése…
update-checking = Frissítések keresése…
update-up-to-date = A Text³ { $version } a legújabb verzió.
update-no-releases = A Text³ programból még nem jelent meg kiadás.
update-failed = Nem sikerült frissítéseket keresni: { $reason }
update-invalid = váratlan válasz
update-available-title = Elérhető a Text³ { $version }
update-available-body = A letöltéshez nyissa meg a letöltési oldalt. A Text³ magától semmit sem tölt le és nem telepít.
update-open-page = Letöltési oldal megnyitása
update-later = Később
settings-check-updates = Frissítések keresése
settings-check-updates-detail = Naponta egyszer lekérdezi a github.com-tól a csatorna legújabb buildjét. Semmi mást nem küld.
first-run-check-updates = Frissítések keresése naponta egyszer
first-run-check-updates-detail = A legújabb kiadást kérdezi le a github.com-tól. Semmi mást nem küld. Ezt később a Beállítások › Általános részben módosíthatod.
first-run-check-updates-nightly-detail = Éjszakai buildeket keres, amelyek minden változtatásból készülnek, és nem tesztelik őket úgy, mint a kiadásokat. Naponta egyszer lekérdezi a github.com-ot. Semmi mást nem küld. Ezt később a Beállítások › Általános részben módosíthatod.
settings-updates-off = Ki
settings-updates-stable = Stabil kiadások
settings-updates-nightly = Éjszakai buildek
settings-updates-nightly-detail = Az éjszakai buildek minden változtatásból készülnek, és nem tesztelik őket úgy, mint a kiadásokat. Naponta egyszer lekérdezi a github.com-ot. Semmi mást nem küld.
update-status-available = Elérhető a Text³ { $version }
update-status-nightly = Újabb éjszakai build érhető el ({ $date })
update-nightly-title = Újabb éjszakai build érhető el
update-nightly-body = Készült: { $date }. A letöltéshez nyissa meg a letöltési oldalt. A Text³ magától semmit sem tölt le és nem telepít.
file-local-history = Helyi előzmények…
menu-local-history = Helyi előzmények
file-clear-history = Helyi előzmények törlése…
history-title = { $name } helyi előzményei
history-open = Megnyitás
history-restore = Visszaállítás
history-empty = Még nincsenek mentett verziók. Minden mentéskor megmarad egy másolat.
history-unreadable = Ez a verzió nem olvasható.
history-just-now = Épp most
history-minutes-ago = { $count ->
    [one] 1 perce
   *[other] { $count } perce
    }
history-hours-ago = { $count ->
    [one] 1 órája
   *[other] { $count } órája
    }
history-days-ago = { $count ->
    [one] 1 napja
   *[other] { $count } napja
    }
history-purge-title = Törli a teljes helyi előzményt?
history-purge-body = Az összes fájl mentett másolatai törlődnek erről a számítógépről. Maguk a fájlok nem változnak.
history-purge-confirm = Előzmények törlése
history-purged = A helyi előzmények törölve.
settings-local-history = Mentett fájlok helyi előzményeinek megőrzése
settings-local-history-detail = Fájlonként legfeljebb 50 verziót őriz meg 30 napig, csak ezen a számítógépen.
file-open-log = Megnyitás naplómegjelenítőben…
log-lines = { $count ->
    [one] 1 sor
   *[other] { $count } sor
    }
log-indexing = Olvasás… { $percent }%
log-matches = { $count ->
    [one] 1 egyező sor
   *[other] { $count } egyező sor
    }
log-filter-hint = Sorok szűrése
log-bad-pattern = Érvénytelen minta
log-follow = Követés
log-opened-large = A(z) { $name } nagy, ezért csak olvasható módon nyílt meg a naplómegjelenítőben.
tab-pin = Lap rögzítése
tab-unpin = Lap rögzítésének feloldása
edit-add-cursor-above = Kurzor hozzáadása fölé
edit-add-cursor-below = Kurzor hozzáadása alá
edit-add-cursors-to-line-ends = Kurzorok hozzáadása a sorok végére
view-word-wrap = Automatikus sortörés
view-check-spelling = Helyesírás-ellenőrzés
menu-go-to = Ugrás
edit-next-spelling-error = Következő helyesírási hiba
edit-prev-spelling-error = Előző helyesírási hiba
spell-no-suggestions = Nincs javaslat
spell-add = Hozzáadás a szótárhoz
spell-ignore = Kihagyás ebben a dokumentumban
spell-no-errors = Nincs helyesírási hiba.
spell-dictionary-add-failed = A szó nem adható hozzá: { $error }. A mentett szavak változatlanok. Ellenőrizze a személyes szótár fájlját, majd próbálja újra.
spell-search-paused = A helyesírási hibák keresése még tart. A folytatáshoz nyomja meg újra: { $shortcut }.
spell-search-paused-no-shortcut = A helyesírási hibák keresése még tart. A folytatáshoz válassza újra: { $command }.
spell-misspelled = Hibás: { $word }. Javaslatok: { $suggestions }.
spell-misspelled-no-suggestions = Hibás: { $word }. Nincs javaslat.
spell-needs-dictionary = A helyesírás-ellenőrzéshez Hunspell-szótár kell. Telepítsen egyet a nyelvéhez (például hunspell-hu).
spell-needs-windows-language = A helyesírás-ellenőrzéshez helyesírást támogató Windows-nyelv kell. Adjon hozzá egyet: Gépház › Idő és nyelv › Nyelv és régió.
spell-unavailable = A helyesírás-ellenőrzés ezen a rendszeren még nem érhető el.
settings-spelling-language = Helyesírás nyelve
settings-spelling-match = Automatikus (az Ön nyelvei)
view-minimap = Minitérkép
view-invisible-characters = Láthatatlan karakterek
status-invisibles-on = A láthatatlan karakterek láthatók.
status-invisibles-off = A láthatatlan karakterek el vannak rejtve.
view-indent-guides = Behúzási vonalak
status-indent-guides-on = A behúzási vonalak láthatók.
status-indent-guides-off = A behúzási vonalak el vannak rejtve.
view-column-guide = Oszlopvonal
status-wrap-on = A hosszú sorok mostantól az ablak szélességénél törnek.
status-wrap-off = A hosszú sorok már nem törnek.
settings-word-wrap = Hosszú sorok tördelése
settings-minimap = Minitérkép megjelenítése
settings-invisibles = Láthatatlan karakterek megjelenítése
settings-indent-guides = Behúzási vonalak megjelenítése
settings-indent-guides-detail = Kód-, konfigurációs és adatfájlokban.
settings-color-swatches = Színminták megjelenítése
settings-column-guide = Oszlopvonal megjelenítése
settings-guide-column = A vonal oszlopa
settings-suggest-words = Szavak javaslása kódírás közben
settings-suggest-words-detail = Három betű után megjeleníti a nyitott lapok egyező szavait és a nyelv kulcsszavait. Markdownban és egyszerű szövegben használd a Szerkesztés menü Szó kiegészítése parancsát.
settings-close-pairs = Zárójelek és idézőjelek automatikus bezárása
settings-close-pairs-detail = Kód-, konfigurációs és adatfájlokban. A HTML- és XML-címkéket is lezárja. Ha van kijelölt szöveg, a beírt zárójel vagy idézőjel közrefogja.
settings-mark-word = A kijelölt szó többi előfordulásának megjelölése
edit-go-to-line = Ugrás sorra…
edit-go-to-heading = Ugrás címsorra…
edit-go-to-matching-bracket = Ugrás a megfelelő zárójelre
edit-select-inside-brackets = Kijelölés a zárójelek között
bracket-no-match = Nem található megfelelő zárójel.
goto-line-hint = Sor vagy sor:oszlop
goto-line-note = { $count ->
    [one] A dokumentum 1 sorból áll.
   *[other] A dokumentum { $count } sorból áll.
    }
goto-line-invalid = Adjon meg egy sorszámot, opcionálisan :oszlop utótaggal.
goto-heading-hint = Gépeljen a címsorok szűréséhez
goto-heading-none = Ebben a dokumentumban nincsenek címsorok.
edit-goto-anything = Ugrás bárhová…
goto-anything-hint = Fájlnév, vagy :sor, @szimbólum, #szöveg
goto-anything-line = Ugrás a(z) { $line }. sorra
goto-anything-open = megnyitva
goto-anything-scanning = Fájlok listázása: { $folder }…
goto-anything-scanned = Fájlok itt: { $folder }: { $count }
goto-anything-ignored = Fel nem sorolt mellőzött elemek: { $count }
goto-anything-limit = Csak az első { $max } fájl látható innen: { $folder }.
folder-search-no-access = Nincs hozzáférés ehhez: { $folder }. Válassza ki a mappát, hogy keresni lehessen benne.
folder-access-message = Válassza ki ezt: { $folder }, hogy a Text³ hozzáférjen a fájljaihoz.
goto-anything-no-access = Nincs hozzáférés ehhez: { $folder }. Válassza ki a mappát a fájljai listázásához.
folder-choose = Mappa kiválasztása…
goto-anything-symbols-none = Ebben a dokumentumban nincsenek szimbólumok.
goto-anything-matches-none = Ebben a dokumentumban nincs találat.
format-xml = XML
format-yaml = YAML
tools-tree-error = Érvénytelen { $format } a(z) { $line }. sor { $column }. oszlopában: { $reason }
edit-select-next-occurrence = Következő előfordulás kijelölése
tools-record-macro = Makrórögzítés indítása vagy leállítása
tools-play-macro = Makró lejátszása
macro-recording = Makró rögzítése
macro-recorded = { $count ->
    [one] Makró rögzítve: 1 lépés.
   *[other] Makró rögzítve: { $count } lépés.
    }
tools-compare-saved = Összehasonlítás a mentett verzióval
tools-compare-clipboard = Összehasonlítás a vágólappal
compare-saved-label = { $name } (lemezen)
compare-clipboard-label = Vágólap
compare-saved-failed = A mentett fájl nem olvasható: { $reason }
compare-clipboard-empty = A vágólapon nincs összehasonlítható szöveg.
error-save-disk-full = A(z) { $name } nem lett mentve: a lemez megtelt. A lemezen lévő fájl nem változott, és a szöveg továbbra is itt van. Szabadítson fel helyet, vagy a Mentés másként paranccsal mentse máshová.
error-save-permission = A(z) { $name } nem lett mentve: nincs engedélye arra, hogy ide írjon. A lemezen lévő fájl nem változott. A Mentés másként paranccsal mentse máshová.
error-save-read-only-volume = A(z) { $name } nem lett mentve: a lemez csak olvasható. A lemezen lévő fájl nem változott. A Mentés másként paranccsal mentse máshová.
auto-save-refused = Nem lett automatikusan mentve: { $reason }
auto-save-changed = megváltozott a lemezen
auto-save-read-only = csak olvasható
auto-save-disk-full = a lemez megtelt
auto-save-permission = nincs írási jogosultság
auto-save-missing = már nincs a lemezen
auto-save-encoding = egy karakter nem szerepel ebben: { $encoding }
disk-reloaded = A(z) { $name } megváltozott a lemezen, és újra betöltődött. A Visszavonás visszaállítja.
disk-changed = Megváltozott a lemezen
disk-unreadable = Nem sikerült olvasni a lemezről
disk-gone = Már nincs a lemezen
disk-keep = Saját változat megtartása
replace-preview-title = { $count ->
    [one] Lecserél 1 találatot?
   *[other] Lecserél { $count } találatot?
    }
replace-preview-confirm = { $count ->
    [one] 1 cseréje
   *[other] { $count } cseréje
    }
replace-preview-more = Csak az első 200 módosuló sor látható.
replace-preview-stale = A dokumentum megváltozott, semmi sem lett lecserélve. Futtassa újra az Összes cseréje parancsot.
encoding-detected = Megnyitva { $encoding } kódolással (a fájl tartalmából felismerve).
encoding-suggested = A fájl tartalma alapján javasolt: { $encoding }. Megnyitás előtt ellenőrizze az előnézetet.
app-about = A Text³ névjegye
menu-help = Súgó
app-help = Text³ súgó
app-keyboard-shortcuts = Billentyűparancsok
app-report-problem = Probléma jelentése
about-version = Verzió: { $version }
about-license = Szabad és nyílt forráskódú szoftver a Mozilla Public License 2.0 licenc alatt.
about-ai = MI segítségével (az Anthropic Claude modelljével) fejlesztve, a karbantartó irányításával.
about-notices = A külső komponensek és licenceik a THIRD_PARTY_NOTICES fájlban találhatók, amely minden kiadás része.
about-source = Forráskód és hibajegyek a GitHubon
about-privacy = Adatvédelmi irányelvek
about-sponsor = A Text³ támogatása a GitHubon
about-support = A Text³ ingyenes, offline is működik, és nincs benne reklám vagy követés. A fejlesztést szponzorálás finanszírozza.
about-support-store = A Text³ ingyenes és offline is működik, reklámok és követés nélkül.
about-star = Csillagozd a Text³-at a GitHubon
support-title = Támogasd a Text³-at
support-sponsor = Szponzorálás a GitHubon
support-star = Csillagozás a GitHubon
support-thanks = Köszönjük, hogy a Text³-at használod.
support-done = Kész
support-dont-show = Ne jelenjen meg többé
settings-support-note = Támogatási üzenet megjelenítése frissítések után
support-link-hint = Megnyitja a github.com oldalt a böngészőben
# The optional support purchase of the store builds. "Support" means backing
# the project, not technical help; do not write "donate". $price is the
# store's own price text, such as "4.99 €".
app-support = A Text³ támogatása…
support-once = A támogatói vásárlás egyszeri fizetés. Nem kötelező, és semmit sem old fel.
support-buy = Támogatás ennyivel: { $price }
support-loading = Árak lekérése az áruházból.
support-unreachable = Az áruház nem érhető el.
support-retry = Újrapróbálás
support-disabled = A vásárlás ki van kapcsolva ezen az eszközön.
support-working = Várakozás az áruházra.
support-pending = Jóváhagyásra vár.
support-failed = A vásárlás nem sikerült.
support-bought = Köszönjük a támogatást.
tools-xml-validate = XML ellenőrzése
tools-yaml-validate = YAML ellenőrzése
tools-markup-valid = A { $format } érvényes
file-open-recent = Legutóbbi megnyitása…
file-save-all = Összes mentése
file-revert = Visszaállítás a mentett változatra
recent-hint = Gépeljen a legutóbbi fájlok szűréséhez
recent-none = Még nincsenek legutóbbi fájlok.
revert-title = Elveti a(z) { $name } módosításait?
revert-body = A fájl újra betöltődik a lemezről. A Visszavonás visszahozza a módosításait.
revert-confirm = Elvetés és újratöltés
revert-done = A(z) { $name } újra betöltve a lemezről.
status-saved-all = { $count ->
    [0] Nincs mit menteni.
    [one] 1 fájl mentve.
   *[other] { $count } fájl mentve.
    }
edit-toggle-comment = Sorkomment be/ki
edit-complete-word = Szó kiegészítése
menu-bookmarks = Könyvjelzők
edit-toggle-bookmark = Könyvjelző be/ki
edit-next-bookmark = Következő könyvjelző
edit-prev-bookmark = Előző könyvjelző
edit-go-to-bookmark = Ugrás könyvjelzőre…
edit-clear-bookmarks = Könyvjelzők törlése
bookmark-added = Könyvjelző hozzáadva a(z) { $line }. sorhoz.
bookmark-removed = Könyvjelző eltávolítva a(z) { $line }. sorból.
bookmark-wrapped-first = Folytatás az első könyvjelzőnél.
bookmark-wrapped-last = Folytatás az utolsó könyvjelzőnél.
bookmark-none = Ebben a dokumentumban nincs könyvjelző.
bookmark-cleared = Könyvjelzők törölve.
bookmark-hint = Gépeljen a könyvjelzők szűréséhez
bookmark-line = { $line }. sor
menu-markdown = Markdown
edit-md-bold = Félkövér
edit-md-italic = Dőlt
edit-md-code = Szövegközi kód
edit-md-link = Hivatkozás
edit-md-heading = Címsor
edit-md-bullet = Felsorolás
edit-md-numbered = Számozott lista
edit-md-task = Feladatlista
edit-md-quote = Idézet
md-heading-level = { $level }. szintű címsor.
md-heading-removed = Címsor eltávolítva.
edit-indent = Sorok behúzása
edit-outdent = Sorok behúzásának csökkentése
comment-unsupported = Ez a fájltípus nem támogatja a sorkommenteket.
completion-list = Javaslatok
completion-count = { $count ->
    [one] Egy javaslat
   *[other] { $count } javaslat
    }
completion-none = Nincs javaslat
tab-close-others = Többi lap bezárása
tab-close-all = Összes lap bezárása
file-copy-path = Fájl elérési útjának másolása
file-reveal-macos = Megjelenítés a Finderben
file-reveal-windows = Megjelenítés a Fájlkezelőben
file-reveal-other = Megjelenítés a fájlkezelőben
status-path-copied = A fájl elérési útja másolva.
tabs-kept-unsaved = { $count ->
    [one] 1 nem mentett módosításokat tartalmazó lap nyitva maradt.
   *[other] { $count } nem mentett módosításokat tartalmazó lap nyitva maradt.
    }
status-indent-tabs = Tabulátorok
status-indent-spaces = Szóközök: { $count }
find-searching = Keresés…
compare-ignore-whitespace = Szóközök figyelmen kívül hagyása
tools-compare-file = Összehasonlítás fájllal…
compare-file-failed = Nem sikerült összehasonlítani a(z) { $name } fájllal: { $reason }
cli-help =
    Használat:
      text3 [FÁJL…]             fájlok megnyitása
      text3 FÁJL:12:5           fájl megnyitása adott sorban és oszlopban
      text3 --wait FÁJL         várakozás a fájlok bezárásáig
      text3 -                   másik program kimenetének megnyitása
      text3 --diff BAL JOBB     két fájl összehasonlítása egymás mellett
      text3 --version           a verzió megjelenítése
      text3 --help              ennek a súgónak a megjelenítése
    Kötőjellel kezdődő fájlnevek előtt használja a -- jelet.
input-too-large = A bemenet nagyobb, mint { $size } MB, ezért nem nyílt meg.
input-unreadable = A bemenet nem olvasható UTF-8 vagy UTF-16 szövegként.
cli-unknown-option = Ismeretlen kapcsoló: { $option }.
cli-diff-needs-two = A --diff két fájlt igényel: text3 --diff BAL JOBB
window-move-tab-left = Lap mozgatása balra
window-move-tab-right = Lap mozgatása jobbra
edit-skip-occurrence = Ugrás a következő előfordulásra
edit-select-all-occurrences = Minden előfordulás kijelölése
too-many-cursors = Több mint 10 000 kurzor kellene. Semmi sem lett kijelölve.
no-word-at-cursor = Nincs szó a kurzornál.
edit-insert-at-cursors = Szöveg vagy számok beszúrása…
insert-at-cursors-hint = Szöveg, vagy számok, mint 1, 10+5, 001, 0x0A
insert-at-cursors-empty = Írj szöveget, vagy egy kezdőszámot opcionális +lépéssel vagy -lépéssel. Kezdd aposztróffal, ha számot szövegként szúrnál be.
insert-at-cursors-numbers = Beszúrja: { $values }, helye: { $count ->
        [one] 1 kurzor
       *[other] { $count } kurzor
    }
insert-at-cursors-text = Beszúrja: „{ $text }”, helye: { $count ->
        [one] 1 kurzor
       *[other] { $count } kurzor
    }
insert-at-cursors-below-zero = A sorozat 0 alá megy a(z) { $n }. kurzornál. Használj kisebb lépést.
insert-at-cursors-too-large = A sorozat túl nagy a(z) { $n }. kurzornál. Használj kisebb kezdőértéket vagy lépést.
insert-at-cursors-nothing = Semmi sem lett beszúrva.
tools-play-macro-times = Makró lejátszása többször…
macro-times-hint = Ismétlések száma
macro-times-note = 1 és { $max } között
macro-times-invalid = Adjon meg egy számot 1 és { $max } között.
view-outline = Vázlat
view-distraction-free = Zavarmentes mód
focus-mode-on = Zavarmentes mód. Kilépés: Esc.
focus-mode-off = Zavarmentes mód kikapcsolva
view-log-follow = Napló követése
view-compare-ignore-whitespace = Szóközök figyelmen kívül hagyása az összevetésben
outline-empty = Ebben a dokumentumban nincsenek címsorok.
outline-close = Vázlat bezárása
folder-replace-placeholder = Csere erre
folder-replace-name = Csere a mappában erre
folder-replace-run = Csere a fájlokban…
replace-files-title = { $count ->
    [one] 1 találat
   *[other] { $count } találat
    } cseréje { $files ->
    [one] 1 fájlban
   *[other] { $files } fájlban
    }?
replace-files-body = A lapon megnyitott fájlok ott módosulnak, és a módosítás visszavonható; ezeket mentse saját maga. A többi fájl most mentésre kerül, korábbi tartalmuk pedig megmarad a helyi előzményekben, ha azok be vannak kapcsolva. Az a fájl, amely közben megváltozott a lemezen, kimarad.
replace-files-confirm = { $files ->
    [one] Csere { $files } fájlban
   *[other] Csere { $files } fájlban
}
replace-files-no-history = A helyi előzmények ki vannak kapcsolva, ezért a most mentett fájlok nem állíthatók vissza.
replace-files-done = { $count ->
    [one] 1 találat
   *[other] { $count } találat
    } lecserélve { $files ->
    [one] 1 fájlban
   *[other] { $files } fájlban
    } (lapon megnyitva: { $open }, nincs mentve).
replace-files-failed = { $failed ->
    [one] 1 fájl nem módosult:
   *[other] { $failed } fájl nem módosult; az első:
    } { $first }
image-outside = Ez a kép a dokumentum mappáján kívül található.
image-allow = Képek megjelenítése ebből a mappából
cli-help-integration =
    Integráció a fájlkezelővel (csak az aktuális felhasználónak):
      text3 --register            a Text³ hozzáadása a „Megnyitás ezzel” menühöz (Linux, Windows)
      text3 --unregister          eltávolítás onnan
      text3 --default-apps[=plain,markdown,code,data,web]
                                  a Text³ legyen ezeknek a fájloknak az alapértelmezett alkalmazása
cli-registered = A Text³ bekerült a „Megnyitás ezzel” menübe. { $place }
cli-unregistered = A Text³ kikerült a „Megnyitás ezzel” menüből.
cli-register-failed = A fájlkezelő-integrációt nem sikerült módosítani: { $reason }
cli-register-macos = macOS-en semmit sem kell regisztrálni: amint a Text³.app az Alkalmazások mappában van, a Finder felkínálja a „Megnyitás ezzel” menüben.
cli-register-store-windows = A Microsoft Store-verziót nem kell regisztrálni: a Windows felkínálja a Text³-at a „Megnyitás ezzel” menüben, az alapértelmezett alkalmazásokat pedig a Gépház › Alkalmazások › Alapértelmezett alkalmazások pontban választhatja ki.
cli-default-apps-set = A Text³ mostantól ezeket a fájltípusokat nyitja meg: { $types }
cli-default-apps-unknown = Ismeretlen fájltípus-csoport: { $group }. Ismert csoportok: plain, markdown, code, data, web.
setup-title = A Text³ beállítása
default-apps-title = Fájlok megnyitása a Text³ programmal
default-apps-body = A Text³ lehet az alkalmazás, amely dupla kattintásra megnyitja ezeket a fájlokat. Ezt később a Beállítások › Általános részben módosíthatod.
default-apps-body-windows = Windowson az alapértelmezett alkalmazásokat te választod ki: a Text³ megnyitja a Beállítások › Alapértelmezett alkalmazások oldalt, ahol minden fájltípushoz kiválaszthatod a Text³ programot.
default-apps-unavailable = A Text³ ezen példánya nem módosíthatja az alapértelmezett alkalmazásokat: hordozható példány, vagy macOS-en nem a Text³.app-ból indult.
# Do not translate xdg-mime and xdg-utils (program and package names).
default-apps-unavailable-xdg = A Text³ nem tudja módosítani az alapértelmezett alkalmazásokat: hiányzik az xdg-mime program. Telepítse az xdg-utils csomagot, majd nyissa meg újra ezt az ablakot.
default-apps-stopped = A háttérfeladat leállt.
default-apps-plain = Szöveg és naplók
default-apps-markdown = Markdown
default-apps-code = Forráskód és szkriptek
default-apps-data = Adatok és konfiguráció
default-apps-web = Weboldalak és stílusok
default-apps-is-default = már a Text³
default-apps-apply = A Text³ legyen az alapértelmezett
default-apps-open-settings = Windows Beállítások megnyitása
default-apps-not-now = Most nem
default-apps-close = Bezárás
window-close = Bezárás
default-apps-done = A Text³ mostantól a kiválasztott fájltípusokat nyitja meg.
default-apps-settings-opened = A Windows Beállítások meg van nyitva: válaszd ki a Text³ programot azokhoz a fájltípusokhoz, amelyeket meg kell nyitnia.
default-apps-failed = Az alapértelmezett alkalmazások nem módosíthatók: { $reason }
settings-default-apps = Alapértelmezett alkalmazások
settings-default-apps-button = Fájltípusok kiválasztása…
settings-tab-general = Általános
settings-tab-editor = Szerkesztő
settings-tab-appearance = Megjelenés
settings-shortcut-search = Parancsok vagy billentyűk keresése
settings-font = Betűtípus
settings-font-default = Beépített fix szélességű
settings-font-filter = Betűtípusok szűrése
settings-font-none = Nincs egyező betűtípus
settings-font-count = { $count ->
    [one] 1 betűtípus
   *[other] { $count } betűtípus
    }
settings-font-loading = Telepített betűtípusok keresése…
settings-font-missing = A(z) { $font } betűtípus nem található; a beépített betűtípus van használatban.
language-auto = Automatikus felismerés
language-choose = Válassza ki ennek a lapnak a szintaxisnyelvét
tools-xml-format = XML formázása
tools-save-macro = Makró mentése…
tools-play-saved-macro = Mentett makró lejátszása…
tools-delete-saved-macro = Mentett makró törlése…
macro-save-hint = Makró neve
macro-save-note = Az azonos nevű mentett makró felülíródik.
macro-save-empty = Nincs mit menteni: előbb rögzítsen egy makrót.
macro-saved = Makró mentve: { $name }
macro-deleted = Makró törölve: { $name }
macro-name-invalid = Adjon meg egy 1–{ $max } karakteres nevet egy sorban.
macro-save-too-large = Ez a makró túl hosszú a mentéshez.
macro-save-full = Legfeljebb { $max } makró menthető. Előbb töröljön egyet.
macro-save-failed = A makrók mentése nem sikerült: { $error }
macro-saved-hint = Gépeljen a mentett makrók szűréséhez
macro-saved-none = Még nincsenek mentett makrók.
settings-shortcut-import-npp = Importálás a Notepad++-ból…
settings-shortcut-import-npp-hint = Válasszon egy Notepad++ shortcuts.xml fájlt. Windowson itt található: %AppData%\Notepad++\shortcuts.xml.
settings-shortcut-import-npp-done = Importálva a Notepad++-ból: { $imported }. Kihagyva: { $skipped }. Megmaradt ütközések: { $conflicts }.
settings-shortcut-import-npp-failed = A(z) { $name } importálása nem sikerült: { $reason }
settings-shortcut-import-npp-too-large = A fájl nagyobb 1 MiB-nál.
settings-shortcut-import-npp-invalid = A fájl nem érvényes Notepad++ shortcuts.xml.
view-split-right = Felosztás jobbra
view-split-down = Felosztás lefelé
view-close-pane = Panel bezárása
view-focus-next-pane = Következő panel
view-focus-prev-pane = Előző panel
view-focus-next-region = Következő terület
view-focus-prev-region = Előző terület
status-pane-limit = Elérte a panelek maximális számát (legfeljebb { $max }).
a11y-csv-grid = CSV-táblázat
a11y-log-lines = Naplósorok
a11y-grid-cell = { $row }. sor, { $column }. oszlop: { $name }
a11y-grid-cell-plain = { $row }. sor, { $column }. oszlop
a11y-grid-column-header = { $column }. oszlop fejléce
a11y-grid-row-header = { $row }. sor
a11y-edit-field = Szerkesztés: { $item }
a11y-json-tree = JSON-fa
a11y-xml-tree = XML-fa
a11y-yaml-tree = YAML-fa
a11y-tree-item = { $level }. szint
a11y-tree-item-expanded = { $level }. szint, kibontva
a11y-tree-item-collapsed = { $level }. szint, összecsukva
a11y-tree-object = Objektum, bejegyzések: { $count }
a11y-tree-list = Lista, elemek: { $count }
a11y-tree-element = Elem: { $name }
a11y-tree-attribute = Attribútum: { $name }
a11y-tree-text = Szöveg
a11y-pane = { $pane }. panel ({ $count } közül): { $name }
a11y-pane-active = { $pane }. panel ({ $count } közül): { $name }, aktív
a11y-pane-editor = Szövegszerkesztő, { $pane }. panel ({ $count } közül): { $name }
a11y-mermaid-flowchart = Folyamatábra. Csomópontok: { $nodes }, kapcsolatok: { $links }.
a11y-mermaid-sequence = Szekvenciadiagram. Résztvevők: { $participants }, üzenetek: { $messages }.
a11y-mermaid-state = Állapotdiagram. Állapotok: { $states }, átmenetek: { $transitions }.
a11y-mermaid-class = Osztálydiagram. Osztályok: { $classes }, kapcsolatok: { $relations }.
a11y-mermaid-er = Egyed-kapcsolat diagram. Egyedek: { $entities }, kapcsolatok: { $relations }.
a11y-mermaid-gantt = Gantt-diagram, { $title }. Szakaszok: { $sections }, feladatok: { $tasks }, { $start } – { $end }.
a11y-mermaid-gantt-untitled = Gantt-diagram. Szakaszok: { $sections }, feladatok: { $tasks }, { $start } – { $end }.
preview-mermaid-gantt-excludes = A kizárt napok figyelmen kívül maradnak; az időtartam naptári napokban számít.
a11y-mermaid-pie = Kördiagram, { $title }. { $list }.
a11y-mermaid-pie-untitled = Kördiagram. { $list }.
a11y-mermaid-journey = Felhasználói út, { $title }. Szakaszok: { $sections }, feladatok: { $tasks }.
a11y-mermaid-journey-untitled = Felhasználói út. Szakaszok: { $sections }, feladatok: { $tasks }.
preview-mermaid-journey-score = { $score }/5
a11y-mermaid-timeline = Idővonal, { $title }. Időszakok: { $periods }, események: { $events }.
a11y-mermaid-timeline-untitled = Idővonal. Időszakok: { $periods }, események: { $events }.
a11y-mermaid-mindmap = Gondolattérkép, { $root }. Ötletek: { $ideas }.
a11y-mermaid-quadrant = Kvadránsdiagram, { $title }. Pontok: { $list }.
a11y-mermaid-quadrant-untitled = Kvadránsdiagram. Pontok: { $list }.
preview-mermaid-pie-ignored = A nulla vagy negatív értékű szeletek nem látszanak.
a11y-task-empty = Üres feladat
a11y-shortcut-change = Billentyűparancs módosítása: { $command }
a11y-shortcut-change-current = Billentyűparancs módosítása: { $command }, jelenleg { $keys }
a11y-shortcut-reset = Billentyűparancs visszaállítása: { $command }
status-line-ending-choose = A fájl sorvégjeleinek módosítása
status-encoding-choose = Újranyitás vagy mentés más kódolással
status-indent-choose = A fájl behúzásának módosítása
status-position-choose = Ugrás sorra
a11y-settings-sections = Beállítások szakaszai
a11y-tab-strip = Megnyitott fájlok
a11y-tab-unsaved = { $name }, nem mentett módosítások
a11y-tab-log = { $name }, naplómegjelenítő, csak olvasható
a11y-tab-compare = { $left } összevetve: { $right }
migration-copied = Egy korábbi verzió beállításai és adatai átmásolódtak a Text³ programba. A régi mappák változatlanok maradtak.

# Character and word count (status bar)
# How one thousand is written with digit grouping: the characters between
# 1 and 000 separate groups of three digits.
number-thousand = 1{ "\u00A0" }000
count-status = Karakterek: { $chars } · Szavak: { $words }
count-status-selection = Karakterek: { $chars } / { $total-chars } · Szavak: { $words } / { $total-words }
count-choose = Karakterek, szavak, sorok és bájtok száma
count-a11y-pending = Karakterek és szavak: még nincsenek megszámolva. Nyissa meg a számoláshoz.
count-heading-selection = Kijelölés
count-heading-document = Dokumentum
count-characters = Karakterek
count-characters-no-spaces = Karakterek (szóközök nélkül)
count-words = Szavak
count-lines = Sorok
count-bytes = Bájtok ({ $encoding })
count-unencodable = Néhány karakter nem menthető { $encoding } kódolással.
count-counting = Számolás…
settings-show-counts = Karakter- és szószám megjelenítése az állapotsorban
view-folder-sidebar = Mappa oldalsáv
file-open-folder = Mappa megnyitása…
view-reveal-in-sidebar = Aktív fájl megjelenítése az oldalsávban
sidebar-refresh = Frissítés
sidebar-close = Mappa oldalsáv bezárása
sidebar-name = Mappa oldalsáv: { $folder }
sidebar-name-empty = Mappa oldalsáv
sidebar-empty-title = Nincs megnyitott mappa
sidebar-empty-body = Nyiss meg egy mappát, hogy itt lásd a fájljait.
sidebar-loading = Betöltés…
sidebar-more = { $count ->
    [one] … és még 1
   *[other] … és még { $count }
    }
sidebar-failed = A mappa nem olvasható: { $reason }
sidebar-open = Megnyitás
sidebar-open-other-pane = Megnyitás a másik panelen
sidebar-new-file = Új fájl
sidebar-new-folder = Új mappa
sidebar-rename = Átnevezés
sidebar-trash = Áthelyezés a Kukába
sidebar-name-field = Név
sidebar-trashed = Áthelyezve a(z) { $bin } mappába: { $name }
sidebar-bin-macos = Kuka
sidebar-bin-windows = Lomtár
sidebar-bin-other = Kuka
sidebar-trash-title = Áthelyezi a(z) { $name } elemet a(z) { $bin } mappába?
sidebar-trash-body = Benne lévő elemek: { $count }. Visszaállíthatja a(z) { $bin } mappából.
sidebar-err-exists = A(z) { $name } már létezik itt.
sidebar-err-invalid = A név nem lehet üres, és nem tartalmazhatja ezeket: \ : * ? { "\"" } < > |.
sidebar-err-outside = Ez a megnyitott mappán kívül van.
sidebar-err-rename = A(z) { $name } átnevezése nem sikerült: { $reason }. Semmi sem változott.
sidebar-err-create = A(z) { $name } létrehozása nem sikerült: { $reason }. Semmi sem változott.
sidebar-err-trash = A(z) { $name } nem helyezhető a(z) { $bin } mappába: { $reason }. Nem lett törölve.
sidebar-renamed = Átnevezve: { $name }
sidebar-created = Létrehozva: { $name }
file-rename = Fájl átnevezése
goto-anything-no-folder = Mentsd a fájlt, vagy nyiss meg egy mappát a fájljai listázásához.

language-open-folder = Nyelvdefiníciók mappájának megnyitása
language-folder-failed = A nyelvdefiníciók mappája nem nyitható meg: { $reason }
language-loaded = A(z) „{ $name }” nyelv betöltve.
language-error-line = { $file }, { $line }. sor: { $reason }
language-error-format = kulcs = érték formátum várható
language-error-key = ismeretlen kulcs: „{ $key }”
language-error-value = a(z) „{ $key }” értéke nem megengedett
language-error-limit = a(z) „{ $key }” több mint { $max } elemet tartalmaz
language-error-name = { $file }: a név hiányzik, vagy már egy másik nyelv használja
language-error-size = a(z) { $file } nagyobb, mint { $max } KB
language-error-read = a(z) { $file } nem olvasható: { $reason }
language-error-encoding = a(z) { $file } nem UTF-8 szöveg
language-error-too-many = a(z) { $file } nem lett beolvasva: csak az első { $max } nyelvfájl kerül beolvasásra
language-error-skipped = { $error }. Ez a fájl nem töltődött be; a többi nyelv továbbra is működik. Javítsa ki, és mentse újra.

language-pick-hint = Gépeljen a szintaxisnyelvek szűréséhez
theme-error-line = { $file }, { $line }. sor: { $reason }
theme-error-format = kulcs = érték formátum várható
theme-error-key = ismeretlen kulcs: „{ $key }”
theme-error-color = a(z) „{ $key }” nem #RRGGBB szín
theme-error-style = a(z) „{ $key }” a szín után csak bold, italic vagy underline értéket kaphat
theme-error-name = { $file }: a név hiányzik
theme-error-size = a(z) { $file } nagyobb, mint { $max } KB
theme-error-encoding = a(z) { $file } nem UTF-8 szöveg
theme-error-read = a(z) { $file } nem olvasható: { $reason }
theme-error-too-many = a(z) { $file } nem lett beolvasva: csak az első { $max } témafájl kerül beolvasásra
theme-error-kept = { $error }. A téma megtartja a jelenlegi megjelenését; javítsa ki a fájlt, és mentse újra.
theme-file-missing = A témafájl hiányzik vagy üres. A téma megtartja a jelenlegi megjelenését; állítsa vissza a fájlt, és mentse.
theme-contrast-low = Alacsony kontraszt: „{ $key }” ezen: „{ $background }” – { $ratio }:1. Legalább { $needed }:1 ajánlott.

file-print = Nyomtatás…
file-export-pdf = Exportálás PDF-be…
print-line-numbers = Sorszámok
print-syntax-colors = Szintaxisszínek
print-header-footer = Élőfej és élőláb
print-range = Nyomtatandó szöveg
print-range-all = Teljes szöveg
print-range-selection = Kijelölés
print-markdown-label = Markdown:
print-markdown = Markdown
print-markdown-source = Forrás
print-markdown-preview = Előnézet
print-page-of = { $page }. oldal / { $pages }
print-preparing = { $name } előkészítése nyomtatásra
print-failed = { $name } nem lett kinyomtatva. A szöveg nem változott.
print-quit-waiting = A Text³ kilép, amint a(z) { $name } a nyomtatóhoz került. Lépjen ki újra az azonnali kilépéshez.
print-quit-waiting-export = A Text³ kilép, amint a(z) { $pdf } mentése kész. Lépjen ki újra az azonnali kilépéshez nélküle.
pdf-export-title = Exportálás PDF-be
pdf-export-button = Exportálás
pdf-export-selection = Csak a kijelölés
pdf-exporting = { $pdf } exportálása. Az Esc megállítja.
pdf-exported = { $pdf } exportálva
pdf-export-failed = A(z) { $pdf } nem lett mentve: { $reason }. A szöveg nem változott. Válasszon másik helyet, és próbálja újra.
pdf-export-tab-closed = A(z) { $pdf } nem lett exportálva: a lapját bezárták.
pdf-reason-denied = ebbe a mappába nem menthet
pdf-reason-full = a lemez megtelt
pdf-reason-no-printer = a „Microsoft Print to PDF” nyomtató ki van kapcsolva a Windows-szolgáltatásokban, vagy nincs telepítve
pdf-reason-printer = a „Microsoft Print to PDF” nyomtató hibát jelzett a feladattal
pdf-reason-other = a rendszer nem tudta megírni a PDF-et
pdf-reason-open = ez a fájl meg van nyitva a Text³-ban
pdf-export-in-use = A(z) { $pdf } fájlt egy másik alkalmazás használja, ezért nem lett lecserélve. Az új PDF: { $kept }.
pdf-export-appeared = Az exportálás közben megjelent egy { $pdf } nevű fájl, ezért nem lett lecserélve. Az új PDF: { $kept }.
goto-anything-moved = Ez a billentyűparancs most nyomtat. Az Ugrás bárhová: { $shortcut }.
macos-local-network-usage = Lehetővé teszi, hogy a nyomtatási párbeszédablak megtalálja a helyi hálózat nyomtatóit. A Text³ semmi másra nem használja.

# Toolbar (#548)
view-toolbar = Eszköztár
menu-show = Megjelenítés
settings-tab-toolbar = Eszköztár
settings-toolbar-show = Eszköztár megjelenítése
settings-toolbar-items = Az eszköztár elemei
settings-toolbar-move-up = Mozgatás felfelé
settings-toolbar-move-down = Mozgatás lefelé
settings-toolbar-remove = Eltávolítás
settings-toolbar-add-command = Parancs hozzáadása…
settings-toolbar-add-separator = Elválasztó hozzáadása
settings-toolbar-reset = Alapértelmezés visszaállítása
settings-toolbar-hint = A parancsok a kijelölt elem után kerülnek. Az elemek húzásával módosíthatja a sorrendet.
settings-toolbar-separator = Elválasztó
settings-toolbar-empty = Az eszköztáron nincsenek elemek. Adjon hozzá egy parancsot, vagy állítsa vissza az alapértelmezést.
settings-toolbar-moved = { $command }, { $position }. hely a(z) { $count } közül
toolbar-customize = Eszköztár testreszabása…
toolbar-hide = Eszköztár elrejtése
toolbar-remove-item = Eltávolítás az eszköztárról
toolbar-more = További eszköztár-parancsok
a11y-toolbar = Eszköztár
palette-add-to-toolbar = Válasszon egy parancsot az eszköztárhoz
palette-on-toolbar = Az eszköztáron

# Toolbar appearance (#780)
toolbar-display = Megjelenítés
toolbar-icons-only = Csak ikonok
toolbar-icons-text = Ikonok és szöveg
toolbar-text-only = Csak szöveg
toolbar-icon-size = Ikonméret
toolbar-icon-small = Kicsi
toolbar-icon-large = Nagy
toolbar-change-icon = Ikon módosítása…
toolbar-reset-icon = Ikon visszaállítása

# Change marks against the committed version (#466)
tools-compare-committed = Összehasonlítás a véglegesített verzióval
compare-committed-label = Véglegesített verzió
edit-next-change = Következő változás
edit-prev-change = Előző változás
edit-stage-change = Változás előkészítése
edit-discard-change = Változás elvetése
change-staged = A(z) { $index }. változás ({ $total }-ból) előkészítve.
change-staged-unsaved = A(z) { $index }. változás ({ $total }-ból) előkészítve a szerkesztő szövegéből (még nincs mentve).
change-discarded = A(z) { $index }. változás ({ $total }-ból) elvetve.
change-already-staged = A(z) { $index }. változás már elő van készítve.
change-none-here = A kurzornál nincs változás.
change-err-no-git = A Git nem található. Semmi sem változott.
change-err-locked = A Git másik művelettel van elfoglalva (index.lock). Próbálja újra egy pillanat múlva.
change-err-conflict = Ebben a fájlban egyesítési ütközések vannak. Először oldja fel őket.
change-err-failed = A változást nem sikerült előkészíteni: { $reason }. A szöveg változatlan.
change-err-encoding = Csak UTF-8 fájlok készíthetők elő. Semmi sem változott.
settings-change-marks = Módosított sorok jelölése a margón
change-added = { $index }. változás ({ $total } közül), { $count ->
    [1] { $first }. sor
   *[other] { $first }–{ $last }. sor
    }, hozzáadva
change-changed = { $index }. változás ({ $total } közül), { $count ->
    [1] { $first }. sor
   *[other] { $first }–{ $last }. sor
    }, módosítva
change-deleted = { $index }. változás ({ $total } közül), törölve a(z) { $line }. sor előtt
change-deleted-end = { $index }. változás ({ $total } közül), törölve a végén
change-none = Nincs változás az utolsó véglegesítés óta.
change-not-committed = Ennek a fájlnak nincs véglegesített verziója.
change-too-large = A fájl túl nagy a változásjelölésekhez.
compare-committed-unavailable = A véglegesített verzió olvasását nem sikerült elindítani.
change-tip-added = Hozzáadott sor
change-tip-changed = Módosított sor
change-tip-deleted = Fent törölt sorok
settings-keymode = Billentyűmód
settings-keymode-standard = Szabványos
settings-keymode-vim = Vim
view-vim-mode = Vim billentyűk
vim-mode-normal = NORMÁL
vim-mode-insert = BESZÚRÁS
vim-mode-visual = VIZUÁLIS
vim-mode-visual-line = VIZUÁLIS SOR
vim-announce-normal = Normál mód
vim-announce-insert = Beszúrás mód
vim-announce-visual = Vizuális mód
vim-announce-visual-line = Vizuális sormód
vim-too-large = Ez a szám túl sok szöveget hozna létre. Semmi sem változott.
vim-label-search = Keresés
vim-label-search-back = Keresés visszafelé
vim-label-command = Parancssor
vim-not-found = A minta nem található: { $pattern }
vim-no-search = Nincs korábbi keresés
vim-not-a-command = Nem Text³-parancs: { $text }
vim-press-esc = Semmi sem változott. A folytatáshoz nyomja meg az Esc billentyűt.
vim-macro-not-kept = A(z) { $name } makró nem lett rögzítve: az egér, a menük és a keresések nem játszhatók le.
vim-macro-none-yet = Nincs megismételhető makró.
vim-macro-missing = Nincs { $name } makró.
vim-macro-ended = A makró leállt: túl sokáig futott, vagy túl sok szöveget hozott létre. A Visszavonás mindent visszavon.

# Extension packages, data only (#942). A package is a folder in the
# extensions folder; “package” and “extension” mean that, not a software
# update or a spelling dictionary.
extensions-open-folder = Bővítmények mappájának megnyitása
extensions-folder-failed = A bővítmények mappája nem nyitható meg: { $reason }
menu-extensions = Bővítmények
extensions-install-folder = Bővítmény telepítése mappából…
extensions-install-file = Bővítmény telepítése fájlból…
extensions-file-filter = Bővítményarchívum
extensions-manage = Bővítmények kezelése…
extensions-use = Bővítmények használata
extensions-none = Nincs telepített bővítmény.
extension-not-loaded = Nincs betöltve: { $reason }
extension-remove = Eltávolítás…
extension-remove-name = „{ $name }” eltávolítása…
extension-install-title = Telepíti ezt: „{ $name }”?
extension-replace-title = Lecseréli ezt: „{ $name }”?
extension-install-version = Verzió: { $version }
extension-install-author = Szerző: { $author }
extension-install-description = Leírás: { $description }
extension-install-contents = Nyelvek: { $languages }, témák: { $themes }, receptek: { $recipes }
extension-install-data-only = Csak adatokat tartalmaz. Kód nem fut.
extension-install-commands = Parancsok: { $names }
extension-command-name = „{ $name }”
extension-code-unavailable = A Text³ ezen verziója nem futtat bővítménykódot, ezért a bővítmény parancsai nem érhetők el.
extension-install-hash = SHA-256
extension-replace-installed = Telepítve: { $version } verzió
extension-replace-new = Új: { $version } verzió
extension-replace-note = A telepített fájlok törlődnek.
extension-replace-unreadable = A telepített verzió nem olvasható.
extension-install-confirm = Telepítés
extension-replace-confirm = Csere
extension-installed = Bővítmény telepítve: { $name }
extension-preparing = A bővítmény ellenőrzése…
extension-same = Ez a bővítmény már telepítve van.
extension-install-failed = Nem települt: { $reason }. Semmi sem változott.
extension-error-archive = az archívum sérült vagy nem olvasható
extension-error-entry = a(z) „{ $file }” elérési útja nem engedélyezett
extension-error-duplicate = a(z) „{ $file }” kétszer szerepel
extension-error-archive-size = az archívum kicsomagolva túl sok adat
extension-error-write = a fájlokat nem sikerült kiírni
extension-error-changed = a telepített bővítmény megváltozott a párbeszédablak megjelenítése után
extension-error-read = a fájlokat nem sikerült beolvasni
extension-what-mb = MB
extension-error-package = { $package }: { $reason }
extension-error-manifest = a package.toml hiányzik vagy érvénytelen
extension-error-id = a mappanév csak a-z, 0-9 és „-” karaktereket tartalmazhat, legfeljebb 32 karakter
extension-error-file-id = a fájlnév csak a-z, 0-9 és „-” karaktereket tartalmazhat, legfeljebb 32 karakter
extension-error-limit = több mint { $max } { $what }
extension-what-packages = csomag
extension-what-files = fájl
extension-error-link = „{ $file }” hivatkozás; a hivatkozásokat nem követjük
extension-error-recipe = { $file } nem legfeljebb { $max } KB méretű UTF-8 szöveg
extension-error-module = a(z) { $file } hiányzik vagy nagyobb, mint { $max } MB
extension-error-wasm = a(z) { $file } nem WebAssembly-modul
extension-error-api = a package.toml olyan „api” verziót kér, amely a Text³ ezen verziójában nincs meg
extension-error-commands = a parancsokhoz „api = 1”, „command.1”–„command.16” kulcsok (mindegyik 1–40 karakteres, idézőjel nélküli névvel) és a(z) { $file } fájl szükséges
extension-error-clash = „{ $name }” már használatban van; ez nem lett betöltve
extension-error-claimed = „{ $name }” olyan fájltípusokat használ, amelyeket már egy beépített nyelv kezel; ez nem lett betöltve
extension-error-more = és még { $count } probléma
tools-run-extension-command = Bővítményparancs futtatása…
extension-command-entry = „{ $package }” bővítmény: { $command }
extension-command-hint = Válasszon bővítményparancsot
extension-command-none = Nincsenek bővítményparancsok. Telepítsen olyan bővítményt, amelyben van.
extension-command-done = { $name } – elkészült.
extension-command-failed = { $name } – nem futott le: { $reason }. A szövege nem változott.
extension-command-message = { $name } – nem történt változás. A bővítmény üzenete: { $message }
extension-command-stale = A lap vagy a szöveg megváltozott, miközben ez futott: { $name }. A szövege nem változott.
extension-command-dialog = Egy párbeszédablak volt nyitva, amikor ez befejeződött: { $name }. A szövege nem változott.
extension-reason-limit = több időt vagy memóriát igényel, mint amennyit egy bővítmény használhat
extension-reason-input = a szöveg nagyobb, mint { $max } MB
extension-reason-result = az eredménye túl nagy
extension-reason-code = a kódját nem sikerült futtatni
extension-reason-changed = a fájljai megváltoztak; válassza ki újra
extension-reason-encoding = ez a fájl nem UTF-8 kódolású
extension-reason-cancelled = megszakították
extension-reason-gone = a bővítményt kikapcsolták vagy eltávolították
extension-turned-off = A(z) „{ $name }” bővítmény kikapcsolt, mert háromszor elért egy korlátot. A Beállítások › Bővítmények alatt visszakapcsolhatja.
extension-install-code = Kódot tartalmaz: { $count } szöveges parancs. A kód csak azt a szöveget kapja meg, amelyen futtatja, és néhány adatot róla (nyelv, sorvég, tabulátorszélesség). Nem fér hozzá a fájljaihoz és a hálózathoz.
extension-what-recipe-mb = MB recept fájl

settings-icons = Ikonok
settings-icons-default = Text³ (alapértelmezett)
icon-pack-error-size = A(z) „{ $name }” ikoncsomag nagyobb, mint { $max } KB; a beépített ikonok lesznek használatban
icon-pack-error-encoding = A(z) „{ $name }” ikoncsomag nem UTF-8 szöveg; a beépített ikonok lesznek használatban
icon-pack-error-read = A(z) „{ $name }” ikoncsomag nem olvasható: { $reason }
icon-pack-skipped = „{ $name }” ikoncsomag: { $count } nincs használatban, helyettük a beépített ikonok jelennek meg. Az első hiba a(z) { $line }. sorban: { $reason }
icon-pack-why-syntax = nem érthető
icon-pack-why-range = egy szám kívül esik a -2 és 18 közötti tartományon (a kör sugara 0,1 és 10 között)
icon-pack-why-size = túl sok szakasz vagy pont
icon-pack-why-duplicate = az ikon kétszer van megadva
icon-pack-why-many = csak az első 200 ikon kerül beolvasásra

# Recipes (#956)
menu-recipes = Receptek
tools-run-recipe = Recept futtatása…
tools-open-recipes-folder = Receptek mappájának megnyitása
recipe-palette-entry = Recept: { $name }
recipe-pick-hint = Válassz egy futtatandó receptet
recipe-pick-none = Még nincsenek receptek. Tegyél .t3recipe.json fájlokat a receptek mappájába (Eszközök › Receptek › Receptek mappájának megnyitása).
recipe-error-step-failed = A(z) { $n }. lépés ({ $action }) nem futott le: { $reason }. A szöveg nem változott.
recipe-error-unknown-step = Ez a recept olyan műveletet használ, amelyet a Text³ nem ismer ({ $id }). Nem futott le.
recipe-error-invalid = Ez a receptfájl érvénytelen. A szöveg nem változott.
recipe-cancelled = A recept megszakítva. A szöveg nem változott.
recipe-done = A recept lefutott. Lépések: { $count }. A visszavonás visszaállítja.
recipe-stale = A szöveg megváltozott a recept futása közben. A szöveg nem változott.
recipe-reason-too-large = az eredmény nagyobb 64 MB-nál
recipe-running = Futtatás: { $name }…
recipe-preview-title = Előnézet: { $name }
recipe-preview-confirm = Recept alkalmazása
recipe-folder-failed = A receptek mappája nem nyitható meg: { $reason }
recipe-loading = Receptek keresése…
recipe-error-crashed = A recept váratlanul leállt. A szöveg nem változott.
recipe-example-tidy-lines = Sorok rendbetétele
recipe-example-unique-sorted = Egyedi, rendezett sorok
recipe-example-base64-json = Base64 dekódolása olvasható JSON-ná
recipe-example-json-url = JSON tömörítése URL-hez
recipe-example-spaces-lf = Szóközök és LF
recipe-example-label = { $name } (példa)
tools-copy-example-recipe = Példarecept másolása…
recipe-copy-hint = Válassz egy másolandó példát
recipe-copied = A receptjeid közé másolva: { $name }
recipe-copy-failed = A példa nem másolható: { $reason }
tools-save-recipe = Utolsó műveletek mentése receptként…
recipe-save-hint = Recept neve
recipe-save-note = Lépések: { $steps }. Az azonos nevű saját recepted lecserélődik.
recipe-save-empty = Nincs mit menteni. Előbb használj egy műveletet az Eszközök menüből, például a sorok rendezését.
recipe-save-too-long = Legfeljebb { $max } művelet menthető. Semmi nem lett elmentve.
recipe-save-full = Legfeljebb { $max } recept menthető. Előbb törölj egyet.
recipe-saved = Recept mentve: { $name }
recipe-save-failed = A recept nem menthető: { $reason }
tools-new-recipe = Új recept…
tools-edit-recipe = Recept szerkesztése…
recipe-editor-title = Receptszerkesztő
recipe-edit-hint = Válassz egy szerkesztendő receptet
recipe-steps = Lépések
recipe-add-step = Lépés hozzáadása…
recipe-no-steps = Még nincsenek lépések. Adj hozzá egy lépést.
recipe-step-remove-empty = Üres sorok eltávolítása
recipe-step-reverse = Sorok sorrendjének megfordítása
recipe-name-taken = Már van ilyen nevű recept.
settings-editor-example-recipes = Példareceptek megjelenítése
save-cut-title = A(z) { $name } mentése nem fejeződött be
save-cut-incomplete = Lehet, hogy a fájl hiányos.
save-cut-missing = A fájl már nincs a lemezen.
save-cut-unchecked = A Text³ most nem tudja olvasni a fájlt, ezért lehet, hogy hiányos.
save-cut-kept = A Text³ megőrizte annak a szövegnek a másolatát, amely a mentés előtt a fájlban volt ({ $date }).
save-cut-newer = Az újabb, nem mentett szövege is visszaállt, a fájl lapján.
save-cut-stays = A másolat megmarad, amíg nem törli.
save-cut-bad-copy = A Text³ nem tudja olvasni a korábbi szöveg másolatát.
save-cut-open = Régi szöveg megnyitása
save-cut-later = Később
save-cut-delete = Régi szöveg törlése
save-cut-tab = { $name } (régi szöveg)
save-cut-conflict-body = A fájl utolsó mentése nem fejeződött be. A felülírás lecseréli a jelenlegi tartalmát.
save-cut-delete-failed = A régi szöveg nem törölhető: { $reason }
error-file-dialog-unavailable = Nem található fájlválasztó párbeszédablak. Telepítse az xdg-desktop-portal-gtk vagy a zenity csomagot; a módosításai továbbra is nyitva vannak.
