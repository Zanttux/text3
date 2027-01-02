# Machine translation by Claude (AI); review by a native speaker required before release.
app-name = Text³
menu-file = Fil
file-open = Åpne…
file-save = Lagre
status-tabs = { $count ->
    [one] Én fane
   *[other] { $count } faner
    }
error-open = Kunne ikke åpne { $name }.
menu-edit = Rediger
file-new = Ny fane
file-save-as = Lagre som…
edit-undo = Angre
edit-redo = Gjør om
edit-select-all = Merk alt
untitled = Uten navn
window-title = { $dirty ->
    [yes] ● { $name } — Text³
   *[no] { $name } — Text³
    }
status-position = Linje { $line }, kol. { $column }
status-selections = { $count ->
    [one] 1 markering
   *[other] { $count } markeringer
    }
status-saved = Lagret { $name }
encoding-utf8 = UTF-8
encoding-utf8-bom = UTF-8 med BOM
encoding-utf16le = UTF-16 LE
encoding-utf16be = UTF-16 BE
line-ending-lf = LF
line-ending-crlf = CRLF
line-ending-cr = CR
line-ending-mixed = Blandede linjeskift
editor-accessible-name = Tekstredigeringsprogram
button-save = Lagre
button-dont-save = Ikke lagre
button-cancel = Avbryt
button-apply = Bruk
button-ok = OK
button-overwrite = Overskriv
button-save-as = Lagre som…
dialog-unsaved-title = Vil du lagre endringene i { $name }?
dialog-unsaved-body = Endringene går tapt hvis du ikke lagrer dem.
dialog-conflict-title = { $name } er endret på disken
dialog-conflict-body = Et annet program endret denne filen etter at du åpnet den. Overskriving erstatter disse endringene.
dialog-readonly-title = { $name } er skrivebeskyttet
dialog-readonly-body = Lagre i stedet en kopi under et annet navn.
error-open-encoding = { $name } er ikke UTF-8- eller UTF-16-tekst. Filen ble ikke åpnet, så innholdet er uendret. Bruk Fil > Åpne på nytt med koding for å velge koding.
error-save = Kunne ikke lagre { $name }: { $reason }
menu-window = Vindu
edit-cut = Klipp ut
edit-copy = Kopier
edit-paste = Lim inn
app-quit = Avslutt Text³
app-hide = Skjul Text³
app-hide-others = Skjul andre
app-show-all = Vis alle
window-minimize = Minimer
window-zoom = Zoom
status-recovered = Gjenopprettet ulagrede endringer fra forrige økt
status-recovery-failed = Kunne ikke lagre en gjenopprettingskopi: { $reason }
status-hot-exit-failed = Kunne ikke ta vare på ulagrede endringer til neste oppstart ({ $reason }); spør i stedet.
status-hot-exit-too-large = { $name } er for stor til å tas vare på til neste oppstart; spør i stedet.
end-session-saving = Tar vare på ulagrede endringer til neste oppstart
quit-waiting-unsaved = Text³ avslutter når de ulagrede endringene er tatt vare på til neste oppstart.
quit-waiting-history = Text³ avslutter når { $name } er i lokal historikk. Avslutt igjen for å avslutte nå.
quit-waiting-history-clear = Text³ avslutter når den lokale historikken er tømt. Avslutt igjen for å avslutte nå.
status-restored-changed = { $name } ble endret på disken etter at de ulagrede endringene dine ble tatt vare på. Teksten din er i fanen; filen er ikke rørt.
status-restored-missing = { $name } finnes ikke lenger på disken. Den ulagrede teksten er tatt vare på i fanen; lagring oppretter filen på nytt.
edit-duplicate-line = Dupliser linje
edit-delete-line = Slett linje
edit-join-lines = Slå sammen linjer
edit-move-line-up = Flytt linje opp
edit-move-line-down = Flytt linje ned
file-close-tab = Lukk fane
file-reopen-tab = Åpne lukket fane på nytt
window-next-tab = Neste fane
window-prev-tab = Forrige fane
tab-close = Lukk fane
tab-missing-on-disk = Ikke funnet på disken
tab-read-only = Skrivebeskyttet
# Tooltip and accessible name of the arrow buttons at the left of the tab row.
# They scroll the row; they do not switch to another tab.
tabs-scroll-left = Rull faner til venstre
tabs-scroll-right = Rull faner til høyre
edit-find = Søk…
edit-find-next = Søk etter neste
edit-find-prev = Søk etter forrige
edit-replace = Erstatt…
find-placeholder = Søk
replace-placeholder = Erstatt med
find-match-case = Skill mellom store og små bokstaver
find-whole-word = Hele ord
find-regex = Regulært uttrykk
find-no-results = Ingen treff
find-count = { $total ->
    [one] 1 treff
   *[other] { $total } treff
    }
find-count-current = { $current } av { $total }
find-prev = Forrige treff
find-next = Neste treff
find-close = Lukk søk
folder-close = Lukk mappesøk
replace-one = Erstatt
replace-all = Erstatt alle
status-replaced = { $count ->
    [one] Erstattet 1 treff
   *[other] Erstattet { $count } treff
    }
