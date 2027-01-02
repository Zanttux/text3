# Machine translation by Claude (AI); review by a native speaker required before release.
app-name = Text³
menu-file = Fișier
file-open = Deschide…
file-save = Salvează
status-tabs = { $count ->
    [one] O filă
    [few] { $count } file
   *[other] { $count } de file
    }
error-open = Nu s-a putut deschide { $name }.
menu-edit = Editare
file-new = Filă nouă
file-save-as = Salvează ca…
edit-undo = Anulează
edit-redo = Refă
edit-select-all = Selectează tot
untitled = Fără titlu
window-title = { $dirty ->
    [yes] ● { $name } — Text³
   *[no] { $name } — Text³
    }
status-position = Rd { $line }, Col { $column }
status-selections = { $count ->
    [one] 1 selecție
    [few] { $count } selecții
   *[other] { $count } de selecții
    }
status-saved = S-a salvat { $name }
encoding-utf8 = UTF-8
encoding-utf8-bom = UTF-8 cu BOM
encoding-utf16le = UTF-16 LE
encoding-utf16be = UTF-16 BE
line-ending-lf = LF
line-ending-crlf = CRLF
line-ending-cr = CR
line-ending-mixed = Terminații de linie mixte
editor-accessible-name = Editor de text
button-save = Salvează
button-dont-save = Nu salva
button-cancel = Anulează
button-apply = Aplică
button-ok = OK
button-overwrite = Suprascrie
button-save-as = Salvează ca…
dialog-unsaved-title = Salvați modificările din { $name }?
dialog-unsaved-body = Modificările se vor pierde dacă nu le salvați.
dialog-conflict-title = { $name } s-a modificat pe disc
dialog-conflict-body = Alt program a modificat acest fișier după ce l-ați deschis. Suprascrierea înlocuiește acele modificări.
dialog-readonly-title = { $name } este doar în citire
dialog-readonly-body = Salvați în schimb o copie sub alt nume.
error-open-encoding = { $name } nu este text UTF-8 sau UTF-16. Nu a fost deschis, deci conținutul său este neschimbat. Folosiți Fișier > Redeschide cu codificarea pentru a-i alege codificarea.
error-save = Nu s-a putut salva { $name }: { $reason }
menu-window = Fereastră
edit-cut = Decupează
edit-copy = Copiază
edit-paste = Lipește
app-quit = Ieși din Text³
app-hide = Ascunde Text³
app-hide-others = Ascunde celelalte
app-show-all = Afișează tot
window-minimize = Minimizează
window-zoom = Zoom
status-recovered = Au fost restaurate modificările nesalvate din sesiunea anterioară
status-recovery-failed = Nu s-a putut salva o copie de recuperare: { $reason }
status-hot-exit-failed = Modificările nesalvate nu au putut fi păstrate pentru următoarea pornire ({ $reason }); veți fi întrebat în schimb.
status-hot-exit-too-large = { $name } este prea mare pentru a fi păstrat până la următoarea pornire; veți fi întrebat în schimb.
end-session-saving = Se păstrează modificările nesalvate pentru următoarea pornire
quit-waiting-unsaved = Text³ se închide după ce modificările nesalvate sunt păstrate pentru următoarea pornire.
quit-waiting-history = Text³ se închide după ce { $name } este în istoricul local. Ieșiți din nou pentru a închide acum.
quit-waiting-history-clear = Text³ se închide după ce istoricul local este golit. Ieșiți din nou pentru a închide acum.
status-restored-changed = { $name } s-a modificat pe disc după ce modificările dvs. nesalvate au fost păstrate. Textul dvs. este în filă; fișierul nu a fost atins.
status-restored-missing = { $name } nu mai există pe disc. Textul său nesalvat este păstrat în filă; salvarea creează din nou fișierul.
edit-duplicate-line = Duplică linia
edit-delete-line = Șterge linia
edit-join-lines = Unește liniile
edit-move-line-up = Mută linia în sus
edit-move-line-down = Mută linia în jos
file-close-tab = Închide fila
file-reopen-tab = Redeschide fila închisă
window-next-tab = Fila următoare
window-prev-tab = Fila anterioară
tab-close = Închide fila
tab-missing-on-disk = Nu a fost găsit pe disc
tab-read-only = Doar citire
# Tooltip and accessible name of the arrow buttons at the left of the tab row.
# They scroll the row; they do not switch to another tab.
tabs-scroll-left = Derulează filele la stânga
tabs-scroll-right = Derulează filele la dreapta
edit-find = Caută…
edit-find-next = Caută următorul
edit-find-prev = Caută anteriorul
edit-replace = Înlocuiește…
find-placeholder = Caută
replace-placeholder = Înlocuiește cu
find-match-case = Potrivire majuscule/minuscule
find-whole-word = Cuvânt întreg
find-regex = Expresie regulată
find-no-results = Niciun rezultat
find-count = { $total ->
    [one] 1 potrivire
    [few] { $total } potriviri
   *[other] { $total } de potriviri
    }
find-count-current = { $current } din { $total }
find-prev = Potrivirea anterioară
find-next = Potrivirea următoare
find-close = Închide căutarea
folder-close = Închide căutarea în dosar
replace-one = Înlocuiește
replace-all = Înlocuiește tot
status-replaced = { $count ->
    [one] S-a înlocuit 1 potrivire
    [few] S-au înlocuit { $count } potriviri
   *[other] S-au înlocuit { $count } de potriviri
    }
