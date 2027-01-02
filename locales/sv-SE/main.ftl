# Machine translation by Claude (AI); review by a native speaker required before release.
app-name = Text³
menu-file = Arkiv
file-open = Öppna…
file-save = Spara
status-tabs = { $count ->
    [one] En flik
   *[other] { $count } flikar
    }
error-open = Det gick inte att öppna { $name }.
menu-edit = Redigera
file-new = Ny flik
file-save-as = Spara som…
edit-undo = Ångra
edit-redo = Gör om
edit-select-all = Markera allt
untitled = Namnlös
window-title = { $dirty ->
    [yes] ● { $name } — Text³
   *[no] { $name } — Text³
    }
status-position = Rad { $line }, kol { $column }
status-selections = { $count ->
    [one] 1 markering
   *[other] { $count } markeringar
    }
status-saved = { $name } har sparats
encoding-utf8 = UTF-8
encoding-utf8-bom = UTF-8 med BOM
encoding-utf16le = UTF-16 LE
encoding-utf16be = UTF-16 BE
line-ending-lf = LF
line-ending-crlf = CRLF
line-ending-cr = CR
line-ending-mixed = Blandade radslut
editor-accessible-name = Textredigerare
button-save = Spara
button-dont-save = Spara inte
button-cancel = Avbryt
button-apply = Verkställ
button-ok = OK
button-overwrite = Skriv över
button-save-as = Spara som…
dialog-unsaved-title = Vill du spara ändringarna i { $name }?
dialog-unsaved-body = Dina ändringar går förlorade om du inte sparar dem.
dialog-conflict-title = { $name } har ändrats på disken
dialog-conflict-body = Ett annat program ändrade filen efter att du öppnade den. Om du skriver över ersätts de ändringarna.
dialog-readonly-title = { $name } är skrivskyddad
dialog-readonly-body = Spara en kopia med ett annat namn i stället.
error-open-encoding = { $name } är inte UTF-8- eller UTF-16-text. Filen öppnades inte, så innehållet är oförändrat. Välj teckenkodning med Arkiv > Öppna igen med teckenkodning.
error-save = Det gick inte att spara { $name }: { $reason }
menu-window = Fönster
edit-cut = Klipp ut
edit-copy = Kopiera
edit-paste = Klistra in
app-quit = Avsluta Text³
app-hide = Göm Text³
app-hide-others = Göm övriga
app-show-all = Visa alla
window-minimize = Minimera
window-zoom = Zooma
status-recovered = Osparade ändringar från förra sessionen har återställts
status-recovery-failed = Det gick inte att spara en återställningskopia: { $reason }
status-hot-exit-failed = Det gick inte att behålla osparade ändringar till nästa start ({ $reason }); du får frågor i stället.
status-hot-exit-too-large = { $name } är för stor för att behållas till nästa start; du får en fråga i stället.
end-session-saving = Behåller osparade ändringar till nästa start
quit-waiting-unsaved = Text³ avslutas när dina osparade ändringar har behållits till nästa start.
quit-waiting-history = Text³ avslutas när { $name } finns i den lokala historiken. Avsluta igen för att avsluta nu.
quit-waiting-history-clear = Text³ avslutas när den lokala historiken har rensats. Avsluta igen för att avsluta nu.
status-restored-changed = { $name } ändrades på disken efter att dina osparade ändringar behölls. Din text finns i fliken; filen har inte rörts.
status-restored-missing = { $name } finns inte längre på disken. Den osparade texten finns kvar i fliken; när du sparar skapas filen igen.
edit-duplicate-line = Duplicera rad
edit-delete-line = Radera rad
edit-join-lines = Slå ihop rader
edit-move-line-up = Flytta rad uppåt
edit-move-line-down = Flytta rad nedåt
file-close-tab = Stäng flik
file-reopen-tab = Öppna stängd flik igen
window-next-tab = Nästa flik
window-prev-tab = Föregående flik
tab-close = Stäng flik
tab-missing-on-disk = Hittades inte på disken
tab-read-only = Skrivskyddad
# Tooltip and accessible name of the arrow buttons at the left of the tab row.
# They scroll the row; they do not switch to another tab.
tabs-scroll-left = Rulla flikar åt vänster
tabs-scroll-right = Rulla flikar åt höger
edit-find = Sök…
edit-find-next = Sök nästa
edit-find-prev = Sök föregående
edit-replace = Ersätt…
find-placeholder = Sök
replace-placeholder = Ersätt med
find-match-case = Matcha skiftläge
find-whole-word = Hela ord
find-regex = Reguljärt uttryck
find-no-results = Inga resultat
find-count = { $total ->
    [one] 1 träff
   *[other] { $total } träffar
    }
find-count-current = { $current } av { $total }
find-prev = Föregående träff
find-next = Nästa träff
find-close = Stäng sökning
folder-close = Stäng mappsökning
replace-one = Ersätt
replace-all = Ersätt alla
status-replaced = { $count ->
    [one] 1 träff ersattes
   *[other] { $count } träffar ersattes
    }