language-plain = Ren tekst
menu-view = Vis
app-settings = Innstillinger…
menu-zoom = Zoom
view-zoom-in = Zoom inn
view-zoom-out = Zoom ut
view-zoom-reset = Faktisk størrelse
settings-title = Innstillinger
settings-font-size = Skriftstørrelse
settings-font-size-value = { $size } pkt.
settings-tab-width = Tabulatorbredde
settings-insert-spaces = Sett inn mellomrom ved trykk på Tab
settings-theme = Tema
settings-theme-system = Følg systemet
settings-theme-system-detail = Følger systemets innstillinger for lys, mørk og høy kontrast.
settings-theme-open-folder = Åpne temamappen
settings-theme-import = Importer tema…
settings-theme-import-hint = Velg en TextMate .tmTheme eller et VS Code-fargetema (.json). Det konverteres én gang til en .theme-fil i temamappen.
settings-theme-import-done = Importert som { $file }. Farger: { $colours }. Ubrukte innstillinger: { $dropped }.
settings-theme-import-failed = Kunne ikke importere { $name }: { $reason }
settings-theme-import-too-large = Filen er større enn 1 MiB.
settings-theme-import-invalid = Filen er verken en TextMate .tmTheme eller et VS Code-fargetema.
settings-theme-import-no-colours = Temaet har ingen farger som Text³ kan bruke.
settings-theme-import-no-folder = Det finnes ingen innstillingsmappe.
# Settings › Appearance check box. The arrows scroll the row of open-file tabs sideways.
settings-tab-scroll-arrows = Vis piler for å rulle fanene
settings-tab-scroll-arrows-detail = Pilene vises til venstre for fanene når ikke alle faner får plass.
settings-theme-folder-failed = Temamappen kunne ikke åpnes: { $reason }
settings-theme-light = Lyst
settings-theme-dark = Mørkt
settings-restore-session = Åpne filer fra forrige økt på nytt
settings-hot-exit = Husk ulagrede endringer ved avslutning
settings-hot-exit-detail = Avslutt uten å bli spurt om hver ulagrede fane. Ulagrede faner og faner uten navn kommer tilbake med teksten sin ved neste oppstart, også når åpning av filer fra forrige økt er slått av. Lukking av én enkelt fane spør fortsatt.
settings-auto-save = Lagre filer automatisk
settings-auto-save-detail = Lagrer en fil som allerede har et navn, når du forlater fanen eller vinduet, og etter en kort pause i skrivingen. En fil som er endret på disken, erstattes aldri.
settings-language = Språk
settings-language-system = Følg systemet
settings-language-note = Språkendringer trer i kraft når Text³ startes på nytt.
settings-save-failed = Kunne ikke lagre innstillingene: { $reason }
tools-export-settings = Eksporter innstillinger…
tools-import-settings = Importer innstillinger…
settings-file-filter = Text³-innstillinger
settings-exported = Innstillinger eksportert.
settings-exported-macros = Innstillinger eksportert. Makroer inneholder teksten som ble skrevet under opptaket.
settings-export-failed = Innstillinger ikke eksportert: { $reason }
settings-import-failed = Innstillinger ikke importert: { $reason }
settings-import-other = filen er skadet eller er ikke en eksportert innstillingsfil
settings-import-newer = filen er eksportert fra en nyere versjon av Text³
settings-import-macros-full = det ville blitt for mange makroer
settings-import-same = Disse innstillingene er allerede i bruk.
settings-import-title = Importere innstillinger?
settings-import-button = Importer
settings-import-changes = Innstillinger som endres: { $count }
settings-import-change = { $name }: { $old } → { $new }
settings-import-more = og { $count } til
settings-import-shortcuts = Snarveier som endres: { $count }
settings-import-themes = Temaer: { $added } legges til, { $replaced } erstattes
settings-import-languages = Språk: { $added } legges til, { $replaced } erstattes
settings-import-recipes = Oppskrifter: { $added } legges til, { $replaced } erstattes
settings-import-macros = Makroer: { $added } legges til, { $replaced } erstattes
settings-import-note = Ingenting slettes. Den inneholder bare data. Ingen kode kjøres.
settings-import-backup = De nåværende innstillingene lagres først som { $file }. Importer den filen for å gå tilbake. Elementer som ble lagt til, blir værende.
settings-import-no-backup = de nåværende innstillingene kunne ikke lagres først: { $reason }
settings-import-left = { $reason }. Allerede endret: { $items }
settings-imported = Innstillinger importert.
settings-value-on = På
settings-value-off = Av
view-command-palette = Kommandopalett…
palette-placeholder = Skriv inn en kommando
view-markdown-source = Markdown-kilde
view-markdown-split = Markdown-kilde og forhåndsvisning
view-markdown-preview = Markdown-forhåndsvisning
preview-too-large = Dokumentet er for stort til å forhåndsvises.
preview-mermaid-unsupported-type = Diagramtypen støttes ikke; kilden vises.
preview-mermaid-unsupported-syntax = Diagrammet bruker syntaks som ikke kan tegnes; kilden vises.
preview-mermaid-too-large = Diagrammet er for stort til å tegnes; kilden vises.
menu-tools = Verktøy
menu-encoding = Tegnkoding
menu-format = Formater og valider
menu-clean-lines = Sorter og rydd linjer
menu-case = Endre store/små bokstaver
menu-convert = Konverter
menu-line-endings = Linjeskift
menu-indentation = Innrykk
menu-compare = Sammenlign
menu-macros = Makroer
menu-folding = Bretting
menu-panes = Ruter
menu-lines = Linjer
menu-cursors = Flere markører
menu-record-macro = Ta opp makro
menu-stop-macro = Stopp opptak av makro
menu-line-ending-lf = LF (Unix/macOS)
menu-line-ending-crlf = CRLF (Windows)
tools-json-validate = Valider JSON
tools-json-format = Formater JSON
tools-json-minify = Minimer JSON
tools-sort-lines = Sorter linjer
tools-sort-lines-desc = Sorter linjer synkende
tools-sort-lines-natural = Sorter linjer i naturlig rekkefølge
tools-sort-lines-ignoring-case = Sorter linjer uten å skille mellom store og små bokstaver
tools-unique-lines = Fjern dupliserte linjer
tools-trim-trailing = Fjern etterfølgende mellomrom
tools-upper-case = Store bokstaver
tools-lower-case = Små bokstaver
tools-title-case = Stor forbokstav
# The next five are written in the style they name, in every language.
tools-camel-case = camelCase
tools-pascal-case = PascalCase
tools-snake-case = snake_case
tools-kebab-case = kebab-case
tools-constant-case = CONSTANT_CASE
tools-base64-encode = Base64-koding
tools-base64-decode = Base64-dekoding
tools-url-encode = URL-koding
tools-url-decode = URL-dekoding
tools-timestamp-utc = Konverter tidsstempel (UTC)
tools-timestamp-local = Konverter tidsstempel (lokal)
tools-uuid-insert = Sett inn UUID
tools-base64-error = Ugyldig Base64: uventet tegn på posisjon { $position }
tools-base64-not-text = Dekodet Base64 er ikke gyldig UTF-8-tekst
tools-url-error = Ugyldig prosentkoding på posisjon { $position }
tools-timestamp-error = Ikke et Unix-tidsstempel eller en ISO 8601-dato
tools-convert-partial = { $count ->
    [one] 1 markering kunne ikke konverteres; ingenting er endret
   *[other] { $count } markeringer kunne ikke konverteres; ingenting er endret
}
tools-too-large = Markeringen er for stor til å konverteres (grense 10 MB)
tools-timestamp-done = Konvertert med { $zone }
tools-zone-local = lokal tid (UTC{ $offset })
tools-to-lf = Konverter linjeskift til LF
tools-to-crlf = Konverter linjeskift til CRLF
tools-indent-default = Bruk standard innrykk
tools-indent-spaces = Rykk inn med mellomrom
tools-indent-tabs = Rykk inn med tabulatorer
tools-indent-width-2 = Tabulatorbredde: 2
tools-indent-width-4 = Tabulatorbredde: 4
tools-indent-width-8 = Tabulatorbredde: 8
tools-indent-to-spaces = Konverter innrykk til mellomrom
tools-indent-to-tabs = Konverter innrykk til tabulatorer
tools-indent-settings = Innstillinger for innrykk…
tools-choose-language = Velg syntaksspråk…
tools-open-link = Åpne lenke…
tools-json-valid = JSON er gyldig
tools-done = Ferdig. Angre tilbakestiller endringen.
tools-no-change = Ingenting å endre
tools-json-error = Ugyldig JSON på linje { $line }, kolonne { $column }: { $reason }
json-reason-unterminated-string = uavsluttet streng
json-reason-invalid-u-escape = ugyldig \u-escape
json-reason-invalid-escape = ugyldig escape-sekvens
json-reason-control-character-in-string = kontrolltegn i streng
json-reason-invalid-number = ugyldig tall
json-reason-unexpected-character = uventet tegn
json-reason-unexpected-content-after-the-value = uventet innhold etter verdien
json-reason-unexpected-comma = uventet komma
json-reason-expected-a-string-key = forventet en strengnøkkel
json-reason-expected = forventet ':'
json-reason-expected-or-a-closing-bracket = forventet ',' eller en avsluttende parentes
json-reason-expected-a-value = forventet en verdi
json-reason-empty-document = tomt dokument
json-reason-unexpected-end-of-input = uventet slutt på inndata
json-reason-too-deeply-nested-to-format = for dypt nestet til å formateres
tools-compare = Sammenlign med…
compare-need-two = Åpne en annen fane å sammenligne med.
compare-pick-placeholder = Sammenlign { $name } med
compare-count = { $count ->
    [0] Ingen forskjeller
    [one] 1 endring
   *[other] { $count } endringer
    }
compare-to-left = Kopier denne endringen til venstre
compare-to-right = Kopier denne endringen til høyre
compare-stale = Et dokument ble endret under sammenligningen. Sammenligningen er oppdatert; prøv igjen.
view-structured = Strukturert visning (CSV, JSON, XML, YAML)
csv-delimiter = Skilletegn
csv-delimiter-comma = Komma
csv-delimiter-semicolon = Semikolon
csv-delimiter-tab = Tabulator
csv-delimiter-pipe = Loddrett strek
csv-rows = { $count ->
    [one] 1 rad
   *[other] { $count } rader
    }
csv-unterminated = Uavsluttet anførselstegn som starter på linje { $line }
csv-truncated = Viser de første 200 000 radene
csv-edit-cell = Rediger celle
csv-insert-row-below = Sett inn rad under
csv-delete-row = Slett rad
csv-read-only = Skrivebeskyttet fil: rutenettet kan ikke redigeres
json-more = … { $count } til
json-edit-value = Rediger verdi
json-rename-key = Gi nøkkel nytt navn
json-add-after = Legg til etter
json-add-inside = Legg til inni
json-delete-node = Slett
json-read-only = Skrivebeskyttet fil: treet kan ikke redigeres
json-invalid-value = Ikke en gyldig JSON-verdi
json-duplicate-key = Objektet har allerede en nøkkel med dette navnet
xml-edit-value = Rediger verdi
xml-edit-text = Rediger tekst
xml-rename = Gi nytt navn
xml-add-attribute = Legg til attributt
xml-add-child = Legg til underelement
xml-add-after = Legg til etter
xml-delete = Slett
xml-invalid-name = Ikke et gyldig XML-navn
xml-duplicate-attribute = Elementet har allerede et attributt med dette navnet
xml-not-well-formed = Endringen ville gjøre XML-en ugyldig
yaml-not-preserved = Endringen ville påvirke andre deler av YAML-filen
yaml-key-too-long = En nøkkel kan være høyst 1024 tegn lang
yaml-read-only-flow = Flytstil (skrevet innenfor klammer) kan ikke redigeres i treet ennå
yaml-read-only-anchor = Verdier med anker (&) kan ikke redigeres i treet
yaml-read-only-tag = Verdier med tagg (!) kan ikke redigeres i treet
yaml-read-only-alias = Alias (*) kan ikke redigeres i treet
yaml-read-only-block-scalar = Tekstblokker (| eller >) kan ikke redigeres i treet ennå
yaml-read-only-complex-key = Komplekse nøkler kan ikke redigeres i treet
yaml-read-only-document = Bare det første dokumentet kan redigeres i treet
yaml-read-only-layout = Oppføringen deler linjer med annet innhold og kan derfor ikke endres her
yaml-read-only-only-child = Den eneste oppføringen kan ikke fjernes
dialog-open-link-title = Vil du åpne denne lenken i nettleseren?
dialog-open-mail-title = Vil du åpne denne adressen i e-postprogrammet?
dialog-open-link-host = Går til: { $host }
button-open = Åpne
link-blocked = Denne typen lenke åpnes ikke av sikkerhetshensyn.
open-link-none = Det er ingen nett- eller e-postadresse ved markøren.
link-not-found = Fant ikke den lenkede filen: { $target }
enc-windows-1252 = Vesteuropeisk
enc-iso-8859-15 = Vesteuropeisk
enc-windows-1250 = Sentraleuropeisk
enc-iso-8859-2 = Sentraleuropeisk
enc-windows-1251 = Kyrillisk
enc-koi8-r = Kyrillisk
enc-windows-1253 = Gresk
enc-windows-1254 = Tyrkisk
enc-windows-1255 = Hebraisk
enc-windows-1256 = Arabisk
enc-windows-1257 = Baltisk
enc-windows-874 = Thai
enc-shift_jis = Japansk
enc-euc-jp = Japansk
enc-gb18030 = Kinesisk, forenklet
enc-big5 = Kinesisk, tradisjonell
enc-euc-kr = Koreansk
file-reopen-encoding = Åpne på nytt med koding…
file-save-encoding = Lagre med koding…
encoding-reopen-title = Åpne på nytt med koding
encoding-save-title = Lagre med koding
encoding-not-exact = Denne kodingen kan ikke åpne filen uten å endre den: { $reason }
encoding-unencodable = «{ $character }» kan ikke lagres som { $encoding }. Velg en annen koding eller endre teksten; ingenting ble skrevet.
encoding-save-first = Lagre eller angre endringene før du åpner på nytt med en annen koding.
image-remote = Eksterne bilder lastes ikke inn.
image-blocked = Bare bilder i dokumentets mappe vises.
image-unsupported = Bildeformatet støttes ikke.
image-too-large = Bildet er for stort til å vises.
image-unreadable = Bildet kunne ikke leses.
settings-theme-high-contrast = Høy kontrast, mørk
settings-theme-high-contrast-light = Høy kontrast, lys
view-fold = Brett sammen
view-unfold = Brett ut
view-unfold-all = Brett ut alle
settings-shortcuts = Hurtigtaster
settings-keymap-preset = Forhåndsinnstilling
settings-keymap-default = Text³
settings-keymap-notepadpp = Notepad++
settings-shortcut-change = Endre
settings-shortcut-reset = Tilbakestill
settings-shortcut-press = Trykk en hurtigtast… (Esc avbryter)
settings-shortcut-moved = Hurtigtasten ble flyttet fra:
edit-find-in-folder = Søk i mappe…
folder-search-placeholder = Søk i mappe
folder-search-ignored = Søk i ignorerte filer
folder-search-ignored-detail = Søker også i det .gitignore nevner, og i byggemapper som target. Skjulte filer hoppes fortsatt over.
folder-search-ignored-count = Ignorerte elementer som ikke er gjennomsøkt: { $count }
folder-search-run = Søk
folder-search-stop = Stopp
folder-search-no-folder = Velg mappe
folder-search-summary = { $count ->
    [one] 1 treff
   *[other] { $count } treff
    } i { $files ->
    [one] 1 fil
   *[other] { $files } filer
    }