language-plain = Text simplu
menu-view = Vizualizare
app-settings = Setări…
menu-zoom = Zoom
view-zoom-in = Mărește
view-zoom-out = Micșorează
view-zoom-reset = Dimensiune reală
settings-title = Setări
settings-font-size = Dimensiunea fontului
settings-font-size-value = { $size } pt
settings-tab-width = Lățimea tabulatorului
settings-insert-spaces = Inserează spații la apăsarea tastei Tab
settings-theme = Temă
settings-theme-system = Ca sistemul
settings-theme-system-detail = Urmează setările de sistem pentru luminos, întunecat și contrast ridicat.
settings-theme-open-folder = Deschide dosarul de teme
settings-theme-import = Importă temă…
settings-theme-import-hint = Alegeți un .tmTheme TextMate sau o temă de culori VS Code (.json). Este convertită o singură dată într-un fișier .theme în dosarul de teme.
settings-theme-import-done = Importat ca { $file }. Culori: { $colours }. Setări neutilizate: { $dropped }.
settings-theme-import-failed = Nu s-a putut importa { $name }: { $reason }
settings-theme-import-too-large = Fișierul este mai mare de 1 MiB.
settings-theme-import-invalid = Fișierul nu este un .tmTheme TextMate și nici o temă de culori VS Code.
settings-theme-import-no-colours = Tema nu are culori pe care Text³ le poate folosi.
settings-theme-import-no-folder = Nu există dosar de setări.
# Settings › Appearance check box. The arrows scroll the row of open-file tabs sideways.
settings-tab-scroll-arrows = Afișează săgeți pentru derularea filelor
settings-tab-scroll-arrows-detail = Săgețile apar în stânga filelor când nu încap toate filele.
settings-theme-folder-failed = Dosarul de teme nu a putut fi deschis: { $reason }
settings-theme-light = Luminos
settings-theme-dark = Întunecat
settings-restore-session = Redeschide fișierele din sesiunea anterioară
settings-hot-exit = Păstrează modificările nesalvate la ieșire
settings-hot-exit-detail = Ieșire fără întrebări pentru fiecare filă nesalvată. Filele nesalvate și cele fără titlu revin cu textul lor la următoarea pornire, chiar dacă redeschiderea fișierelor din sesiunea anterioară este dezactivată. Închiderea unei singure file cere în continuare confirmare.
settings-auto-save = Salvează fișierele automat
settings-auto-save-detail = Salvează un fișier care are deja un nume când părăsiți fila lui sau fereastra și după o scurtă pauză în tastare. Un fișier modificat pe disc nu este înlocuit niciodată.
settings-language = Limbă
settings-language-system = Ca sistemul
settings-language-note = Schimbarea limbii se aplică după repornirea Text³.
settings-save-failed = Nu s-au putut salva setările: { $reason }
tools-export-settings = Exportă setările…
tools-import-settings = Importă setări…
settings-file-filter = Setări Text³
settings-exported = Setările au fost exportate.
settings-exported-macros = Setările au fost exportate. Macrocomenzile includ textul tastat în timpul înregistrării.
settings-export-failed = Setările nu au fost exportate: { $reason }
settings-import-failed = Setările nu au fost importate: { $reason }
settings-import-other = fișierul este deteriorat sau nu este un fișier de setări exportat
settings-import-newer = fișierul a fost exportat de o versiune mai nouă de Text³
settings-import-macros-full = ar fi prea multe macrocomenzi
settings-import-same = Aceste setări sunt deja folosite.
settings-import-title = Importați setările?
settings-import-button = Importă
settings-import-changes = Setări care se schimbă: { $count }
settings-import-change = { $name }: { $old } → { $new }
settings-import-more = și încă { $count }
settings-import-shortcuts = Scurtături care se schimbă: { $count }
settings-import-themes = Teme: { $added } de adăugat, { $replaced } de înlocuit
settings-import-languages = Limbaje: { $added } de adăugat, { $replaced } de înlocuit
settings-import-recipes = Rețete: { $added } de adăugat, { $replaced } de înlocuit
settings-import-macros = Macrocomenzi: { $added } de adăugat, { $replaced } de înlocuit
settings-import-note = Nu se șterge nimic. Conține doar date. Nu se execută cod.
settings-import-backup = Setările actuale sunt salvate mai întâi ca { $file }. Pentru a reveni, importați acel fișier. Elementele adăugate rămân.
settings-import-no-backup = setările actuale nu au putut fi salvate mai întâi: { $reason }
settings-import-left = { $reason }. Deja schimbate: { $items }
settings-imported = Setările au fost importate.
settings-value-on = Da
settings-value-off = Nu
view-command-palette = Paleta de comenzi…
palette-placeholder = Tastați o comandă
view-markdown-source = Sursă Markdown
view-markdown-split = Sursă și previzualizare Markdown
view-markdown-preview = Previzualizare Markdown
preview-too-large = Acest document este prea mare pentru previzualizare.
preview-mermaid-unsupported-type = Tipul de diagramă nu este acceptat; se afișează sursa.
preview-mermaid-unsupported-syntax = Diagrama folosește o sintaxă care nu poate fi desenată; se afișează sursa.
preview-mermaid-too-large = Diagrama este prea mare pentru a fi desenată; se afișează sursa.
menu-tools = Instrumente
menu-encoding = Codificare
menu-format = Formatare și validare
menu-clean-lines = Sortare și curățare rânduri
menu-case = Schimbare majuscule/minuscule
menu-convert = Convertește
menu-line-endings = Sfârșituri de rând
menu-indentation = Indentare
menu-compare = Comparare
menu-macros = Macrocomenzi
menu-folding = Pliere
menu-panes = Panouri
menu-lines = Rânduri
menu-cursors = Cursoare multiple
menu-record-macro = Înregistrează macrocomandă
menu-stop-macro = Oprește înregistrarea macrocomenzii
menu-line-ending-lf = LF (Unix/macOS)
menu-line-ending-crlf = CRLF (Windows)
tools-json-validate = Validează JSON
tools-json-format = Formatează JSON
tools-json-minify = Minimizează JSON
tools-sort-lines = Sortează liniile
tools-sort-lines-desc = Sortează liniile descrescător
tools-sort-lines-natural = Sortează liniile în ordine naturală
tools-sort-lines-ignoring-case = Sortează liniile ignorând majusculele
tools-unique-lines = Elimină liniile duplicate
tools-trim-trailing = Elimină spațiile de la final
tools-upper-case = Majuscule
tools-lower-case = Minuscule
tools-title-case = Inițiale majuscule
# The next five are written in the style they name, in every language.
tools-camel-case = camelCase
tools-pascal-case = PascalCase
tools-snake-case = snake_case
tools-kebab-case = kebab-case
tools-constant-case = CONSTANT_CASE
tools-base64-encode = Codifică Base64
tools-base64-decode = Decodifică Base64
tools-url-encode = Codifică URL
tools-url-decode = Decodifică URL
tools-timestamp-utc = Convertește marcajul de timp (UTC)
tools-timestamp-local = Convertește marcajul de timp (local)
tools-uuid-insert = Inserează UUID
tools-base64-error = Base64 nevalid: caracter neașteptat la poziția { $position }
tools-base64-not-text = Base64 decodat nu este text UTF-8 valid
tools-url-error = Codificare procentuală nevalidă la poziția { $position }
tools-timestamp-error = Nu este un marcaj de timp Unix și nici o dată ISO 8601
tools-convert-partial = { $count ->
    [one] 1 selecție nu a putut fi convertită; nimic nu s-a schimbat
   *[other] { $count } selecții nu au putut fi convertite; nimic nu s-a schimbat
}
tools-too-large = Selecția este prea mare pentru conversie (limită 10 MB)
tools-timestamp-done = Convertit folosind { $zone }
tools-zone-local = ora locală (UTC{ $offset })
tools-to-lf = Convertește terminațiile de linie în LF
tools-to-crlf = Convertește terminațiile de linie în CRLF
tools-indent-default = Folosește indentarea implicită
tools-indent-spaces = Indentează cu spații
tools-indent-tabs = Indentează cu taburi
tools-indent-width-2 = Lățime tab: 2
tools-indent-width-4 = Lățime tab: 4
tools-indent-width-8 = Lățime tab: 8
tools-indent-to-spaces = Convertește indentarea în spații
tools-indent-to-tabs = Convertește indentarea în taburi
tools-indent-settings = Setări de indentare…
tools-choose-language = Alegeți limbajul de sintaxă…
tools-open-link = Deschide linkul…
tools-json-valid = JSON-ul este valid
tools-done = Gata. Anulează revine asupra modificării.
tools-no-change = Nimic de modificat
tools-json-error = JSON nevalid la linia { $line }, coloana { $column }: { $reason }
json-reason-unterminated-string = șir neterminat
json-reason-invalid-u-escape = secvență \u nevalidă
json-reason-invalid-escape = secvență escape nevalidă
json-reason-control-character-in-string = caracter de control în șir
json-reason-invalid-number = număr nevalid
json-reason-unexpected-character = caracter neașteptat
json-reason-unexpected-content-after-the-value = conținut neașteptat după valoare
json-reason-unexpected-comma = virgulă neașteptată
json-reason-expected-a-string-key = se aștepta o cheie de tip șir
json-reason-expected = se aștepta ':'
json-reason-expected-or-a-closing-bracket = se aștepta ',' sau o paranteză de închidere
json-reason-expected-a-value = se aștepta o valoare
json-reason-empty-document = document gol
json-reason-unexpected-end-of-input = sfârșit neașteptat al intrării
json-reason-too-deeply-nested-to-format = imbricare prea adâncă pentru formatare
tools-compare = Compară cu…
compare-need-two = Deschideți altă filă pentru comparare.
compare-pick-placeholder = Compară { $name } cu
compare-count = { $count ->
    [0] Nicio diferență
    [one] 1 modificare
    [few] { $count } modificări
   *[other] { $count } de modificări
    }
compare-to-left = Copiază această modificare în stânga
compare-to-right = Copiază această modificare în dreapta
compare-stale = Un document s-a modificat în timpul comparării. Compararea a fost reîmprospătată; încercați din nou.
view-structured = Vizualizare structurată (CSV, JSON, XML, YAML)
csv-delimiter = Delimitator
csv-delimiter-comma = Virgulă
csv-delimiter-semicolon = Punct și virgulă
csv-delimiter-tab = Tab
csv-delimiter-pipe = Bară verticală
csv-rows = { $count ->
    [one] 1 rând
    [few] { $count } rânduri
   *[other] { $count } de rânduri
    }
csv-unterminated = Ghilimele neînchise începând de la linia { $line }
csv-truncated = Se afișează primele 200.000 de rânduri
csv-edit-cell = Editează celula
csv-insert-row-below = Inserează rând dedesubt
csv-delete-row = Șterge rândul
csv-read-only = Fișier doar în citire: grila nu poate fi editată
json-more = … încă { $count }
json-edit-value = Editează valoarea
json-rename-key = Redenumește cheia
json-add-after = Adaugă după
json-add-inside = Adaugă în interior
json-delete-node = Șterge
json-read-only = Fișier doar în citire: arborele nu poate fi editat
json-invalid-value = Nu este o valoare JSON validă
json-duplicate-key = Obiectul are deja o cheie cu acest nume
xml-edit-value = Editează valoarea
xml-edit-text = Editează textul
xml-rename = Redenumește
xml-add-attribute = Adaugă atribut
xml-add-child = Adaugă element copil
xml-add-after = Adaugă după
xml-delete = Șterge
xml-invalid-name = Nu este un nume XML valid
xml-duplicate-attribute = Elementul are deja un atribut cu acest nume
xml-not-well-formed = Această modificare ar face XML-ul invalid
yaml-not-preserved = Această modificare ar schimba alte părți ale YAML-ului
yaml-key-too-long = O cheie poate avea cel mult 1024 de caractere
yaml-read-only-flow = Stilul flow (scris între paranteze) nu poate fi încă editat în arbore
yaml-read-only-anchor = Valorile cu ancoră (&) nu pot fi editate în arbore
yaml-read-only-tag = Valorile cu etichetă (!) nu pot fi editate în arbore
yaml-read-only-alias = Aliasurile (*) nu pot fi editate în arbore
yaml-read-only-block-scalar = Blocurile de text (| sau >) nu pot fi încă editate în arbore
yaml-read-only-complex-key = Cheile complexe nu pot fi editate în arbore
yaml-read-only-document = Doar primul document poate fi editat în arbore
yaml-read-only-layout = Această intrare își împarte liniile cu alt conținut și nu poate fi modificată aici
yaml-read-only-only-child = Singura intrare nu poate fi eliminată
dialog-open-link-title = Deschideți acest link în browserul web?
dialog-open-mail-title = Deschideți această adresă în programul de e-mail?
dialog-open-link-host = Duce la: { $host }
button-open = Deschide
link-blocked = Acest tip de link nu este deschis, din motive de siguranță.
open-link-none = Nu există nicio adresă web sau de e-mail la cursor.
link-not-found = Fișierul legat nu a fost găsit: { $target }
enc-windows-1252 = Europa de Vest
enc-iso-8859-15 = Europa de Vest
enc-windows-1250 = Europa Centrală
enc-iso-8859-2 = Europa Centrală
enc-windows-1251 = Chirilic
enc-koi8-r = Chirilic
enc-windows-1253 = Greacă
enc-windows-1254 = Turcă
enc-windows-1255 = Ebraică
enc-windows-1256 = Arabă
enc-windows-1257 = Baltică
enc-windows-874 = Thailandeză
enc-shift_jis = Japoneză
enc-euc-jp = Japoneză
enc-gb18030 = Chineză simplificată
enc-big5 = Chineză tradițională
enc-euc-kr = Coreeană
file-reopen-encoding = Redeschide cu codificarea…
file-save-encoding = Salvează cu codificarea…
encoding-reopen-title = Redeschide cu codificarea
encoding-save-title = Salvează cu codificarea
encoding-not-exact = Această codificare nu poate deschide fișierul fără a-l modifica: { $reason }
encoding-unencodable = „{ $character }” nu poate fi salvat ca { $encoding }. Alegeți altă codificare sau modificați textul; nu s-a scris nimic.
encoding-save-first = Salvați sau anulați modificările înainte de a redeschide cu altă codificare.
image-remote = Imaginile de la distanță nu sunt încărcate.
image-blocked = Sunt afișate doar imaginile din dosarul acestui document.
image-unsupported = Format de imagine neacceptat.
image-too-large = Imaginea este prea mare pentru a fi afișată.
image-unreadable = Imaginea nu a putut fi citită.
settings-theme-high-contrast = Contrast ridicat, întunecat
settings-theme-high-contrast-light = Contrast ridicat, luminos
view-fold = Pliază
view-unfold = Depliază
view-unfold-all = Depliază tot
settings-shortcuts = Comenzi rapide de la tastatură
settings-keymap-preset = Presetare
settings-keymap-default = Text³
settings-keymap-notepadpp = Notepad++
settings-shortcut-change = Modifică
settings-shortcut-reset = Resetează
settings-shortcut-press = Apăsați o comandă rapidă… (Esc anulează)
settings-shortcut-moved = Comandă rapidă mutată de la:
edit-find-in-folder = Caută în dosar…
folder-search-placeholder = Caută în dosar
folder-search-ignored = Caută în fișierele ignorate
folder-search-ignored-detail = Caută și în ce indică .gitignore și în dosarele de compilare, precum target. Fișierele ascunse sunt în continuare omise.
folder-search-ignored-count = Elemente ignorate necercetate: { $count }
folder-search-run = Caută
folder-search-stop = Oprește
folder-search-no-folder = Alegeți dosarul
folder-search-summary = { $count ->
    [one] 1 potrivire
    [few] { $count } potriviri
   *[other] { $count } de potriviri
    } în { $files ->
    [one] 1 fișier
    [few] { $files } fișiere
   *[other] { $files } de fișiere
    }