language-plain = Oformaterad text
menu-view = Visa
app-settings = Inställningar…
menu-zoom = Zoom
view-zoom-in = Zooma in
view-zoom-out = Zooma ut
view-zoom-reset = Verklig storlek
settings-title = Inställningar
settings-font-size = Teckenstorlek
settings-font-size-value = { $size } pt
settings-tab-width = Tabbbredd
settings-insert-spaces = Infoga blanksteg när Tab trycks
settings-theme = Tema
settings-theme-system = Följ systemet
settings-theme-system-detail = Följer systemets inställningar för ljust, mörkt och hög kontrast.
settings-theme-open-folder = Öppna temamappen
settings-theme-import = Importera tema…
settings-theme-import-hint = Välj en TextMate .tmTheme eller ett VS Code-färgtema (.json). Det konverteras en gång till en .theme-fil i temamappen.
settings-theme-import-done = Importerat som { $file }. Färger: { $colours }. Oanvända inställningar: { $dropped }.
settings-theme-import-failed = Kunde inte importera { $name }: { $reason }
settings-theme-import-too-large = Filen är större än 1 MiB.
settings-theme-import-invalid = Filen är varken en TextMate .tmTheme eller ett VS Code-färgtema.
settings-theme-import-no-colours = Temat har inga färger som Text³ kan använda.
settings-theme-import-no-folder = Det finns ingen inställningsmapp.
# Settings › Appearance check box. The arrows scroll the row of open-file tabs sideways.
settings-tab-scroll-arrows = Visa pilar för att rulla flikarna
settings-tab-scroll-arrows-detail = Pilarna visas till vänster om flikarna när alla flikar inte får plats.
settings-theme-folder-failed = Temamappen kunde inte öppnas: { $reason }
settings-theme-light = Ljust
settings-theme-dark = Mörkt
settings-restore-session = Öppna filer från förra sessionen igen
settings-hot-exit = Kom ihåg osparade ändringar vid avslut
settings-hot-exit-detail = Avsluta utan att få frågor om varje osparad flik. Osparade flikar och flikar utan namn kommer tillbaka med sin text vid nästa start, även när öppning av filer från förra sessionen är avstängd. Att stänga en enskild flik frågar fortfarande.
settings-auto-save = Spara filer automatiskt
settings-auto-save-detail = Sparar en fil som redan har ett namn när du lämnar dess flik eller fönstret och efter en kort paus i skrivandet. En fil som har ändrats på disken ersätts aldrig.
settings-language = Språk
settings-language-system = Följ systemet
settings-language-note = Språkändringar börjar gälla när Text³ startas om.
settings-save-failed = Det gick inte att spara inställningarna: { $reason }
tools-export-settings = Exportera inställningar…
tools-import-settings = Importera inställningar…
settings-file-filter = Text³-inställningar
settings-exported = Inställningarna exporterades.
settings-exported-macros = Inställningarna exporterades. Makron innehåller texten som skrevs under inspelningen.
settings-export-failed = Inställningarna exporterades inte: { $reason }
settings-import-failed = Inställningarna importerades inte: { $reason }
settings-import-other = filen är skadad eller är inte en exporterad inställningsfil
settings-import-newer = filen exporterades av en senare version av Text³
settings-import-macros-full = det skulle bli för många makron
settings-import-same = De här inställningarna används redan.
settings-import-title = Importera inställningar?
settings-import-button = Importera
settings-import-changes = Inställningar som ändras: { $count }
settings-import-change = { $name }: { $old } → { $new }
settings-import-more = och { $count } till
settings-import-shortcuts = Kortkommandon som ändras: { $count }
settings-import-themes = Teman: { $added } läggs till, { $replaced } ersätts
settings-import-languages = Språk: { $added } läggs till, { $replaced } ersätts
settings-import-recipes = Recept: { $added } läggs till, { $replaced } ersätts
settings-import-macros = Makron: { $added } läggs till, { $replaced } ersätts
settings-import-note = Inget tas bort. Den innehåller bara data. Ingen kod körs.
settings-import-backup = De nuvarande inställningarna sparas först som { $file }. Importera den filen för att gå tillbaka. Det som lades till blir kvar.
settings-import-no-backup = de nuvarande inställningarna kunde inte sparas först: { $reason }
settings-import-left = { $reason }. Redan ändrat: { $items }
settings-imported = Inställningarna importerades.
settings-value-on = På
settings-value-off = Av
view-command-palette = Kommandopalett…
palette-placeholder = Skriv ett kommando
view-markdown-source = Markdown-källa
view-markdown-split = Markdown-källa och förhandsvisning
view-markdown-preview = Markdown-förhandsvisning
preview-too-large = Dokumentet är för stort för att förhandsvisas.
preview-mermaid-unsupported-type = Diagramtypen stöds inte; källan visas.
preview-mermaid-unsupported-syntax = Diagrammet använder syntax som inte kan ritas; källan visas.
preview-mermaid-too-large = Diagrammet är för stort för att ritas; källan visas.
menu-tools = Verktyg
menu-encoding = Teckenkodning
menu-format = Formatera och validera
menu-clean-lines = Sortera och rensa rader
menu-case = Ändra skiftläge
menu-convert = Konvertera
menu-line-endings = Radslut
menu-indentation = Indrag
menu-compare = Jämför
menu-macros = Makron
menu-folding = Vikning
menu-panes = Rutor
menu-lines = Rader
menu-cursors = Flera markörer
menu-record-macro = Spela in makro
menu-stop-macro = Stoppa makroinspelning
menu-line-ending-lf = LF (Unix/macOS)
menu-line-ending-crlf = CRLF (Windows)
tools-json-validate = Validera JSON
tools-json-format = Formatera JSON
tools-json-minify = Minimera JSON
tools-sort-lines = Sortera rader
tools-sort-lines-desc = Sortera rader fallande
tools-sort-lines-natural = Sortera rader i naturlig ordning
tools-sort-lines-ignoring-case = Sortera rader utan hänsyn till versaler och gemener
tools-unique-lines = Ta bort dubblettrader
tools-trim-trailing = Ta bort blanksteg i radslut
tools-upper-case = Versaler
tools-lower-case = Gemener
tools-title-case = Inledande versaler
# The next five are written in the style they name, in every language.
tools-camel-case = camelCase
tools-pascal-case = PascalCase
tools-snake-case = snake_case
tools-kebab-case = kebab-case
tools-constant-case = CONSTANT_CASE
tools-base64-encode = Base64-koda
tools-base64-decode = Base64-avkoda
tools-url-encode = URL-koda
tools-url-decode = URL-avkoda
tools-timestamp-utc = Konvertera tidsstämpel (UTC)
tools-timestamp-local = Konvertera tidsstämpel (lokal)
tools-uuid-insert = Infoga UUID
tools-base64-error = Ogiltig Base64: oväntat tecken på position { $position }
tools-base64-not-text = Avkodad Base64 är inte giltig UTF-8-text
tools-url-error = Ogiltig procentkodning på position { $position }
tools-timestamp-error = Varken en Unix-tidsstämpel eller ett ISO 8601-datum
tools-convert-partial = { $count ->
    [one] 1 markering kunde inte konverteras; inget ändrades
   *[other] { $count } markeringar kunde inte konverteras; inget ändrades
}
tools-too-large = Markeringen är för stor för att konverteras (gräns 10 MB)
tools-timestamp-done = Konverterat med { $zone }
tools-zone-local = lokal tid (UTC{ $offset })
tools-to-lf = Konvertera radslut till LF
tools-to-crlf = Konvertera radslut till CRLF
tools-indent-default = Använd standardindrag
tools-indent-spaces = Indrag med blanksteg
tools-indent-tabs = Indrag med tabbar
tools-indent-width-2 = Tabbbredd: 2
tools-indent-width-4 = Tabbbredd: 4
tools-indent-width-8 = Tabbbredd: 8
tools-indent-to-spaces = Konvertera indrag till blanksteg
tools-indent-to-tabs = Konvertera indrag till tabbar
tools-indent-settings = Inställningar för indrag…
tools-choose-language = Välj syntaxspråk…
tools-open-link = Öppna länk…
tools-json-valid = JSON är giltig
tools-done = Klart. Ångra återställer ändringen.
tools-no-change = Inget att ändra
tools-json-error = Ogiltig JSON på rad { $line }, kolumn { $column }: { $reason }
json-reason-unterminated-string = oavslutad sträng
json-reason-invalid-u-escape = ogiltig \u-escape
json-reason-invalid-escape = ogiltig escape
json-reason-control-character-in-string = kontrolltecken i sträng
json-reason-invalid-number = ogiltigt tal
json-reason-unexpected-character = oväntat tecken
json-reason-unexpected-content-after-the-value = oväntat innehåll efter värdet
json-reason-unexpected-comma = oväntat kommatecken
json-reason-expected-a-string-key = förväntade en strängnyckel
json-reason-expected = förväntade ':'
json-reason-expected-or-a-closing-bracket = förväntade ',' eller en avslutande hakparentes
json-reason-expected-a-value = förväntade ett värde
json-reason-empty-document = tomt dokument
json-reason-unexpected-end-of-input = oväntat slut på indata
json-reason-too-deeply-nested-to-format = för djupt nästlat för att formateras
tools-compare = Jämför med…
compare-need-two = Öppna en annan flik att jämföra med.
compare-pick-placeholder = Jämför { $name } med
compare-count = { $count ->
    [0] Inga skillnader
    [one] 1 ändring
   *[other] { $count } ändringar
    }
compare-to-left = Kopiera ändringen till vänster
compare-to-right = Kopiera ändringen till höger
compare-stale = Ett dokument ändrades under jämförelsen. Jämförelsen har uppdaterats; försök igen.
view-structured = Strukturerad vy (CSV, JSON, XML, YAML)
csv-delimiter = Avgränsare
csv-delimiter-comma = Komma
csv-delimiter-semicolon = Semikolon
csv-delimiter-tab = Tabb
csv-delimiter-pipe = Lodstreck
csv-rows = { $count ->
    [one] 1 rad
   *[other] { $count } rader
    }
csv-unterminated = Oavslutat citattecken från rad { $line }
csv-truncated = Visar de första 200 000 raderna
csv-edit-cell = Redigera cell
csv-insert-row-below = Infoga rad nedanför
csv-delete-row = Ta bort rad
csv-read-only = Skrivskyddad fil: rutnätet kan inte redigeras
json-more = … { $count } till
json-edit-value = Redigera värde
json-rename-key = Byt namn på nyckel
json-add-after = Lägg till efter
json-add-inside = Lägg till inuti
json-delete-node = Ta bort
json-read-only = Skrivskyddad fil: trädet kan inte redigeras
json-invalid-value = Inte ett giltigt JSON-värde
json-duplicate-key = Objektet har redan en nyckel med det namnet
xml-edit-value = Redigera värde
xml-edit-text = Redigera text
xml-rename = Byt namn
xml-add-attribute = Lägg till attribut
xml-add-child = Lägg till underelement
xml-add-after = Lägg till efter
xml-delete = Ta bort
xml-invalid-name = Inte ett giltigt XML-namn
xml-duplicate-attribute = Elementet har redan ett attribut med det namnet
xml-not-well-formed = Ändringen skulle göra XML-koden ogiltig
yaml-not-preserved = Ändringen skulle påverka andra delar av YAML-filen
yaml-key-too-long = En nyckel får vara högst 1024 tecken lång
yaml-read-only-flow = Flödesstil (skriven inom hakparenteser) kan inte redigeras i trädet ännu
yaml-read-only-anchor = Värden med ett ankare (&) kan inte redigeras i trädet
yaml-read-only-tag = Värden med en tagg (!) kan inte redigeras i trädet
yaml-read-only-alias = Alias (*) kan inte redigeras i trädet
yaml-read-only-block-scalar = Textblock (| eller >) kan inte redigeras i trädet ännu
yaml-read-only-complex-key = Komplexa nycklar kan inte redigeras i trädet
yaml-read-only-document = Bara det första dokumentet kan redigeras i trädet
yaml-read-only-layout = Posten delar rader med annat innehåll och kan därför inte ändras här
yaml-read-only-only-child = Den enda posten kan inte tas bort
dialog-open-link-title = Vill du öppna länken i webbläsaren?
dialog-open-mail-title = Öppna den här adressen i ditt e-postprogram?
dialog-open-link-host = Går till: { $host }
button-open = Öppna
link-blocked = Den här typen av länk öppnas inte av säkerhetsskäl.
open-link-none = Det finns ingen webb- eller e-postadress vid markören.
link-not-found = Den länkade filen hittades inte: { $target }
enc-windows-1252 = Västeuropeisk
enc-iso-8859-15 = Västeuropeisk
enc-windows-1250 = Centraleuropeisk
enc-iso-8859-2 = Centraleuropeisk
enc-windows-1251 = Kyrillisk
enc-koi8-r = Kyrillisk
enc-windows-1253 = Grekisk
enc-windows-1254 = Turkisk
enc-windows-1255 = Hebreisk
enc-windows-1256 = Arabisk
enc-windows-1257 = Baltisk
enc-windows-874 = Thailändsk
enc-shift_jis = Japansk
enc-euc-jp = Japansk
enc-gb18030 = Kinesisk, förenklad
enc-big5 = Kinesisk, traditionell
enc-euc-kr = Koreansk
file-reopen-encoding = Öppna igen med teckenkodning…
file-save-encoding = Spara med teckenkodning…
encoding-reopen-title = Öppna igen med teckenkodning
encoding-save-title = Spara med teckenkodning
encoding-not-exact = Den här teckenkodningen kan inte öppna filen utan att ändra den: { $reason }
encoding-unencodable = ”{ $character }” kan inte sparas som { $encoding }. Välj en annan teckenkodning eller ändra texten; inget skrevs.
encoding-save-first = Spara eller ångra dina ändringar innan du öppnar igen med en annan teckenkodning.
image-remote = Fjärrbilder läses inte in.
image-blocked = Endast bilder i dokumentets mapp visas.
image-unsupported = Bildformatet stöds inte.
image-too-large = Bilden är för stor för att visas.
image-unreadable = Det gick inte att läsa bilden.
settings-theme-high-contrast = Hög kontrast, mörk
settings-theme-high-contrast-light = Hög kontrast, ljus
view-fold = Fäll ihop
view-unfold = Fäll ut
view-unfold-all = Fäll ut alla
settings-shortcuts = Kortkommandon
settings-keymap-preset = Förinställning
settings-keymap-default = Text³
settings-keymap-notepadpp = Notepad++
settings-shortcut-change = Ändra
settings-shortcut-reset = Återställ
settings-shortcut-press = Tryck på ett kortkommando… (Esc avbryter)
settings-shortcut-moved = Kortkommandot flyttades från:
edit-find-in-folder = Sök i mapp…
folder-search-placeholder = Sök i mapp
folder-search-ignored = Sök i ignorerade filer
folder-search-ignored-detail = Söker även i det som .gitignore anger och i byggmappar som target. Dolda filer hoppas fortfarande över.
folder-search-ignored-count = Ignorerade objekt som inte genomsökts: { $count }
folder-search-run = Sök
folder-search-stop = Stoppa
folder-search-no-folder = Välj mapp
folder-search-summary = { $count ->
    [one] 1 träff
   *[other] { $count } träffar
    } i { $files ->
    [one] 1 fil
   *[other] { $files } filer
    }