app-check-updates = Se etter oppdateringer…
update-checking = Ser etter oppdateringer…
update-up-to-date = Text³ { $version } er den nyeste versjonen.
update-no-releases = Ingen versjoner av Text³ er publisert ennå.
update-failed = Kunne ikke se etter oppdateringer: { $reason }
update-invalid = uventet svar
update-available-title = Text³ { $version } er tilgjengelig
update-available-body = Åpne nedlastingssiden for å hente den. Text³ laster ikke ned eller installerer noe av seg selv.
update-open-page = Åpne nedlastingsside
update-later = Senere
settings-check-updates = Se etter oppdateringer
settings-check-updates-detail = Spør github.com én gang om dagen om den nyeste builden på denne kanalen. Ingenting annet sendes.
first-run-check-updates = Se etter oppdateringer én gang om dagen
first-run-check-updates-detail = Spør github.com om den nyeste utgivelsen. Ingenting annet sendes. Du kan endre dette senere under Innstillinger › Generelt.
first-run-check-updates-nightly-detail = Ser etter nattlige builder, som lages av hver endring og ikke testes som utgivelser. Spør github.com én gang om dagen. Ingenting annet sendes. Du kan endre dette senere under Innstillinger › Generelt.
settings-updates-off = Av
settings-updates-stable = Stabile utgivelser
settings-updates-nightly = Nattlige builder
settings-updates-nightly-detail = Nattlige builder lages av hver endring og testes ikke som utgivelser. Spør github.com én gang om dagen. Ingenting annet sendes.
update-status-available = Text³ { $version } er tilgjengelig
update-status-nightly = En nyere nattlig build er tilgjengelig ({ $date })
update-nightly-title = En nyere nattlig build er tilgjengelig
update-nightly-body = Bygget { $date }. Åpne nedlastingssiden for å hente den. Text³ laster ikke ned eller installerer noe av seg selv.
file-local-history = Lokal historikk…
menu-local-history = Lokal historikk
file-clear-history = Tøm lokal historikk…
history-title = Lokal historikk for { $name }
history-open = Åpne
history-restore = Gjenopprett
history-empty = Ingen lagrede versjoner ennå. En kopi beholdes hver gang du lagrer.
history-unreadable = Denne versjonen kunne ikke leses.
history-just-now = Akkurat nå
history-minutes-ago = { $count ->
    [one] for 1 minutt siden
   *[other] for { $count } minutter siden
    }
history-hours-ago = { $count ->
    [one] for 1 time siden
   *[other] for { $count } timer siden
    }
history-days-ago = { $count ->
    [one] for 1 dag siden
   *[other] for { $count } dager siden
    }
history-purge-title = Slette all lokal historikk?
history-purge-body = Lagrede kopier av alle filer fjernes fra denne datamaskinen. Selve filene endres ikke.
history-purge-confirm = Slett historikk
history-purged = Lokal historikk er slettet.
settings-local-history = Behold lokal historikk for lagrede filer
settings-local-history-detail = Beholder opptil 50 versjoner per fil i 30 dager, kun på denne datamaskinen.
file-open-log = Åpne i loggviser…
log-lines = { $count ->
    [one] 1 linje
   *[other] { $count } linjer
    }
log-indexing = Leser… { $percent } %
log-matches = { $count ->
    [one] 1 samsvarende linje
   *[other] { $count } samsvarende linjer
    }
log-filter-hint = Filtrer linjer
log-bad-pattern = Ugyldig mønster
log-follow = Følg
log-opened-large = { $name } er stor, så den ble åpnet skrivebeskyttet i loggviseren.
tab-pin = Fest fane
tab-unpin = Løsne fane
edit-add-cursor-above = Legg til markør over
edit-add-cursor-below = Legg til markør under
edit-add-cursors-to-line-ends = Legg til markører på slutten av linjene
view-word-wrap = Tekstbryting
view-check-spelling = Kontroller stavemåte
menu-go-to = Gå til
edit-next-spelling-error = Neste stavefeil
edit-prev-spelling-error = Forrige stavefeil
spell-no-suggestions = Ingen forslag
spell-add = Legg til i ordlisten
spell-ignore = Ignorer i dette dokumentet
spell-no-errors = Ingen stavefeil.
spell-dictionary-add-failed = Kunne ikke legge til ordet: { $error }. Lagrede ord er uendret. Kontroller filen med den personlige ordboken, og prøv igjen.
spell-search-paused = Leter fortsatt etter stavefeil. Trykk { $shortcut } igjen for å fortsette.
spell-search-paused-no-shortcut = Leter fortsatt etter stavefeil. Velg { $command } igjen for å fortsette.
spell-misspelled = Feilstavet: { $word }. Forslag: { $suggestions }.
spell-misspelled-no-suggestions = Feilstavet: { $word }. Ingen forslag.
spell-needs-dictionary = Stavekontrollen trenger en Hunspell-ordliste. Installer en for språket ditt (for eksempel hunspell-nb).
spell-needs-windows-language = Stavekontroll krever et Windows-språk med stavekontroll. Legg til et under Innstillinger › Tid og språk › Språk og område.
spell-unavailable = Stavekontroll er ikke tilgjengelig på dette systemet ennå.
settings-spelling-language = Stavespråk
settings-spelling-match = Automatisk (språkene dine)
view-minimap = Minikart
view-invisible-characters = Usynlige tegn
status-invisibles-on = Usynlige tegn vises.
status-invisibles-off = Usynlige tegn er skjult.
view-indent-guides = Innrykkslinjer
status-indent-guides-on = Innrykkslinjer vises.
status-indent-guides-off = Innrykkslinjer er skjult.
view-column-guide = Kolonnelinje
status-wrap-on = Lange linjer brytes nå ved vindusbredden.
status-wrap-off = Lange linjer brytes ikke lenger.
settings-word-wrap = Bryt lange linjer
settings-minimap = Vis minikart
settings-invisibles = Vis usynlige tegn
settings-indent-guides = Vis innrykkslinjer
settings-indent-guides-detail = I kode-, konfigurasjons- og datafiler.
settings-color-swatches = Vis fargeprøver
settings-column-guide = Vis en kolonnelinje
settings-guide-column = Linjens kolonne
settings-suggest-words = Foreslå ord mens du skriver kode
settings-suggest-words-detail = Viser samsvarende ord fra de åpne fanene og språkets nøkkelord etter tre bokstaver. I Markdown og ren tekst bruker du Fullfør ord i Rediger-menyen.
settings-close-pairs = Lukk parenteser og anførselstegn automatisk
settings-close-pairs-detail = I kode-, konfigurasjons- og datafiler. Lukker også HTML- og XML-tagger. Når tekst er valgt, settes en skrevet parentes eller et anførselstegn rundt den.
settings-mark-word = Marker andre forekomster av det valgte ordet
edit-go-to-line = Gå til linje…
edit-go-to-heading = Gå til overskrift…
edit-go-to-matching-bracket = Gå til samsvarende parentes
edit-select-inside-brackets = Merk innholdet mellom parenteser
bracket-no-match = Fant ingen samsvarende parentes.
goto-line-hint = Linje eller linje:kolonne
goto-line-note = { $count ->
    [one] Dokumentet har 1 linje.
   *[other] Dokumentet har { $count } linjer.
    }