app-check-updates = Caută actualizări…
update-checking = Se caută actualizări…
update-up-to-date = Text³ { $version } este cea mai nouă versiune.
update-no-releases = Nu a fost publicată încă nicio versiune Text³.
update-failed = Nu s-a putut căuta actualizări: { $reason }
update-invalid = răspuns neașteptat
update-available-title = Text³ { $version } este disponibil
update-available-body = Deschide pagina de descărcare pentru a-l obține. Text³ nu descarcă și nu instalează nimic de la sine.
update-open-page = Deschide pagina de descărcare
update-later = Mai târziu
settings-check-updates = Caută actualizări
settings-check-updates-detail = Interoghează github.com o dată pe zi pentru cea mai nouă versiune de pe acest canal. Nu se trimite nimic altceva.
first-run-check-updates = Caută actualizări o dată pe zi
first-run-check-updates-detail = Interoghează github.com pentru cea mai recentă versiune. Nu se trimite nimic altceva. Poți schimba asta mai târziu în Setări › General.
first-run-check-updates-nightly-detail = Caută versiuni nightly, care sunt create din fiecare modificare și nu sunt testate ca versiunile publicate. Interoghează github.com o dată pe zi. Nu se trimite nimic altceva. Poți schimba asta mai târziu în Setări › General.
settings-updates-off = Dezactivat
settings-updates-stable = Versiuni stabile
settings-updates-nightly = Versiuni nightly
settings-updates-nightly-detail = Versiunile nightly sunt create din fiecare modificare și nu sunt testate ca versiunile publicate. Interoghează github.com o dată pe zi. Nu se trimite nimic altceva.
update-status-available = Text³ { $version } este disponibil
update-status-nightly = Este disponibilă o versiune nightly mai nouă ({ $date })
update-nightly-title = Este disponibilă o versiune nightly mai nouă
update-nightly-body = Compilată pe { $date }. Deschide pagina de descărcare pentru a-l obține. Text³ nu descarcă și nu instalează nimic de la sine.
file-local-history = Istoric local…
menu-local-history = Istoric local
file-clear-history = Golește istoricul local…
history-title = Istoricul local al { $name }
history-open = Deschide
history-restore = Restaurează
history-empty = Încă nu există versiuni salvate. La fiecare salvare se păstrează o copie.
history-unreadable = Această versiune nu a putut fi citită.
history-just-now = Chiar acum
history-minutes-ago = { $count ->
    [one] acum 1 minut
    [few] acum { $count } minute
   *[other] acum { $count } de minute
    }
history-hours-ago = { $count ->
    [one] acum 1 oră
    [few] acum { $count } ore
   *[other] acum { $count } de ore
    }
history-days-ago = { $count ->
    [one] acum 1 zi
    [few] acum { $count } zile
   *[other] acum { $count } de zile
    }
history-purge-title = Ștergeți tot istoricul local?
history-purge-body = Copiile salvate ale tuturor fișierelor sunt eliminate de pe acest computer. Fișierele în sine nu sunt modificate.
history-purge-confirm = Șterge istoricul
history-purged = Istoricul local a fost șters.
settings-local-history = Păstrează istoricul local al fișierelor salvate
settings-local-history-detail = Păstrează până la 50 de versiuni per fișier timp de 30 de zile, doar pe acest computer.
file-open-log = Deschide în vizualizatorul de jurnale…
log-lines = { $count ->
    [one] 1 linie
    [few] { $count } linii
   *[other] { $count } de linii
    }
log-indexing = Se citește… { $percent } %
log-matches = { $count ->
    [one] 1 linie potrivită
    [few] { $count } linii potrivite
   *[other] { $count } de linii potrivite
    }
log-filter-hint = Filtrează liniile
log-bad-pattern = Model nevalid
log-follow = Urmărește
log-opened-large = { $name } este mare, așa că a fost deschis doar în citire în vizualizatorul de jurnale.
tab-pin = Fixează fila
tab-unpin = Anulează fixarea filei
edit-add-cursor-above = Adaugă cursor deasupra
edit-add-cursor-below = Adaugă cursor dedesubt
edit-add-cursors-to-line-ends = Adaugă cursoare la sfârșitul rândurilor
view-word-wrap = Încadrare cuvinte
view-check-spelling = Verifică ortografia
menu-go-to = Salt la
edit-next-spelling-error = Greșeala următoare
edit-prev-spelling-error = Greșeala anterioară
spell-no-suggestions = Nicio sugestie
spell-add = Adaugă în dicționar
spell-ignore = Ignoră în acest document
spell-no-errors = Nicio greșeală de ortografie.
spell-dictionary-add-failed = Cuvântul nu a putut fi adăugat: { $error }. Cuvintele salvate au rămas neschimbate. Verificați fișierul dicționarului personal și încercați din nou.
spell-search-paused = Căutarea greșelilor de ortografie continuă. Apăsați din nou { $shortcut } pentru a continua.
spell-search-paused-no-shortcut = Căutarea greșelilor de ortografie continuă. Alegeți din nou { $command } pentru a continua.
spell-misspelled = Greșit scris: { $word }. Sugestii: { $suggestions }.
spell-misspelled-no-suggestions = Greșit scris: { $word }. Nicio sugestie.
spell-needs-dictionary = Verificarea ortografică are nevoie de un dicționar Hunspell. Instalează unul pentru limba ta (de exemplu hunspell-ro).
spell-needs-windows-language = Verificarea ortografică are nevoie de o limbă Windows cu ortografie. Adăugați una în Setări › Oră și limbă › Limbă și regiune.
spell-unavailable = Verificarea ortografică nu este încă disponibilă pe acest sistem.
settings-spelling-language = Limba ortografiei
settings-spelling-match = Automat (limbile dvs.)
view-minimap = Minihartă
view-invisible-characters = Caractere invizibile
status-invisibles-on = Caracterele invizibile sunt afișate.
status-invisibles-off = Caracterele invizibile sunt ascunse.
view-indent-guides = Ghidaje de indentare
status-indent-guides-on = Ghidajele de indentare sunt afișate.
status-indent-guides-off = Ghidajele de indentare sunt ascunse.
view-column-guide = Ghid de coloană
status-wrap-on = Rândurile lungi se încadrează acum în lățimea ferestrei.
status-wrap-off = Rândurile lungi nu se mai încadrează.
settings-word-wrap = Încadrează rândurile lungi
settings-minimap = Afișează miniharta
settings-invisibles = Afișează caracterele invizibile
settings-indent-guides = Afișează ghidajele de indentare
settings-indent-guides-detail = În fișiere de cod, configurare și date.
settings-color-swatches = Afișează mostrele de culoare
settings-column-guide = Afișează un ghid de coloană
settings-guide-column = Coloana ghidului
settings-suggest-words = Sugerează cuvinte în timp ce scrii cod
settings-suggest-words-detail = După trei litere, afișează cuvinte potrivite din filele deschise și cuvintele cheie ale limbajului. În Markdown și text simplu, folosește Completează cuvântul din meniul Editare.
settings-close-pairs = Închide automat parantezele și ghilimelele
settings-close-pairs-detail = În fișiere de cod, configurare și date. Închide și etichetele HTML și XML. Când este selectat text, paranteza sau ghilimelele tastate îl încadrează.
settings-mark-word = Marchează celelalte apariții ale cuvântului selectat
edit-go-to-line = Salt la linia…
edit-go-to-heading = Salt la titlu…
edit-go-to-matching-bracket = Salt la paranteza pereche
edit-select-inside-brackets = Selectează conținutul dintre paranteze
bracket-no-match = Nu s-a găsit paranteza pereche.
goto-line-hint = Linie sau linie:coloană
goto-line-note = { $count ->
    [one] Documentul are 1 linie.
    [few] Documentul are { $count } linii.
   *[other] Documentul are { $count } de linii.
    }
