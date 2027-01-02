# Machine translation by Claude (AI); review by a native speaker required before release.
app-name = Text³
menu-file = Filer
file-open = Åbn…
file-save = Gem
status-tabs = { $count ->
    [one] Én fane
   *[other] { $count } faner
    }
error-open = Kunne ikke åbne { $name }.
menu-edit = Rediger
file-new = Ny fane
file-save-as = Gem som…
edit-undo = Fortryd
edit-redo = Annuller fortryd
edit-select-all = Marker alt
untitled = Uden navn
window-title = { $dirty ->
    [yes] ● { $name } — Text³
   *[no] { $name } — Text³
    }
status-position = Linje { $line }, kol. { $column }
status-selections = { $count ->
    [one] 1 markering
   *[other] { $count } markeringer
    }
status-saved = Gemte { $name }
encoding-utf8 = UTF-8
encoding-utf8-bom = UTF-8 med BOM
encoding-utf16le = UTF-16 LE
encoding-utf16be = UTF-16 BE
line-ending-lf = LF
line-ending-crlf = CRLF
line-ending-cr = CR
line-ending-mixed = Blandede linjeskift
editor-accessible-name = Teksteditor
button-save = Gem
button-dont-save = Gem ikke
button-cancel = Annuller
button-apply = Anvend
button-ok = OK
button-overwrite = Overskriv
button-save-as = Gem som…
dialog-unsaved-title = Vil du gemme ændringerne i { $name }?
dialog-unsaved-body = Dine ændringer går tabt, hvis du ikke gemmer dem.
dialog-conflict-title = { $name } er ændret på disken
dialog-conflict-body = Et andet program har ændret denne fil, efter du åbnede den. Hvis du overskriver, erstattes disse ændringer.
dialog-readonly-title = { $name } er skrivebeskyttet
dialog-readonly-body = Gem i stedet en kopi under et andet navn.
error-open-encoding = { $name } er ikke UTF-8- eller UTF-16-tekst. Filen blev ikke åbnet, så indholdet er uændret. Brug Filer > Genåbn med tegnkodning for at vælge tegnkodning.
error-save = Kunne ikke gemme { $name }: { $reason }
menu-window = Vindue
edit-cut = Klip
edit-copy = Kopier
edit-paste = Indsæt
app-quit = Afslut Text³
app-hide = Skjul Text³
app-hide-others = Skjul andre
app-show-all = Vis alle
window-minimize = Minimer
window-zoom = Zoom
status-recovered = Ikke-gemte ændringer fra sidste session er gendannet
status-recovery-failed = Kunne ikke gemme en gendannelseskopi: { $reason }
status-hot-exit-failed = Ikke-gemte ændringer kunne ikke bevares til næste start ({ $reason }); spørger i stedet.
status-hot-exit-too-large = { $name } er for stor til at blive bevaret til næste start; spørger i stedet.
end-session-saving = Gemmer ikke-gemte ændringer til næste start
quit-waiting-unsaved = Text³ afslutter, når dine ikke-gemte ændringer er gemt til næste start.
quit-waiting-history = Text³ afslutter, når { $name } er i lokal historik. Afslut igen for at afslutte nu.
quit-waiting-history-clear = Text³ afslutter, når den lokale historik er ryddet. Afslut igen for at afslutte nu.
status-restored-changed = { $name } er ændret på disken, efter dine ikke-gemte ændringer blev bevaret. Din tekst er i fanen; filen er ikke rørt.
status-restored-missing = { $name } findes ikke længere på disken. Den ikke-gemte tekst er bevaret i fanen; når du gemmer, oprettes filen igen.
edit-duplicate-line = Dupliker linje
edit-delete-line = Slet linje
edit-join-lines = Saml linjer
edit-move-line-up = Flyt linje op
edit-move-line-down = Flyt linje ned
file-close-tab = Luk fane
file-reopen-tab = Genåbn lukket fane
window-next-tab = Næste fane
window-prev-tab = Forrige fane
tab-close = Luk fane
tab-missing-on-disk = Ikke fundet på disken
tab-read-only = Skrivebeskyttet
# Tooltip and accessible name of the arrow buttons at the left of the tab row.
# They scroll the row; they do not switch to another tab.
tabs-scroll-left = Rul faner til venstre
tabs-scroll-right = Rul faner til højre
edit-find = Søg…
edit-find-next = Søg efter næste
edit-find-prev = Søg efter forrige
edit-replace = Erstat…
find-placeholder = Søg
replace-placeholder = Erstat med
find-match-case = Forskel på store og små bogstaver
find-whole-word = Hele ord
find-regex = Regulært udtryk
find-no-results = Ingen resultater
find-count = { $total ->
    [one] 1 forekomst
   *[other] { $total } forekomster
    }
find-count-current = { $current } af { $total }
find-prev = Forrige forekomst
find-next = Næste forekomst
find-close = Luk søgning
folder-close = Luk mappesøgning
replace-one = Erstat
replace-all = Erstat alle
status-replaced = { $count ->
    [one] Erstattede 1 forekomst
   *[other] Erstattede { $count } forekomster
    }