goto-line-invalid = Skriv inn et linjenummer, eventuelt etterfulgt av :kolonne.
goto-heading-hint = Skriv for å filtrere overskrifter
goto-heading-none = Dette dokumentet har ingen overskrifter.
edit-goto-anything = Gå til hva som helst…
goto-anything-hint = Filnavn, eller :linje, @symbol, #tekst
goto-anything-line = Gå til linje { $line }
goto-anything-open = åpen
goto-anything-scanning = Lister filer i { $folder }…
goto-anything-scanned = Filer i { $folder }: { $count }
goto-anything-ignored = Ignorerte elementer som ikke vises: { $count }
goto-anything-limit = Bare de første { $max } filene i { $folder } vises.
folder-search-no-access = Ingen tilgang til { $folder }. Velg mappen for å kunne søke i den.
folder-access-message = Velg { $folder } for å gi Text³ tilgang til filene i den.
goto-anything-no-access = Ingen tilgang til { $folder }. Velg mappen for å vise filene i den.
folder-choose = Velg mappe…
goto-anything-symbols-none = Ingen symboler i dette dokumentet.
goto-anything-matches-none = Ingen treff i dette dokumentet.
format-xml = XML
format-yaml = YAML
tools-tree-error = Ugyldig { $format } på linje { $line }, kolonne { $column }: { $reason }
edit-select-next-occurrence = Merk neste forekomst
tools-record-macro = Start eller stopp makroopptak
tools-play-macro = Spill av makro
macro-recording = Tar opp makro
macro-recorded = { $count ->
    [one] Makro tatt opp: 1 trinn.
   *[other] Makro tatt opp: { $count } trinn.
    }
tools-compare-saved = Sammenlign med lagret versjon
tools-compare-clipboard = Sammenlign med utklippstavlen
compare-saved-label = { $name } (på disk)
compare-clipboard-label = Utklippstavle
compare-saved-failed = Kunne ikke lese den lagrede filen: { $reason }
compare-clipboard-empty = Utklippstavlen inneholder ingen tekst å sammenligne.
error-save-disk-full = { $name } ble ikke lagret: disken er full. Filen på disken er uendret, og teksten din er fortsatt her. Frigjør plass, eller bruk Lagre som for å lagre den et annet sted.
error-save-permission = { $name } ble ikke lagret: du har ikke tillatelse til å skrive der. Filen på disken er uendret. Bruk Lagre som for å lagre den et annet sted.
error-save-read-only-volume = { $name } ble ikke lagret: disken er skrivebeskyttet. Filen på disken er uendret. Bruk Lagre som for å lagre den et annet sted.
auto-save-refused = Ikke lagret automatisk: { $reason }
auto-save-changed = endret på disken
auto-save-read-only = skrivebeskyttet
auto-save-disk-full = disken er full
auto-save-permission = ingen skrivetillatelse
auto-save-missing = finnes ikke lenger på disken
auto-save-encoding = et tegn finnes ikke i { $encoding }
disk-reloaded = { $name } ble endret på disken og lastet inn på nytt. Angre tilbakestiller det.
disk-changed = Endret på disken
disk-unreadable = Kunne ikke lese fra disken
disk-gone = Finnes ikke lenger på disken
disk-keep = Behold min versjon
replace-preview-title = { $count ->
    [one] Erstatte 1 treff?
   *[other] Erstatte { $count } treff?
    }
replace-preview-confirm = { $count ->
    [one] Erstatt 1
   *[other] Erstatt { $count }
    }
replace-preview-more = Bare de første 200 endrede linjene vises.
replace-preview-stale = Dokumentet er endret; ingenting ble erstattet. Kjør Erstatt alle på nytt.
encoding-detected = Åpnet som { $encoding } (oppdaget fra innholdet i filen).
encoding-suggested = Foreslått ut fra innholdet i filen: { $encoding }. Kontroller forhåndsvisningen før du åpner.
app-about = Om Text³
menu-help = Hjelp
app-help = Text³-hjelp
app-keyboard-shortcuts = Hurtigtaster
app-report-problem = Rapporter et problem
about-version = Versjon { $version }
about-license = Fri og åpen kildekode under Mozilla Public License 2.0.
about-ai = Utviklet med KI-hjelp (Claude fra Anthropic) under ledelse av prosjektets vedlikeholder.
about-notices = Tredjepartskomponenter og lisensene deres er oppført i THIRD_PARTY_NOTICES, som følger med hver utgivelse.
about-source = Kildekode og feilrapporter på GitHub
about-privacy = Personvernerklæring
about-sponsor = Spons Text³ på GitHub
about-support = Text³ er gratis, fungerer uten nett og har ingen reklame eller sporing. Utviklingen finansieres gjennom sponsing.
about-support-store = Text³ er gratis og fungerer uten nett, uten reklame eller sporing.
about-star = Gi Text³ en stjerne på GitHub
support-title = Støtt Text³
support-sponsor = Sponsor på GitHub
support-star = Gi en stjerne på GitHub
support-thanks = Takk for at du bruker Text³.
support-done = Ferdig
support-dont-show = Ikke vis dette igjen
settings-support-note = Vis støttemeldingen etter oppdateringer
support-link-hint = Åpner github.com i nettleseren
# The optional support purchase of the store builds. "Support" means backing
# the project, not technical help; do not write "donate". $price is the
# store's own price text, such as "4.99 €".
app-support = Støtt Text³…
support-once = Et støttekjøp er en engangsbetaling. Det er frivillig og låser ikke opp noe.
support-buy = Støtt med { $price }
support-loading = Henter priser fra butikken.
support-unreachable = Fikk ikke kontakt med butikken.
support-retry = Prøv igjen
support-disabled = Kjøp er slått av på denne enheten.
support-working = Venter på butikken.
support-pending = Venter på godkjenning.
support-failed = Kjøpet gikk ikke gjennom.
support-bought = Takk for støtten.
tools-xml-validate = Valider XML
tools-yaml-validate = Valider YAML
tools-markup-valid = { $format } er gyldig
file-open-recent = Åpne nylig brukt…
file-save-all = Lagre alle
file-revert = Tilbakestill til lagret versjon
recent-hint = Skriv for å filtrere nylig brukte filer
recent-none = Ingen nylig brukte filer ennå.
revert-title = Forkaste endringene i { $name }?
revert-body = Filen lastes inn på nytt fra disken. Angre henter endringene dine tilbake.
revert-confirm = Forkast og last inn på nytt
revert-done = { $name } er lastet inn på nytt fra disken.
status-saved-all = { $count ->
    [0] Ingenting å lagre.
    [one] 1 fil er lagret.
   *[other] { $count } filer er lagret.
    }
edit-toggle-comment = Slå linjekommentar av/på
edit-complete-word = Fullfør ord
menu-bookmarks = Bokmerker
edit-toggle-bookmark = Slå bokmerke av/på
edit-next-bookmark = Neste bokmerke
edit-prev-bookmark = Forrige bokmerke
edit-go-to-bookmark = Gå til bokmerke…
edit-clear-bookmarks = Fjern bokmerker
bookmark-added = Bokmerke lagt til på linje { $line }.
bookmark-removed = Bokmerke fjernet fra linje { $line }.
bookmark-wrapped-first = Fortsatte til første bokmerke.
bookmark-wrapped-last = Fortsatte til siste bokmerke.
bookmark-none = Dette dokumentet har ingen bokmerker.
bookmark-cleared = Bokmerkene ble fjernet.
bookmark-hint = Skriv for å filtrere bokmerker
bookmark-line = Linje { $line }
menu-markdown = Markdown
edit-md-bold = Fet
edit-md-italic = Kursiv
edit-md-code = Kode i tekst
edit-md-link = Lenke
edit-md-heading = Overskrift
edit-md-bullet = Punktliste
edit-md-numbered = Nummerert liste
edit-md-task = Oppgaveliste
edit-md-quote = Sitat
md-heading-level = Overskriftsnivå { $level }.
md-heading-removed = Overskrift fjernet.
edit-indent = Rykk inn linjer
edit-outdent = Fjern innrykk for linjer
comment-unsupported = Denne filtypen har ingen linjekommentarer.
completion-list = Forslag
completion-count = { $count ->
    [one] Ett forslag
   *[other] { $count } forslag
    }
completion-none = Ingen forslag
tab-close-others = Lukk andre faner
tab-close-all = Lukk alle faner
file-copy-path = Kopier filbane
file-reveal-macos = Vis i Finder
file-reveal-windows = Vis i Filutforsker
file-reveal-other = Vis i filbehandler
status-path-copied = Filbanen ble kopiert.
tabs-kept-unsaved = { $count ->
    [one] 1 fane med ulagrede endringer ble holdt åpen.
   *[other] { $count } faner med ulagrede endringer ble holdt åpne.
    }