goto-line-invalid = Introdu un număr de linie, urmat opțional de :coloană.
goto-heading-hint = Tastează pentru a filtra titlurile
goto-heading-none = Acest document nu are titluri.
edit-goto-anything = Salt la orice…
goto-anything-hint = Nume de fișier, sau :linie, @simbol, #text
goto-anything-line = Salt la linia { $line }
goto-anything-open = deschis
goto-anything-scanning = Se listează fișierele din { $folder }…
goto-anything-scanned = Fișiere în { $folder }: { $count }
goto-anything-ignored = Elemente ignorate neafișate: { $count }
goto-anything-limit = Sunt listate doar primele { $max } fișiere din { $folder }.
folder-search-no-access = Nu există acces la { $folder }. Alegeți dosarul pentru a putea căuta în el.
folder-access-message = Alegeți { $folder } pentru a da Text³ acces la fișierele sale.
goto-anything-no-access = Nu există acces la { $folder }. Alegeți dosarul pentru a-i lista fișierele.
folder-choose = Alegeți dosarul…
goto-anything-symbols-none = Niciun simbol în acest document.
goto-anything-matches-none = Nicio potrivire în acest document.
format-xml = XML
format-yaml = YAML
tools-tree-error = { $format } nevalid la linia { $line }, coloana { $column }: { $reason }
edit-select-next-occurrence = Selectează următoarea apariție
tools-record-macro = Pornește sau oprește înregistrarea macro
tools-play-macro = Redă macro
macro-recording = Se înregistrează macro
macro-recorded = { $count ->
    [one] Macro înregistrat: 1 pas.
    [few] Macro înregistrat: { $count } pași.
   *[other] Macro înregistrat: { $count } de pași.
    }
tools-compare-saved = Compară cu versiunea salvată
tools-compare-clipboard = Compară cu clipboardul
compare-saved-label = { $name } (pe disc)
compare-clipboard-label = Clipboard
compare-saved-failed = Fișierul salvat nu a putut fi citit: { $reason }
compare-clipboard-empty = Clipboardul nu conține text de comparat.
error-save-disk-full = { $name } nu a fost salvat: discul este plin. Fișierul de pe disc nu s-a modificat, iar textul dvs. este încă aici. Eliberați spațiu sau folosiți Salvează ca pentru a-l salva în altă parte.
error-save-permission = { $name } nu a fost salvat: nu aveți permisiunea de a scrie în acea locație. Fișierul de pe disc nu s-a modificat. Folosiți Salvează ca pentru a-l salva în altă parte.
error-save-read-only-volume = { $name } nu a fost salvat: discul este doar în citire. Fișierul de pe disc nu s-a modificat. Folosiți Salvează ca pentru a-l salva în altă parte.
auto-save-refused = Nesalvat automat: { $reason }
auto-save-changed = modificat pe disc
auto-save-read-only = doar în citire
auto-save-disk-full = disc plin
auto-save-permission = fără permisiune de scriere
auto-save-missing = nu mai este pe disc
auto-save-encoding = un caracter nu există în { $encoding }
disk-reloaded = { $name } a fost modificat pe disc și reîncărcat. Anulează revine asupra modificării.
disk-changed = Modificat pe disc
disk-unreadable = Nu s-a putut citi de pe disc
disk-gone = Nu mai este pe disc
disk-keep = Păstrează versiunea mea
replace-preview-title = { $count ->
    [one] Se înlocuiește 1 potrivire?
    [few] Se înlocuiesc { $count } potriviri?
   *[other] Se înlocuiesc { $count } de potriviri?
    }
replace-preview-confirm = { $count ->
    [one] Înlocuiește 1
    [few] Înlocuiește { $count }
   *[other] Înlocuiește { $count }
    }
replace-preview-more = Sunt afișate doar primele 200 de rânduri modificate.
replace-preview-stale = Documentul s-a modificat; nu s-a înlocuit nimic. Rulați din nou Înlocuiește tot.
encoding-detected = Deschis ca { $encoding } (detectat din conținutul fișierului).
encoding-suggested = Sugerată pe baza conținutului fișierului: { $encoding }. Verificați previzualizarea înainte de deschidere.
app-about = Despre Text³
menu-help = Ajutor
app-help = Ajutor Text³
app-keyboard-shortcuts = Comenzi rapide de la tastatură
app-report-problem = Raportează o problemă
about-version = Versiunea { $version }
about-license = Liber și open source sub licența Mozilla Public License 2.0.
about-ai = Dezvoltat cu ajutorul AI (Claude de la Anthropic) sub îndrumarea întreținătorului.
about-notices = Componentele terțe și licențele lor sunt enumerate în THIRD_PARTY_NOTICES, inclus în fiecare versiune.
about-source = Cod sursă și probleme pe GitHub
about-privacy = Politica de confidențialitate
about-sponsor = Sponsorizează Text³ pe GitHub
about-support = Text³ este gratuit, funcționează offline și nu are reclame sau urmărire. Dezvoltarea lui este finanțată prin sponsorizări.
about-support-store = Text³ este gratuit și funcționează offline, fără reclame sau urmărire.
about-star = Dă o stea aplicației Text³ pe GitHub
support-title = Susține Text³
support-sponsor = Sponsorizează pe GitHub
support-star = Dă o stea pe GitHub
support-thanks = Mulțumim că folosești Text³.
support-done = Gata
support-dont-show = Nu mai afișa
settings-support-note = Afișează mesajul de susținere după actualizări
support-link-hint = Deschide github.com în browser
# The optional support purchase of the store builds. "Support" means backing
# the project, not technical help; do not write "donate". $price is the
# store's own price text, such as "4.99 €".
app-support = Susține Text³…
support-once = O achiziție de susținere este o plată unică. Este opțională și nu deblochează nimic.
support-buy = Susține cu { $price }
support-loading = Se obțin prețurile din magazin.
support-unreachable = Magazinul nu a putut fi contactat.
support-retry = Încearcă din nou
support-disabled = Achizițiile sunt dezactivate pe acest dispozitiv.
support-working = Se așteaptă magazinul.
support-pending = Se așteaptă aprobarea.
support-failed = Achiziția nu s-a finalizat.
support-bought = Vă mulțumim pentru susținere.
tools-xml-validate = Validează XML
tools-yaml-validate = Validează YAML
tools-markup-valid = { $format } este valid
file-open-recent = Deschide recente…
file-save-all = Salvează tot
file-revert = Revino la versiunea salvată
recent-hint = Tastează pentru a filtra fișierele recente
recent-none = Încă nu există fișiere recente.
revert-title = Renunți la modificările din { $name }?
revert-body = Fișierul este reîncărcat de pe disc. Anulează aduce înapoi modificările dvs.
revert-confirm = Renunță și reîncarcă
revert-done = { $name } a fost reîncărcat de pe disc.
status-saved-all = { $count ->
    [0] Nimic de salvat.
    [one] A fost salvat 1 fișier.
    [few] Au fost salvate { $count } fișiere.
   *[other] Au fost salvate { $count } de fișiere.
    }
edit-toggle-comment = Comută comentariul de linie
edit-complete-word = Completează cuvântul
menu-bookmarks = Semne de carte
edit-toggle-bookmark = Comută semnul de carte
edit-next-bookmark = Semnul de carte următor
edit-prev-bookmark = Semnul de carte anterior
edit-go-to-bookmark = Salt la semnul de carte…
edit-clear-bookmarks = Șterge semnele de carte
bookmark-added = Semn de carte adăugat pe linia { $line }.
bookmark-removed = Semn de carte eliminat de pe linia { $line }.
bookmark-wrapped-first = S-a revenit la primul semn de carte.
bookmark-wrapped-last = S-a revenit la ultimul semn de carte.
bookmark-none = Acest document nu are semne de carte.
bookmark-cleared = Semnele de carte au fost șterse.
bookmark-hint = Tastează pentru a filtra semnele de carte
bookmark-line = Linia { $line }
menu-markdown = Markdown
edit-md-bold = Aldin
edit-md-italic = Cursiv
edit-md-code = Cod în text
edit-md-link = Link
edit-md-heading = Titlu
edit-md-bullet = Listă cu marcatori
edit-md-numbered = Listă numerotată
edit-md-task = Listă de sarcini
edit-md-quote = Citat
md-heading-level = Titlu de nivel { $level }.
md-heading-removed = Titlu eliminat.
edit-indent = Indentează liniile
edit-outdent = Anulează indentarea liniilor
comment-unsupported = Acest tip de fișier nu are comentarii de linie.
completion-list = Sugestii
completion-count = { $count ->
    [one] O sugestie
    [few] { $count } sugestii
   *[other] { $count } de sugestii
    }
completion-none = Nicio sugestie
tab-close-others = Închide celelalte file
tab-close-all = Închide toate filele
file-copy-path = Copiază calea fișierului
file-reveal-macos = Afișează în Finder
file-reveal-windows = Afișează în Explorer
file-reveal-other = Afișează în managerul de fișiere
status-path-copied = Calea fișierului a fost copiată.
tabs-kept-unsaved = { $count ->
    [one] 1 filă cu modificări nesalvate a rămas deschisă.
    [few] { $count } file cu modificări nesalvate au rămas deschise.
   *[other] { $count } de file cu modificări nesalvate au rămas deschise.
    }