language-plain = Almindelig tekst
menu-view = Vis
app-settings = Indstillinger…
menu-zoom = Zoom
view-zoom-in = Zoom ind
view-zoom-out = Zoom ud
view-zoom-reset = Faktisk størrelse
settings-title = Indstillinger
settings-font-size = Skriftstørrelse
settings-font-size-value = { $size } pkt.
settings-tab-width = Tabulatorbredde
settings-insert-spaces = Indsæt mellemrum ved tryk på Tab
settings-theme = Tema
settings-theme-system = Følg systemet
settings-theme-system-detail = Følger systemets indstillinger for lys, mørk og høj kontrast.
settings-theme-open-folder = Åbn temamappen
settings-theme-import = Importér tema…
settings-theme-import-hint = Vælg et TextMate .tmTheme eller et VS Code-farvetema (.json). Det konverteres én gang til en .theme-fil i temamappen.
settings-theme-import-done = Importeret som { $file }. Farver: { $colours }. Ubrugte indstillinger: { $dropped }.
settings-theme-import-failed = Kunne ikke importere { $name }: { $reason }
settings-theme-import-too-large = Filen er større end 1 MiB.
settings-theme-import-invalid = Filen er ikke et TextMate .tmTheme eller et VS Code-farvetema.
settings-theme-import-no-colours = Temaet har ingen farver, som Text³ kan bruge.
settings-theme-import-no-folder = Der er ingen indstillingsmappe.
# Settings › Appearance check box. The arrows scroll the row of open-file tabs sideways.
settings-tab-scroll-arrows = Vis pile til at rulle fanerne
settings-tab-scroll-arrows-detail = Pilene vises til venstre for fanerne, når der ikke er plads til alle faner.
settings-theme-folder-failed = Temamappen kunne ikke åbnes: { $reason }
settings-theme-light = Lyst
settings-theme-dark = Mørkt
settings-restore-session = Genåbn filer fra sidste session
settings-hot-exit = Husk ikke-gemte ændringer ved afslutning
settings-hot-exit-detail = Afslut uden at blive spurgt om hver ikke-gemt fane. Ikke-gemte faner og faner uden navn kommer tilbage med deres tekst ved næste start, også når genåbning af filer fra sidste session er slået fra. Lukning af en enkelt fane spørger stadig.
settings-auto-save = Gem filer automatisk
settings-auto-save-detail = Gemmer en fil, der allerede har et navn, når du forlader dens fane eller vinduet, og efter en kort pause i skrivningen. En fil, der er ændret på disken, erstattes aldrig.
settings-language = Sprog
settings-language-system = Følg systemet
settings-language-note = Sprogændringer træder i kraft, når Text³ genstartes.
settings-save-failed = Kunne ikke gemme indstillingerne: { $reason }
tools-export-settings = Eksportér indstillinger…
tools-import-settings = Importér indstillinger…
settings-file-filter = Text³-indstillinger
settings-exported = Indstillinger eksporteret.
settings-exported-macros = Indstillinger eksporteret. Makroer indeholder den tekst, der blev skrevet under optagelsen.
settings-export-failed = Indstillinger ikke eksporteret: { $reason }
settings-import-failed = Indstillinger ikke importeret: { $reason }
settings-import-other = filen er beskadiget eller er ikke en eksporteret indstillingsfil
settings-import-newer = filen er eksporteret fra en nyere version af Text³
settings-import-macros-full = der ville være for mange makroer
settings-import-same = Disse indstillinger er allerede i brug.
settings-import-title = Importér indstillinger?
settings-import-button = Importér
settings-import-changes = Indstillinger, der ændres: { $count }
settings-import-change = { $name }: { $old } → { $new }
settings-import-more = og { $count } mere
settings-import-shortcuts = Genveje, der ændres: { $count }
settings-import-themes = Temaer: { $added } tilføjes, { $replaced } erstattes
settings-import-languages = Sprog: { $added } tilføjes, { $replaced } erstattes
settings-import-recipes = Opskrifter: { $added } tilføjes, { $replaced } erstattes
settings-import-macros = Makroer: { $added } tilføjes, { $replaced } erstattes
settings-import-note = Intet slettes. Den indeholder kun data. Ingen kode køres.
settings-import-backup = De nuværende indstillinger gemmes først som { $file }. Importér den fil for at gå tilbage. Tilføjede elementer bliver.
settings-import-no-backup = de nuværende indstillinger kunne ikke gemmes først: { $reason }
settings-import-left = { $reason }. Allerede ændret: { $items }
settings-imported = Indstillinger importeret.
settings-value-on = Til
settings-value-off = Fra
view-command-palette = Kommandopalet…
palette-placeholder = Skriv en kommando
view-markdown-source = Markdown-kilde
view-markdown-split = Markdown-kilde og forhåndsvisning
view-markdown-preview = Markdown-forhåndsvisning
preview-too-large = Dokumentet er for stort til at blive forhåndsvist.
preview-mermaid-unsupported-type = Diagramtypen understøttes ikke; kilden vises.
preview-mermaid-unsupported-syntax = Diagrammet bruger syntaks, der ikke kan tegnes; kilden vises.
preview-mermaid-too-large = Diagrammet er for stort til at blive tegnet; kilden vises.
menu-tools = Værktøjer
menu-encoding = Tegnkodning
menu-format = Formatér og valider
menu-clean-lines = Sortér og ryd op i linjer
menu-case = Skift store/små bogstaver
menu-convert = Konvertér
menu-line-endings = Linjeskift
menu-indentation = Indrykning
menu-compare = Sammenlign
menu-macros = Makroer
menu-folding = Foldning
menu-panes = Ruder
menu-lines = Linjer
menu-cursors = Flere markører
menu-record-macro = Optag makro
menu-stop-macro = Stop optagelse af makro
menu-line-ending-lf = LF (Unix/macOS)
menu-line-ending-crlf = CRLF (Windows)
tools-json-validate = Valider JSON
tools-json-format = Formater JSON
tools-json-minify = Minimer JSON
tools-sort-lines = Sorter linjer
tools-sort-lines-desc = Sorter linjer faldende
tools-sort-lines-natural = Sorter linjer i naturlig rækkefølge
tools-sort-lines-ignoring-case = Sorter linjer uden forskel på store og små bogstaver
tools-unique-lines = Fjern dublerede linjer
tools-trim-trailing = Fjern efterstillede mellemrum
tools-upper-case = Store bogstaver
tools-lower-case = Små bogstaver
tools-title-case = Stort begyndelsesbogstav
# The next five are written in the style they name, in every language.
tools-camel-case = camelCase
tools-pascal-case = PascalCase
tools-snake-case = snake_case
tools-kebab-case = kebab-case
tools-constant-case = CONSTANT_CASE
tools-base64-encode = Base64-kod
tools-base64-decode = Base64-afkod
tools-url-encode = URL-kod
tools-url-decode = URL-afkod
tools-timestamp-utc = Konvertér tidsstempel (UTC)
tools-timestamp-local = Konvertér tidsstempel (lokal)
tools-uuid-insert = Indsæt UUID
tools-base64-error = Ugyldig Base64: uventet tegn på position { $position }
tools-base64-not-text = Afkodet Base64 er ikke gyldig UTF-8-tekst
tools-url-error = Ugyldig procentkodning på position { $position }
tools-timestamp-error = Ikke et Unix-tidsstempel eller en ISO 8601-dato
tools-convert-partial = { $count ->
    [one] 1 markering kunne ikke konverteres; intet er ændret
   *[other] { $count } markeringer kunne ikke konverteres; intet er ændret
}
tools-too-large = Markeringen er for stor til at konvertere (grænse 10 MB)
tools-timestamp-done = Konverteret med { $zone }
tools-zone-local = lokal tid (UTC{ $offset })
tools-to-lf = Konverter linjeskift til LF
tools-to-crlf = Konverter linjeskift til CRLF
tools-indent-default = Brug standardindrykning
tools-indent-spaces = Indryk med mellemrum
tools-indent-tabs = Indryk med tabulatorer
tools-indent-width-2 = Tabulatorbredde: 2
tools-indent-width-4 = Tabulatorbredde: 4
tools-indent-width-8 = Tabulatorbredde: 8
tools-indent-to-spaces = Konvertér indrykning til mellemrum
tools-indent-to-tabs = Konvertér indrykning til tabulatorer
tools-indent-settings = Indstillinger for indrykning…
tools-choose-language = Vælg syntakssprog…
tools-open-link = Åbn link…
tools-json-valid = JSON er gyldig
tools-done = Færdig. Fortryd tilbagefører ændringen.
tools-no-change = Intet at ændre
tools-json-error = Ugyldig JSON på linje { $line }, kolonne { $column }: { $reason }
json-reason-unterminated-string = uafsluttet streng
json-reason-invalid-u-escape = ugyldig \u-escape
json-reason-invalid-escape = ugyldig escape-sekvens
json-reason-control-character-in-string = kontroltegn i streng
json-reason-invalid-number = ugyldigt tal
json-reason-unexpected-character = uventet tegn
json-reason-unexpected-content-after-the-value = uventet indhold efter værdien
json-reason-unexpected-comma = uventet komma
json-reason-expected-a-string-key = forventede en strengnøgle
json-reason-expected = forventede ':'
json-reason-expected-or-a-closing-bracket = forventede ',' eller en afsluttende parentes
json-reason-expected-a-value = forventede en værdi
json-reason-empty-document = tomt dokument
json-reason-unexpected-end-of-input = uventet slutning på input
json-reason-too-deeply-nested-to-format = for dybt indlejret til at formatere
tools-compare = Sammenlign med…
compare-need-two = Åbn en anden fane at sammenligne med.
compare-pick-placeholder = Sammenlign { $name } med
compare-count = { $count ->
    [0] Ingen forskelle
    [one] 1 ændring
   *[other] { $count } ændringer
    }
compare-to-left = Kopier denne ændring til venstre
compare-to-right = Kopier denne ændring til højre
compare-stale = Et dokument blev ændret under sammenligningen. Sammenligningen er opdateret; prøv igen.
view-structured = Struktureret visning (CSV, JSON, XML, YAML)
csv-delimiter = Skilletegn
csv-delimiter-comma = Komma
csv-delimiter-semicolon = Semikolon
csv-delimiter-tab = Tabulator
csv-delimiter-pipe = Lodret streg
csv-rows = { $count ->
    [one] 1 række
   *[other] { $count } rækker
    }
csv-unterminated = Uafsluttet anførselstegn, der starter på linje { $line }
csv-truncated = Viser de første 200.000 rækker
csv-edit-cell = Rediger celle
csv-insert-row-below = Indsæt række nedenunder
csv-delete-row = Slet række
csv-read-only = Skrivebeskyttet fil: gitteret kan ikke redigeres
json-more = … { $count } mere
json-edit-value = Rediger værdi
json-rename-key = Omdøb nøgle
json-add-after = Tilføj efter
json-add-inside = Tilføj indeni
json-delete-node = Slet
json-read-only = Skrivebeskyttet fil: træet kan ikke redigeres
json-invalid-value = Ikke en gyldig JSON-værdi
json-duplicate-key = Objektet har allerede en nøgle med dette navn
xml-edit-value = Rediger værdi
xml-edit-text = Rediger tekst
xml-rename = Omdøb
xml-add-attribute = Tilføj attribut
xml-add-child = Tilføj underelement
xml-add-after = Tilføj efter
xml-delete = Slet
xml-invalid-name = Ikke et gyldigt XML-navn
xml-duplicate-attribute = Elementet har allerede en attribut med dette navn
xml-not-well-formed = Ændringen ville gøre XML'en ugyldig
yaml-not-preserved = Ændringen ville påvirke andre dele af YAML-filen
yaml-key-too-long = En nøgle må højst være 1024 tegn lang
yaml-read-only-flow = Flow-stil (skrevet inden for klammer) kan endnu ikke redigeres i træet
yaml-read-only-anchor = Værdier med et anker (&) kan ikke redigeres i træet
yaml-read-only-tag = Værdier med et tag (!) kan ikke redigeres i træet
yaml-read-only-alias = Aliasser (*) kan ikke redigeres i træet
yaml-read-only-block-scalar = Tekstblokke (| eller >) kan endnu ikke redigeres i træet
yaml-read-only-complex-key = Komplekse nøgler kan ikke redigeres i træet
yaml-read-only-document = Kun det første dokument kan redigeres i træet
yaml-read-only-layout = Posten deler linjer med andet indhold og kan derfor ikke ændres her
yaml-read-only-only-child = Den eneste post kan ikke fjernes
dialog-open-link-title = Vil du åbne dette link i din webbrowser?
dialog-open-mail-title = Åbn denne adresse i dit mailprogram?
dialog-open-link-host = Fører til: { $host }
button-open = Åbn
link-blocked = Denne type link åbnes ikke af sikkerhedshensyn.
open-link-none = Der er ingen web- eller mailadresse ved markøren.
link-not-found = Den linkede fil blev ikke fundet: { $target }
enc-windows-1252 = Vesteuropæisk
enc-iso-8859-15 = Vesteuropæisk
enc-windows-1250 = Centraleuropæisk
enc-iso-8859-2 = Centraleuropæisk
enc-windows-1251 = Kyrillisk
enc-koi8-r = Kyrillisk
enc-windows-1253 = Græsk
enc-windows-1254 = Tyrkisk
enc-windows-1255 = Hebraisk
enc-windows-1256 = Arabisk
enc-windows-1257 = Baltisk
enc-windows-874 = Thai
enc-shift_jis = Japansk
enc-euc-jp = Japansk
enc-gb18030 = Kinesisk, forenklet
enc-big5 = Kinesisk, traditionelt
enc-euc-kr = Koreansk
file-reopen-encoding = Genåbn med tegnkodning…
file-save-encoding = Gem med tegnkodning…
encoding-reopen-title = Genåbn med tegnkodning
encoding-save-title = Gem med tegnkodning
encoding-not-exact = Denne tegnkodning kan ikke åbne filen uden at ændre den: { $reason }
encoding-unencodable = “{ $character }” kan ikke gemmes som { $encoding }. Vælg en anden tegnkodning, eller ret teksten; intet blev skrevet.
encoding-save-first = Gem eller fortryd dine ændringer, før du genåbner med en anden tegnkodning.
image-remote = Eksterne billeder indlæses ikke.
image-blocked = Kun billeder i dokumentets mappe vises.
image-unsupported = Billedformatet understøttes ikke.
image-too-large = Billedet er for stort til at blive vist.
image-unreadable = Billedet kunne ikke læses.
settings-theme-high-contrast = Høj kontrast, mørk
settings-theme-high-contrast-light = Høj kontrast, lys
view-fold = Fold sammen
view-unfold = Fold ud
view-unfold-all = Fold alle ud
settings-shortcuts = Tastaturgenveje
settings-keymap-preset = Forudindstilling
settings-keymap-default = Text³
settings-keymap-notepadpp = Notepad++
settings-shortcut-change = Skift
settings-shortcut-reset = Nulstil
settings-shortcut-press = Tryk på en genvej… (Esc annullerer)
settings-shortcut-moved = Genvejen er flyttet fra:
edit-find-in-folder = Søg i mappe…
folder-search-placeholder = Søg i mappe
folder-search-ignored = Søg i ignorerede filer
folder-search-ignored-detail = Søger også i det, .gitignore nævner, og i byggemapper som target. Skjulte filer springes stadig over.
folder-search-ignored-count = Ignorerede elementer, der ikke er gennemsøgt: { $count }
folder-search-run = Søg
folder-search-stop = Stop
folder-search-no-folder = Vælg mappe
folder-search-summary = { $count ->
    [one] 1 forekomst
   *[other] { $count } forekomster
    } i { $files ->
    [one] 1 fil
   *[other] { $files } filer
    }