status-indent-tabs = Tabulatorer
status-indent-spaces = Mellomrom: { $count }
find-searching = Søker…
compare-ignore-whitespace = Ignorer mellomrom
tools-compare-file = Sammenlign med fil…
compare-file-failed = Kunne ikke sammenligne med { $name }: { $reason }
cli-help =
    Bruk:
      text3 [FIL…]                   åpne filer
      text3 FIL:12:5                 åpne en fil på en linje og kolonne
      text3 --wait FIL               vent til filene er lukket
      text3 -                        åpne det et annet program skriver ut
      text3 --diff VENSTRE HØYRE     sammenlign to filer side om side
      text3 --version                vis versjonen
      text3 --help                   vis denne hjelpen
    Bruk -- foran filnavn som begynner med bindestrek.
input-too-large = Inndataene er større enn { $size } MB og ble ikke åpnet.
input-unreadable = Inndataene kunne ikke leses som UTF-8- eller UTF-16-tekst.
cli-unknown-option = Ukjent valg { $option }.
cli-diff-needs-two = --diff trenger to filer: text3 --diff VENSTRE HØYRE
window-move-tab-left = Flytt fane til venstre
window-move-tab-right = Flytt fane til høyre
edit-skip-occurrence = Hopp til neste forekomst
edit-select-all-occurrences = Merk alle forekomster
too-many-cursors = Det ville trenges mer enn 10 000 markører. Ingenting ble merket.
no-word-at-cursor = Det er ikke noe ord ved markøren.
edit-insert-at-cursors = Sett inn tekst eller tall…
insert-at-cursors-hint = Tekst, eller tall som 1, 10+5, 001, 0x0A
insert-at-cursors-empty = Skriv tekst, eller et starttall med valgfritt +steg eller -steg. Start med en apostrof for å sette inn et tall som tekst.
insert-at-cursors-numbers = Setter inn { $values } ved { $count ->
        [one] 1 markør
       *[other] { $count } markører
    }
insert-at-cursors-text = Setter inn «{ $text }» ved { $count ->
        [one] 1 markør
       *[other] { $count } markører
    }
insert-at-cursors-below-zero = Rekken går under 0 ved markør { $n }. Bruk et mindre steg.
insert-at-cursors-too-large = Rekken blir for stor ved markør { $n }. Bruk en mindre start eller et mindre steg.
insert-at-cursors-nothing = Ingenting ble satt inn.
tools-play-macro-times = Spill av makro flere ganger…
macro-times-hint = Antall ganger
macro-times-note = Fra 1 til { $max }
macro-times-invalid = Skriv inn et tall fra 1 til { $max }.
view-outline = Disposisjon
view-distraction-free = Distraksjonsfri modus
focus-mode-on = Distraksjonsfri modus. Trykk Esc for å gå ut.
focus-mode-off = Distraksjonsfri modus av
view-log-follow = Følg loggen
view-compare-ignore-whitespace = Ignorer mellomrom i sammenligning
outline-empty = Ingen overskrifter i dette dokumentet.
outline-close = Lukk disposisjon
folder-replace-placeholder = Erstatt med
folder-replace-name = Erstatt i mappe med
folder-replace-run = Erstatt i filer…
replace-files-title = Erstatte { $count ->
    [one] 1 treff
   *[other] { $count } treff
    } i { $files ->
    [one] 1 fil
   *[other] { $files } filer
    }?
replace-files-body = Filer som er åpne i en fane, endres der og kan angres; du må lagre dem selv. Andre filer lagres nå, og det tidligere innholdet beholdes i den lokale historikken hvis den er slått på. En fil som er endret på disken i mellomtiden, hoppes over.
replace-files-confirm = { $files ->
    [one] Erstatt i { $files } fil
   *[other] Erstatt i { $files } filer
}
replace-files-no-history = Lokal historikk er slått av, så filer som lagres nå, kan ikke gjenopprettes.
replace-files-done = Erstattet { $count ->
    [one] 1 treff
   *[other] { $count } treff
    } i { $files ->
    [one] 1 fil
   *[other] { $files } filer
    } (åpne i faner: { $open }, ikke lagret).
replace-files-failed = { $failed ->
    [one] 1 fil ble ikke endret:
   *[other] { $failed } filer ble ikke endret; første:
    } { $first }
image-outside = Dette bildet ligger utenfor dokumentets mappe.
image-allow = Vis bilder fra denne mappen
cli-help-integration =
    Integrasjon med filbehandleren (bare for gjeldende bruker):
      text3 --register            legg Text³ til i «Åpne med» (Linux, Windows)
      text3 --unregister          fjern den igjen
      text3 --default-apps[=plain,markdown,code,data,web]
                                  gjør Text³ til standardapp for disse filene
cli-registered = Text³ ble lagt til i «Åpne med». { $place }
cli-unregistered = Text³ ble fjernet fra «Åpne med».
cli-register-failed = Integrasjonen med filbehandleren kunne ikke endres: { $reason }
cli-register-macos = På macOS trenger ingenting å registreres: Når Text³.app ligger i Programmer-mappen, tilbyr Finder den under «Åpne med».
cli-register-store-windows = Microsoft Store-versjonen trenger ingen registrering: Windows tilbyr Text³ under Åpne med, og du velger standardapper i Innstillinger › Apper › Standardapper.
cli-default-apps-set = Text³ åpner nå disse filtypene: { $types }
cli-default-apps-unknown = Ukjent filtypegruppe: { $group }. Kjente grupper: plain, markdown, code, data, web.
setup-title = Konfigurer Text³
default-apps-title = Åpne filer med Text³
default-apps-body = Text³ kan være appen som åpner disse filene når du dobbeltklikker på dem. Du kan endre dette senere under Innstillinger › Generelt.
default-apps-body-windows = I Windows velger du standardapper selv: Text³ åpner Innstillinger › Standardapper, der du velger Text³ for hver filtype.
default-apps-unavailable = Denne kopien av Text³ kan ikke endre standardappene: den er en bærbar kopi, eller på macOS ble den ikke startet fra Text³.app.
# Do not translate xdg-mime and xdg-utils (program and package names).
default-apps-unavailable-xdg = Text³ kan ikke endre standardappene: programmet xdg-mime mangler. Installer pakken xdg-utils, og åpne deretter dette vinduet på nytt.
default-apps-stopped = Bakgrunnsoppgaven stoppet.
default-apps-plain = Tekst og logger
default-apps-markdown = Markdown
default-apps-code = Kildekode og skript
default-apps-data = Data og konfigurasjon
default-apps-web = Nettsider og stiler
default-apps-is-default = allerede Text³
default-apps-apply = Gjør Text³ til standard
default-apps-open-settings = Åpne Windows-innstillinger
default-apps-not-now = Ikke nå
default-apps-close = Lukk
window-close = Lukk
default-apps-done = Text³ åpner nå de valgte filtypene.
default-apps-settings-opened = Windows-innstillinger er åpne: velg Text³ for filtypene den skal åpne.
default-apps-failed = Standardappene kunne ikke endres: { $reason }
settings-default-apps = Standardapper
settings-default-apps-button = Velg filtyper…
settings-tab-general = Generelt
settings-tab-editor = Redigering
settings-tab-appearance = Utseende
settings-shortcut-search = Søk etter kommandoer eller taster
settings-font = Skrifttype
settings-font-default = Innebygd fastbreddeskrift
settings-font-filter = Filtrer skrifter
settings-font-none = Ingen samsvarende skrifter
settings-font-count = { $count ->
    [one] 1 skrift
   *[other] { $count } skrifter
    }