status-indent-tabs = Tabulatoare
status-indent-spaces = Spații: { $count }
find-searching = Se caută…
compare-ignore-whitespace = Ignoră spațiile albe
tools-compare-file = Compară cu un fișier…
compare-file-failed = Nu s-a putut compara cu { $name }: { $reason }
cli-help =
    Utilizare:
      text3 [FIȘIER…]                 deschide fișiere
      text3 FIȘIER:12:5               deschide un fișier la o linie și coloană
      text3 --wait FIȘIER             așteaptă până când fișierele sunt închise
      text3 -                         deschide ce scrie alt program
      text3 --diff STÂNGA DREAPTA     compară două fișiere unul lângă altul
      text3 --version                 afișează versiunea
      text3 --help                    afișează acest ajutor
    Folosiți -- înaintea numelor de fișiere care încep cu o cratimă.
input-too-large = Intrarea depășește { $size } MB și nu a fost deschisă.
input-unreadable = Intrarea nu a putut fi citită ca text UTF-8 sau UTF-16.
cli-unknown-option = Opțiune necunoscută { $option }.
cli-diff-needs-two = --diff necesită două fișiere: text3 --diff STÂNGA DREAPTA
window-move-tab-left = Mută fila la stânga
window-move-tab-right = Mută fila la dreapta
edit-skip-occurrence = Sari la următoarea apariție
edit-select-all-occurrences = Selectează toate aparițiile
too-many-cursors = Ar fi nevoie de peste 10.000 de cursoare. Nu s-a selectat nimic.
no-word-at-cursor = Nu există niciun cuvânt la cursor.
edit-insert-at-cursors = Inserează text sau numere…
insert-at-cursors-hint = Text, sau numere ca 1, 10+5, 001, 0x0A
insert-at-cursors-empty = Scrie text, sau un număr de început cu un +pas sau -pas opțional. Începe cu un apostrof pentru a insera un număr ca text.
insert-at-cursors-numbers = Inserează { $values } la { $count ->
        [one] 1 cursor
       *[other] { $count } cursoare
    }
insert-at-cursors-text = Inserează „{ $text }” la { $count ->
        [one] 1 cursor
       *[other] { $count } cursoare
    }
insert-at-cursors-below-zero = Secvența scade sub 0 la cursorul { $n }. Folosește un pas mai mic.
insert-at-cursors-too-large = Secvența devine prea mare la cursorul { $n }. Folosește un început sau un pas mai mic.
insert-at-cursors-nothing = Nu s-a inserat nimic.
tools-play-macro-times = Redă macro de mai multe ori…
macro-times-hint = Număr de repetări
macro-times-note = De la 1 la { $max }
macro-times-invalid = Introdu un număr de la 1 la { $max }.
view-outline = Schiță
view-distraction-free = Mod fără distrageri
focus-mode-on = Mod fără distrageri. Apasă Esc pentru a ieși.
focus-mode-off = Mod fără distrageri oprit
view-log-follow = Urmărește jurnalul
view-compare-ignore-whitespace = Ignoră spațiile la comparare
outline-empty = Nu există titluri în acest document.
outline-close = Închide schița
folder-replace-placeholder = Înlocuiește cu
folder-replace-name = Înlocuiește în dosar cu
folder-replace-run = Înlocuiește în fișiere…
replace-files-title = Înlocuiți { $count ->
    [one] 1 potrivire
    [few] { $count } potriviri
   *[other] { $count } de potriviri
    } în { $files ->
    [one] 1 fișier
    [few] { $files } fișiere
   *[other] { $files } de fișiere
    }?
replace-files-body = Fișierele deschise într-o filă sunt modificate acolo, iar modificarea poate fi anulată; salvați-le dvs. Celelalte fișiere sunt salvate acum, iar conținutul lor anterior este păstrat în istoricul local, dacă este activat. Un fișier care s-a modificat între timp pe disc este omis.
replace-files-confirm = { $files ->
    [one] Înlocuiește în { $files } fișier
    [few] Înlocuiește în { $files } fișiere
   *[other] Înlocuiește în { $files } de fișiere
}
replace-files-no-history = Istoricul local este oprit, deci fișierele salvate acum nu pot fi restaurate.
replace-files-done = { $count ->
    [one] A fost înlocuită 1 potrivire
    [few] Au fost înlocuite { $count } potriviri
   *[other] Au fost înlocuite { $count } de potriviri
    } în { $files ->
    [one] 1 fișier
    [few] { $files } fișiere
   *[other] { $files } de fișiere
    } (deschise în file: { $open }, nesalvate).
replace-files-failed = { $failed ->
    [one] 1 fișier nu a fost modificat:
    [few] { $failed } fișiere nu au fost modificate; primul:
   *[other] { $failed } de fișiere nu au fost modificate; primul:
    } { $first }
image-outside = Această imagine se află în afara dosarului documentului.
image-allow = Afișează imaginile din acest dosar
cli-help-integration =
    Integrare cu managerul de fișiere (doar pentru utilizatorul curent):
      text3 --register            adaugă Text³ la „Deschide cu” (Linux, Windows)
      text3 --unregister          îl elimină din nou
      text3 --default-apps[=plain,markdown,code,data,web]
                                  fă din Text³ aplicația implicită pentru aceste fișiere
cli-registered = Text³ a fost adăugat la „Deschide cu”. { $place }
cli-unregistered = Text³ a fost eliminat din „Deschide cu”.
cli-register-failed = Integrarea cu managerul de fișiere nu a putut fi modificată: { $reason }
cli-register-macos = Pe macOS nu trebuie înregistrat nimic: odată ce Text³.app se află în dosarul Aplicații, Finder îl oferă în „Deschide cu”.
cli-register-store-windows = Versiunea din Microsoft Store nu necesită înregistrare: Windows oferă Text³ în „Deschidere cu”, iar aplicațiile implicite se aleg în Setări › Aplicații › Aplicații implicite.
cli-default-apps-set = Text³ deschide acum aceste tipuri de fișiere: { $types }
cli-default-apps-unknown = Grup de tipuri de fișiere necunoscut: { $group }. Grupuri cunoscute: plain, markdown, code, data, web.
setup-title = Configurează Text³
default-apps-title = Deschide fișierele cu Text³
default-apps-body = Text³ poate fi aplicația care deschide aceste fișiere când faci dublu clic pe ele. Poți schimba asta mai târziu în Setări › General.
default-apps-body-windows = În Windows alegi singur aplicațiile implicite: Text³ deschide Setări › Aplicații implicite, unde alegi Text³ pentru fiecare tip de fișier.
default-apps-unavailable = Această copie Text³ nu poate schimba aplicațiile implicite: este o copie portabilă sau, pe macOS, nu a fost pornită din Text³.app.
# Do not translate xdg-mime and xdg-utils (program and package names).
default-apps-unavailable-xdg = Text³ nu poate schimba aplicațiile implicite: lipsește programul xdg-mime. Instalați pachetul xdg-utils, apoi redeschideți această fereastră.
default-apps-stopped = Sarcina din fundal s-a oprit.
default-apps-plain = Text și jurnale
default-apps-markdown = Markdown
default-apps-code = Cod sursă și scripturi
default-apps-data = Date și configurare
default-apps-web = Pagini web și stiluri
default-apps-is-default = deja Text³
default-apps-apply = Fă din Text³ aplicația implicită
default-apps-open-settings = Deschide Setările Windows
default-apps-not-now = Nu acum
default-apps-close = Închide
window-close = Închide
default-apps-done = Text³ deschide acum tipurile de fișiere alese.
default-apps-settings-opened = Setările Windows sunt deschise: alege Text³ pentru tipurile de fișiere pe care trebuie să le deschidă.
default-apps-failed = Aplicațiile implicite nu au putut fi schimbate: { $reason }
settings-default-apps = Aplicații implicite
settings-default-apps-button = Alege tipurile de fișiere…
settings-tab-general = General
settings-tab-editor = Editor
settings-tab-appearance = Aspect
settings-shortcut-search = Caută comenzi sau taste
settings-font = Font
settings-font-default = Monospațiat integrat
settings-font-filter = Filtrează fonturile
settings-font-none = Niciun font potrivit
settings-font-count = { $count ->
    [one] 1 font
   *[other] { $count } fonturi
    }