app-check-updates = Søg efter opdateringer…
update-checking = Søger efter opdateringer…
update-up-to-date = Text³ { $version } er den nyeste version.
update-no-releases = Der er endnu ikke udgivet nogen versioner af Text³.
update-failed = Kunne ikke søge efter opdateringer: { $reason }
update-invalid = uventet svar
update-available-title = Text³ { $version } er tilgængelig
update-available-body = Åbn downloadsiden for at hente den. Text³ downloader eller installerer ikke noget af sig selv.
update-open-page = Åbn downloadside
update-later = Senere
settings-check-updates = Søg efter opdateringer
settings-check-updates-detail = Spørger github.com én gang om dagen efter den nyeste build på denne kanal. Der sendes intet andet.
first-run-check-updates = Søg efter opdateringer én gang om dagen
first-run-check-updates-detail = Spørger github.com om den seneste udgivelse. Der sendes intet andet. Du kan ændre det senere under Indstillinger › Generelt.
first-run-check-updates-nightly-detail = Søger efter natlige builds, som laves ud fra hver ændring og ikke testes som udgivelser. Spørger github.com én gang om dagen. Der sendes intet andet. Du kan ændre det senere under Indstillinger › Generelt.
settings-updates-off = Fra
settings-updates-stable = Stabile udgivelser
settings-updates-nightly = Natlige builds
settings-updates-nightly-detail = Natlige builds laves ud fra hver ændring og testes ikke som udgivelser. Spørger github.com én gang om dagen. Der sendes intet andet.
update-status-available = Text³ { $version } er tilgængelig
update-status-nightly = En nyere natlig build er tilgængelig ({ $date })
update-nightly-title = En nyere natlig build er tilgængelig
update-nightly-body = Bygget { $date }. Åbn downloadsiden for at hente den. Text³ downloader eller installerer ikke noget af sig selv.
file-local-history = Lokal historik…
menu-local-history = Lokal historik
file-clear-history = Ryd lokal historik…
history-title = Lokal historik for { $name }
history-open = Åbn
history-restore = Gendan
history-empty = Ingen gemte versioner endnu. Der gemmes en kopi, hver gang du gemmer.
history-unreadable = Denne version kunne ikke læses.
history-just-now = Lige nu
history-minutes-ago = { $count ->
    [one] for 1 minut siden
   *[other] for { $count } minutter siden
    }
history-hours-ago = { $count ->
    [one] for 1 time siden
   *[other] for { $count } timer siden
    }
history-days-ago = { $count ->
    [one] for 1 dag siden
   *[other] for { $count } dage siden
    }
history-purge-title = Slet al lokal historik?
history-purge-body = Gemte kopier af alle filer fjernes fra denne computer. Selve filerne ændres ikke.
history-purge-confirm = Slet historik
history-purged = Lokal historik er slettet.
settings-local-history = Behold lokal historik for gemte filer
settings-local-history-detail = Beholder op til 50 versioner pr. fil i 30 dage, kun på denne computer.
file-open-log = Åbn i logfremviser…
log-lines = { $count ->
    [one] 1 linje
   *[other] { $count } linjer
    }
log-indexing = Læser… { $percent } %
log-matches = { $count ->
    [one] 1 matchende linje
   *[other] { $count } matchende linjer
    }
log-filter-hint = Filtrer linjer
log-bad-pattern = Ugyldigt mønster
log-follow = Følg
log-opened-large = { $name } er stor, så den blev åbnet skrivebeskyttet i logfremviseren.
tab-pin = Fastgør fane
tab-unpin = Frigør fane
edit-add-cursor-above = Tilføj markør ovenfor
edit-add-cursor-below = Tilføj markør nedenfor
edit-add-cursors-to-line-ends = Tilføj markører for enden af linjerne
view-word-wrap = Automatisk linjeskift
view-check-spelling = Kontrollér stavning
menu-go-to = Gå til
edit-next-spelling-error = Næste stavefejl
edit-prev-spelling-error = Forrige stavefejl
spell-no-suggestions = Ingen forslag
spell-add = Føj til ordbogen
spell-ignore = Ignorer i dette dokument
spell-no-errors = Ingen stavefejl.
spell-dictionary-add-failed = Ordet kunne ikke tilføjes: { $error }. Gemte ord er uændrede. Kontrollér filen med den personlige ordbog, og prøv igen.
spell-search-paused = Leder stadig efter stavefejl. Tryk på { $shortcut } igen for at fortsætte.
spell-search-paused-no-shortcut = Leder stadig efter stavefejl. Vælg { $command } igen for at fortsætte.
spell-misspelled = Stavefejl: { $word }. Forslag: { $suggestions }.
spell-misspelled-no-suggestions = Stavefejl: { $word }. Ingen forslag.
spell-needs-dictionary = Stavekontrollen kræver en Hunspell-ordbog. Installer en til dit sprog (for eksempel hunspell-da).
spell-needs-windows-language = Stavekontrol kræver et Windows-sprog med stavning. Tilføj et under Indstillinger › Klokkeslæt og sprog › Sprog og område.
spell-unavailable = Stavekontrol findes ikke på dette system endnu.
settings-spelling-language = Stavesprog
settings-spelling-match = Automatisk (dine sprog)
view-minimap = Minikort
view-invisible-characters = Usynlige tegn
status-invisibles-on = Usynlige tegn vises.
status-invisibles-off = Usynlige tegn er skjult.
view-indent-guides = Indrykningslinjer
status-indent-guides-on = Indrykningslinjer vises.
status-indent-guides-off = Indrykningslinjer er skjult.
view-column-guide = Kolonnelinje
status-wrap-on = Lange linjer ombrydes nu efter vinduets bredde.
status-wrap-off = Lange linjer ombrydes ikke længere.
settings-word-wrap = Ombryd lange linjer
settings-minimap = Vis minikort
settings-invisibles = Vis usynlige tegn
settings-indent-guides = Vis indrykningslinjer
settings-indent-guides-detail = I kode-, konfigurations- og datafiler.
settings-color-swatches = Vis farveprøver
settings-column-guide = Vis en kolonnelinje
settings-guide-column = Linjens kolonne
settings-suggest-words = Foreslå ord, mens du skriver kode
settings-suggest-words-detail = Viser matchende ord fra dine åbne faner og sprogets nøgleord efter tre bogstaver. I Markdown og almindelig tekst skal du bruge Fuldfør ord i menuen Rediger.
settings-close-pairs = Luk parenteser og anførselstegn automatisk
settings-close-pairs-detail = I kode-, konfigurations- og datafiler. Lukker også HTML- og XML-tags. Når tekst er markeret, sættes en skrevet parentes eller et anførselstegn omkring den.
settings-mark-word = Markér andre forekomster af det valgte ord
edit-go-to-line = Gå til linje…
edit-go-to-heading = Gå til overskrift…
edit-go-to-matching-bracket = Gå til matchende parentes
edit-select-inside-brackets = Markér indholdet mellem parenteser
bracket-no-match = Ingen matchende parentes fundet.
goto-line-hint = Linje eller linje:kolonne
goto-line-note = { $count ->
    [one] Dokumentet har 1 linje.
   *[other] Dokumentet har { $count } linjer.
    }