app-check-updates = Sök efter uppdateringar…
update-checking = Söker efter uppdateringar…
update-up-to-date = Text³ { $version } är den senaste versionen.
update-no-releases = Inga versioner av Text³ har publicerats ännu.
update-failed = Kunde inte söka efter uppdateringar: { $reason }
update-invalid = oväntat svar
update-available-title = Text³ { $version } är tillgänglig
update-available-body = Öppna nedladdningssidan för att hämta den. Text³ laddar inte ned eller installerar något på egen hand.
update-open-page = Öppna nedladdningssidan
update-later = Senare
settings-check-updates = Sök efter uppdateringar
settings-check-updates-detail = Frågar github.com en gång om dagen efter det senaste bygget i den här kanalen. Inget annat skickas.
first-run-check-updates = Sök efter uppdateringar en gång om dagen
first-run-check-updates-detail = Frågar github.com efter den senaste versionen. Inget annat skickas. Du kan ändra det senare under Inställningar › Allmänt.
first-run-check-updates-nightly-detail = Söker efter nattliga byggen, som görs av varje ändring och inte testas som versioner. Frågar github.com en gång om dagen. Inget annat skickas. Du kan ändra det senare under Inställningar › Allmänt.
settings-updates-off = Av
settings-updates-stable = Stabila versioner
settings-updates-nightly = Nattliga byggen
settings-updates-nightly-detail = Nattliga byggen görs av varje ändring och testas inte som versioner. Frågar github.com en gång om dagen. Inget annat skickas.
update-status-available = Text³ { $version } är tillgänglig
update-status-nightly = Ett nyare nattligt bygge finns ({ $date })
update-nightly-title = Ett nyare nattligt bygge finns
update-nightly-body = Byggt { $date }. Öppna nedladdningssidan för att hämta den. Text³ laddar inte ned eller installerar något på egen hand.
file-local-history = Lokal historik…
menu-local-history = Lokal historik
file-clear-history = Rensa lokal historik…
history-title = Lokal historik för { $name }
history-open = Öppna
history-restore = Återställ
history-empty = Inga sparade versioner ännu. En kopia behålls varje gång du sparar.
history-unreadable = Den här versionen kunde inte läsas.
history-just-now = Nyss
history-minutes-ago = { $count ->
    [one] för 1 minut sedan
   *[other] för { $count } minuter sedan
    }
history-hours-ago = { $count ->
    [one] för 1 timme sedan
   *[other] för { $count } timmar sedan
    }
history-days-ago = { $count ->
    [one] för 1 dag sedan
   *[other] för { $count } dagar sedan
    }
history-purge-title = Radera all lokal historik?
history-purge-body = Sparade kopior av alla filer tas bort från den här datorn. Själva filerna ändras inte.
history-purge-confirm = Radera historik
history-purged = Lokal historik har raderats.
settings-local-history = Behåll lokal historik för sparade filer
settings-local-history-detail = Behåller upp till 50 versioner per fil i 30 dagar, endast på den här datorn.
file-open-log = Öppna i loggvisaren…
log-lines = { $count ->
    [one] 1 rad
   *[other] { $count } rader
    }
log-indexing = Läser… { $percent } %
log-matches = { $count ->
    [one] 1 matchande rad
   *[other] { $count } matchande rader
    }
log-filter-hint = Filtrera rader
log-bad-pattern = Ogiltigt mönster
log-follow = Följ
log-opened-large = { $name } är stor och öppnades därför skrivskyddad i loggvisaren.
tab-pin = Fäst flik
tab-unpin = Lossa flik
edit-add-cursor-above = Lägg till markör ovanför
edit-add-cursor-below = Lägg till markör nedanför
edit-add-cursors-to-line-ends = Lägg till markörer vid radslut
view-word-wrap = Radbrytning
view-check-spelling = Kontrollera stavning
menu-go-to = Gå till
edit-next-spelling-error = Nästa stavfel
edit-prev-spelling-error = Föregående stavfel
spell-no-suggestions = Inga förslag
spell-add = Lägg till i ordlistan
spell-ignore = Ignorera i det här dokumentet
spell-no-errors = Inga stavfel.
spell-dictionary-add-failed = Det gick inte att lägga till ordet: { $error }. Sparade ord är oförändrade. Kontrollera filen med den personliga ordlistan och försök igen.
spell-search-paused = Letar fortfarande efter stavfel. Tryck på { $shortcut } igen för att fortsätta.
spell-search-paused-no-shortcut = Letar fortfarande efter stavfel. Välj { $command } igen för att fortsätta.
spell-misspelled = Felstavat: { $word }. Förslag: { $suggestions }.
spell-misspelled-no-suggestions = Felstavat: { $word }. Inga förslag.
spell-needs-dictionary = Stavningskontrollen behöver en Hunspell-ordlista. Installera en för ditt språk (till exempel hunspell-sv).
spell-needs-windows-language = Stavningskontroll kräver ett Windows-språk med stavning. Lägg till ett i Inställningar › Tid och språk › Språk och region.
spell-unavailable = Stavningskontroll finns inte i det här systemet ännu.
settings-spelling-language = Stavningsspråk
settings-spelling-match = Automatiskt (dina språk)
view-minimap = Minikarta
view-invisible-characters = Osynliga tecken
status-invisibles-on = Osynliga tecken visas.
status-invisibles-off = Osynliga tecken är dolda.
view-indent-guides = Indragslinjer
status-indent-guides-on = Indragslinjer visas.
status-indent-guides-off = Indragslinjer är dolda.
view-column-guide = Kolumnlinje
status-wrap-on = Långa rader bryts nu vid fönsterbredden.
status-wrap-off = Långa rader bryts inte längre.
settings-word-wrap = Bryt långa rader
settings-minimap = Visa minikarta
settings-invisibles = Visa osynliga tecken
settings-indent-guides = Visa indragslinjer
settings-indent-guides-detail = I kod-, konfigurations- och datafiler.
settings-color-swatches = Visa färgprover
settings-column-guide = Visa en kolumnlinje
settings-guide-column = Linjens kolumn
settings-suggest-words = Föreslå ord när du skriver kod
settings-suggest-words-detail = Visar matchande ord från dina öppna flikar och språkets nyckelord efter tre bokstäver. I Markdown och vanlig text använder du Komplettera ord i menyn Redigera.
settings-close-pairs = Stäng parenteser och citattecken automatiskt
settings-close-pairs-detail = I kod-, konfigurations- och datafiler. Stänger även HTML- och XML-taggar. När text är markerad hamnar en skriven parentes eller ett citattecken runt den.
settings-mark-word = Markera andra förekomster av det valda ordet
edit-go-to-line = Gå till rad…
edit-go-to-heading = Gå till rubrik…
edit-go-to-matching-bracket = Gå till matchande parentes
edit-select-inside-brackets = Markera innehållet mellan parenteser
bracket-no-match = Ingen matchande parentes hittades.
goto-line-hint = Rad eller rad:kolumn
goto-line-note = { $count ->
    [one] Dokumentet har 1 rad.
   *[other] Dokumentet har { $count } rader.
    }