settings-font-loading = Søker etter installerte skrifttyper…
settings-font-missing = Fant ikke skrifttypen { $font }; bruker den innebygde skrifttypen.
language-auto = Oppdag automatisk
language-choose = Velg syntaksspråket for denne fanen
tools-xml-format = Formater XML
tools-save-macro = Lagre makro…
tools-play-saved-macro = Spill av lagret makro…
tools-delete-saved-macro = Slett lagret makro…
macro-save-hint = Makronavn
macro-save-note = En lagret makro med samme navn erstattes.
macro-save-empty = Ingenting å lagre: ta først opp en makro.
macro-saved = Makro lagret: { $name }
macro-deleted = Makro slettet: { $name }
macro-name-invalid = Skriv inn et navn på 1 til { $max } tegn på én linje.
macro-save-too-large = Denne makroen er for lang til å lagres.
macro-save-full = Du kan lagre opptil { $max } makroer. Slett én først.
macro-save-failed = Kunne ikke lagre makroene: { $error }
macro-saved-hint = Skriv for å filtrere lagrede makroer
macro-saved-none = Ingen lagrede makroer ennå.
settings-shortcut-import-npp = Importer fra Notepad++…
settings-shortcut-import-npp-hint = Velg en shortcuts.xml fra Notepad++. På Windows ligger den i %AppData%\Notepad++\shortcuts.xml.
settings-shortcut-import-npp-done = Importert fra Notepad++: { $imported }. Hoppet over: { $skipped }. Gjenstående konflikter: { $conflicts }.
settings-shortcut-import-npp-failed = Kunne ikke importere { $name }: { $reason }
settings-shortcut-import-npp-too-large = Filen er større enn 1 MiB.
settings-shortcut-import-npp-invalid = Filen er ikke en gyldig shortcuts.xml fra Notepad++.
view-split-right = Del til høyre
view-split-down = Del nedover
view-close-pane = Lukk rute
view-focus-next-pane = Gå til neste rute
view-focus-prev-pane = Gå til forrige rute
view-focus-next-region = Gå til neste område
view-focus-prev-region = Gå til forrige område
status-pane-limit = Grensen for ruter er nådd (høyst { $max }).
a11y-csv-grid = CSV-tabell
a11y-log-lines = Logglinjer
a11y-grid-cell = Rad { $row }, kolonne { $column }: { $name }
a11y-grid-cell-plain = Rad { $row }, kolonne { $column }
a11y-grid-column-header = Overskrift for kolonne { $column }
a11y-grid-row-header = Rad { $row }
a11y-edit-field = Redigerer: { $item }
a11y-json-tree = JSON-tre
a11y-xml-tree = XML-tre
a11y-yaml-tree = YAML-tre
a11y-tree-item = Nivå { $level }
a11y-tree-item-expanded = Nivå { $level }, utvidet
a11y-tree-item-collapsed = Nivå { $level }, skjult
a11y-tree-object = Objekt, oppføringer: { $count }
a11y-tree-list = Liste, elementer: { $count }
a11y-tree-element = Element { $name }
a11y-tree-attribute = Attributt { $name }
a11y-tree-text = Tekst
a11y-pane = Rute { $pane } av { $count }: { $name }
a11y-pane-active = Rute { $pane } av { $count }: { $name }, aktiv
a11y-pane-editor = Tekstredigeringsprogram, rute { $pane } av { $count }: { $name }
a11y-mermaid-flowchart = Flytskjema. Noder: { $nodes }, koblinger: { $links }.
a11y-mermaid-sequence = Sekvensdiagram. Deltakere: { $participants }, meldinger: { $messages }.
a11y-mermaid-state = Tilstandsdiagram. Tilstander: { $states }, overganger: { $transitions }.
a11y-mermaid-class = Klassediagram. Klasser: { $classes }, relasjoner: { $relations }.
a11y-mermaid-er = ER-diagram. Entiteter: { $entities }, relasjoner: { $relations }.
a11y-mermaid-gantt = Gantt-diagram, { $title }. Seksjoner: { $sections }, oppgaver: { $tasks }, fra { $start } til { $end }.
a11y-mermaid-gantt-untitled = Gantt-diagram. Seksjoner: { $sections }, oppgaver: { $tasks }, fra { $start } til { $end }.
preview-mermaid-gantt-excludes = Unntatte dager ignoreres; varighet telles i kalenderdager.
a11y-mermaid-pie = Kakediagram, { $title }. { $list }.
a11y-mermaid-pie-untitled = Kakediagram. { $list }.
a11y-mermaid-journey = Brukerreise, { $title }. Seksjoner: { $sections }, oppgaver: { $tasks }.
a11y-mermaid-journey-untitled = Brukerreise. Seksjoner: { $sections }, oppgaver: { $tasks }.
preview-mermaid-journey-score = { $score }/5
a11y-mermaid-timeline = Tidslinje, { $title }. Perioder: { $periods }, hendelser: { $events }.
a11y-mermaid-timeline-untitled = Tidslinje. Perioder: { $periods }, hendelser: { $events }.
a11y-mermaid-mindmap = Tankekart, { $root }. Ideer: { $ideas }.
a11y-mermaid-quadrant = Kvadrantdiagram, { $title }. Punkter: { $list }.
a11y-mermaid-quadrant-untitled = Kvadrantdiagram. Punkter: { $list }.
preview-mermaid-pie-ignored = Sektorer med null eller negative verdier vises ikke.
a11y-task-empty = Tom oppgave
a11y-shortcut-change = Endre hurtigtast for { $command }
a11y-shortcut-change-current = Endre hurtigtast for { $command }, nå { $keys }
a11y-shortcut-reset = Tilbakestill hurtigtast for { $command }
status-line-ending-choose = Endre linjeskift i filen
status-encoding-choose = Åpne på nytt eller lagre med en annen tegnkoding
status-indent-choose = Endre innrykket i denne filen
status-position-choose = Gå til linje
a11y-settings-sections = Innstillingsdeler
a11y-tab-strip = Åpne filer
a11y-tab-unsaved = { $name }, ulagrede endringer
a11y-tab-log = { $name }, loggviser, skrivebeskyttet
a11y-tab-compare = { $left } sammenlignet med { $right }
migration-copied = Innstillinger og data fra en tidligere versjon ble kopiert til Text³. De gamle mappene ble ikke endret.

# Character and word count (status bar)
# How one thousand is written with digit grouping: the characters between
# 1 and 000 separate groups of three digits.
number-thousand = 1{ "\u00A0" }000
count-status = Tegn: { $chars } · Ord: { $words }
count-status-selection = Tegn: { $chars } av { $total-chars } · Ord: { $words } av { $total-words }
count-choose = Antall tegn, ord, linjer og byte
count-a11y-pending = Tegn og ord: ikke telt ennå. Åpne for å telle.
count-heading-selection = Markering
count-heading-document = Dokument
count-characters = Tegn
count-characters-no-spaces = Tegn (uten mellomrom)
count-words = Ord
count-lines = Linjer
count-bytes = Byte ({ $encoding })
count-unencodable = Noen tegn kan ikke lagres som { $encoding }.
count-counting = Teller…
settings-show-counts = Vis antall tegn og ord på statuslinjen
view-folder-sidebar = Mappesidepanel
file-open-folder = Åpne mappe…
view-reveal-in-sidebar = Vis aktiv fil i sidepanelet
sidebar-refresh = Oppdater
sidebar-close = Lukk mappesidepanelet
sidebar-name = Mappesidepanel: { $folder }
sidebar-name-empty = Mappesidepanel
sidebar-empty-title = Ingen mappe åpen
sidebar-empty-body = Åpne en mappe for å se filene her.
sidebar-loading = Laster inn…
sidebar-more = { $count ->
    [one] … og 1 til
   *[other] … og { $count } til
    }
sidebar-failed = Mappen kunne ikke leses: { $reason }
sidebar-open = Åpne
sidebar-open-other-pane = Åpne i den andre ruten
sidebar-new-file = Ny fil
sidebar-new-folder = Ny mappe
sidebar-rename = Gi nytt navn
sidebar-trash = Flytt til papirkurven
sidebar-name-field = Navn
sidebar-trashed = { $name } flyttet til { $bin }
sidebar-bin-macos = papirkurven
sidebar-bin-windows = papirkurven
sidebar-bin-other = papirkurven
sidebar-trash-title = Flytte { $name } til { $bin }?
sidebar-trash-body = Elementer inni: { $count }. Du kan gjenopprette den fra { $bin }.
sidebar-err-exists = { $name } finnes allerede her.
sidebar-err-invalid = Et navn kan ikke være tomt eller inneholde \ : * ? { "\"" } < > |.
sidebar-err-outside = Det er utenfor den åpne mappen.
sidebar-err-rename = Kunne ikke gi nytt navn til { $name }: { $reason }. Ingenting ble endret.
sidebar-err-create = Kunne ikke opprette { $name }: { $reason }. Ingenting ble endret.
sidebar-err-trash = { $name } kunne ikke flyttes til { $bin }: { $reason }. Den ble ikke slettet.
sidebar-renamed = Nytt navn: { $name }
sidebar-created = Opprettet: { $name }
file-rename = Gi filen nytt navn
goto-anything-no-folder = Lagre filen eller åpne en mappe for å vise filene.

language-open-folder = Åpne mappen med språkdefinisjoner
language-folder-failed = Mappen med språkdefinisjoner kunne ikke åpnes: { $reason }
language-loaded = Språket «{ $name }» er lastet inn.
language-error-line = { $file }, linje { $line }: { $reason }
language-error-format = forventet nøkkel = verdi
language-error-key = ukjent nøkkel «{ $key }»
language-error-value = «{ $key }» har en verdi som ikke er tillatt
language-error-limit = «{ $key }» har mer enn { $max } oppføringer
language-error-name = { $file }: navnet mangler eller brukes allerede av et annet språk
language-error-size = { $file } er større enn { $max } KB
language-error-read = { $file } kunne ikke leses: { $reason }
language-error-encoding = { $file } er ikke UTF-8-tekst
language-error-too-many = { $file } ble ikke lest: bare de første { $max } språkfilene leses
language-error-skipped = { $error }. Denne filen ble ikke lastet inn; andre språk virker fortsatt. Rett den og lagre på nytt.

language-pick-hint = Skriv for å filtrere syntaksspråk
theme-error-line = { $file }, linje { $line }: { $reason }
theme-error-format = forventet nøkkel = verdi
theme-error-key = ukjent nøkkel «{ $key }»
theme-error-color = «{ $key }» er ikke en #RRGGBB-farge
theme-error-style = «{ $key }» kan etter fargen bare følges av bold, italic eller underline
theme-error-name = { $file }: navnet mangler
theme-error-size = { $file } er større enn { $max } KB
theme-error-encoding = { $file } er ikke UTF-8-tekst
theme-error-read = { $file } kunne ikke leses: { $reason }
theme-error-too-many = { $file } ble ikke lest: bare de første { $max } temafilene leses
theme-error-kept = { $error }. Temaet beholder det nåværende utseendet; rett filen og lagre på nytt.
theme-file-missing = Temafilen mangler eller er tom. Temaet beholder det nåværende utseendet; gjenopprett filen og lagre den.
theme-contrast-low = Lav kontrast: «{ $key }» på «{ $background }» er { $ratio }:1. Minst { $needed }:1 anbefales.