goto-line-invalid = Angiv et linjenummer, eventuelt efterfulgt af :kolonne.
goto-heading-hint = Skriv for at filtrere overskrifter
goto-heading-none = Dette dokument har ingen overskrifter.
edit-goto-anything = Gå til hvad som helst…
goto-anything-hint = Filnavn, eller :linje, @symbol, #tekst
goto-anything-line = Gå til linje { $line }
goto-anything-open = åben
goto-anything-scanning = Viser filer i { $folder }…
goto-anything-scanned = Filer i { $folder }: { $count }
goto-anything-ignored = Ignorerede elementer, der ikke vises: { $count }
goto-anything-limit = Kun de første { $max } filer i { $folder } vises.
folder-search-no-access = Ingen adgang til { $folder }. Vælg mappen for at kunne søge i den.
folder-access-message = Vælg { $folder } for at give Text³ adgang til dens filer.
goto-anything-no-access = Ingen adgang til { $folder }. Vælg mappen for at vise dens filer.
folder-choose = Vælg mappe…
goto-anything-symbols-none = Ingen symboler i dette dokument.
goto-anything-matches-none = Ingen resultater i dette dokument.
format-xml = XML
format-yaml = YAML
tools-tree-error = Ugyldig { $format } på linje { $line }, kolonne { $column }: { $reason }
edit-select-next-occurrence = Marker næste forekomst
tools-record-macro = Start eller stop makrooptagelse
tools-play-macro = Afspil makro
macro-recording = Optager makro
macro-recorded = { $count ->
    [one] Makro optaget: 1 trin.
   *[other] Makro optaget: { $count } trin.
    }
tools-compare-saved = Sammenlign med gemt version
tools-compare-clipboard = Sammenlign med udklipsholder
compare-saved-label = { $name } (på disk)
compare-clipboard-label = Udklipsholder
compare-saved-failed = Den gemte fil kunne ikke læses: { $reason }
compare-clipboard-empty = Udklipsholderen indeholder ingen tekst at sammenligne.
error-save-disk-full = { $name } blev ikke gemt: disken er fuld. Filen på disken er uændret, og din tekst er her stadig. Frigør noget plads, eller brug Gem som for at gemme den et andet sted.
error-save-permission = { $name } blev ikke gemt: du har ikke tilladelse til at skrive den der. Filen på disken er uændret. Brug Gem som for at gemme den et andet sted.
error-save-read-only-volume = { $name } blev ikke gemt: disken er skrivebeskyttet. Filen på disken er uændret. Brug Gem som for at gemme den et andet sted.
auto-save-refused = Ikke gemt automatisk: { $reason }
auto-save-changed = ændret på disken
auto-save-read-only = skrivebeskyttet
auto-save-disk-full = disken er fuld
auto-save-permission = ingen skrivetilladelse
auto-save-missing = findes ikke længere på disken
auto-save-encoding = et tegn findes ikke i { $encoding }
disk-reloaded = { $name } blev ændret på disken og er genindlæst. Fortryd tilbagefører det.
disk-changed = Ændret på disken
disk-unreadable = Kunne ikke læse fra disken
disk-gone = Findes ikke længere på disken
disk-keep = Behold min version
replace-preview-title = { $count ->
    [one] Erstat 1 forekomst?
   *[other] Erstat { $count } forekomster?
    }
replace-preview-confirm = { $count ->
    [one] Erstat 1
   *[other] Erstat { $count }
    }
replace-preview-more = Kun de første 200 ændrede linjer vises.
replace-preview-stale = Dokumentet er ændret; intet blev erstattet. Kør Erstat alle igen.
encoding-detected = Åbnet som { $encoding } (registreret ud fra filens indhold).
encoding-suggested = Foreslået ud fra filens indhold: { $encoding }. Kontrollér forhåndsvisningen, før du åbner.
app-about = Om Text³
menu-help = Hjælp
app-help = Text³ Hjælp
app-keyboard-shortcuts = Tastaturgenveje
app-report-problem = Rapportér et problem
about-version = Version { $version }
about-license = Fri og open source under Mozilla Public License 2.0.
about-ai = Udviklet med AI-assistance (Claude fra Anthropic) under ledelse af projektets vedligeholder.
about-notices = Tredjepartskomponenter og deres licenser er angivet i THIRD_PARTY_NOTICES, som følger med hver udgivelse.
about-source = Kildekode og fejlrapporter på GitHub
about-privacy = Privatlivspolitik
about-sponsor = Sponsorér Text³ på GitHub
about-support = Text³ er gratis, virker offline og har ingen reklamer eller sporing. Udviklingen finansieres gennem sponsorater.
about-support-store = Text³ er gratis og virker offline, uden reklamer eller sporing.
about-star = Giv Text³ en stjerne på GitHub
support-title = Støt Text³
support-sponsor = Sponsorer på GitHub
support-star = Giv en stjerne på GitHub
support-thanks = Tak, fordi du bruger Text³.
support-done = Færdig
support-dont-show = Vis ikke dette igen
settings-support-note = Vis støttenotatet efter opdateringer
support-link-hint = Åbner github.com i din browser
# The optional support purchase of the store builds. "Support" means backing
# the project, not technical help; do not write "donate". $price is the
# store's own price text, such as "4.99 €".
app-support = Støt Text³…
support-once = Et støttekøb er en engangsbetaling. Det er frivilligt og låser ikke noget op.
support-buy = Støt med { $price }
support-loading = Henter priser fra butikken.
support-unreachable = Der kunne ikke oprettes forbindelse til butikken.
support-retry = Prøv igen
support-disabled = Køb er slået fra på denne enhed.
support-working = Venter på butikken.
support-pending = Venter på godkendelse.
support-failed = Købet blev ikke gennemført.
support-bought = Tak for din støtte.
tools-xml-validate = Valider XML
tools-yaml-validate = Valider YAML
tools-markup-valid = { $format } er gyldig
file-open-recent = Åbn seneste…
file-save-all = Gem alle
file-revert = Gendan gemt version
recent-hint = Skriv for at filtrere seneste filer
recent-none = Ingen seneste filer endnu.
revert-title = Kassér ændringer i { $name }?
revert-body = Filen genindlæses fra disken. Fortryd henter dine ændringer tilbage.
revert-confirm = Kassér og genindlæs
revert-done = { $name } er genindlæst fra disken.
status-saved-all = { $count ->
    [0] Intet at gemme.
    [one] 1 fil er gemt.
   *[other] { $count } filer er gemt.
    }
edit-toggle-comment = Slå linjekommentar til/fra
edit-complete-word = Fuldfør ord
menu-bookmarks = Bogmærker
edit-toggle-bookmark = Slå bogmærke til/fra
edit-next-bookmark = Næste bogmærke
edit-prev-bookmark = Forrige bogmærke
edit-go-to-bookmark = Gå til bogmærke…
edit-clear-bookmarks = Ryd bogmærker
bookmark-added = Bogmærke tilføjet på linje { $line }.
bookmark-removed = Bogmærke fjernet fra linje { $line }.
bookmark-wrapped-first = Fortsatte til første bogmærke.
bookmark-wrapped-last = Fortsatte til sidste bogmærke.
bookmark-none = Dette dokument har ingen bogmærker.
bookmark-cleared = Bogmærker ryddet.
bookmark-hint = Skriv for at filtrere bogmærker
bookmark-line = Linje { $line }
menu-markdown = Markdown
edit-md-bold = Fed
edit-md-italic = Kursiv
edit-md-code = Kode i tekst
edit-md-link = Link
edit-md-heading = Overskrift
edit-md-bullet = Punktopstilling
edit-md-numbered = Nummereret liste
edit-md-task = Opgaveliste
edit-md-quote = Citat
md-heading-level = Overskriftsniveau { $level }.
md-heading-removed = Overskrift fjernet.
edit-indent = Indryk linjer
edit-outdent = Fjern indrykning af linjer
comment-unsupported = Denne filtype har ingen linjekommentarer.
completion-list = Forslag
completion-count = { $count ->
    [one] Ét forslag
   *[other] { $count } forslag
    }
completion-none = Ingen forslag
tab-close-others = Luk andre faner
tab-close-all = Luk alle faner
file-copy-path = Kopiér filsti
file-reveal-macos = Vis i Finder
file-reveal-windows = Vis i Stifinder
file-reveal-other = Vis i filhåndtering
status-path-copied = Filstien blev kopieret.
tabs-kept-unsaved = { $count ->
    [one] 1 fane med ikke-gemte ændringer blev holdt åben.
   *[other] { $count } faner med ikke-gemte ændringer blev holdt åbne.
    }