goto-line-invalid = Ange ett radnummer, eventuellt följt av :kolumn.
goto-heading-hint = Skriv för att filtrera rubriker
goto-heading-none = Det här dokumentet har inga rubriker.
edit-goto-anything = Gå till vad som helst…
goto-anything-hint = Filnamn, eller :rad, @symbol, #text
goto-anything-line = Gå till rad { $line }
goto-anything-open = öppen
goto-anything-scanning = Listar filer i { $folder }…
goto-anything-scanned = Filer i { $folder }: { $count }
goto-anything-ignored = Ignorerade objekt som inte listas: { $count }
goto-anything-limit = Bara de första { $max } filerna i { $folder } listas.
folder-search-no-access = Ingen åtkomst till { $folder }. Välj mappen för att kunna söka i den.
folder-access-message = Välj { $folder } för att ge Text³ åtkomst till dess filer.
goto-anything-no-access = Ingen åtkomst till { $folder }. Välj mappen för att visa dess filer.
folder-choose = Välj mapp…
goto-anything-symbols-none = Inga symboler i det här dokumentet.
goto-anything-matches-none = Inga träffar i det här dokumentet.
format-xml = XML
format-yaml = YAML
tools-tree-error = Ogiltig { $format } på rad { $line }, kolumn { $column }: { $reason }
edit-select-next-occurrence = Markera nästa förekomst
tools-record-macro = Starta eller stoppa makroinspelning
tools-play-macro = Spela upp makro
macro-recording = Spelar in makro
macro-recorded = { $count ->
    [one] Makro inspelat: 1 steg.
   *[other] Makro inspelat: { $count } steg.
    }
tools-compare-saved = Jämför med sparad version
tools-compare-clipboard = Jämför med urklipp
compare-saved-label = { $name } (på disk)
compare-clipboard-label = Urklipp
compare-saved-failed = Det gick inte att läsa den sparade filen: { $reason }
compare-clipboard-empty = Urklipp innehåller ingen text att jämföra.
error-save-disk-full = { $name } sparades inte: disken är full. Filen på disken är oförändrad och din text finns kvar här. Frigör utrymme eller använd Spara som för att spara den någon annanstans.
error-save-permission = { $name } sparades inte: du har inte behörighet att skriva där. Filen på disken är oförändrad. Använd Spara som för att spara den någon annanstans.
error-save-read-only-volume = { $name } sparades inte: disken är skrivskyddad. Filen på disken är oförändrad. Använd Spara som för att spara den någon annanstans.
auto-save-refused = Inte sparad automatiskt: { $reason }
auto-save-changed = ändrad på disken
auto-save-read-only = skrivskyddad
auto-save-disk-full = disken är full
auto-save-permission = ingen skrivbehörighet
auto-save-missing = finns inte längre på disken
auto-save-encoding = ett tecken finns inte i { $encoding }
disk-reloaded = { $name } ändrades på disken och lästes in på nytt. Ångra återställer det.
disk-changed = Ändrad på disken
disk-unreadable = Det gick inte att läsa från disken
disk-gone = Finns inte längre på disken
disk-keep = Behåll min version
replace-preview-title = { $count ->
    [one] Ersätta 1 träff?
   *[other] Ersätta { $count } träffar?
    }
replace-preview-confirm = { $count ->
    [one] Ersätt 1
   *[other] Ersätt { $count }
    }
replace-preview-more = Endast de första 200 ändrade raderna visas.
replace-preview-stale = Dokumentet har ändrats; inget ersattes. Kör Ersätt alla igen.
encoding-detected = Öppnad som { $encoding } (identifierad utifrån filens innehåll).
encoding-suggested = Föreslagen utifrån filens innehåll: { $encoding }. Kontrollera förhandsgranskningen innan du öppnar.
app-about = Om Text³
menu-help = Hjälp
app-help = Hjälp för Text³
app-keyboard-shortcuts = Kortkommandon
app-report-problem = Rapportera ett problem
about-version = Version { $version }
about-license = Fri och öppen källkod under Mozilla Public License 2.0.
about-ai = Utvecklat med AI-hjälp (Claude från Anthropic) under ledning av projektets förvaltare.
about-notices = Komponenter från tredje part och deras licenser listas i THIRD_PARTY_NOTICES, som ingår i varje version.
about-source = Källkod och ärenden på GitHub
about-privacy = Integritetspolicy
about-sponsor = Sponsra Text³ på GitHub
about-support = Text³ är gratis, fungerar offline och har inga annonser eller spårning. Utvecklingen finansieras genom sponsring.
about-support-store = Text³ är gratis och fungerar offline, utan annonser eller spårning.
about-star = Ge Text³ en stjärna på GitHub
support-title = Stöd Text³
support-sponsor = Sponsra på GitHub
support-star = Ge en stjärna på GitHub
support-thanks = Tack för att du använder Text³.
support-done = Klar
support-dont-show = Visa inte detta igen
settings-support-note = Visa supportnotisen efter uppdateringar
support-link-hint = Öppnar github.com i webbläsaren
# The optional support purchase of the store builds. "Support" means backing
# the project, not technical help; do not write "donate". $price is the
# store's own price text, such as "4.99 €".
app-support = Stöd Text³…
support-once = Ett stödköp är en engångsbetalning. Det är frivilligt och låser inte upp något.
support-buy = Stöd med { $price }
support-loading = Hämtar priser från butiken.
support-unreachable = Det gick inte att nå butiken.
support-retry = Försök igen
support-disabled = Köp är avstängda på den här enheten.
support-working = Väntar på butiken.
support-pending = Väntar på godkännande.
support-failed = Köpet gick inte igenom.
support-bought = Tack för ditt stöd.
tools-xml-validate = Validera XML
tools-yaml-validate = Validera YAML
tools-markup-valid = { $format } är giltig
file-open-recent = Öppna senaste…
file-save-all = Spara alla
file-revert = Återgå till sparad version
recent-hint = Skriv för att filtrera senaste filer
recent-none = Inga senaste filer ännu.
revert-title = Vill du ignorera ändringarna i { $name }?
revert-body = Filen läses in på nytt från disken. Ångra hämtar tillbaka dina ändringar.
revert-confirm = Ignorera och läs in igen
revert-done = { $name } har lästs in på nytt från disken.
status-saved-all = { $count ->
    [0] Inget att spara.
    [one] 1 fil har sparats.
   *[other] { $count } filer har sparats.
    }
edit-toggle-comment = Växla radkommentar
edit-complete-word = Komplettera ord
menu-bookmarks = Bokmärken
edit-toggle-bookmark = Växla bokmärke
edit-next-bookmark = Nästa bokmärke
edit-prev-bookmark = Föregående bokmärke
edit-go-to-bookmark = Gå till bokmärke…
edit-clear-bookmarks = Rensa bokmärken
bookmark-added = Bokmärke tillagt på rad { $line }.
bookmark-removed = Bokmärke borttaget från rad { $line }.
bookmark-wrapped-first = Fortsatte till första bokmärket.
bookmark-wrapped-last = Fortsatte till sista bokmärket.
bookmark-none = Det här dokumentet har inga bokmärken.
bookmark-cleared = Bokmärkena rensades.
bookmark-hint = Skriv för att filtrera bokmärken
bookmark-line = Rad { $line }
menu-markdown = Markdown
edit-md-bold = Fetstil
edit-md-italic = Kursiv
edit-md-code = Kod i text
edit-md-link = Länk
edit-md-heading = Rubrik
edit-md-bullet = Punktlista
edit-md-numbered = Numrerad lista
edit-md-task = Uppgiftslista
edit-md-quote = Citat
md-heading-level = Rubriknivå { $level }.
md-heading-removed = Rubriken togs bort.
edit-indent = Öka indrag för rader
edit-outdent = Minska indrag för rader
comment-unsupported = Den här filtypen har inga radkommentarer.
completion-list = Förslag
completion-count = { $count ->
    [one] Ett förslag
   *[other] { $count } förslag
    }
completion-none = Inga förslag
tab-close-others = Stäng andra flikar
tab-close-all = Stäng alla flikar
file-copy-path = Kopiera filsökväg
file-reveal-macos = Visa i Finder
file-reveal-windows = Visa i Utforskaren
file-reveal-other = Visa i filhanteraren
status-path-copied = Filsökvägen kopierades.
tabs-kept-unsaved = { $count ->
    [one] 1 flik med osparade ändringar hölls öppen.
   *[other] { $count } flikar med osparade ändringar hölls öppna.
    }