settings-font-loading = Se caută fonturile instalate…
settings-font-missing = Fontul { $font } nu a fost găsit; se folosește fontul integrat.
language-auto = Detectează automat
language-choose = Alegeți limbajul de sintaxă al acestei file
tools-xml-format = Formatează XML
tools-save-macro = Salvează macro…
tools-play-saved-macro = Redă macro salvat…
tools-delete-saved-macro = Șterge macro salvat…
macro-save-hint = Numele macro-ului
macro-save-note = Un macro salvat cu același nume este înlocuit.
macro-save-empty = Nimic de salvat: înregistrează mai întâi un macro.
macro-saved = Macro salvat: { $name }
macro-deleted = Macro șters: { $name }
macro-name-invalid = Introdu un nume de 1 până la { $max } caractere pe un singur rând.
macro-save-too-large = Acest macro este prea lung pentru a fi salvat.
macro-save-full = Se pot salva cel mult { $max } macro-uri. Șterge mai întâi unul.
macro-save-failed = Macro-urile nu au putut fi salvate: { $error }
macro-saved-hint = Tastează pentru a filtra macro-urile salvate
macro-saved-none = Încă nu există macro-uri salvate.
settings-shortcut-import-npp = Importă din Notepad++…
settings-shortcut-import-npp-hint = Alegeți un fișier shortcuts.xml din Notepad++. Pe Windows se află în %AppData%\Notepad++\shortcuts.xml.
settings-shortcut-import-npp-done = Importate din Notepad++: { $imported }. Omise: { $skipped }. Conflicte rămase: { $conflicts }.
settings-shortcut-import-npp-failed = Nu s-a putut importa { $name }: { $reason }
settings-shortcut-import-npp-too-large = Fișierul depășește 1 MiB.
settings-shortcut-import-npp-invalid = Fișierul nu este un shortcuts.xml valid din Notepad++.
view-split-right = Împarte la dreapta
view-split-down = Împarte în jos
view-close-pane = Închide panoul
view-focus-next-pane = Panoul următor
view-focus-prev-pane = Panoul anterior
view-focus-next-region = Zona următoare
view-focus-prev-region = Zona anterioară
status-pane-limit = S-a atins limita de panouri (cel mult { $max }).
a11y-csv-grid = Tabel CSV
a11y-log-lines = Liniile jurnalului
a11y-grid-cell = Rândul { $row }, coloana { $column }: { $name }
a11y-grid-cell-plain = Rândul { $row }, coloana { $column }
a11y-grid-column-header = Antetul coloanei { $column }
a11y-grid-row-header = Rândul { $row }
a11y-edit-field = Editare: { $item }
a11y-json-tree = Arbore JSON
a11y-xml-tree = Arbore XML
a11y-yaml-tree = Arbore YAML
a11y-tree-item = Nivelul { $level }
a11y-tree-item-expanded = Nivelul { $level }, extins
a11y-tree-item-collapsed = Nivelul { $level }, restrâns
a11y-tree-object = Obiect, intrări: { $count }
a11y-tree-list = Listă, elemente: { $count }
a11y-tree-element = Elementul { $name }
a11y-tree-attribute = Atributul { $name }
a11y-tree-text = Text
a11y-pane = Panoul { $pane } din { $count }: { $name }
a11y-pane-active = Panoul { $pane } din { $count }: { $name }, activ
a11y-pane-editor = Editor de text, panoul { $pane } din { $count }: { $name }
a11y-mermaid-flowchart = Diagramă de flux. Noduri: { $nodes }, legături: { $links }.
a11y-mermaid-sequence = Diagramă de secvență. Participanți: { $participants }, mesaje: { $messages }.
a11y-mermaid-state = Diagramă de stări. Stări: { $states }, tranziții: { $transitions }.
a11y-mermaid-class = Diagramă de clase. Clase: { $classes }, relații: { $relations }.
a11y-mermaid-er = Diagramă entitate-relație. Entități: { $entities }, relații: { $relations }.
a11y-mermaid-gantt = Diagramă Gantt, { $title }. Secțiuni: { $sections }, sarcini: { $tasks }, de la { $start } la { $end }.
a11y-mermaid-gantt-untitled = Diagramă Gantt. Secțiuni: { $sections }, sarcini: { $tasks }, de la { $start } la { $end }.
preview-mermaid-gantt-excludes = Zilele excluse sunt ignorate; duratele numără zile calendaristice.
a11y-mermaid-pie = Diagramă circulară, { $title }. { $list }.
a11y-mermaid-pie-untitled = Diagramă circulară. { $list }.
a11y-mermaid-journey = Parcursul utilizatorului, { $title }. Secțiuni: { $sections }, sarcini: { $tasks }.
a11y-mermaid-journey-untitled = Parcursul utilizatorului. Secțiuni: { $sections }, sarcini: { $tasks }.
preview-mermaid-journey-score = { $score }/5
a11y-mermaid-timeline = Cronologie, { $title }. Perioade: { $periods }, evenimente: { $events }.
a11y-mermaid-timeline-untitled = Cronologie. Perioade: { $periods }, evenimente: { $events }.
a11y-mermaid-mindmap = Hartă mentală, { $root }. Idei: { $ideas }.
a11y-mermaid-quadrant = Diagramă pe cadrane, { $title }. Puncte: { $list }.
a11y-mermaid-quadrant-untitled = Diagramă pe cadrane. Puncte: { $list }.
preview-mermaid-pie-ignored = Felii cu valori zero sau negative nu sunt afișate.
a11y-task-empty = Sarcină goală
a11y-shortcut-change = Schimbă scurtătura pentru { $command }
a11y-shortcut-change-current = Schimbă scurtătura pentru { $command }, acum { $keys }
a11y-shortcut-reset = Resetează scurtătura pentru { $command }
status-line-ending-choose = Schimbă sfârșiturile de linie ale fișierului
status-encoding-choose = Redeschide sau salvează cu altă codificare
status-indent-choose = Schimbă indentarea acestui fișier
status-position-choose = Salt la linie
a11y-settings-sections = Secțiuni de setări
a11y-tab-strip = Fișiere deschise
a11y-tab-unsaved = { $name }, modificări nesalvate
a11y-tab-log = { $name }, vizualizator de jurnal, doar citire
a11y-tab-compare = { $left } comparat cu { $right }
migration-copied = Setările și datele dintr-o versiune anterioară au fost copiate în Text³. Folderele vechi au rămas neschimbate.

# Character and word count (status bar)
# How one thousand is written with digit grouping: the characters between
# 1 and 000 separate groups of three digits.
number-thousand = 1{ "." }000
count-status = Caractere: { $chars } · Cuvinte: { $words }
count-status-selection = Caractere: { $chars } din { $total-chars } · Cuvinte: { $words } din { $total-words }
count-choose = Numărul de caractere, cuvinte, rânduri și octeți
count-a11y-pending = Caractere și cuvinte: încă nenumărate. Deschideți pentru a le număra.
count-heading-selection = Selecție
count-heading-document = Document
count-characters = Caractere
count-characters-no-spaces = Caractere (fără spații)
count-words = Cuvinte
count-lines = Rânduri
count-bytes = Octeți ({ $encoding })
count-unencodable = Unele caractere nu pot fi salvate ca { $encoding }.
count-counting = Se numără…
settings-show-counts = Afișează numărul de caractere și cuvinte în bara de stare
view-folder-sidebar = Bară laterală de dosar
file-open-folder = Deschide dosarul…
view-reveal-in-sidebar = Arată fișierul activ în bara laterală
sidebar-refresh = Reîmprospătează
sidebar-close = Închide bara laterală de dosar
sidebar-name = Bară laterală de dosar: { $folder }
sidebar-name-empty = Bară laterală de dosar
sidebar-empty-title = Niciun dosar deschis
sidebar-empty-body = Deschide un dosar pentru a-i vedea fișierele aici.
sidebar-loading = Se încarcă…
sidebar-more = { $count ->
    [one] … și încă 1
   *[other] … și încă { $count }
    }
sidebar-failed = Dosarul nu a putut fi citit: { $reason }
sidebar-open = Deschide
sidebar-open-other-pane = Deschide în celălalt panou
sidebar-new-file = Fișier nou
sidebar-new-folder = Folder nou
sidebar-rename = Redenumește
sidebar-trash = Mută în Coșul de gunoi
sidebar-name-field = Nume
sidebar-trashed = { $name } a fost mutat în { $bin }
sidebar-bin-macos = Coșul de gunoi
sidebar-bin-windows = Coșul de reciclare
sidebar-bin-other = Coșul de gunoi
sidebar-trash-title = Muți { $name } în { $bin }?
sidebar-trash-body = Elemente în interior: { $count }. Îl poți restaura din { $bin }.
sidebar-err-exists = { $name } există deja aici.
sidebar-err-invalid = Un nume nu poate fi gol și nu poate conține \ : * ? { "\"" } < > |.
sidebar-err-outside = Aceasta este în afara folderului deschis.
sidebar-err-rename = { $name } nu a putut fi redenumit: { $reason }. Nu s-a modificat nimic.
sidebar-err-create = { $name } nu a putut fi creat: { $reason }. Nu s-a modificat nimic.
sidebar-err-trash = { $name } nu a putut fi mutat în { $bin }: { $reason }. Nu a fost șters.
sidebar-renamed = Redenumit: { $name }
sidebar-created = Creat: { $name }
file-rename = Redenumește fișierul
goto-anything-no-folder = Salvează fișierul sau deschide un dosar pentru a-i lista fișierele.

language-open-folder = Deschide dosarul de definiții de limbaje
language-folder-failed = Dosarul de definiții de limbaje nu a putut fi deschis: { $reason }
language-loaded = Limbajul „{ $name }” a fost încărcat.
language-error-line = { $file }, linia { $line }: { $reason }
language-error-format = se aștepta cheie = valoare
language-error-key = cheie necunoscută „{ $key }”
language-error-value = „{ $key }” are o valoare nepermisă
language-error-limit = „{ $key }” are mai mult de { $max } intrări
language-error-name = { $file }: numele lipsește sau este deja folosit de alt limbaj
language-error-size = { $file } depășește { $max } KB
language-error-read = { $file } nu a putut fi citit: { $reason }
language-error-encoding = { $file } nu este text UTF-8
language-error-too-many = { $file } nu a fost citit: se citesc doar primele { $max } fișiere de limbaj
language-error-skipped = { $error }. Acest fișier nu a fost încărcat; celelalte limbaje funcționează în continuare. Corectează-l și salvează din nou.