status-indent-tabs = Tabulatorer
status-indent-spaces = Mellemrum: { $count }
find-searching = Søger…
compare-ignore-whitespace = Ignorer mellemrum
tools-compare-file = Sammenlign med fil…
compare-file-failed = Kunne ikke sammenligne med { $name }: { $reason }
cli-help =
    Brug:
      text3 [FIL…]                   åbn filer
      text3 FIL:12:5                 åbn en fil på en linje og kolonne
      text3 --wait FIL               vent, til filerne er lukket
      text3 -                        åbn det, et andet program skriver
      text3 --diff VENSTRE HØJRE     sammenlign to filer side om side
      text3 --version                vis versionen
      text3 --help                   vis denne hjælp
    Brug -- før filnavne, der begynder med en bindestreg.
input-too-large = Inputtet er større end { $size } MB og blev ikke åbnet.
input-unreadable = Inputtet kunne ikke læses som UTF-8- eller UTF-16-tekst.
cli-unknown-option = Ukendt tilvalg { $option }.
cli-diff-needs-two = --diff kræver to filer: text3 --diff VENSTRE HØJRE
window-move-tab-left = Flyt fane til venstre
window-move-tab-right = Flyt fane til højre
edit-skip-occurrence = Spring til næste forekomst
edit-select-all-occurrences = Marker alle forekomster
too-many-cursors = Der ville skulle bruges mere end 10.000 markører. Intet blev markeret.
no-word-at-cursor = Der er intet ord ved markøren.
edit-insert-at-cursors = Indsæt tekst eller tal…
insert-at-cursors-hint = Tekst, eller tal som 1, 10+5, 001, 0x0A
insert-at-cursors-empty = Skriv tekst, eller et starttal med valgfrit +trin eller -trin. Start med en apostrof for at indsætte et tal som tekst.
insert-at-cursors-numbers = Indsætter { $values } ved { $count ->
        [one] 1 markør
       *[other] { $count } markører
    }
insert-at-cursors-text = Indsætter “{ $text }” ved { $count ->
        [one] 1 markør
       *[other] { $count } markører
    }
insert-at-cursors-below-zero = Rækken går under 0 ved markør { $n }. Brug et mindre trin.
insert-at-cursors-too-large = Rækken bliver for stor ved markør { $n }. Brug en mindre start eller et mindre trin.
insert-at-cursors-nothing = Intet blev indsat.
tools-play-macro-times = Afspil makro flere gange…
macro-times-hint = Antal gange
macro-times-note = Fra 1 til { $max }
macro-times-invalid = Angiv et tal fra 1 til { $max }.
view-outline = Disposition
view-distraction-free = Forstyrrelsesfri tilstand
focus-mode-on = Forstyrrelsesfri tilstand. Tryk på Esc for at forlade.
focus-mode-off = Forstyrrelsesfri tilstand fra
view-log-follow = Følg log
view-compare-ignore-whitespace = Ignorer mellemrum i sammenligning
outline-empty = Ingen overskrifter i dette dokument.
outline-close = Luk disposition
folder-replace-placeholder = Erstat med
folder-replace-name = Erstat i mappe med
folder-replace-run = Erstat i filer…
replace-files-title = Erstat { $count ->
    [one] 1 forekomst
   *[other] { $count } forekomster
    } i { $files ->
    [one] 1 fil
   *[other] { $files } filer
    }?
replace-files-body = Filer, der er åbne i en fane, ændres dér og kan fortrydes; du skal selv gemme dem. Andre filer gemmes nu, og deres tidligere indhold bevares i den lokale historik, hvis den er slået til. En fil, der er ændret på disken i mellemtiden, springes over.
replace-files-confirm = { $files ->
    [one] Erstat i { $files } fil
   *[other] Erstat i { $files } filer
}
replace-files-no-history = Lokal historik er slået fra, så filer, der gemmes nu, kan ikke gendannes.
replace-files-done = Erstattede { $count ->
    [one] 1 forekomst
   *[other] { $count } forekomster
    } i { $files ->
    [one] 1 fil
   *[other] { $files } filer
    } (åbne i faner: { $open }, ikke gemt).
replace-files-failed = { $failed ->
    [one] 1 fil blev ikke ændret:
   *[other] { $failed } filer blev ikke ændret; første:
    } { $first }
image-outside = Dette billede ligger uden for dokumentets mappe.
image-allow = Vis billeder fra denne mappe
cli-help-integration =
    Integration med filhåndteringen (kun den aktuelle bruger):
      text3 --register            føj Text³ til “Åbn med” (Linux, Windows)
      text3 --unregister          fjern den igen
      text3 --default-apps[=plain,markdown,code,data,web]
                                  gør Text³ til standardapp for disse filer
cli-registered = Text³ blev føjet til “Åbn med”. { $place }
cli-unregistered = Text³ blev fjernet fra “Åbn med”.
cli-register-failed = Integrationen med filhåndteringen kunne ikke ændres: { $reason }
cli-register-macos = På macOS skal intet registreres: Når Text³.app ligger i mappen Programmer, tilbyder Finder den under “Åbn med”.
cli-register-store-windows = Microsoft Store-versionen kræver ingen registrering: Windows tilbyder Text³ under Åbn med, og du vælger standardapps i Indstillinger › Apps › Standardapps.
cli-default-apps-set = Text³ åbner nu disse filtyper: { $types }
cli-default-apps-unknown = Ukendt filtypegruppe: { $group }. Kendte grupper: plain, markdown, code, data, web.
setup-title = Konfigurer Text³
default-apps-title = Åbn filer med Text³
default-apps-body = Text³ kan være den app, der åbner disse filer, når du dobbeltklikker på dem. Du kan ændre det senere under Indstillinger › Generelt.
default-apps-body-windows = I Windows vælger du selv standardapps: Text³ åbner Indstillinger › Standardapps, hvor du vælger Text³ for hver filtype.
default-apps-unavailable = Denne kopi af Text³ kan ikke ændre standardapps: den er en bærbar kopi, eller på macOS blev den ikke startet fra Text³.app.
# Do not translate xdg-mime and xdg-utils (program and package names).
default-apps-unavailable-xdg = Text³ kan ikke ændre standardapps: programmet xdg-mime mangler. Installer pakken xdg-utils, og åbn derefter dette vindue igen.
default-apps-stopped = Baggrundsopgaven stoppede.
default-apps-plain = Tekst og logfiler
default-apps-markdown = Markdown
default-apps-code = Kildekode og scripts
default-apps-data = Data og konfiguration
default-apps-web = Websider og typografier
default-apps-is-default = allerede Text³
default-apps-apply = Gør Text³ til standard
default-apps-open-settings = Åbn Windows-indstillinger
default-apps-not-now = Ikke nu
default-apps-close = Luk
window-close = Luk
default-apps-done = Text³ åbner nu de valgte filtyper.
default-apps-settings-opened = Windows-indstillinger er åbne: vælg Text³ for de filtyper, den skal åbne.
default-apps-failed = Standardapps kunne ikke ændres: { $reason }
settings-default-apps = Standardapps
settings-default-apps-button = Vælg filtyper…
settings-tab-general = Generelt
settings-tab-editor = Editor
settings-tab-appearance = Udseende
settings-shortcut-search = Søg efter kommandoer eller taster
settings-font = Skrifttype
settings-font-default = Indbygget monospace
settings-font-filter = Filtrér skrifttyper
settings-font-none = Ingen matchende skrifttyper
settings-font-count = { $count ->
    [one] 1 skrifttype
   *[other] { $count } skrifttyper
    }