status-indent-tabs = Tabbar
status-indent-spaces = Blanksteg: { $count }
find-searching = Söker…
compare-ignore-whitespace = Ignorera blanksteg
tools-compare-file = Jämför med fil…
compare-file-failed = Det gick inte att jämföra med { $name }: { $reason }
cli-help =
    Användning:
      text3 [FIL…]                   öppna filer
      text3 FIL:12:5                 öppna en fil på en rad och kolumn
      text3 --wait FIL               vänta tills filerna är stängda
      text3 -                        öppna det ett annat program skriver ut
      text3 --diff VÄNSTER HÖGER     jämför två filer sida vid sida
      text3 --version                visa versionen
      text3 --help                   visa den här hjälpen
    Använd -- före filnamn som börjar med bindestreck.
input-too-large = Indata är större än { $size } MB och öppnades inte.
input-unreadable = Indata kunde inte läsas som UTF-8- eller UTF-16-text.
cli-unknown-option = Okänt alternativ { $option }.
cli-diff-needs-two = --diff behöver två filer: text3 --diff VÄNSTER HÖGER
window-move-tab-left = Flytta flik åt vänster
window-move-tab-right = Flytta flik åt höger
edit-skip-occurrence = Hoppa till nästa förekomst
edit-select-all-occurrences = Markera alla förekomster
too-many-cursors = Det skulle behövas fler än 10 000 markörer. Inget markerades.
no-word-at-cursor = Det finns inget ord vid markören.
edit-insert-at-cursors = Infoga text eller nummer…
insert-at-cursors-hint = Text, eller nummer som 1, 10+5, 001, 0x0A
insert-at-cursors-empty = Skriv text, eller ett startnummer med valfritt +steg eller -steg. Börja med en apostrof för att infoga ett nummer som text.
insert-at-cursors-numbers = Infogar { $values } vid { $count ->
        [one] 1 markör
       *[other] { $count } markörer
    }
insert-at-cursors-text = Infogar ”{ $text }” vid { $count ->
        [one] 1 markör
       *[other] { $count } markörer
    }
insert-at-cursors-below-zero = Serien går under 0 vid markör { $n }. Använd ett mindre steg.
insert-at-cursors-too-large = Serien blir för stor vid markör { $n }. Använd en mindre start eller ett mindre steg.
insert-at-cursors-nothing = Inget infogades.
tools-play-macro-times = Spela upp makro flera gånger…
macro-times-hint = Antal gånger
macro-times-note = Från 1 till { $max }
macro-times-invalid = Ange ett tal från 1 till { $max }.
view-outline = Disposition
view-distraction-free = Distraktionsfritt läge
focus-mode-on = Distraktionsfritt läge. Tryck på Esc för att lämna.
focus-mode-off = Distraktionsfritt läge av
view-log-follow = Följ loggen
view-compare-ignore-whitespace = Ignorera blanksteg i jämförelsen
outline-empty = Inga rubriker i det här dokumentet.
outline-close = Stäng disposition
folder-replace-placeholder = Ersätt med
folder-replace-name = Ersätt i mapp med
folder-replace-run = Ersätt i filer…
replace-files-title = Ersätta { $count ->
    [one] 1 träff
   *[other] { $count } träffar
    } i { $files ->
    [one] 1 fil
   *[other] { $files } filer
    }?
replace-files-body = Filer som är öppna i en flik ändras där och kan ångras; spara dem själv. Övriga filer sparas nu, och deras tidigare innehåll behålls i den lokala historiken om den är aktiverad. En fil som har ändrats på disken under tiden hoppas över.
replace-files-confirm = { $files ->
    [one] Ersätt i { $files } fil
   *[other] Ersätt i { $files } filer
}
replace-files-no-history = Lokal historik är avstängd, så filer som sparas nu kan inte återställas.
replace-files-done = Ersatte { $count ->
    [one] 1 träff
   *[other] { $count } träffar
    } i { $files ->
    [one] 1 fil
   *[other] { $files } filer
    } (öppna i flikar: { $open }, inte sparade).
replace-files-failed = { $failed ->
    [one] 1 fil ändrades inte:
   *[other] { $failed } filer ändrades inte; första:
    } { $first }
image-outside = Den här bilden ligger utanför dokumentets mapp.
image-allow = Visa bilder från den här mappen
cli-help-integration =
    Integrering med filhanteraren (endast aktuell användare):
      text3 --register            lägg till Text³ i ”Öppna med” (Linux, Windows)
      text3 --unregister          ta bort det igen
      text3 --default-apps[=plain,markdown,code,data,web]
                                  gör Text³ till standardapp för dessa filer
cli-registered = Text³ lades till i ”Öppna med”. { $place }
cli-unregistered = Text³ togs bort från ”Öppna med”.
cli-register-failed = Integreringen med filhanteraren kunde inte ändras: { $reason }
cli-register-macos = I macOS behöver ingenting registreras: när Text³.app ligger i mappen Program erbjuder Finder den under ”Öppna med”.
cli-register-store-windows = Microsoft Store-versionen behöver ingen registrering: Windows erbjuder Text³ under Öppna med, och du väljer standardappar i Inställningar › Appar › Standardappar.
cli-default-apps-set = Text³ öppnar nu dessa filtyper: { $types }
cli-default-apps-unknown = Okänd filtypsgrupp: { $group }. Kända grupper: plain, markdown, code, data, web.
setup-title = Konfigurera Text³
default-apps-title = Öppna filer med Text³
default-apps-body = Text³ kan vara appen som öppnar de här filerna när du dubbelklickar på dem. Du kan ändra det senare under Inställningar › Allmänt.
default-apps-body-windows = I Windows väljer du standardappar själv: Text³ öppnar Inställningar › Standardappar, där du väljer Text³ för varje filtyp.
default-apps-unavailable = Den här kopian av Text³ kan inte ändra standardapparna: den är portabel, eller så startades den inte från Text³.app i macOS.
# Do not translate xdg-mime and xdg-utils (program and package names).
default-apps-unavailable-xdg = Text³ kan inte ändra standardappar: programmet xdg-mime saknas. Installera paketet xdg-utils och öppna sedan det här fönstret igen.
default-apps-stopped = Bakgrundsuppgiften stoppades.
default-apps-plain = Text och loggar
default-apps-markdown = Markdown
default-apps-code = Källkod och skript
default-apps-data = Data och konfiguration
default-apps-web = Webbsidor och stilmallar
default-apps-is-default = redan Text³
default-apps-apply = Gör Text³ till standard
default-apps-open-settings = Öppna Windows-inställningar
default-apps-not-now = Inte nu
default-apps-close = Stäng
window-close = Stäng
default-apps-done = Text³ öppnar nu de valda filtyperna.
default-apps-settings-opened = Windows-inställningar är öppna: välj Text³ för de filtyper som det ska öppna.
default-apps-failed = Standardapparna kunde inte ändras: { $reason }
settings-default-apps = Standardappar
settings-default-apps-button = Välj filtyper…
settings-tab-general = Allmänt
settings-tab-editor = Redigerare
settings-tab-appearance = Utseende
settings-shortcut-search = Sök kommandon eller tangenter
settings-font = Teckensnitt
settings-font-default = Inbyggt med fast bredd
settings-font-filter = Filtrera teckensnitt
settings-font-none = Inga matchande teckensnitt
settings-font-count = { $count ->
    [one] 1 teckensnitt
   *[other] { $count } teckensnitt
    }