file-print = Skriv ut…
file-export-pdf = Eksporter som PDF…
print-line-numbers = Linjenumre
print-syntax-colors = Syntaksfarger
print-header-footer = Topptekst og bunntekst
print-range = Tekst som skal skrives ut
print-range-all = All tekst
print-range-selection = Markering
print-markdown-label = Markdown:
print-markdown = Markdown
print-markdown-source = Kilde
print-markdown-preview = Forhåndsvisning
print-page-of = Side { $page } av { $pages }
print-preparing = Forbereder { $name } for utskrift
print-failed = { $name } ble ikke skrevet ut. Teksten din er uendret.
print-quit-waiting = Text³ avslutter når { $name } er sendt til skriveren. Avslutt igjen for å avslutte nå.
print-quit-waiting-export = Text³ avslutter når { $pdf } er lagret. Avslutt igjen for å avslutte nå uten den.
pdf-export-title = Eksporter som PDF
pdf-export-button = Eksporter
pdf-export-selection = Bare markering
pdf-exporting = Eksporterer { $pdf }. Trykk Esc for å stoppe.
pdf-exported = { $pdf } er eksportert
pdf-export-failed = { $pdf } ble ikke lagret: { $reason }. Teksten din er uendret. Velg et annet sted og prøv igjen.
pdf-export-tab-closed = { $pdf } ble ikke eksportert: fanen ble lukket.
pdf-reason-denied = du kan ikke lagre i den mappen
pdf-reason-full = disken er full
pdf-reason-no-printer = skriveren «Microsoft Print to PDF» er slått av i Windows-funksjoner eller ikke installert
pdf-reason-printer = skriveren «Microsoft Print to PDF» meldte et problem med jobben
pdf-reason-other = systemet kunne ikke skrive PDF-en
pdf-reason-open = den filen er åpen i Text³
pdf-export-in-use = { $pdf } brukes av en annen app, så den ble ikke erstattet. Den nye PDF-en er { $kept }.
pdf-export-appeared = En fil med navnet { $pdf } dukket opp under eksporten, så den ble ikke erstattet. Den nye PDF-en er { $kept }.
goto-anything-moved = Denne snarveien skriver nå ut. Gå til hva som helst er { $shortcut }.
macos-local-network-usage = Lar utskriftsdialogen finne skrivere på det lokale nettverket ditt. Text³ bruker dette til ingenting annet.

# Toolbar (#548)
view-toolbar = Verktøylinje
menu-show = Vis eller skjul
settings-tab-toolbar = Verktøylinje
settings-toolbar-show = Vis verktøylinjen
settings-toolbar-items = Elementer i verktøylinjen
settings-toolbar-move-up = Flytt opp
settings-toolbar-move-down = Flytt ned
settings-toolbar-remove = Fjern
settings-toolbar-add-command = Legg til kommando…
settings-toolbar-add-separator = Legg til skillelinje
settings-toolbar-reset = Tilbakestill til standard
settings-toolbar-hint = Kommandoer legges til etter det valgte elementet. Dra elementer for å endre rekkefølgen.
settings-toolbar-separator = Skillelinje
settings-toolbar-empty = Verktøylinjen har ingen elementer. Legg til en kommando, eller tilbakestill til standard.
settings-toolbar-moved = { $command }, posisjon { $position } av { $count }
toolbar-customize = Tilpass verktøylinjen…
toolbar-hide = Skjul verktøylinjen
toolbar-remove-item = Fjern fra verktøylinjen
toolbar-more = Flere kommandoer i verktøylinjen
a11y-toolbar = Verktøylinje
palette-add-to-toolbar = Velg en kommando å legge til i verktøylinjen
palette-on-toolbar = I verktøylinjen

# Toolbar appearance (#780)
toolbar-display = Vis
toolbar-icons-only = Bare ikoner
toolbar-icons-text = Ikoner og tekst
toolbar-text-only = Bare tekst
toolbar-icon-size = Ikonstørrelse
toolbar-icon-small = Liten
toolbar-icon-large = Stor
toolbar-change-icon = Endre ikon…
toolbar-reset-icon = Tilbakestill ikon

# Change marks against the committed version (#466)
tools-compare-committed = Sammenlign med innsjekket versjon
compare-committed-label = Innsjekket versjon
edit-next-change = Neste endring
edit-prev-change = Forrige endring
edit-stage-change = Stage endring
edit-discard-change = Forkast endring
change-staged = Endring { $index } av { $total } er stagetet.
change-staged-unsaved = Endring { $index } av { $total } er stagetet fra teksten i editoren (ikke lagret ennå).
change-discarded = Endring { $index } av { $total } er forkastet.
change-already-staged = Endring { $index } er allerede stagetet.
change-none-here = Det er ingen endring ved tekstmarkøren.
change-err-no-git = Fant ikke Git. Ingenting ble endret.
change-err-locked = Git er opptatt med en annen operasjon (index.lock). Prøv igjen om litt.
change-err-conflict = Filen har flettekonflikter. Løs dem først.
change-err-failed = Kunne ikke stage endringen: { $reason }. Teksten er uendret.
change-err-encoding = Bare UTF-8-filer kan stages. Ingenting ble endret.
settings-change-marks = Merk endrede linjer i margen
change-added = Endring { $index } av { $total }, { $count ->
    [1] linje { $first }
   *[other] linjer { $first } til { $last }
    }, lagt til
change-changed = Endring { $index } av { $total }, { $count ->
    [1] linje { $first }
   *[other] linjer { $first } til { $last }
    }, endret
change-deleted = Endring { $index } av { $total }, slettet før linje { $line }
change-deleted-end = Endring { $index } av { $total }, slettet på slutten
change-none = Ingen endringer siden siste innsjekking.
change-not-committed = Denne filen har ingen innsjekket versjon.
change-too-large = Filen er for stor for endringsmerker.
compare-committed-unavailable = Kunne ikke starte lesingen av den committede versjonen.
change-tip-added = Lagt til linje
change-tip-changed = Endret linje
change-tip-deleted = Slettede linjer over
settings-keymode = Tastemodus
settings-keymode-standard = Standard
settings-keymode-vim = Vim
view-vim-mode = Vim-taster
vim-mode-normal = NORMAL
vim-mode-insert = SETT INN
vim-mode-visual = VISUELL
vim-mode-visual-line = VISUELL LINJE
vim-announce-normal = Normalmodus
vim-announce-insert = Innsettingsmodus
vim-announce-visual = Visuell modus
vim-announce-visual-line = Visuell linjemodus
vim-too-large = Det antallet ville gitt for mye tekst. Ingenting ble endret.
vim-label-search = Søk
vim-label-search-back = Søk bakover
vim-label-command = Kommandolinje
vim-not-found = Mønsteret ble ikke funnet: { $pattern }
vim-no-search = Ingen tidligere søk
vim-not-a-command = Ikke en Text³-kommando: { $text }
vim-press-esc = Ingenting ble endret. Trykk Esc for å fortsette.
vim-macro-not-kept = Makroen { $name } ble ikke tatt opp: musen, menyer og søk kan ikke spilles av.
vim-macro-none-yet = Det er ingen makro å gjenta.
vim-macro-missing = Det finnes ingen makro { $name }.
vim-macro-ended = Makroen ble stoppet: den kjørte for lenge eller laget for mye tekst. Angre tar tilbake alt.