settings-font-loading = Søger efter installerede skrifttyper…
settings-font-missing = Skrifttypen { $font } blev ikke fundet; den indbyggede skrifttype bruges.
language-auto = Registrer automatisk
language-choose = Vælg syntakssproget for denne fane
tools-xml-format = Formater XML
tools-save-macro = Gem makro…
tools-play-saved-macro = Afspil gemt makro…
tools-delete-saved-macro = Slet gemt makro…
macro-save-hint = Makronavn
macro-save-note = En gemt makro med samme navn erstattes.
macro-save-empty = Intet at gemme: optag først en makro.
macro-saved = Makro gemt: { $name }
macro-deleted = Makro slettet: { $name }
macro-name-invalid = Angiv et navn på 1 til { $max } tegn på én linje.
macro-save-too-large = Makroen er for lang til at blive gemt.
macro-save-full = Der kan højst gemmes { $max } makroer. Slet først en.
macro-save-failed = Makroerne kunne ikke gemmes: { $error }
macro-saved-hint = Skriv for at filtrere gemte makroer
macro-saved-none = Ingen gemte makroer endnu.
settings-shortcut-import-npp = Importér fra Notepad++…
settings-shortcut-import-npp-hint = Vælg en shortcuts.xml fra Notepad++. På Windows ligger den i %AppData%\Notepad++\shortcuts.xml.
settings-shortcut-import-npp-done = Importeret fra Notepad++: { $imported }. Sprunget over: { $skipped }. Tilbageværende konflikter: { $conflicts }.
settings-shortcut-import-npp-failed = Kunne ikke importere { $name }: { $reason }
settings-shortcut-import-npp-too-large = Filen er større end 1 MiB.
settings-shortcut-import-npp-invalid = Filen er ikke en gyldig shortcuts.xml fra Notepad++.
view-split-right = Opdel til højre
view-split-down = Opdel nedad
view-close-pane = Luk rude
view-focus-next-pane = Gå til næste rude
view-focus-prev-pane = Gå til forrige rude
view-focus-next-region = Gå til næste område
view-focus-prev-region = Gå til forrige område
status-pane-limit = Grænsen for ruder er nået (højst { $max }).
a11y-csv-grid = CSV-tabel
a11y-log-lines = Loglinjer
a11y-grid-cell = Række { $row }, kolonne { $column }: { $name }
a11y-grid-cell-plain = Række { $row }, kolonne { $column }
a11y-grid-column-header = Overskrift for kolonne { $column }
a11y-grid-row-header = Række { $row }
a11y-edit-field = Redigerer: { $item }
a11y-json-tree = JSON-træ
a11y-xml-tree = XML-træ
a11y-yaml-tree = YAML-træ
a11y-tree-item = Niveau { $level }
a11y-tree-item-expanded = Niveau { $level }, udvidet
a11y-tree-item-collapsed = Niveau { $level }, skjult
a11y-tree-object = Objekt, poster: { $count }
a11y-tree-list = Liste, elementer: { $count }
a11y-tree-element = Element { $name }
a11y-tree-attribute = Attribut { $name }
a11y-tree-text = Tekst
a11y-pane = Rude { $pane } af { $count }: { $name }
a11y-pane-active = Rude { $pane } af { $count }: { $name }, aktiv
a11y-pane-editor = Teksteditor, rude { $pane } af { $count }: { $name }
a11y-mermaid-flowchart = Rutediagram. Knuder: { $nodes }, forbindelser: { $links }.
a11y-mermaid-sequence = Sekvensdiagram. Deltagere: { $participants }, beskeder: { $messages }.
a11y-mermaid-state = Tilstandsdiagram. Tilstande: { $states }, overgange: { $transitions }.
a11y-mermaid-class = Klassediagram. Klasser: { $classes }, relationer: { $relations }.
a11y-mermaid-er = ER-diagram. Entiteter: { $entities }, relationer: { $relations }.
a11y-mermaid-gantt = Gantt-diagram, { $title }. Afsnit: { $sections }, opgaver: { $tasks }, fra { $start } til { $end }.
a11y-mermaid-gantt-untitled = Gantt-diagram. Afsnit: { $sections }, opgaver: { $tasks }, fra { $start } til { $end }.
preview-mermaid-gantt-excludes = Udeladte dage ignoreres; varigheder tæller kalenderdage.
a11y-mermaid-pie = Cirkeldiagram, { $title }. { $list }.
a11y-mermaid-pie-untitled = Cirkeldiagram. { $list }.
a11y-mermaid-journey = Brugerrejse, { $title }. Afsnit: { $sections }, opgaver: { $tasks }.
a11y-mermaid-journey-untitled = Brugerrejse. Afsnit: { $sections }, opgaver: { $tasks }.
preview-mermaid-journey-score = { $score }/5
a11y-mermaid-timeline = Tidslinje, { $title }. Perioder: { $periods }, begivenheder: { $events }.
a11y-mermaid-timeline-untitled = Tidslinje. Perioder: { $periods }, begivenheder: { $events }.
a11y-mermaid-mindmap = Mindmap, { $root }. Idéer: { $ideas }.
a11y-mermaid-quadrant = Kvadrantdiagram, { $title }. Punkter: { $list }.
a11y-mermaid-quadrant-untitled = Kvadrantdiagram. Punkter: { $list }.
preview-mermaid-pie-ignored = Udsnit med nul eller negative værdier vises ikke.
a11y-task-empty = Tom opgave
a11y-shortcut-change = Skift genvej for { $command }
a11y-shortcut-change-current = Skift genvej for { $command }, nu { $keys }
a11y-shortcut-reset = Nulstil genvej for { $command }
status-line-ending-choose = Skift linjeskift i filen
status-encoding-choose = Genåbn eller gem med en anden tegnkodning
status-indent-choose = Skift indrykningen i denne fil
status-position-choose = Gå til linje
a11y-settings-sections = Indstillingsafsnit
a11y-tab-strip = Åbne filer
a11y-tab-unsaved = { $name }, ikke-gemte ændringer
a11y-tab-log = { $name }, logfremviser, skrivebeskyttet
a11y-tab-compare = { $left } sammenlignet med { $right }
migration-copied = Indstillinger og data fra en tidligere version blev kopieret til Text³. De gamle mapper blev ikke ændret.

# Character and word count (status bar)
# How one thousand is written with digit grouping: the characters between
# 1 and 000 separate groups of three digits.
number-thousand = 1{ "." }000
count-status = Tegn: { $chars } · Ord: { $words }
count-status-selection = Tegn: { $chars } af { $total-chars } · Ord: { $words } af { $total-words }
count-choose = Antal tegn, ord, linjer og byte
count-a11y-pending = Tegn og ord: endnu ikke talt. Åbn for at tælle.
count-heading-selection = Markering
count-heading-document = Dokument
count-characters = Tegn
count-characters-no-spaces = Tegn (uden mellemrum)
count-words = Ord
count-lines = Linjer
count-bytes = Byte ({ $encoding })
count-unencodable = Nogle tegn kan ikke gemmes som { $encoding }.
count-counting = Tæller…
settings-show-counts = Vis antal tegn og ord på statuslinjen
view-folder-sidebar = Mappesidepanel
file-open-folder = Åbn mappe…
view-reveal-in-sidebar = Vis aktiv fil i sidepanelet
sidebar-refresh = Opdatér
sidebar-close = Luk mappesidepanelet
sidebar-name = Mappesidepanel: { $folder }
sidebar-name-empty = Mappesidepanel
sidebar-empty-title = Ingen mappe åben
sidebar-empty-body = Åbn en mappe for at se dens filer her.
sidebar-loading = Indlæser…
sidebar-more = { $count ->
    [one] … og 1 mere
   *[other] … og { $count } mere
    }
sidebar-failed = Mappen kunne ikke læses: { $reason }
sidebar-open = Åbn
sidebar-open-other-pane = Åbn i den anden rude
sidebar-new-file = Ny fil
sidebar-new-folder = Ny mappe
sidebar-rename = Omdøb
sidebar-trash = Flyt til papirkurven
sidebar-name-field = Navn
sidebar-trashed = { $name } flyttet til { $bin }
sidebar-bin-macos = papirkurven
sidebar-bin-windows = papirkurven
sidebar-bin-other = papirkurven
sidebar-trash-title = Flyt { $name } til { $bin ->
   *[other] papirkurven
    }?
sidebar-trash-body = Elementer indeni: { $count }. Du kan gendanne den fra { $bin ->
   *[other] papirkurven
    }.
sidebar-err-exists = { $name } findes allerede her.
sidebar-err-invalid = Et navn må ikke være tomt eller indeholde \ : * ? { "\"" } < > |.
sidebar-err-outside = Det ligger uden for den åbne mappe.
sidebar-err-rename = Kunne ikke omdøbe { $name }: { $reason }. Intet er ændret.
sidebar-err-create = Kunne ikke oprette { $name }: { $reason }. Intet er ændret.
sidebar-err-trash = { $name } kunne ikke flyttes til { $bin }: { $reason }. Den blev ikke slettet.
sidebar-renamed = Omdøbt: { $name }
sidebar-created = Oprettet: { $name }
file-rename = Omdøb fil
goto-anything-no-folder = Gem filen eller åbn en mappe for at vise dens filer.

language-open-folder = Åbn mappen med sprogdefinitioner
language-folder-failed = Mappen med sprogdefinitioner kunne ikke åbnes: { $reason }
language-loaded = Sproget “{ $name }” er indlæst.
language-error-line = { $file }, linje { $line }: { $reason }
language-error-format = forventede nøgle = værdi
language-error-key = ukendt nøgle “{ $key }”
language-error-value = “{ $key }” har en værdi, der ikke er tilladt
language-error-limit = “{ $key }” har mere end { $max } elementer
language-error-name = { $file }: navnet mangler eller bruges allerede af et andet sprog
language-error-size = { $file } er større end { $max } KB
language-error-read = { $file } kunne ikke læses: { $reason }
language-error-encoding = { $file } er ikke UTF-8-tekst
language-error-too-many = { $file } blev ikke læst: kun de første { $max } sprogfiler læses
language-error-skipped = { $error }. Filen blev ikke indlæst; andre sprog virker stadig. Ret den, og gem igen.

language-pick-hint = Skriv for at filtrere syntakssprog
theme-error-line = { $file }, linje { $line }: { $reason }
theme-error-format = forventede nøgle = værdi
theme-error-key = ukendt nøgle “{ $key }”
theme-error-color = “{ $key }” er ikke en #RRGGBB-farve
theme-error-style = “{ $key }” kan efter farven kun følges af bold, italic eller underline
theme-error-name = { $file }: navnet mangler
theme-error-size = { $file } er større end { $max } KB
theme-error-encoding = { $file } er ikke UTF-8-tekst
theme-error-read = { $file } kunne ikke læses: { $reason }
theme-error-too-many = { $file } blev ikke læst: kun de første { $max } temafiler læses
theme-error-kept = { $error }. Temaet beholder sit nuværende udseende; ret filen, og gem igen.
theme-file-missing = Temafilen mangler eller er tom. Temaet beholder sit nuværende udseende; gendan filen, og gem den.
theme-contrast-low = Lav kontrast: “{ $key }” på “{ $background }” er { $ratio }:1. Mindst { $needed }:1 anbefales.