settings-font-loading = Söker efter installerade teckensnitt…
settings-font-missing = Teckensnittet { $font } hittades inte; det inbyggda teckensnittet används.
language-auto = Identifiera automatiskt
language-choose = Välj syntaxspråk för den här fliken
tools-xml-format = Formatera XML
tools-save-macro = Spara makro…
tools-play-saved-macro = Spela upp sparat makro…
tools-delete-saved-macro = Ta bort sparat makro…
macro-save-hint = Makronamn
macro-save-note = Ett sparat makro med samma namn ersätts.
macro-save-empty = Inget att spara: spela först in ett makro.
macro-saved = Makro sparat: { $name }
macro-deleted = Makro borttaget: { $name }
macro-name-invalid = Ange ett namn på 1 till { $max } tecken på en rad.
macro-save-too-large = Makrot är för långt för att sparas.
macro-save-full = Högst { $max } makron kan sparas. Ta bort ett först.
macro-save-failed = Det gick inte att spara makrona: { $error }
macro-saved-hint = Skriv för att filtrera sparade makron
macro-saved-none = Inga sparade makron ännu.
settings-shortcut-import-npp = Importera från Notepad++…
settings-shortcut-import-npp-hint = Välj en shortcuts.xml från Notepad++. I Windows finns den i %AppData%\Notepad++\shortcuts.xml.
settings-shortcut-import-npp-done = Importerade från Notepad++: { $imported }. Hoppade över: { $skipped }. Kvarvarande konflikter: { $conflicts }.
settings-shortcut-import-npp-failed = Det gick inte att importera { $name }: { $reason }
settings-shortcut-import-npp-too-large = Filen är större än 1 MiB.
settings-shortcut-import-npp-invalid = Filen är inte en giltig shortcuts.xml från Notepad++.
view-split-right = Dela åt höger
view-split-down = Dela nedåt
view-close-pane = Stäng ruta
view-focus-next-pane = Gå till nästa ruta
view-focus-prev-pane = Gå till föregående ruta
view-focus-next-region = Gå till nästa område
view-focus-prev-region = Gå till föregående område
status-pane-limit = Gränsen för rutor är nådd (högst { $max }).
a11y-csv-grid = CSV-tabell
a11y-log-lines = Loggrader
a11y-grid-cell = Rad { $row }, kolumn { $column }: { $name }
a11y-grid-cell-plain = Rad { $row }, kolumn { $column }
a11y-grid-column-header = Rubrik för kolumn { $column }
a11y-grid-row-header = Rad { $row }
a11y-edit-field = Redigerar: { $item }
a11y-json-tree = JSON-träd
a11y-xml-tree = XML-träd
a11y-yaml-tree = YAML-träd
a11y-tree-item = Nivå { $level }
a11y-tree-item-expanded = Nivå { $level }, expanderad
a11y-tree-item-collapsed = Nivå { $level }, komprimerad
a11y-tree-object = Objekt, poster: { $count }
a11y-tree-list = Lista, element: { $count }
a11y-tree-element = Element { $name }
a11y-tree-attribute = Attribut { $name }
a11y-tree-text = Text
a11y-pane = Ruta { $pane } av { $count }: { $name }
a11y-pane-active = Ruta { $pane } av { $count }: { $name }, aktiv
a11y-pane-editor = Textredigerare, ruta { $pane } av { $count }: { $name }
a11y-mermaid-flowchart = Flödesschema. Noder: { $nodes }, länkar: { $links }.
a11y-mermaid-sequence = Sekvensdiagram. Deltagare: { $participants }, meddelanden: { $messages }.
a11y-mermaid-state = Tillståndsdiagram. Tillstånd: { $states }, övergångar: { $transitions }.
a11y-mermaid-class = Klassdiagram. Klasser: { $classes }, relationer: { $relations }.
a11y-mermaid-er = ER-diagram. Entiteter: { $entities }, relationer: { $relations }.
a11y-mermaid-gantt = Gantt-schema, { $title }. Avsnitt: { $sections }, uppgifter: { $tasks }, från { $start } till { $end }.
a11y-mermaid-gantt-untitled = Gantt-schema. Avsnitt: { $sections }, uppgifter: { $tasks }, från { $start } till { $end }.
preview-mermaid-gantt-excludes = Undantagna dagar ignoreras; längder räknas i kalenderdagar.
a11y-mermaid-pie = Cirkeldiagram, { $title }. { $list }.
a11y-mermaid-pie-untitled = Cirkeldiagram. { $list }.
a11y-mermaid-journey = Användarresa, { $title }. Avsnitt: { $sections }, uppgifter: { $tasks }.
a11y-mermaid-journey-untitled = Användarresa. Avsnitt: { $sections }, uppgifter: { $tasks }.
preview-mermaid-journey-score = { $score }/5
a11y-mermaid-timeline = Tidslinje, { $title }. Perioder: { $periods }, händelser: { $events }.
a11y-mermaid-timeline-untitled = Tidslinje. Perioder: { $periods }, händelser: { $events }.
a11y-mermaid-mindmap = Tankekarta, { $root }. Idéer: { $ideas }.
a11y-mermaid-quadrant = Kvadrantdiagram, { $title }. Punkter: { $list }.
a11y-mermaid-quadrant-untitled = Kvadrantdiagram. Punkter: { $list }.
preview-mermaid-pie-ignored = Sektorer med noll eller negativa värden visas inte.
a11y-task-empty = Tom uppgift
a11y-shortcut-change = Ändra kortkommando för { $command }
a11y-shortcut-change-current = Ändra kortkommando för { $command }, nu { $keys }
a11y-shortcut-reset = Återställ kortkommando för { $command }
status-line-ending-choose = Ändra radslut i filen
status-encoding-choose = Öppna igen eller spara med en annan teckenkodning
status-indent-choose = Ändra indraget i den här filen
status-position-choose = Gå till rad
a11y-settings-sections = Inställningsavsnitt
a11y-tab-strip = Öppna filer
a11y-tab-unsaved = { $name }, osparade ändringar
a11y-tab-log = { $name }, loggvisare, skrivskyddad
a11y-tab-compare = { $left } jämförd med { $right }
migration-copied = Inställningar och data från en tidigare version kopierades till Text³. De gamla mapparna lämnades oförändrade.

# Character and word count (status bar)
# How one thousand is written with digit grouping: the characters between
# 1 and 000 separate groups of three digits.
number-thousand = 1{ "\u00A0" }000
count-status = Tecken: { $chars } · Ord: { $words }
count-status-selection = Tecken: { $chars } av { $total-chars } · Ord: { $words } av { $total-words }
count-choose = Antal tecken, ord, rader och byte
count-a11y-pending = Tecken och ord: inte räknade än. Öppna för att räkna.
count-heading-selection = Markering
count-heading-document = Dokument
count-characters = Tecken
count-characters-no-spaces = Tecken (utan blanksteg)
count-words = Ord
count-lines = Rader
count-bytes = Byte ({ $encoding })
count-unencodable = Vissa tecken kan inte sparas som { $encoding }.
count-counting = Räknar…
settings-show-counts = Visa antal tecken och ord i statusfältet
view-folder-sidebar = Mappsidofält
file-open-folder = Öppna mapp…
view-reveal-in-sidebar = Visa aktiv fil i sidofältet
sidebar-refresh = Uppdatera
sidebar-close = Stäng mappsidofältet
sidebar-name = Mappsidofält: { $folder }
sidebar-name-empty = Mappsidofält
sidebar-empty-title = Ingen mapp öppen
sidebar-empty-body = Öppna en mapp för att se dess filer här.
sidebar-loading = Läser in…
sidebar-more = { $count ->
    [one] … och 1 till
   *[other] … och { $count } till
    }
sidebar-failed = Mappen kunde inte läsas: { $reason }
sidebar-open = Öppna
sidebar-open-other-pane = Öppna i den andra rutan
sidebar-new-file = Ny fil
sidebar-new-folder = Ny mapp
sidebar-rename = Byt namn
sidebar-trash = Flytta till papperskorgen
sidebar-name-field = Namn
sidebar-trashed = { $name } flyttades till { $bin }
sidebar-bin-macos = papperskorgen
sidebar-bin-windows = papperskorgen
sidebar-bin-other = papperskorgen
sidebar-trash-title = Flytta { $name } till { $bin }?
sidebar-trash-body = Objekt inuti: { $count }. Du kan återställa den från { $bin }.
sidebar-err-exists = { $name } finns redan här.
sidebar-err-invalid = Ett namn får inte vara tomt eller innehålla \ : * ? { "\"" } < > |.
sidebar-err-outside = Det ligger utanför den öppna mappen.
sidebar-err-rename = Det gick inte att byta namn på { $name }: { $reason }. Inget ändrades.
sidebar-err-create = Det gick inte att skapa { $name }: { $reason }. Inget ändrades.
sidebar-err-trash = { $name } kunde inte flyttas till { $bin }: { $reason }. Den togs inte bort.
sidebar-renamed = Bytte namn: { $name }
sidebar-created = Skapade: { $name }
file-rename = Byt namn på fil
goto-anything-no-folder = Spara filen eller öppna en mapp för att lista dess filer.

language-open-folder = Öppna mappen med språkdefinitioner
language-folder-failed = Mappen med språkdefinitioner kunde inte öppnas: { $reason }
language-loaded = Språket ”{ $name }” har lästs in.
language-error-line = { $file }, rad { $line }: { $reason }
language-error-format = förväntade nyckel = värde
language-error-key = okänd nyckel ”{ $key }”
language-error-value = ”{ $key }” har ett värde som inte är tillåtet
language-error-limit = ”{ $key }” har fler än { $max } poster
language-error-name = { $file }: namnet saknas eller används redan av ett annat språk
language-error-size = { $file } är större än { $max } kB
language-error-read = { $file } kunde inte läsas: { $reason }
language-error-encoding = { $file } är inte UTF-8-text
language-error-too-many = { $file } lästes inte: bara de första { $max } språkfilerna läses
language-error-skipped = { $error }. Filen lästes inte in; andra språk fungerar fortfarande. Rätta den och spara igen.

language-pick-hint = Skriv för att filtrera syntaxspråk
theme-error-line = { $file }, rad { $line }: { $reason }
theme-error-format = förväntade nyckel = värde
theme-error-key = okänd nyckel ”{ $key }”
theme-error-color = ”{ $key }” är inte en #RRGGBB-färg
theme-error-style = ”{ $key }” kan efter färgen bara följas av bold, italic eller underline
theme-error-name = { $file }: namnet saknas
theme-error-size = { $file } är större än { $max } kB
theme-error-encoding = { $file } är inte UTF-8-text
theme-error-read = { $file } kunde inte läsas: { $reason }
theme-error-too-many = { $file } lästes inte: bara de första { $max } temafilerna läses
theme-error-kept = { $error }. Temat behåller sitt nuvarande utseende; rätta filen och spara igen.
theme-file-missing = Temafilen saknas eller är tom. Temat behåller sitt nuvarande utseende; återställ filen och spara den.
theme-contrast-low = Låg kontrast: ”{ $key }” på ”{ $background }” är { $ratio }:1. Minst { $needed }:1 rekommenderas.