language-pick-hint = Tastează pentru a filtra limbajele de sintaxă
theme-error-line = { $file }, linia { $line }: { $reason }
theme-error-format = se aștepta cheie = valoare
theme-error-key = cheie necunoscută „{ $key }”
theme-error-color = „{ $key }” nu este o culoare #RRGGBB
theme-error-style = „{ $key }” poate avea după culoare doar bold, italic sau underline
theme-error-name = { $file }: numele lipsește
theme-error-size = { $file } depășește { $max } KB
theme-error-encoding = { $file } nu este text UTF-8
theme-error-read = { $file } nu a putut fi citit: { $reason }
theme-error-too-many = { $file } nu a fost citit: se citesc doar primele { $max } fișiere de temă
theme-error-kept = { $error }. Tema își păstrează aspectul curent; corectează fișierul și salvează din nou.
theme-file-missing = Fișierul temei lipsește sau este gol. Tema își păstrează aspectul curent; restaurează fișierul și salvează-l.
theme-contrast-low = Contrast scăzut: „{ $key }” pe „{ $background }” are { $ratio }:1. Se recomandă cel puțin { $needed }:1.

file-print = Tipărește…
file-export-pdf = Exportă ca PDF…
print-line-numbers = Numere de linie
print-syntax-colors = Culori de sintaxă
print-header-footer = Antet și subsol
print-range = Text de imprimat
print-range-all = Tot textul
print-range-selection = Selecția
print-markdown-label = Markdown:
print-markdown = Markdown
print-markdown-source = Sursă
print-markdown-preview = Previzualizare
print-page-of = Pagina { $page } din { $pages }
print-preparing = Se pregătește { $name } pentru tipărire
print-failed = { $name } nu a fost tipărit. Textul tău nu s-a schimbat.
print-quit-waiting = Text³ se închide după ce { $name } a fost trimis la imprimantă. Ieșiți din nou pentru a închide acum.
print-quit-waiting-export = Text³ se închide după ce { $pdf } a fost salvat. Ieșiți din nou pentru a închide acum fără el.
pdf-export-title = Exportă ca PDF
pdf-export-button = Exportă
pdf-export-selection = Doar selecția
pdf-exporting = Se exportă { $pdf }. Apăsați Esc pentru a opri.
pdf-exported = { $pdf } a fost exportat
pdf-export-failed = { $pdf } nu a fost salvat: { $reason }. Textul este neschimbat. Alegeți alt loc și încercați din nou.
pdf-export-tab-closed = { $pdf } nu a fost exportat: fila sa a fost închisă.
pdf-reason-denied = nu puteți salva în acel dosar
pdf-reason-full = discul este plin
pdf-reason-no-printer = imprimanta „Microsoft Print to PDF” este dezactivată în Caracteristici Windows sau nu este instalată
pdf-reason-printer = imprimanta „Microsoft Print to PDF” a raportat o problemă cu lucrarea
pdf-reason-other = sistemul nu a putut scrie PDF-ul
pdf-reason-open = acel fișier este deschis în Text³
pdf-export-in-use = { $pdf } este folosit de altă aplicație, așa că nu a fost înlocuit. Noul PDF este { $kept }.
pdf-export-appeared = Un fișier numit { $pdf } a apărut în timpul exportului, așa că nu a fost înlocuit. Noul PDF este { $kept }.
goto-anything-moved = Această scurtătură tipărește acum. Salt la orice este { $shortcut }.
macos-local-network-usage = Permite ferestrei de tipărire să găsească imprimantele din rețeaua locală. Text³ nu folosește acest lucru pentru nimic altceva.

# Toolbar (#548)
view-toolbar = Bară de instrumente
menu-show = Afișare
settings-tab-toolbar = Bară de instrumente
settings-toolbar-show = Afișează bara de instrumente
settings-toolbar-items = Elementele barei de instrumente
settings-toolbar-move-up = Mută în sus
settings-toolbar-move-down = Mută în jos
settings-toolbar-remove = Elimină
settings-toolbar-add-command = Adaugă comandă…
settings-toolbar-add-separator = Adaugă separator
settings-toolbar-reset = Resetează la implicit
settings-toolbar-hint = Comenzile se adaugă după elementul selectat. Trage elementele pentru a le reordona.
settings-toolbar-separator = Separator
settings-toolbar-empty = Bara de instrumente nu are elemente. Adaugă o comandă sau resetează la implicit.
settings-toolbar-moved = { $command }, poziția { $position } din { $count }
toolbar-customize = Personalizează bara de instrumente…
toolbar-hide = Ascunde bara de instrumente
toolbar-remove-item = Elimină din bara de instrumente
toolbar-more = Mai multe comenzi din bara de instrumente
a11y-toolbar = Bară de instrumente
palette-add-to-toolbar = Alege o comandă de adăugat în bara de instrumente
palette-on-toolbar = În bara de instrumente

# Toolbar appearance (#780)
toolbar-display = Afișare
toolbar-icons-only = Doar pictograme
toolbar-icons-text = Pictograme și text
toolbar-text-only = Doar text
toolbar-icon-size = Dimensiunea pictogramelor
toolbar-icon-small = Mică
toolbar-icon-large = Mare
toolbar-change-icon = Schimbă pictograma…
toolbar-reset-icon = Restabilește pictograma

# Change marks against the committed version (#466)
tools-compare-committed = Compară cu versiunea din commit
compare-committed-label = Versiunea din commit
edit-next-change = Modificarea următoare
edit-prev-change = Modificarea anterioară
edit-stage-change = Pregătește modificarea
edit-discard-change = Renunță la modificare
change-staged = Modificarea { $index } din { $total } a fost pregătită.
change-staged-unsaved = Modificarea { $index } din { $total } a fost pregătită din textul din editor (încă nesalvat).
change-discarded = Modificarea { $index } din { $total } a fost anulată.
change-already-staged = Modificarea { $index } este deja pregătită.
change-none-here = Nu există nicio modificare la cursor.
change-err-no-git = Git nu a fost găsit. Nu s-a modificat nimic.
change-err-locked = Git este ocupat cu altă operație (index.lock). Încercați din nou peste puțin timp.
change-err-conflict = Acest fișier are conflicte de îmbinare. Rezolvați-le mai întâi.
change-err-failed = Modificarea nu a putut fi pregătită: { $reason }. Textul dvs. este neschimbat.
change-err-encoding = Doar fișierele UTF-8 pot fi pregătite. Nu s-a modificat nimic.
settings-change-marks = Marchează rândurile modificate în margine
change-added = Modificarea { $index } din { $total }, { $count ->
    [1] rândul { $first }
   *[other] rândurile { $first }–{ $last }
    }, adăugat
change-changed = Modificarea { $index } din { $total }, { $count ->
    [1] rândul { $first }
   *[other] rândurile { $first }–{ $last }
    }, modificat
change-deleted = Modificarea { $index } din { $total }, șters înainte de rândul { $line }
change-deleted-end = Modificarea { $index } din { $total }, șters la sfârșit
change-none = Nicio modificare de la ultimul commit.
change-not-committed = Acest fișier nu are o versiune în commit.
change-too-large = Fișier prea mare pentru marcajele de modificări.
compare-committed-unavailable = Citirea versiunii comise nu a putut fi pornită.
change-tip-added = Rând adăugat
change-tip-changed = Rând modificat
change-tip-deleted = Rânduri șterse deasupra
settings-keymode = Mod taste
settings-keymode-standard = Standard
settings-keymode-vim = Vim
view-vim-mode = Taste Vim
vim-mode-normal = NORMAL
vim-mode-insert = INSERARE
vim-mode-visual = VIZUAL
vim-mode-visual-line = VIZUAL LINIE
vim-announce-normal = Mod normal
vim-announce-insert = Mod inserare
vim-announce-visual = Mod vizual
vim-announce-visual-line = Mod vizual pe linii
vim-too-large = Acel număr ar produce prea mult text. Nu s-a schimbat nimic.
vim-label-search = Căutare
vim-label-search-back = Căutare înapoi
vim-label-command = Linie de comandă
vim-not-found = Modelul nu a fost găsit: { $pattern }
vim-no-search = Nicio căutare anterioară
vim-not-a-command = Nu este o comandă Text³: { $text }
vim-press-esc = Nu s-a schimbat nimic. Apăsați Esc pentru a continua.
vim-macro-not-kept = Macrocomanda { $name } nu a fost înregistrată: mausul, meniurile și căutările nu pot fi redate.
vim-macro-none-yet = Nu există nicio macrocomandă de repetat.
vim-macro-missing = Nu există macrocomanda { $name }.
vim-macro-ended = Macrocomanda a fost oprită: a durat prea mult sau a produs prea mult text. Anulează revine asupra întregului.