file-print = Udskriv…
file-export-pdf = Eksportér som PDF…
print-line-numbers = Linjenumre
print-syntax-colors = Syntaksfarver
print-header-footer = Sidehoved og sidefod
print-range = Tekst, der udskrives
print-range-all = Al tekst
print-range-selection = Markering
print-markdown-label = Markdown:
print-markdown = Markdown
print-markdown-source = Kilde
print-markdown-preview = Eksempel
print-page-of = Side { $page } af { $pages }
print-preparing = Forbereder { $name } til udskrivning
print-failed = { $name } blev ikke udskrevet. Din tekst er uændret.
print-quit-waiting = Text³ afslutter, når { $name } er sendt til printeren. Afslut igen for at afslutte nu.
print-quit-waiting-export = Text³ afslutter, når { $pdf } er gemt. Afslut igen for at afslutte nu uden den.
pdf-export-title = Eksportér som PDF
pdf-export-button = Eksportér
pdf-export-selection = Kun markering
pdf-exporting = Eksporterer { $pdf }. Tryk på Esc for at stoppe.
pdf-exported = { $pdf } er eksporteret
pdf-export-failed = { $pdf } blev ikke gemt: { $reason }. Din tekst er uændret. Vælg et andet sted, og prøv igen.
pdf-export-tab-closed = { $pdf } blev ikke eksporteret: fanen blev lukket.
pdf-reason-denied = du må ikke gemme i den mappe
pdf-reason-full = disken er fuld
pdf-reason-no-printer = printeren “Microsoft Print to PDF” er slået fra i Windows-funktioner eller ikke installeret
pdf-reason-printer = printeren “Microsoft Print to PDF” meldte et problem med jobbet
pdf-reason-other = systemet kunne ikke skrive PDF-filen
pdf-reason-open = den fil er åben i Text³
pdf-export-in-use = { $pdf } bruges af en anden app, så den blev ikke erstattet. Den nye PDF er { $kept }.
pdf-export-appeared = En fil med navnet { $pdf } dukkede op under eksporten, så den blev ikke erstattet. Den nye PDF er { $kept }.
goto-anything-moved = Denne genvej udskriver nu. Gå til hvad som helst er { $shortcut }.
macos-local-network-usage = Lader udskriftsdialogen finde printere på dit lokale netværk. Text³ bruger det ikke til andet.

# Toolbar (#548)
view-toolbar = Værktøjslinje
menu-show = Vis eller skjul
settings-tab-toolbar = Værktøjslinje
settings-toolbar-show = Vis værktøjslinjen
settings-toolbar-items = Elementer på værktøjslinjen
settings-toolbar-move-up = Flyt op
settings-toolbar-move-down = Flyt ned
settings-toolbar-remove = Fjern
settings-toolbar-add-command = Tilføj kommando…
settings-toolbar-add-separator = Tilføj skillelinje
settings-toolbar-reset = Nulstil til standard
settings-toolbar-hint = Kommandoer tilføjes efter det valgte element. Træk elementer for at ændre rækkefølgen.
settings-toolbar-separator = Skillelinje
settings-toolbar-empty = Værktøjslinjen har ingen elementer. Tilføj en kommando, eller nulstil til standard.
settings-toolbar-moved = { $command }, position { $position } af { $count }
toolbar-customize = Tilpas værktøjslinje…
toolbar-hide = Skjul værktøjslinje
toolbar-remove-item = Fjern fra værktøjslinjen
toolbar-more = Flere kommandoer på værktøjslinjen
a11y-toolbar = Værktøjslinje
palette-add-to-toolbar = Vælg en kommando, der skal tilføjes til værktøjslinjen
palette-on-toolbar = På værktøjslinjen

# Toolbar appearance (#780)
toolbar-display = Vis
toolbar-icons-only = Kun ikoner
toolbar-icons-text = Ikoner og tekst
toolbar-text-only = Kun tekst
toolbar-icon-size = Ikonstørrelse
toolbar-icon-small = Lille
toolbar-icon-large = Stor
toolbar-change-icon = Skift ikon…
toolbar-reset-icon = Nulstil ikon

# Change marks against the committed version (#466)
tools-compare-committed = Sammenlign med committet version
compare-committed-label = Committet version
edit-next-change = Næste ændring
edit-prev-change = Forrige ændring
edit-stage-change = Stage ændring
edit-discard-change = Kassér ændring
change-staged = Ændring { $index } af { $total } er staget.
change-staged-unsaved = Ændring { $index } af { $total } er staget fra teksten i editoren (ikke gemt endnu).
change-discarded = Ændring { $index } af { $total } er kasseret.
change-already-staged = Ændring { $index } er allerede staget.
change-none-here = Der er ingen ændring ved markøren.
change-err-no-git = Git blev ikke fundet. Intet blev ændret.
change-err-locked = Git er optaget af en anden handling (index.lock). Prøv igen om lidt.
change-err-conflict = Filen har flettekonflikter. Løs dem først.
change-err-failed = Ændringen kunne ikke stages: { $reason }. Din tekst er uændret.
change-err-encoding = Kun UTF-8-filer kan stages. Intet blev ændret.
settings-change-marks = Markér ændrede linjer i margenen
change-added = Ændring { $index } af { $total }, { $count ->
    [1] linje { $first }
   *[other] linjer { $first } til { $last }
    }, tilføjet
change-changed = Ændring { $index } af { $total }, { $count ->
    [1] linje { $first }
   *[other] linjer { $first } til { $last }
    }, ændret
change-deleted = Ændring { $index } af { $total }, slettet før linje { $line }
change-deleted-end = Ændring { $index } af { $total }, slettet i slutningen
change-none = Ingen ændringer siden sidste commit.
change-not-committed = Denne fil har ingen committet version.
change-too-large = Filen er for stor til ændringsmarkeringer.
compare-committed-unavailable = Læsningen af den committede version kunne ikke startes.
change-tip-added = Tilføjet linje
change-tip-changed = Ændret linje
change-tip-deleted = Slettede linjer ovenfor
settings-keymode = Tastetilstand
settings-keymode-standard = Standard
settings-keymode-vim = Vim
view-vim-mode = Vim-taster
vim-mode-normal = NORMAL
vim-mode-insert = INDSÆT
vim-mode-visual = VISUEL
vim-mode-visual-line = VISUEL LINJE
vim-announce-normal = Normal tilstand
vim-announce-insert = Indsæt-tilstand
vim-announce-visual = Visuel tilstand
vim-announce-visual-line = Visuel linjetilstand
vim-too-large = Det antal ville give for meget tekst. Intet blev ændret.
vim-label-search = Søg
vim-label-search-back = Søg baglæns
vim-label-command = Kommandolinje
vim-not-found = Mønsteret blev ikke fundet: { $pattern }
vim-no-search = Ingen tidligere søgning
vim-not-a-command = Ikke en Text³-kommando: { $text }
vim-press-esc = Intet blev ændret. Tryk på Esc for at fortsætte.
vim-macro-not-kept = Makroen { $name } blev ikke optaget: musen, menuer og søgninger kan ikke afspilles.
vim-macro-none-yet = Der er ingen makro at gentage.
vim-macro-missing = Der er ingen makro { $name }.
vim-macro-ended = Makroen blev stoppet: den kørte for længe eller lavede for meget tekst. Fortryd fjerner det hele.