file-print = Skriv ut…
file-export-pdf = Exportera som PDF…
print-line-numbers = Radnummer
print-syntax-colors = Syntaxfärger
print-header-footer = Sidhuvud och sidfot
print-range = Text att skriva ut
print-range-all = All text
print-range-selection = Markering
print-markdown-label = Markdown:
print-markdown = Markdown
print-markdown-source = Källa
print-markdown-preview = Förhandsvisning
print-page-of = Sida { $page } av { $pages }
print-preparing = Förbereder { $name } för utskrift
print-failed = { $name } skrevs inte ut. Din text är oförändrad.
print-quit-waiting = Text³ avslutas när { $name } har skickats till skrivaren. Avsluta igen för att avsluta nu.
print-quit-waiting-export = Text³ avslutas när { $pdf } har sparats. Avsluta igen för att avsluta nu utan den.
pdf-export-title = Exportera som PDF
pdf-export-button = Exportera
pdf-export-selection = Endast markering
pdf-exporting = Exporterar { $pdf }. Tryck på Esc för att stoppa.
pdf-exported = { $pdf } har exporterats
pdf-export-failed = { $pdf } sparades inte: { $reason }. Din text är oförändrad. Välj en annan plats och försök igen.
pdf-export-tab-closed = { $pdf } exporterades inte: fliken stängdes.
pdf-reason-denied = du får inte spara i den mappen
pdf-reason-full = disken är full
pdf-reason-no-printer = skrivaren ”Microsoft Print to PDF” är avstängd i Windows-funktioner eller inte installerad
pdf-reason-printer = skrivaren ”Microsoft Print to PDF” rapporterade ett problem med jobbet
pdf-reason-other = systemet kunde inte skriva PDF-filen
pdf-reason-open = den filen är öppen i Text³
pdf-export-in-use = { $pdf } används av en annan app och ersattes därför inte. Den nya PDF-filen är { $kept }.
pdf-export-appeared = En fil med namnet { $pdf } dök upp under exporten och ersattes därför inte. Den nya PDF-filen är { $kept }.
goto-anything-moved = Det här kortkommandot skriver nu ut. Gå till vad som helst är { $shortcut }.
macos-local-network-usage = Låter utskriftsdialogen hitta skrivare i ditt lokala nätverk. Text³ använder det inte till något annat.

# Toolbar (#548)
view-toolbar = Verktygsfält
menu-show = Visa eller dölj
settings-tab-toolbar = Verktygsfält
settings-toolbar-show = Visa verktygsfältet
settings-toolbar-items = Objekt i verktygsfältet
settings-toolbar-move-up = Flytta upp
settings-toolbar-move-down = Flytta ned
settings-toolbar-remove = Ta bort
settings-toolbar-add-command = Lägg till kommando…
settings-toolbar-add-separator = Lägg till avgränsare
settings-toolbar-reset = Återställ standard
settings-toolbar-hint = Kommandon läggs till efter det markerade objektet. Dra objekt för att ändra ordning.
settings-toolbar-separator = Avgränsare
settings-toolbar-empty = Verktygsfältet har inga objekt. Lägg till ett kommando eller återställ standard.
settings-toolbar-moved = { $command }, position { $position } av { $count }
toolbar-customize = Anpassa verktygsfält…
toolbar-hide = Dölj verktygsfält
toolbar-remove-item = Ta bort från verktygsfältet
toolbar-more = Fler kommandon i verktygsfältet
a11y-toolbar = Verktygsfält
palette-add-to-toolbar = Välj ett kommando att lägga till i verktygsfältet
palette-on-toolbar = I verktygsfältet

# Toolbar appearance (#780)
toolbar-display = Visa
toolbar-icons-only = Endast ikoner
toolbar-icons-text = Ikoner och text
toolbar-text-only = Endast text
toolbar-icon-size = Ikonstorlek
toolbar-icon-small = Liten
toolbar-icon-large = Stor
toolbar-change-icon = Byt ikon…
toolbar-reset-icon = Återställ ikon

# Change marks against the committed version (#466)
tools-compare-committed = Jämför med incheckad version
compare-committed-label = Incheckad version
edit-next-change = Nästa ändring
edit-prev-change = Föregående ändring
edit-stage-change = Köa ändring
edit-discard-change = Kassera ändring
change-staged = Ändring { $index } av { $total } köad.
change-staged-unsaved = Ändring { $index } av { $total } köad från texten i editorn (inte sparad ännu).
change-discarded = Ändring { $index } av { $total } kasserad.
change-already-staged = Ändring { $index } är redan köad.
change-none-here = Det finns ingen ändring vid markören.
change-err-no-git = Git hittades inte. Inget ändrades.
change-err-locked = Git är upptaget med en annan åtgärd (index.lock). Försök igen om en stund.
change-err-conflict = Filen har sammanfogningskonflikter. Lös dem först.
change-err-failed = Ändringen kunde inte köas: { $reason }. Din text är oförändrad.
change-err-encoding = Bara UTF-8-filer kan köas. Inget ändrades.
settings-change-marks = Markera ändrade rader i marginalen
change-added = Ändring { $index } av { $total }, { $count ->
    [1] rad { $first }
   *[other] rader { $first } till { $last }
    }, tillagd
change-changed = Ändring { $index } av { $total }, { $count ->
    [1] rad { $first }
   *[other] rader { $first } till { $last }
    }, ändrad
change-deleted = Ändring { $index } av { $total }, borttaget före rad { $line }
change-deleted-end = Ändring { $index } av { $total }, borttaget i slutet
change-none = Inga ändringar sedan senaste incheckningen.
change-not-committed = Den här filen har ingen incheckad version.
change-too-large = Filen är för stor för ändringsmarkeringar.
compare-committed-unavailable = Det gick inte att starta läsningen av den committade versionen.
change-tip-added = Tillagd rad
change-tip-changed = Ändrad rad
change-tip-deleted = Borttagna rader ovanför
settings-keymode = Tangentläge
settings-keymode-standard = Standard
settings-keymode-vim = Vim
view-vim-mode = Vim-tangenter
vim-mode-normal = NORMAL
vim-mode-insert = INFOGA
vim-mode-visual = VISUELLT
vim-mode-visual-line = VISUELL RAD
vim-announce-normal = Normalläge
vim-announce-insert = Infogningsläge
vim-announce-visual = Visuellt läge
vim-announce-visual-line = Visuellt radläge
vim-too-large = Det antalet skulle ge för mycket text. Ingenting ändrades.
vim-label-search = Sök
vim-label-search-back = Sök bakåt
vim-label-command = Kommandorad
vim-not-found = Mönstret hittades inte: { $pattern }
vim-no-search = Ingen tidigare sökning
vim-not-a-command = Inte ett Text³-kommando: { $text }
vim-press-esc = Ingenting ändrades. Tryck på Esc för att fortsätta.
vim-macro-not-kept = Makrot { $name } spelades inte in: musen, menyer och sökningar kan inte spelas upp.
vim-macro-none-yet = Det finns inget makro att upprepa.
vim-macro-missing = Det finns inget makro { $name }.
vim-macro-ended = Makrot stoppades: det tog för lång tid eller skapade för mycket text. Ångra tar tillbaka allt.