# Extension packages, data only (#942). A package is a folder in the
# extensions folder; “package” and “extension” mean that, not a software
# update or a spelling dictionary.
extensions-open-folder = Deschide dosarul de extensii
extensions-folder-failed = Dosarul de extensii nu a putut fi deschis: { $reason }
menu-extensions = Extensii
extensions-install-folder = Instalează extensia dintr-un dosar…
extensions-install-file = Instalează extensia dintr-un fișier…
extensions-file-filter = Arhivă de extensie
extensions-manage = Gestionează extensiile…
extensions-use = Folosește extensiile
extensions-none = Nu este instalată nicio extensie.
extension-not-loaded = Neîncărcat: { $reason }
extension-remove = Elimină…
extension-remove-name = Elimină „{ $name }”…
extension-install-title = Instalați „{ $name }”?
extension-replace-title = Înlocuiți „{ $name }”?
extension-install-version = Versiunea { $version }
extension-install-author = Autor: { $author }
extension-install-description = Descriere: { $description }
extension-install-contents = Limbaje: { $languages }, teme: { $themes }, rețete: { $recipes }
extension-install-data-only = Conține numai date. Nu se execută niciun cod.
extension-install-commands = Comenzi: { $names }
extension-command-name = „{ $name }”
extension-code-unavailable = Această versiune de Text³ nu rulează codul extensiilor, așa că comenzile extensiei nu sunt disponibile.
extension-install-hash = SHA-256
extension-replace-installed = Instalată: versiunea { $version }
extension-replace-new = Nouă: versiunea { $version }
extension-replace-note = Fișierele instalate sunt eliminate.
extension-replace-unreadable = Versiunea instalată nu poate fi citită.
extension-install-confirm = Instalează
extension-replace-confirm = Înlocuiește
extension-installed = Extensie instalată: { $name }
extension-preparing = Se verifică extensia…
extension-same = Această extensie este deja instalată.
extension-install-failed = Nu s-a instalat: { $reason }. Nu s-a modificat nimic.
extension-error-archive = arhiva este deteriorată sau nu poate fi citită
extension-error-entry = „{ $file }” are o cale nepermisă
extension-error-duplicate = „{ $file }” apare de două ori
extension-error-archive-size = arhiva conține prea multe date după dezarhivare
extension-error-write = fișierele nu au putut fi scrise
extension-error-changed = extensia instalată s-a schimbat după afișarea dialogului
extension-error-read = fișierele nu au putut fi citite
extension-what-mb = MB
extension-error-package = { $package }: { $reason }
extension-error-manifest = package.toml lipsește sau este invalid
extension-error-id = numele dosarului poate folosi doar a-z, 0-9 și „-”, cel mult 32 de caractere
extension-error-file-id = numele fișierului poate folosi doar a-z, 0-9 și „-”, cel mult 32 de caractere
extension-error-limit = mai mult de { $max } { $what }
extension-what-packages = pachete
extension-what-files = fișiere
extension-error-link = „{ $file }” este o legătură; legăturile nu sunt urmate
extension-error-recipe = { $file } nu este text UTF-8 de cel mult { $max } KB
extension-error-module = { $file } lipsește sau depășește { $max } MB
extension-error-wasm = { $file } nu este un modul WebAssembly
extension-error-api = package.toml cere un „api” pe care această versiune de Text³ nu îl are
extension-error-commands = comenzile necesită „api = 1”, cheile de la „command.1” la „command.16”, fiecare cu un nume de 1 până la 40 de caractere, fără ghilimele, și fișierul { $file }
extension-error-clash = „{ $name }” este deja folosit; acesta nu a fost încărcat
extension-error-claimed = „{ $name }” folosește tipuri de fișiere pe care un limbaj încorporat le tratează deja; acesta nu a fost încărcat
extension-error-more = și încă { $count } probleme
tools-run-extension-command = Rulează comandă de extensie…
extension-command-entry = Extensia „{ $package }”: { $command }
extension-command-hint = Alegeți o comandă de extensie
extension-command-none = Nu există comenzi de extensie. Instalați o extensie care are.
extension-command-done = { $name } – terminat.
extension-command-failed = { $name } nu a rulat: { $reason }. Textul dvs. nu a fost modificat.
extension-command-message = { $name } nu a modificat nimic. Mesajul extensiei: { $message }
extension-command-stale = Fila sau textul s-a schimbat în timp ce rula { $name }. Textul dvs. nu a fost modificat.
extension-command-dialog = O casetă de dialog era deschisă când s-a încheiat { $name }. Textul dvs. nu a fost modificat.
extension-reason-limit = are nevoie de mai mult timp sau memorie decât poate folosi o extensie
extension-reason-input = textul depășește { $max } MB
extension-reason-result = rezultatul este prea mare
extension-reason-code = codul nu a putut fi rulat
extension-reason-changed = fișierele s-au schimbat; alegeți din nou
extension-reason-encoding = acest fișier nu este UTF-8
extension-reason-cancelled = a fost anulată
extension-reason-gone = extensia a fost dezactivată sau eliminată
extension-turned-off = Extensia „{ $name }” a fost dezactivată după ce a atins o limită de trei ori. O puteți activa în Setări › Extensii.
extension-install-code = Conține cod: { $count ->
        [one] 1 comandă de text
        [few] { $count } comenzi de text
       *[other] { $count } de comenzi de text
    }. Codul primește doar textul pe care îl rulați și câteva informații despre el (limbaj, sfârșit de linie, lățimea tabulatorului). Nu are acces la fișierele dvs. și nici la rețea.
extension-what-recipe-mb = MB de fișiere de rețete

settings-icons = Pictograme
settings-icons-default = Text³ (implicit)
icon-pack-error-size = Pachetul de pictograme „{ $name }” depășește { $max } KB; se folosesc pictogramele încorporate
icon-pack-error-encoding = Pachetul de pictograme „{ $name }” nu este text UTF-8; se folosesc pictogramele încorporate
icon-pack-error-read = Pachetul de pictograme „{ $name }” nu a putut fi citit: { $reason }
icon-pack-skipped = Pachetul de pictograme „{ $name }”: { $count } nefolosite, se desenează pictogramele încorporate. Prima problemă la linia { $line }: { $reason }
icon-pack-why-syntax = neînțeles
icon-pack-why-range = un număr este în afara intervalului -2 – 18 (raza cercului 0,1 – 10)
icon-pack-why-size = prea multe segmente sau puncte
icon-pack-why-duplicate = pictograma este definită de două ori
icon-pack-why-many = se citesc doar primele 200 de pictograme

# Recipes (#956)
menu-recipes = Rețete
tools-run-recipe = Rulează rețeta…
tools-open-recipes-folder = Deschide dosarul de rețete
recipe-palette-entry = Rețetă: { $name }
recipe-pick-hint = Alege o rețetă de rulat
recipe-pick-none = Nicio rețetă încă. Pune fișiere .t3recipe.json în dosarul de rețete (Instrumente › Rețete › Deschide dosarul de rețete).
recipe-error-step-failed = Pasul { $n } ({ $action }) nu a putut rula: { $reason }. Textul tău nu a fost modificat.
recipe-error-unknown-step = Această rețetă folosește o acțiune pe care Text³ nu o are ({ $id }). Nu a fost rulată.
recipe-error-invalid = Acest fișier de rețetă nu este valid. Textul tău nu a fost modificat.
recipe-cancelled = Rețetă anulată. Textul tău nu a fost modificat.
recipe-done = Rețeta s-a terminat. Pași: { $count }. Anularea o reface.
recipe-stale = Textul s-a schimbat în timpul rulării rețetei. Textul tău nu a fost modificat.
recipe-reason-too-large = rezultatul depășește 64 MB
recipe-running = Se rulează { $name }…
recipe-preview-title = Previzualizare: { $name }
recipe-preview-confirm = Aplică rețeta
recipe-folder-failed = Dosarul de rețete nu a putut fi deschis: { $reason }
recipe-loading = Se caută rețete…
recipe-error-crashed = Rețeta s-a oprit neașteptat. Textul tău nu a fost modificat.
recipe-example-tidy-lines = Curăță liniile
recipe-example-unique-sorted = Linii unice sortate
recipe-example-base64-json = Decodifică Base64 în JSON lizibil
recipe-example-json-url = Minimizează JSON pentru un URL
recipe-example-spaces-lf = Spații și LF
recipe-example-label = { $name } (exemplu)
tools-copy-example-recipe = Copiază o rețetă exemplu…
recipe-copy-hint = Alege un exemplu de copiat
recipe-copied = Copiată în rețetele tale: { $name }
recipe-copy-failed = Exemplul nu a putut fi copiat: { $reason }
tools-save-recipe = Salvează ultimele acțiuni ca rețetă…
recipe-save-hint = Numele rețetei
recipe-save-note = Pași: { $steps }. O rețetă a ta cu același nume este înlocuită.
recipe-save-empty = Nimic de salvat. Folosește mai întâi o acțiune din Instrumente, de exemplu sortarea liniilor.
recipe-save-too-long = Se pot salva cel mult { $max } acțiuni. Nu s-a salvat nimic.
recipe-save-full = Se pot salva cel mult { $max } rețete. Șterge mai întâi una.
recipe-saved = Rețetă salvată: { $name }
recipe-save-failed = Rețeta nu a putut fi salvată: { $reason }
tools-new-recipe = Rețetă nouă…
tools-edit-recipe = Editează rețeta…
recipe-editor-title = Editor de rețete
recipe-edit-hint = Alege o rețetă de editat
recipe-steps = Pași
recipe-add-step = Adaugă pas…
recipe-no-steps = Încă nu există pași. Adaugă un pas.
recipe-step-remove-empty = Elimină liniile goale
recipe-step-reverse = Inversează ordinea liniilor
recipe-name-taken = Există deja o rețetă cu acest nume.
settings-editor-example-recipes = Afișează rețetele exemplu
save-cut-title = Salvarea fișierului { $name } nu s-a încheiat
save-cut-incomplete = Fișierul poate fi incomplet.
save-cut-missing = Fișierul nu mai este pe disc.
save-cut-unchecked = Text³ nu poate citi fișierul acum, așa că poate fi incomplet.
save-cut-kept = Text³ a păstrat o copie a textului de dinaintea acelei salvări, din { $date }.
save-cut-newer = Textul dvs. mai nou, nesalvat, a fost și el restaurat, în fila acestui fișier.
save-cut-stays = Copia rămâne până când o ștergeți.
save-cut-bad-copy = Text³ nu poate citi copia textului anterior.
save-cut-open = Deschide textul vechi
save-cut-later = Mai târziu
save-cut-delete = Șterge textul vechi
save-cut-tab = { $name } (text vechi)
save-cut-conflict-body = Ultima salvare a acestui fișier nu s-a încheiat. Suprascrierea înlocuiește ce conține acum.
save-cut-delete-failed = Textul vechi nu a putut fi șters: { $reason }
error-file-dialog-unavailable = Nu s-a găsit dialogul pentru fișiere. Instalați xdg-desktop-portal-gtk sau zenity; modificările rămân deschise.