# Extension packages, data only (#942). A package is a folder in the
# extensions folder; “package” and “extension” mean that, not a software
# update or a spelling dictionary.
extensions-open-folder = Åbn mappen med udvidelser
extensions-folder-failed = Mappen med udvidelser kunne ikke åbnes: { $reason }
menu-extensions = Udvidelser
extensions-install-folder = Installer udvidelse fra mappe…
extensions-install-file = Installer udvidelse fra fil…
extensions-file-filter = Udvidelsesarkiv
extensions-manage = Administrer udvidelser…
extensions-use = Brug udvidelser
extensions-none = Ingen udvidelser er installeret.
extension-not-loaded = Ikke indlæst: { $reason }
extension-remove = Fjern…
extension-remove-name = Fjern “{ $name }”…
extension-install-title = Installer “{ $name }”?
extension-replace-title = Erstat “{ $name }”?
extension-install-version = Version { $version }
extension-install-author = Forfatter: { $author }
extension-install-description = Beskrivelse: { $description }
extension-install-contents = Sprog: { $languages }, temaer: { $themes }, opskrifter: { $recipes }
extension-install-data-only = Den indeholder kun data. Ingen kode køres.
extension-install-commands = Kommandoer: { $names }
extension-command-name = “{ $name }”
extension-code-unavailable = Denne version af Text³ kører ikke kode fra udvidelser, så udvidelsens kommandoer er ikke tilgængelige.
extension-install-hash = SHA-256
extension-replace-installed = Installeret: version { $version }
extension-replace-new = Ny: version { $version }
extension-replace-note = De installerede filer fjernes.
extension-replace-unreadable = Den installerede version kan ikke læses.
extension-install-confirm = Installer
extension-replace-confirm = Erstat
extension-installed = Udvidelsen er installeret: { $name }
extension-preparing = Kontrollerer udvidelsen…
extension-same = Denne udvidelse er allerede installeret.
extension-install-failed = Ikke installeret: { $reason }. Intet blev ændret.
extension-error-archive = arkivet er beskadiget eller kan ikke læses
extension-error-entry = “{ $file }” har en sti, der ikke er tilladt
extension-error-duplicate = “{ $file }” forekommer to gange
extension-error-archive-size = arkivet indeholder for mange data, når det pakkes ud
extension-error-write = filerne kunne ikke skrives
extension-error-changed = den installerede udvidelse blev ændret, efter at dialogen blev vist
extension-error-read = filerne kunne ikke læses
extension-what-mb = MB
extension-error-package = { $package }: { $reason }
extension-error-manifest = package.toml mangler eller er ugyldig
extension-error-id = mappenavnet må kun bruge a-z, 0-9 og “-”, højst 32 tegn
extension-error-file-id = filnavnet må kun bruge a-z, 0-9 og “-”, højst 32 tegn
extension-error-limit = mere end { $max } { $what }
extension-what-packages = pakker
extension-what-files = filer
extension-error-link = “{ $file }” er et link; links følges ikke
extension-error-recipe = { $file } er ikke UTF-8-tekst på højst { $max } KB
extension-error-module = { $file } mangler eller er større end { $max } MB
extension-error-wasm = { $file } er ikke et WebAssembly-modul
extension-error-api = package.toml beder om en “api”, som denne version af Text³ ikke har
extension-error-commands = kommandoer kræver “api = 1”, nøglerne “command.1” til “command.16”, hver med et navn på 1 til 40 tegn uden anførselstegn, og filen { $file }
extension-error-clash = “{ $name }” bruges allerede; denne blev ikke indlæst
extension-error-claimed = “{ $name }” bruger filtyper, som et indbygget sprog allerede håndterer; denne blev ikke indlæst
extension-error-more = og { $count } problemer mere
tools-run-extension-command = Kør udvidelseskommando…
extension-command-entry = Udvidelsen “{ $package }”: { $command }
extension-command-hint = Vælg en udvidelseskommando
extension-command-none = Ingen udvidelseskommandoer. Installer en udvidelse, der har nogen.
extension-command-done = { $name } er færdig.
extension-command-failed = { $name } blev ikke kørt: { $reason }. Din tekst blev ikke ændret.
extension-command-message = { $name } ændrede intet. Besked fra udvidelsen: { $message }
extension-command-stale = Fanen eller teksten blev ændret, mens { $name } kørte. Din tekst blev ikke ændret.
extension-command-dialog = Et dialogvindue var åbent, da { $name } var færdig. Din tekst blev ikke ændret.
extension-reason-limit = den kræver mere tid eller hukommelse, end en udvidelse må bruge
extension-reason-input = teksten er større end { $max } MB
extension-reason-result = resultatet er for stort
extension-reason-code = koden kunne ikke køres
extension-reason-changed = filerne er ændret; vælg kommandoen igen
extension-reason-encoding = filen er ikke UTF-8
extension-reason-cancelled = den blev annulleret
extension-reason-gone = udvidelsen blev slået fra eller fjernet
extension-turned-off = Udvidelsen “{ $name }” blev slået fra efter at have nået en grænse tre gange. Du kan slå den til i Indstillinger › Udvidelser.
extension-install-code = Den indeholder kode: { $count ->
        [one] 1 tekstkommando
       *[other] { $count } tekstkommandoer
    }. Koden får kun den tekst, du kører den på, og nogle få oplysninger om den (sprog, linjeskift, tabulatorbredde). Den har ikke adgang til dine filer eller netværket.
extension-what-recipe-mb = MB opskriftsfiler

settings-icons = Ikoner
settings-icons-default = Text³ (standard)
icon-pack-error-size = Ikonpakken “{ $name }” er større end { $max } KB; de indbyggede ikoner bruges
icon-pack-error-encoding = Ikonpakken “{ $name }” er ikke UTF-8-tekst; de indbyggede ikoner bruges
icon-pack-error-read = Ikonpakken “{ $name }” kunne ikke læses: { $reason }
icon-pack-skipped = Ikonpakken “{ $name }”: { $count } bruges ikke, de indbyggede ikoner tegnes i stedet. Første problem i linje { $line }: { $reason }
icon-pack-why-syntax = blev ikke forstået
icon-pack-why-range = et tal ligger uden for -2 til 18 (cirkelradius 0,1 til 10)
icon-pack-why-size = for mange segmenter eller punkter
icon-pack-why-duplicate = ikonet er defineret to gange
icon-pack-why-many = kun de første 200 ikoner læses

# Recipes (#956)
menu-recipes = Opskrifter
tools-run-recipe = Kør opskrift…
tools-open-recipes-folder = Åbn opskriftsmappen
recipe-palette-entry = Opskrift: { $name }
recipe-pick-hint = Vælg en opskrift at køre
recipe-pick-none = Ingen opskrifter endnu. Læg .t3recipe.json-filer i opskriftsmappen (Værktøjer › Opskrifter › Åbn opskriftsmappen).
recipe-error-step-failed = Trin { $n } ({ $action }) kunne ikke køres: { $reason }. Din tekst blev ikke ændret.
recipe-error-unknown-step = Denne opskrift bruger en handling, som Text³ ikke har ({ $id }). Den blev ikke kørt.
recipe-error-invalid = Denne opskriftsfil er ikke gyldig. Din tekst blev ikke ændret.
recipe-cancelled = Opskriften blev annulleret. Din tekst blev ikke ændret.
recipe-done = Opskriften er færdig. Trin: { $count }. Fortryd gendanner den.
recipe-stale = Teksten blev ændret, mens opskriften kørte. Din tekst blev ikke ændret.
recipe-reason-too-large = resultatet er større end 64 MB
recipe-running = Kører { $name }…
recipe-preview-title = Forhåndsvisning: { $name }
recipe-preview-confirm = Anvend opskrift
recipe-folder-failed = Opskriftsmappen kunne ikke åbnes: { $reason }
recipe-loading = Leder efter opskrifter…
recipe-error-crashed = Opskriften stoppede uventet. Din tekst blev ikke ændret.
recipe-example-tidy-lines = Ryd op i linjer
recipe-example-unique-sorted = Unikke sorterede linjer
recipe-example-base64-json = Afkod Base64 til læsbar JSON
recipe-example-json-url = Minimer JSON til en URL
recipe-example-spaces-lf = Mellemrum og LF
recipe-example-label = { $name } (eksempel)
tools-copy-example-recipe = Kopiér eksempelopskrift…
recipe-copy-hint = Vælg et eksempel at kopiere
recipe-copied = Kopieret til dine opskrifter: { $name }
recipe-copy-failed = Eksemplet kunne ikke kopieres: { $reason }
tools-save-recipe = Gem seneste handlinger som opskrift…
recipe-save-hint = Opskriftens navn
recipe-save-note = Trin: { $steps }. En af dine opskrifter med samme navn bliver erstattet.
recipe-save-empty = Intet at gemme. Brug først en handling i Værktøjer, f.eks. Sorter linjer.
recipe-save-too-long = Der kan højst gemmes { $max } handlinger. Intet blev gemt.
recipe-save-full = Der kan højst gemmes { $max } opskrifter. Slet først en.
recipe-saved = Opskrift gemt: { $name }
recipe-save-failed = Opskriften kunne ikke gemmes: { $reason }
tools-new-recipe = Ny opskrift…
tools-edit-recipe = Rediger opskrift…
recipe-editor-title = Opskriftseditor
recipe-edit-hint = Vælg en opskrift at redigere
recipe-steps = Trin
recipe-add-step = Tilføj trin…
recipe-no-steps = Ingen trin endnu. Tilføj et trin.
recipe-step-remove-empty = Fjern tomme linjer
recipe-step-reverse = Vend linjernes rækkefølge
recipe-name-taken = Der findes allerede en opskrift med dette navn.
settings-editor-example-recipes = Vis eksempelopskrifter
save-cut-title = { $name } blev ikke gemt færdig
save-cut-incomplete = Filen kan være ufuldstændig.
save-cut-missing = Filen findes ikke længere på disken.
save-cut-unchecked = Text³ kan ikke læse filen nu, så den kan være ufuldstændig.
save-cut-kept = Text³ har gemt en kopi af den tekst, filen indeholdt før den gemning ({ $date }).
save-cut-newer = Din nyere tekst, der ikke er gemt, er også gendannet i fanen for denne fil.
save-cut-stays = Kopien bliver liggende, indtil du sletter den.
save-cut-bad-copy = Text³ kan ikke læse kopien af den tidligere tekst.
save-cut-open = Åbn gammel tekst
save-cut-later = Senere
save-cut-delete = Slet gammel tekst
save-cut-tab = { $name } (gammel tekst)
save-cut-conflict-body = Den seneste gemning af denne fil blev ikke færdig. Hvis du overskriver, erstattes det, der er i den nu.
save-cut-delete-failed = Den gamle tekst kunne ikke slettes: { $reason }
error-file-dialog-unavailable = Ingen fildialog blev fundet. Installer xdg-desktop-portal-gtk eller zenity; dine ændringer er stadig åbne.