# Extension packages, data only (#942). A package is a folder in the
# extensions folder; “package” and “extension” mean that, not a software
# update or a spelling dictionary.
extensions-open-folder = Öppna tilläggsmappen
extensions-folder-failed = Tilläggsmappen kunde inte öppnas: { $reason }
menu-extensions = Tillägg
extensions-install-folder = Installera tillägg från mapp…
extensions-install-file = Installera tillägg från fil…
extensions-file-filter = Tilläggsarkiv
extensions-manage = Hantera tillägg…
extensions-use = Använd tillägg
extensions-none = Inga tillägg är installerade.
extension-not-loaded = Inte inläst: { $reason }
extension-remove = Ta bort…
extension-remove-name = Ta bort ”{ $name }”…
extension-install-title = Installera ”{ $name }”?
extension-replace-title = Ersätt ”{ $name }”?
extension-install-version = Version { $version }
extension-install-author = Upphovsperson: { $author }
extension-install-description = Beskrivning: { $description }
extension-install-contents = Språk: { $languages }, teman: { $themes }, recept: { $recipes }
extension-install-data-only = Innehåller bara data. Ingen kod körs.
extension-install-commands = Kommandon: { $names }
extension-command-name = ”{ $name }”
extension-code-unavailable = Den här versionen av Text³ kör inte kod från tillägg, så kommandona är inte tillgängliga.
extension-install-hash = SHA-256
extension-replace-installed = Installerad: version { $version }
extension-replace-new = Ny: version { $version }
extension-replace-note = De installerade filerna tas bort.
extension-replace-unreadable = Den installerade versionen kan inte läsas.
extension-install-confirm = Installera
extension-replace-confirm = Ersätt
extension-installed = Tillägget installerades: { $name }
extension-preparing = Kontrollerar tillägget…
extension-same = Det här tillägget är redan installerat.
extension-install-failed = Inte installerat: { $reason }. Ingenting ändrades.
extension-error-archive = arkivet är skadat eller kan inte läsas
extension-error-entry = ”{ $file }” har en otillåten sökväg
extension-error-duplicate = ”{ $file }” förekommer två gånger
extension-error-archive-size = arkivet innehåller för mycket data när det packas upp
extension-error-write = filerna kunde inte skrivas
extension-error-changed = det installerade tillägget ändrades efter att dialogrutan visades
extension-error-read = filerna kunde inte läsas
extension-what-mb = MB
extension-error-package = { $package }: { $reason }
extension-error-manifest = package.toml saknas eller är ogiltig
extension-error-id = mappnamnet får bara använda a-z, 0-9 och ”-”, högst 32 tecken
extension-error-file-id = filnamnet får bara använda a-z, 0-9 och ”-”, högst 32 tecken
extension-error-limit = fler än { $max } { $what }
extension-what-packages = paket
extension-what-files = filer
extension-error-link = ”{ $file }” är en länk; länkar följs inte
extension-error-recipe = { $file } är inte UTF-8-text på högst { $max } kB
extension-error-module = { $file } saknas eller är större än { $max } MB
extension-error-wasm = { $file } är inte en WebAssembly-modul
extension-error-api = package.toml begär ett ”api” som den här versionen av Text³ inte har
extension-error-commands = kommandon kräver ”api = 1”, nycklarna ”command.1” till ”command.16”, var och en med ett namn på 1 till 40 tecken utan citattecken, och filen { $file }
extension-error-clash = ”{ $name }” används redan; den här lästes inte in
extension-error-claimed = ”{ $name }” använder filtyper som ett inbyggt språk redan hanterar; den här lästes inte in
extension-error-more = och { $count } problem till
tools-run-extension-command = Kör tilläggskommando…
extension-command-entry = Tillägget ”{ $package }”: { $command }
extension-command-hint = Välj ett tilläggskommando
extension-command-none = Inga tilläggskommandon. Installera ett tillägg som har sådana.
extension-command-done = { $name } är klart.
extension-command-failed = { $name } kördes inte: { $reason }. Din text ändrades inte.
extension-command-message = { $name } ändrade ingenting. Meddelande från tillägget: { $message }
extension-command-stale = Fliken eller texten ändrades medan { $name } kördes. Din text ändrades inte.
extension-command-dialog = En dialogruta var öppen när { $name } blev klar. Din text ändrades inte.
extension-reason-limit = det kräver mer tid eller minne än ett tillägg får använda
extension-reason-input = texten är större än { $max } MB
extension-reason-result = resultatet är för stort
extension-reason-code = koden kunde inte köras
extension-reason-changed = filerna har ändrats; välj kommandot igen
extension-reason-encoding = den här filen är inte UTF-8
extension-reason-cancelled = det avbröts
extension-reason-gone = tillägget stängdes av eller togs bort
extension-turned-off = Tillägget ”{ $name }” stängdes av efter att ha nått en gräns tre gånger. Du kan slå på det i Inställningar › Tillägg.
extension-install-code = Det innehåller kod: { $count ->
        [one] 1 textkommando
       *[other] { $count } textkommandon
    }. Koden får bara texten du kör den på och några uppgifter om den (språk, radslut, tabbredd). Den har ingen åtkomst till dina filer eller nätverket.
extension-what-recipe-mb = MB receptfiler

settings-icons = Ikoner
settings-icons-default = Text³ (standard)
icon-pack-error-size = Ikonpaketet ”{ $name }” är större än { $max } KB; de inbyggda ikonerna används
icon-pack-error-encoding = Ikonpaketet ”{ $name }” är inte UTF-8-text; de inbyggda ikonerna används
icon-pack-error-read = Ikonpaketet ”{ $name }” kunde inte läsas: { $reason }
icon-pack-skipped = Ikonpaketet ”{ $name }”: { $count } används inte, de inbyggda ikonerna ritas i stället. Första problemet på rad { $line }: { $reason }
icon-pack-why-syntax = förstods inte
icon-pack-why-range = ett tal ligger utanför -2 till 18 (cirkelradie 0,1 till 10)
icon-pack-why-size = för många segment eller punkter
icon-pack-why-duplicate = ikonen är definierad två gånger
icon-pack-why-many = bara de första 200 ikonerna läses

# Recipes (#956)
menu-recipes = Recept
tools-run-recipe = Kör recept…
tools-open-recipes-folder = Öppna receptmappen
recipe-palette-entry = Recept: { $name }
recipe-pick-hint = Välj ett recept att köra
recipe-pick-none = Inga recept ännu. Lägg .t3recipe.json-filer i receptmappen (Verktyg › Recept › Öppna receptmappen).
recipe-error-step-failed = Steg { $n } ({ $action }) kunde inte köras: { $reason }. Din text ändrades inte.
recipe-error-unknown-step = Det här receptet använder en åtgärd som Text³ saknar ({ $id }). Det kördes inte.
recipe-error-invalid = Den här receptfilen är inte giltig. Din text ändrades inte.
recipe-cancelled = Receptet avbröts. Din text ändrades inte.
recipe-done = Receptet är klart. Steg: { $count }. Ångra återställer det.
recipe-stale = Texten ändrades medan receptet kördes. Din text ändrades inte.
recipe-reason-too-large = resultatet är större än 64 MB
recipe-running = Kör { $name }…
recipe-preview-title = Förhandsvisning: { $name }
recipe-preview-confirm = Använd recept
recipe-folder-failed = Receptmappen kunde inte öppnas: { $reason }
recipe-loading = Letar efter recept…
recipe-error-crashed = Receptet stoppade oväntat. Din text ändrades inte.
recipe-example-tidy-lines = Städa rader
recipe-example-unique-sorted = Unika sorterade rader
recipe-example-base64-json = Avkoda Base64 till läsbar JSON
recipe-example-json-url = Minimera JSON för en URL
recipe-example-spaces-lf = Blanksteg och LF
recipe-example-label = { $name } (exempel)
tools-copy-example-recipe = Kopiera exempelrecept…
recipe-copy-hint = Välj ett exempel att kopiera
recipe-copied = Kopierat till dina recept: { $name }
recipe-copy-failed = Exemplet kunde inte kopieras: { $reason }
tools-save-recipe = Spara senaste åtgärder som recept…
recipe-save-hint = Receptets namn
recipe-save-note = Steg: { $steps }. Ett eget recept med samma namn ersätts.
recipe-save-empty = Inget att spara. Använd först en åtgärd i Verktyg, till exempel Sortera rader.
recipe-save-too-long = Högst { $max } åtgärder kan sparas. Inget sparades.
recipe-save-full = Högst { $max } recept kan sparas. Ta bort ett först.
recipe-saved = Receptet sparades: { $name }
recipe-save-failed = Receptet kunde inte sparas: { $reason }
tools-new-recipe = Nytt recept…
tools-edit-recipe = Redigera recept…
recipe-editor-title = Receptredigerare
recipe-edit-hint = Välj ett recept att redigera
recipe-steps = Steg
recipe-add-step = Lägg till steg…
recipe-no-steps = Inga steg ännu. Lägg till ett steg.
recipe-step-remove-empty = Ta bort tomma rader
recipe-step-reverse = Vänd radernas ordning
recipe-name-taken = Det finns redan ett recept med det här namnet.
settings-editor-example-recipes = Visa exempelrecept
save-cut-title = { $name } sparades inte klart
save-cut-incomplete = Filen kan vara ofullständig.
save-cut-missing = Filen finns inte längre på disken.
save-cut-unchecked = Text³ kan inte läsa filen nu, så den kan vara ofullständig.
save-cut-kept = Text³ har behållit en kopia av texten som fanns före den sparningen ({ $date }).
save-cut-newer = Din nyare osparade text har också återställts, i fliken för den här filen.
save-cut-stays = Kopian finns kvar tills du raderar den.
save-cut-bad-copy = Text³ kan inte läsa kopian av den tidigare texten.
save-cut-open = Öppna gammal text
save-cut-later = Senare
save-cut-delete = Radera gammal text
save-cut-tab = { $name } (gammal text)
save-cut-conflict-body = Den senaste sparningen av den här filen blev inte klar. Om du skriver över ersätts det som finns i den nu.
save-cut-delete-failed = Det gick inte att radera den gamla texten: { $reason }
error-file-dialog-unavailable = Ingen fildialog hittades. Installera xdg-desktop-portal-gtk eller zenity; dina ändringar är fortfarande öppna.