# Extension packages, data only (#942). A package is a folder in the
# extensions folder; “package” and “extension” mean that, not a software
# update or a spelling dictionary.
extensions-open-folder = Åpne utvidelsesmappen
extensions-folder-failed = Utvidelsesmappen kunne ikke åpnes: { $reason }
menu-extensions = Utvidelser
extensions-install-folder = Installer utvidelse fra mappe…
extensions-install-file = Installer utvidelse fra fil…
extensions-file-filter = Utvidelsesarkiv
extensions-manage = Administrer utvidelser…
extensions-use = Bruk utvidelser
extensions-none = Ingen utvidelser er installert.
extension-not-loaded = Ikke lastet inn: { $reason }
extension-remove = Fjern…
extension-remove-name = Fjern «{ $name }»…
extension-install-title = Installere «{ $name }»?
extension-replace-title = Erstatte «{ $name }»?
extension-install-version = Versjon { $version }
extension-install-author = Forfatter: { $author }
extension-install-description = Beskrivelse: { $description }
extension-install-contents = Språk: { $languages }, temaer: { $themes }, oppskrifter: { $recipes }
extension-install-data-only = Den inneholder bare data. Ingen kode kjøres.
extension-install-commands = Kommandoer: { $names }
extension-command-name = «{ $name }»
extension-code-unavailable = Denne versjonen av Text³ kjører ikke kode fra utvidelser, så kommandoene er ikke tilgjengelige.
extension-install-hash = SHA-256
extension-replace-installed = Installert: versjon { $version }
extension-replace-new = Ny: versjon { $version }
extension-replace-note = De installerte filene fjernes.
extension-replace-unreadable = Den installerte versjonen kan ikke leses.
extension-install-confirm = Installer
extension-replace-confirm = Erstatt
extension-installed = Utvidelsen er installert: { $name }
extension-preparing = Kontrollerer utvidelsen…
extension-same = Denne utvidelsen er allerede installert.
extension-install-failed = Ikke installert: { $reason }. Ingenting ble endret.
extension-error-archive = arkivet er skadet eller kan ikke leses
extension-error-entry = «{ $file }» har en bane som ikke er tillatt
extension-error-duplicate = «{ $file }» forekommer to ganger
extension-error-archive-size = arkivet inneholder for mye data når det pakkes ut
extension-error-write = filene kunne ikke skrives
extension-error-changed = den installerte utvidelsen ble endret etter at dialogen ble vist
extension-error-read = filene kunne ikke leses
extension-what-mb = MB
extension-error-package = { $package }: { $reason }
extension-error-manifest = package.toml mangler eller er ugyldig
extension-error-id = mappenavnet kan bare bruke a-z, 0-9 og «-», høyst 32 tegn
extension-error-file-id = filnavnet kan bare bruke a-z, 0-9 og «-», høyst 32 tegn
extension-error-limit = mer enn { $max } { $what }
extension-what-packages = pakker
extension-what-files = filer
extension-error-link = «{ $file }» er en lenke; lenker følges ikke
extension-error-recipe = { $file } er ikke UTF-8-tekst på høyst { $max } KB
extension-error-module = { $file } mangler eller er større enn { $max } MB
extension-error-wasm = { $file } er ikke en WebAssembly-modul
extension-error-api = package.toml ber om en «api» som denne versjonen av Text³ ikke har
extension-error-commands = kommandoer krever «api = 1», nøklene «command.1» til «command.16», hver med et navn på 1 til 40 tegn uten anførselstegn, og filen { $file }
extension-error-clash = «{ $name }» er allerede i bruk; denne ble ikke lastet
extension-error-claimed = «{ $name }» bruker filtyper som et innebygd språk allerede håndterer; denne ble ikke lastet
extension-error-more = og { $count } problemer til
tools-run-extension-command = Kjør utvidelseskommando…
extension-command-entry = Utvidelsen «{ $package }»: { $command }
extension-command-hint = Velg en utvidelseskommando
extension-command-none = Ingen utvidelseskommandoer. Installer en utvidelse som har noen.
extension-command-done = { $name } er ferdig.
extension-command-failed = { $name } ble ikke kjørt: { $reason }. Teksten din ble ikke endret.
extension-command-message = { $name } endret ingenting. Melding fra utvidelsen: { $message }
extension-command-stale = Fanen eller teksten ble endret mens { $name } kjørte. Teksten din ble ikke endret.
extension-command-dialog = En dialogrute var åpen da { $name } ble ferdig. Teksten din ble ikke endret.
extension-reason-limit = den trenger mer tid eller minne enn en utvidelse kan bruke
extension-reason-input = teksten er større enn { $max } MB
extension-reason-result = resultatet er for stort
extension-reason-code = koden kunne ikke kjøres
extension-reason-changed = filene er endret; velg kommandoen på nytt
extension-reason-encoding = denne filen er ikke UTF-8
extension-reason-cancelled = den ble avbrutt
extension-reason-gone = utvidelsen ble slått av eller fjernet
extension-turned-off = Utvidelsen «{ $name }» ble slått av etter å ha nådd en grense tre ganger. Du kan slå den på i Innstillinger › Utvidelser.
extension-install-code = Den inneholder kode: { $count ->
        [one] 1 tekstkommando
       *[other] { $count } tekstkommandoer
    }. Koden får bare teksten du kjører den på, og noen få opplysninger om den (språk, linjeskift, tabulatorbredde). Den har ikke tilgang til filene dine eller nettverket.
extension-what-recipe-mb = MB oppskriftsfiler

settings-icons = Ikoner
settings-icons-default = Text³ (standard)
icon-pack-error-size = Ikonpakken «{ $name }» er større enn { $max } KB; de innebygde ikonene brukes
icon-pack-error-encoding = Ikonpakken «{ $name }» er ikke UTF-8-tekst; de innebygde ikonene brukes
icon-pack-error-read = Ikonpakken «{ $name }» kunne ikke leses: { $reason }
icon-pack-skipped = Ikonpakken «{ $name }»: { $count } brukes ikke, de innebygde ikonene tegnes i stedet. Første problem på linje { $line }: { $reason }
icon-pack-why-syntax = ble ikke forstått
icon-pack-why-range = et tall er utenfor -2 til 18 (sirkelradius 0,1 til 10)
icon-pack-why-size = for mange segmenter eller punkter
icon-pack-why-duplicate = ikonet er definert to ganger
icon-pack-why-many = bare de første 200 ikonene leses

# Recipes (#956)
menu-recipes = Oppskrifter
tools-run-recipe = Kjør oppskrift…
tools-open-recipes-folder = Åpne oppskriftsmappen
recipe-palette-entry = Oppskrift: { $name }
recipe-pick-hint = Velg en oppskrift å kjøre
recipe-pick-none = Ingen oppskrifter ennå. Legg .t3recipe.json-filer i oppskriftsmappen (Verktøy › Oppskrifter › Åpne oppskriftsmappen).
recipe-error-step-failed = Trinn { $n } ({ $action }) kunne ikke kjøres: { $reason }. Teksten din ble ikke endret.
recipe-error-unknown-step = Denne oppskriften bruker en handling som Text³ ikke har ({ $id }). Den ble ikke kjørt.
recipe-error-invalid = Denne oppskriftsfilen er ikke gyldig. Teksten din ble ikke endret.
recipe-cancelled = Oppskriften ble avbrutt. Teksten din ble ikke endret.
recipe-done = Oppskriften er ferdig. Trinn: { $count }. Angre tilbakestiller den.
recipe-stale = Teksten ble endret mens oppskriften kjørte. Teksten din ble ikke endret.
recipe-reason-too-large = resultatet er større enn 64 MB
recipe-running = Kjører { $name }…
recipe-preview-title = Forhåndsvisning: { $name }
recipe-preview-confirm = Bruk oppskrift
recipe-folder-failed = Oppskriftsmappen kunne ikke åpnes: { $reason }
recipe-loading = Leter etter oppskrifter…
recipe-error-crashed = Oppskriften stoppet uventet. Teksten din ble ikke endret.
recipe-example-tidy-lines = Rydd i linjer
recipe-example-unique-sorted = Unike sorterte linjer
recipe-example-base64-json = Dekod Base64 til lesbar JSON
recipe-example-json-url = Minimer JSON for en URL
recipe-example-spaces-lf = Mellomrom og LF
recipe-example-label = { $name } (eksempel)
tools-copy-example-recipe = Kopier eksempeloppskrift…
recipe-copy-hint = Velg et eksempel å kopiere
recipe-copied = Kopiert til oppskriftene dine: { $name }
recipe-copy-failed = Eksemplet kunne ikke kopieres: { $reason }
tools-save-recipe = Lagre siste handlinger som oppskrift…
recipe-save-hint = Navn på oppskriften
recipe-save-note = Trinn: { $steps }. En av dine oppskrifter med samme navn blir erstattet.
recipe-save-empty = Ingenting å lagre. Bruk først en handling i Verktøy, for eksempel Sorter linjer.
recipe-save-too-long = Du kan lagre opptil { $max } handlinger. Ingenting ble lagret.
recipe-save-full = Du kan lagre opptil { $max } oppskrifter. Slett én først.
recipe-saved = Oppskrift lagret: { $name }
recipe-save-failed = Oppskriften kunne ikke lagres: { $reason }
tools-new-recipe = Ny oppskrift…
tools-edit-recipe = Rediger oppskrift…
recipe-editor-title = Oppskriftsredigering
recipe-edit-hint = Velg en oppskrift å redigere
recipe-steps = Trinn
recipe-add-step = Legg til trinn…
recipe-no-steps = Ingen trinn ennå. Legg til et trinn.
recipe-step-remove-empty = Fjern tomme linjer
recipe-step-reverse = Snu rekkefølgen på linjene
recipe-name-taken = Det finnes allerede en oppskrift med dette navnet.
settings-editor-example-recipes = Vis eksempeloppskrifter
save-cut-title = Lagringen av { $name } ble ikke fullført
save-cut-incomplete = Filen kan være ufullstendig.
save-cut-missing = Filen finnes ikke lenger på disken.
save-cut-unchecked = Text³ kan ikke lese filen nå, så den kan være ufullstendig.
save-cut-kept = Text³ har beholdt en kopi av teksten filen hadde før den lagringen ({ $date }).
save-cut-newer = Den nyere, ulagrede teksten din er også gjenopprettet, i fanen for denne filen.
save-cut-stays = Kopien blir liggende til du sletter den.
save-cut-bad-copy = Text³ kan ikke lese kopien av den tidligere teksten.
save-cut-open = Åpne gammel tekst
save-cut-later = Senere
save-cut-delete = Slett gammel tekst
save-cut-tab = { $name } (gammel tekst)
save-cut-conflict-body = Den siste lagringen av denne filen ble ikke fullført. Overskriving erstatter det som står i den nå.
save-cut-delete-failed = Kunne ikke slette den gamle teksten: { $reason }
error-file-dialog-unavailable = Fant ingen fildialog. Installer xdg-desktop-portal-gtk eller zenity; endringene dine er fortsatt åpne.
