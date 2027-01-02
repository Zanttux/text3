# Machine translation by Claude (AI); review by a native speaker required before release.
app-name = Text³
menu-file = Bestand
file-open = Open…
file-save = Bewaar
status-tabs = { $count ->
    [one] Eén tabblad
   *[other] { $count } tabbladen
    }
error-open = Kan { $name } niet openen.
menu-edit = Wijzig
file-new = Nieuw tabblad
file-save-as = Bewaar als…
edit-undo = Herstel
edit-redo = Opnieuw
edit-select-all = Selecteer alles
untitled = Naamloos
window-title = { $dirty ->
    [yes] ● { $name } — Text³
   *[no] { $name } — Text³
    }
status-position = Rg { $line }, Kol { $column }
status-selections = { $count ->
    [one] 1 selectie
   *[other] { $count } selecties
    }
status-saved = { $name } bewaard
encoding-utf8 = UTF-8
encoding-utf8-bom = UTF-8 met BOM
encoding-utf16le = UTF-16 LE
encoding-utf16be = UTF-16 BE
line-ending-lf = LF
line-ending-crlf = CRLF
line-ending-cr = CR
line-ending-mixed = Gemengde regeleinden
editor-accessible-name = Teksteditor
button-save = Bewaar
button-dont-save = Niet bewaren
button-cancel = Annuleer
button-apply = Toepassen
button-ok = OK
button-overwrite = Overschrijf
button-save-as = Bewaar als…
dialog-unsaved-title = Wijzigingen in { $name } bewaren?
dialog-unsaved-body = Je wijzigingen gaan verloren als je ze niet bewaart.
dialog-conflict-title = { $name } is op schijf gewijzigd
dialog-conflict-body = Een ander programma heeft dit bestand gewijzigd nadat je het opende. Overschrijven vervangt die wijzigingen.
dialog-readonly-title = { $name } is alleen-lezen
dialog-readonly-body = Bewaar in plaats daarvan een kopie onder een andere naam.
error-open-encoding = { $name } is geen UTF-8- of UTF-16-tekst. Het bestand is niet geopend, dus de inhoud is ongewijzigd. Kies de codering via Bestand > Opnieuw openen met codering.
error-save = Kan { $name } niet bewaren: { $reason }
menu-window = Venster
edit-cut = Knip
edit-copy = Kopieer
edit-paste = Plak
app-quit = Stop Text³
app-hide = Verberg Text³
app-hide-others = Verberg andere
app-show-all = Toon alles
window-minimize = Minimaliseer
window-zoom = Zoom
status-recovered = Niet-bewaarde wijzigingen van de vorige sessie zijn hersteld
status-recovery-failed = Kan geen herstelkopie bewaren: { $reason }
status-hot-exit-failed = Kan niet-opgeslagen wijzigingen niet bewaren voor de volgende start ({ $reason }); in plaats daarvan wordt gevraagd.
status-hot-exit-too-large = { $name } is te groot om te bewaren voor de volgende start; in plaats daarvan wordt gevraagd.
end-session-saving = Niet-opgeslagen wijzigingen bewaren voor de volgende start
quit-waiting-unsaved = Text³ sluit af zodra je niet-opgeslagen wijzigingen zijn bewaard voor de volgende start.
quit-waiting-history = Text³ sluit af zodra { $name } in de lokale geschiedenis staat. Sluit nogmaals af om nu te stoppen.
quit-waiting-history-clear = Text³ sluit af zodra de lokale geschiedenis is gewist. Sluit nogmaals af om nu te stoppen.
status-restored-changed = { $name } is op de schijf gewijzigd nadat je niet-opgeslagen wijzigingen waren bewaard. Je tekst staat in het tabblad; het bestand is niet aangeraakt.
status-restored-missing = { $name } staat niet meer op de schijf. De niet-opgeslagen tekst blijft in het tabblad; opslaan maakt het bestand opnieuw aan.
edit-duplicate-line = Dupliceer regel
edit-delete-line = Verwijder regel
edit-join-lines = Regels samenvoegen
edit-move-line-up = Verplaats regel omhoog
edit-move-line-down = Verplaats regel omlaag
file-close-tab = Sluit tabblad
file-reopen-tab = Open gesloten tabblad opnieuw
window-next-tab = Volgend tabblad
window-prev-tab = Vorig tabblad
tab-close = Sluit tabblad
tab-missing-on-disk = Niet gevonden op de schijf
tab-read-only = Alleen-lezen
# Tooltip and accessible name of the arrow buttons at the left of the tab row.
# They scroll the row; they do not switch to another tab.
tabs-scroll-left = Tabbladen naar links scrollen
tabs-scroll-right = Tabbladen naar rechts scrollen
edit-find = Zoek…
edit-find-next = Zoek volgende
edit-find-prev = Zoek vorige
edit-replace = Vervang…
find-placeholder = Zoek
replace-placeholder = Vervang door
find-match-case = Hoofdlettergevoelig
find-whole-word = Heel woord
find-regex = Reguliere expressie
find-no-results = Geen resultaten
find-count = { $total ->
    [one] 1 overeenkomst
   *[other] { $total } overeenkomsten
    }
find-count-current = { $current } van { $total }
find-prev = Vorige overeenkomst
find-next = Volgende overeenkomst
find-close = Zoeken sluiten
folder-close = Zoeken in map sluiten
replace-one = Vervang
replace-all = Vervang alles
status-replaced = { $count ->
    [one] 1 overeenkomst vervangen
   *[other] { $count } overeenkomsten vervangen
    }
language-plain = Platte tekst
menu-view = Weergave
app-settings = Instellingen…
menu-zoom = Zoomen
view-zoom-in = Zoom in
view-zoom-out = Zoom uit
view-zoom-reset = Werkelijke grootte
settings-title = Instellingen
settings-font-size = Lettergrootte
settings-font-size-value = { $size } pt
settings-tab-width = Tabbreedte
settings-insert-spaces = Spaties invoegen bij drukken op Tab
settings-theme = Thema
settings-theme-system = Volg systeem
settings-theme-system-detail = Volgt de systeeminstellingen voor licht, donker en hoog contrast.
settings-theme-open-folder = Themamap openen
settings-theme-import = Thema importeren…
settings-theme-import-hint = Kies een TextMate-.tmTheme of een VS Code-kleurthema (.json). Het wordt eenmalig omgezet naar een .theme-bestand in de themamap.
settings-theme-import-done = Geïmporteerd als { $file }. Kleuren: { $colours }. Ongebruikte instellingen: { $dropped }.
settings-theme-import-failed = { $name } kon niet worden geïmporteerd: { $reason }
settings-theme-import-too-large = Het bestand is groter dan 1 MiB.
settings-theme-import-invalid = Het bestand is geen TextMate-.tmTheme of VS Code-kleurthema.
settings-theme-import-no-colours = Het thema heeft geen kleuren die Text³ kan gebruiken.
settings-theme-import-no-folder = Er is geen instellingenmap.
# Settings › Appearance check box. The arrows scroll the row of open-file tabs sideways.
settings-tab-scroll-arrows = Pijlen tonen om door de tabbladen te scrollen
settings-tab-scroll-arrows-detail = De pijlen verschijnen links van de tabbladen als niet alle tabbladen passen.
settings-theme-folder-failed = De themamap kon niet worden geopend: { $reason }
settings-theme-light = Licht
settings-theme-dark = Donker
settings-restore-session = Bestanden van de vorige sessie opnieuw openen
settings-hot-exit = Niet-opgeslagen wijzigingen onthouden bij afsluiten
settings-hot-exit-detail = Afsluiten zonder vragen per niet-opgeslagen tabblad. Niet-opgeslagen en naamloze tabbladen komen bij de volgende start terug met hun tekst, ook als het opnieuw openen van bestanden van de vorige sessie uit staat. Bij het sluiten van één tabblad wordt nog steeds gevraagd.
settings-auto-save = Bestanden automatisch bewaren
settings-auto-save-detail = Bewaart een bestand dat al een naam heeft wanneer je het tabblad of het venster verlaat en na een korte typpauze. Een bestand dat op schijf is gewijzigd, wordt nooit vervangen.
settings-language = Taal
settings-language-system = Volg systeem
settings-language-note = Taalwijzigingen worden toegepast nadat Text³ opnieuw is gestart.
settings-save-failed = Kan instellingen niet bewaren: { $reason }
tools-export-settings = Instellingen exporteren…
tools-import-settings = Instellingen importeren…
settings-file-filter = Text³-instellingen
settings-exported = Instellingen geëxporteerd.
settings-exported-macros = Instellingen geëxporteerd. Macro’s bevatten de tekst die tijdens het opnemen is getypt.
settings-export-failed = Instellingen niet geëxporteerd: { $reason }
settings-import-failed = Instellingen niet geïmporteerd: { $reason }
settings-import-other = het bestand is beschadigd of is geen geëxporteerd instellingenbestand
settings-import-newer = het bestand is geëxporteerd door een nieuwere versie van Text³
settings-import-macros-full = er zouden te veel macro’s zijn
settings-import-same = Deze instellingen zijn al in gebruik.
settings-import-title = Instellingen importeren?
settings-import-button = Importeren
settings-import-changes = Instellingen die veranderen: { $count }
settings-import-change = { $name }: { $old } → { $new }
settings-import-more = en nog { $count }
settings-import-shortcuts = Sneltoetsen die veranderen: { $count }
settings-import-themes = Thema’s: { $added } toegevoegd, { $replaced } vervangen
settings-import-languages = Talen: { $added } toegevoegd, { $replaced } vervangen
settings-import-recipes = Recepten: { $added } toegevoegd, { $replaced } vervangen
settings-import-macros = Macro’s: { $added } toegevoegd, { $replaced } vervangen
settings-import-note = Er wordt niets verwijderd. Het bevat alleen gegevens. Er wordt geen code uitgevoerd.
settings-import-backup = De huidige instellingen worden eerst bewaard als { $file }. Importeer dat bestand om terug te gaan. Toegevoegde onderdelen blijven.
settings-import-no-backup = de huidige instellingen konden niet eerst worden bewaard: { $reason }
settings-import-left = { $reason }. Al gewijzigd: { $items }
settings-imported = Instellingen geïmporteerd.
settings-value-on = Aan
settings-value-off = Uit
view-command-palette = Opdrachtpalet…
palette-placeholder = Typ een opdracht
view-markdown-source = Markdown-bron
view-markdown-split = Markdown-bron en voorvertoning
view-markdown-preview = Markdown-voorvertoning
preview-too-large = Dit document is te groot voor een voorvertoning.
preview-mermaid-unsupported-type = Diagramtype wordt niet ondersteund; de bron wordt getoond.
preview-mermaid-unsupported-syntax = Het diagram gebruikt syntaxis die niet getekend kan worden; de bron wordt getoond.
preview-mermaid-too-large = Het diagram is te groot om te tekenen; de bron wordt getoond.
menu-tools = Gereedschap
menu-encoding = Codering
menu-format = Opmaken en valideren
menu-clean-lines = Regels sorteren en opschonen
menu-case = Hoofdletters wijzigen
menu-convert = Converteren
menu-line-endings = Regeleinden
menu-indentation = Inspringing
menu-compare = Vergelijken
menu-macros = Macro’s
menu-folding = Invouwen
menu-panes = Deelvensters
menu-lines = Regels
menu-cursors = Meerdere cursors
menu-record-macro = Macro opnemen
menu-stop-macro = Macro-opname stoppen
menu-line-ending-lf = LF (Unix/macOS)
menu-line-ending-crlf = CRLF (Windows)
tools-json-validate = Valideer JSON
tools-json-format = Formatteer JSON
tools-json-minify = Minimaliseer JSON
tools-sort-lines = Sorteer regels
tools-sort-lines-desc = Sorteer regels aflopend
tools-sort-lines-natural = Sorteer regels in natuurlijke volgorde
tools-sort-lines-ignoring-case = Sorteer regels zonder onderscheid tussen hoofdletters en kleine letters
tools-unique-lines = Verwijder dubbele regels
tools-trim-trailing = Verwijder witruimte aan regeleinden
tools-upper-case = Hoofdletters
tools-lower-case = Kleine letters
tools-title-case = Beginhoofdletters
# The next five are written in the style they name, in every language.
tools-camel-case = camelCase
tools-pascal-case = PascalCase
tools-snake-case = snake_case
tools-kebab-case = kebab-case
tools-constant-case = CONSTANT_CASE
tools-base64-encode = Base64 coderen
tools-base64-decode = Base64 decoderen
tools-url-encode = URL coderen
tools-url-decode = URL decoderen
tools-timestamp-utc = Tijdstempel converteren (UTC)
tools-timestamp-local = Tijdstempel converteren (lokaal)
tools-uuid-insert = UUID invoegen
tools-base64-error = Ongeldige Base64: onverwacht teken op positie { $position }
tools-base64-not-text = Gedecodeerde Base64 is geen geldige UTF-8-tekst
tools-url-error = Ongeldige procentcodering op positie { $position }
tools-timestamp-error = Geen Unix-tijdstempel of ISO 8601-datum
tools-convert-partial = { $count ->
    [one] 1 selectie kon niet worden geconverteerd; niets gewijzigd
   *[other] { $count } selecties konden niet worden geconverteerd; niets gewijzigd
}
tools-too-large = Selectie is te groot om te converteren (limiet 10 MB)
tools-timestamp-done = Geconverteerd met { $zone }
tools-zone-local = lokale tijd (UTC{ $offset })
tools-to-lf = Zet regeleinden om naar LF
tools-to-crlf = Zet regeleinden om naar CRLF
tools-indent-default = Standaardinspringing gebruiken
tools-indent-spaces = Inspringen met spaties
tools-indent-tabs = Inspringen met tabs
tools-indent-width-2 = Tabbreedte: 2
tools-indent-width-4 = Tabbreedte: 4
tools-indent-width-8 = Tabbreedte: 8
tools-indent-to-spaces = Inspringing omzetten naar spaties
tools-indent-to-tabs = Inspringing omzetten naar tabs
tools-indent-settings = Instellingen voor inspringing…
tools-choose-language = Syntaxtaal kiezen…
tools-open-link = Link openen…
tools-json-valid = JSON is geldig
tools-done = Klaar. Herstel maakt het ongedaan.
tools-no-change = Niets te wijzigen
tools-json-error = Ongeldige JSON op regel { $line }, kolom { $column }: { $reason }
json-reason-unterminated-string = niet-afgesloten tekenreeks
json-reason-invalid-u-escape = ongeldige \u-escape
json-reason-invalid-escape = ongeldige escape
json-reason-control-character-in-string = besturingsteken in tekenreeks
json-reason-invalid-number = ongeldig getal
json-reason-unexpected-character = onverwacht teken
json-reason-unexpected-content-after-the-value = onverwachte inhoud na de waarde
json-reason-unexpected-comma = onverwachte komma
json-reason-expected-a-string-key = tekenreekssleutel verwacht
json-reason-expected = ':' verwacht
json-reason-expected-or-a-closing-bracket = ',' of een sluithaak verwacht
json-reason-expected-a-value = waarde verwacht
json-reason-empty-document = leeg document
json-reason-unexpected-end-of-input = onverwacht einde van invoer
json-reason-too-deeply-nested-to-format = te diep genest om te formatteren
tools-compare = Vergelijk met…
compare-need-two = Open een ander tabblad om mee te vergelijken.
compare-pick-placeholder = Vergelijk { $name } met
compare-count = { $count ->
    [0] Geen verschillen
    [one] 1 wijziging
   *[other] { $count } wijzigingen
    }
compare-to-left = Kopieer deze wijziging naar links
compare-to-right = Kopieer deze wijziging naar rechts
compare-stale = Een document is tijdens de vergelijking gewijzigd. De vergelijking is vernieuwd; probeer het opnieuw.
view-structured = Gestructureerde weergave (CSV, JSON, XML, YAML)
csv-delimiter = Scheidingsteken
csv-delimiter-comma = Komma
csv-delimiter-semicolon = Puntkomma
csv-delimiter-tab = Tab
csv-delimiter-pipe = Verticale streep
csv-rows = { $count ->
    [one] 1 rij
   *[other] { $count } rijen
    }
csv-unterminated = Niet-afgesloten aanhalingsteken vanaf regel { $line }
csv-truncated = De eerste 200.000 rijen worden getoond
csv-edit-cell = Cel bewerken
csv-insert-row-below = Rij eronder invoegen
csv-delete-row = Rij verwijderen
csv-read-only = Alleen-lezen bestand: het raster kan niet worden bewerkt
json-more = … nog { $count }
json-edit-value = Waarde bewerken
json-rename-key = Sleutel hernoemen
json-add-after = Erna toevoegen
json-add-inside = Erin toevoegen
json-delete-node = Verwijderen
json-read-only = Alleen-lezen bestand: de boom kan niet worden bewerkt
json-invalid-value = Geen geldige JSON-waarde
json-duplicate-key = Het object heeft al een sleutel met deze naam
xml-edit-value = Waarde bewerken
xml-edit-text = Tekst bewerken
xml-rename = Hernoemen
xml-add-attribute = Attribuut toevoegen
xml-add-child = Onderliggend element toevoegen
xml-add-after = Erna toevoegen
xml-delete = Verwijderen
xml-invalid-name = Geen geldige XML-naam
xml-duplicate-attribute = Het element heeft al een attribuut met deze naam
xml-not-well-formed = Deze wijziging zou de XML ongeldig maken
yaml-not-preserved = Deze wijziging zou andere delen van de YAML veranderen
yaml-key-too-long = Een sleutel mag hoogstens 1024 tekens lang zijn
yaml-read-only-flow = Flow-stijl (tussen haakjes geschreven) kan nog niet in de boom worden bewerkt
yaml-read-only-anchor = Waarden met een anker (&) kunnen niet in de boom worden bewerkt
yaml-read-only-tag = Waarden met een tag (!) kunnen niet in de boom worden bewerkt
yaml-read-only-alias = Aliassen (*) kunnen niet in de boom worden bewerkt
yaml-read-only-block-scalar = Tekstblokken (| of >) kunnen nog niet in de boom worden bewerkt
yaml-read-only-complex-key = Complexe sleutels kunnen niet in de boom worden bewerkt
yaml-read-only-document = Alleen het eerste document kan in de boom worden bewerkt
yaml-read-only-layout = Dit item deelt zijn regels met andere inhoud en kan hier niet worden gewijzigd
yaml-read-only-only-child = Het enige item kan niet worden verwijderd
dialog-open-link-title = Deze link openen in je webbrowser?
dialog-open-mail-title = Dit adres openen in uw e-mailprogramma?
dialog-open-link-host = Gaat naar: { $host }
button-open = Open
link-blocked = Dit soort link wordt om veiligheidsredenen niet geopend.
open-link-none = Er staat geen web- of e-mailadres bij de cursor.
link-not-found = Gekoppeld bestand niet gevonden: { $target }
enc-windows-1252 = West-Europees
enc-iso-8859-15 = West-Europees
enc-windows-1250 = Centraal-Europees
enc-iso-8859-2 = Centraal-Europees
enc-windows-1251 = Cyrillisch
enc-koi8-r = Cyrillisch
enc-windows-1253 = Grieks
enc-windows-1254 = Turks
enc-windows-1255 = Hebreeuws
enc-windows-1256 = Arabisch
enc-windows-1257 = Baltisch
enc-windows-874 = Thai
enc-shift_jis = Japans
enc-euc-jp = Japans
enc-gb18030 = Chinees, vereenvoudigd
enc-big5 = Chinees, traditioneel
enc-euc-kr = Koreaans
file-reopen-encoding = Opnieuw openen met codering…
file-save-encoding = Bewaar met codering…
encoding-reopen-title = Opnieuw openen met codering
encoding-save-title = Bewaar met codering
encoding-not-exact = Met deze codering kan het bestand niet worden geopend zonder het te wijzigen: { $reason }
encoding-unencodable = “{ $character }” kan niet worden bewaard als { $encoding }. Kies een andere codering of wijzig de tekst; er is niets geschreven.
encoding-save-first = Bewaar je wijzigingen of maak ze ongedaan voordat je opnieuw opent met een andere codering.
image-remote = Externe afbeeldingen worden niet geladen.
image-blocked = Alleen afbeeldingen in de map van dit document worden getoond.
image-unsupported = Niet-ondersteunde afbeeldingsindeling.
image-too-large = Afbeelding is te groot om te tonen.
image-unreadable = Afbeelding kan niet worden gelezen.
settings-theme-high-contrast = Hoog contrast, donker
settings-theme-high-contrast-light = Hoog contrast, licht
view-fold = Vouw in
view-unfold = Vouw uit
view-unfold-all = Vouw alles uit
settings-shortcuts = Toetscombinaties
settings-keymap-preset = Voorinstelling
settings-keymap-default = Text³
settings-keymap-notepadpp = Notepad++
settings-shortcut-change = Wijzig
settings-shortcut-reset = Herstel standaard
settings-shortcut-press = Druk op een toetscombinatie… (Esc annuleert)
settings-shortcut-moved = Toetscombinatie verplaatst van:
edit-find-in-folder = Zoek in map…
folder-search-placeholder = Zoek in map
folder-search-ignored = Genegeerde bestanden doorzoeken
folder-search-ignored-detail = Doorzoekt ook wat .gitignore noemt en buildmappen zoals target. Verborgen bestanden worden nog steeds overgeslagen.
folder-search-ignored-count = Genegeerde items niet doorzocht: { $count }
folder-search-run = Zoek
folder-search-stop = Stop
folder-search-no-folder = Kies map
folder-search-summary = { $count ->
    [one] 1 overeenkomst
   *[other] { $count } overeenkomsten
    } in { $files ->
    [one] 1 bestand
   *[other] { $files } bestanden
    }
app-check-updates = Zoeken naar updates…
update-checking = Zoeken naar updates…
update-up-to-date = Text³ { $version } is de nieuwste versie.
update-no-releases = Er zijn nog geen versies van Text³ gepubliceerd.
update-failed = Kan niet zoeken naar updates: { $reason }
update-invalid = onverwacht antwoord
update-available-title = Text³ { $version } is beschikbaar
update-available-body = Open de downloadpagina om het te downloaden. Text³ downloadt of installeert zelf niets.
update-open-page = Downloadpagina openen
update-later = Later
settings-check-updates = Controleren op updates
settings-check-updates-detail = Vraagt github.com eenmaal per dag naar de nieuwste build op dit kanaal. Er wordt niets anders verzonden.
first-run-check-updates = Eén keer per dag zoeken naar updates
first-run-check-updates-detail = Vraagt github.com naar de nieuwste release. Er wordt niets anders verzonden. Je kunt dit later wijzigen in Instellingen › Algemeen.
first-run-check-updates-nightly-detail = Zoekt naar nightly builds, die bij elke wijziging worden gemaakt en niet worden getest zoals releases. Vraagt github.com eenmaal per dag. Er wordt niets anders verzonden. Je kunt dit later wijzigen in Instellingen › Algemeen.
settings-updates-off = Uit
settings-updates-stable = Stabiele releases
settings-updates-nightly = Nightly builds
settings-updates-nightly-detail = Nightly builds worden bij elke wijziging gemaakt en worden niet getest zoals releases. Vraagt github.com eenmaal per dag. Er wordt niets anders verzonden.
update-status-available = Text³ { $version } is beschikbaar
update-status-nightly = Er is een nieuwere nightly build beschikbaar ({ $date })
update-nightly-title = Er is een nieuwere nightly build beschikbaar
update-nightly-body = Gebouwd op { $date }. Open de downloadpagina om het te downloaden. Text³ downloadt of installeert zelf niets.
file-local-history = Lokale geschiedenis…
menu-local-history = Lokale geschiedenis
file-clear-history = Wis lokale geschiedenis…
history-title = Lokale geschiedenis van { $name }
history-open = Open
history-restore = Herstel
history-empty = Nog geen bewaarde versies. Bij elke keer bewaren wordt een kopie behouden.
history-unreadable = Deze versie kan niet worden gelezen.
history-just-now = Zojuist
history-minutes-ago = { $count ->
    [one] 1 minuut geleden
   *[other] { $count } minuten geleden
    }
history-hours-ago = { $count ->
    [one] 1 uur geleden
   *[other] { $count } uur geleden
    }
history-days-ago = { $count ->
    [one] 1 dag geleden
   *[other] { $count } dagen geleden
    }
history-purge-title = Alle lokale geschiedenis verwijderen?
history-purge-body = Bewaarde kopieën van alle bestanden worden van deze computer verwijderd. Je bestanden zelf worden niet gewijzigd.
history-purge-confirm = Verwijder geschiedenis
history-purged = Lokale geschiedenis verwijderd.
settings-local-history = Lokale geschiedenis van bewaarde bestanden bijhouden
settings-local-history-detail = Houdt maximaal 50 versies per bestand 30 dagen bij, alleen op deze computer.
file-open-log = Openen in logviewer…
log-lines = { $count ->
    [one] 1 regel
   *[other] { $count } regels
    }
log-indexing = Lezen… { $percent }%
log-matches = { $count ->
    [one] 1 overeenkomende regel
   *[other] { $count } overeenkomende regels
    }
log-filter-hint = Regels filteren
log-bad-pattern = Ongeldig patroon
log-follow = Volgen
log-opened-large = { $name } is groot en is daarom alleen-lezen geopend in de logviewer.
tab-pin = Tabblad vastmaken
tab-unpin = Tabblad losmaken
edit-add-cursor-above = Cursor erboven toevoegen
edit-add-cursor-below = Cursor eronder toevoegen
edit-add-cursors-to-line-ends = Cursors aan regeleinden toevoegen
view-word-wrap = Automatische terugloop
view-check-spelling = Spelling controleren
menu-go-to = Ga naar
edit-next-spelling-error = Volgende spelfout
edit-prev-spelling-error = Vorige spelfout
spell-no-suggestions = Geen suggesties
spell-add = Toevoegen aan woordenboek
spell-ignore = Negeren in dit document
spell-no-errors = Geen spelfouten.
spell-dictionary-add-failed = Kan het woord niet toevoegen: { $error }. Opgeslagen woorden zijn ongewijzigd. Controleer het bestand van het persoonlijke woordenboek en probeer het opnieuw.
spell-search-paused = Nog bezig met zoeken naar spelfouten. Druk nogmaals op { $shortcut } om verder te gaan.
spell-search-paused-no-shortcut = Nog bezig met zoeken naar spelfouten. Kies nogmaals { $command } om verder te gaan.
spell-misspelled = Verkeerd gespeld: { $word }. Suggesties: { $suggestions }.
spell-misspelled-no-suggestions = Verkeerd gespeld: { $word }. Geen suggesties.
spell-needs-dictionary = De spellingcontrole heeft een Hunspell-woordenboek nodig. Installeer er een voor je taal (bijvoorbeeld hunspell-nl).
spell-needs-windows-language = Spellingcontrole heeft een Windows-taal met spelling nodig. Voeg er een toe via Instellingen › Tijd en taal › Taal en regio.
spell-unavailable = Spellingcontrole is op dit systeem nog niet beschikbaar.
settings-spelling-language = Taal voor spelling
settings-spelling-match = Automatisch (je talen)
view-minimap = Minikaart
view-invisible-characters = Onzichtbare tekens
status-invisibles-on = Onzichtbare tekens worden getoond.
status-invisibles-off = Onzichtbare tekens zijn verborgen.
view-indent-guides = Inspringlijnen
status-indent-guides-on = Inspringlijnen worden getoond.
status-indent-guides-off = Inspringlijnen zijn verborgen.
view-column-guide = Kolomlijn
status-wrap-on = Lange regels lopen nu terug op de vensterbreedte.
status-wrap-off = Lange regels lopen niet meer terug.
settings-word-wrap = Lange regels laten teruglopen
settings-minimap = Minikaart tonen
settings-invisibles = Onzichtbare tekens tonen
settings-indent-guides = Inspringlijnen tonen
settings-indent-guides-detail = In code-, configuratie- en gegevensbestanden.
settings-color-swatches = Kleurstalen tonen
settings-column-guide = Een kolomlijn tonen
settings-guide-column = Kolom van de lijn
settings-suggest-words = Woorden voorstellen tijdens het typen van code
settings-suggest-words-detail = Toont na drie letters overeenkomende woorden uit je geopende tabbladen en de sleutelwoorden van de taal. Gebruik in Markdown en platte tekst Woord aanvullen in het menu Wijzig.
settings-close-pairs = Haakjes en aanhalingstekens automatisch sluiten
settings-close-pairs-detail = In code-, configuratie- en gegevensbestanden. Sluit ook HTML- en XML-tags. Is er tekst geselecteerd, dan komt een getypt haakje of aanhalingsteken eromheen.
settings-mark-word = Andere plaatsen van het geselecteerde woord markeren
edit-go-to-line = Ga naar regel…
edit-go-to-heading = Ga naar kop…
edit-go-to-matching-bracket = Ga naar bijbehorend haakje
edit-select-inside-brackets = Inhoud tussen haakjes selecteren
bracket-no-match = Geen bijbehorend haakje gevonden.
goto-line-hint = Regel of regel:kolom
goto-line-note = { $count ->
    [one] Het document heeft 1 regel.
   *[other] Het document heeft { $count } regels.
    }
goto-line-invalid = Voer een regelnummer in, eventueel gevolgd door :kolom.
goto-heading-hint = Typ om koppen te filteren
goto-heading-none = Dit document heeft geen koppen.
edit-goto-anything = Ga naar alles…
goto-anything-hint = Bestandsnaam, of :regel, @symbool, #tekst
goto-anything-line = Ga naar regel { $line }
goto-anything-open = open
goto-anything-scanning = Bestanden in { $folder } worden opgesomd…
goto-anything-scanned = Bestanden in { $folder }: { $count }
goto-anything-ignored = Genegeerde items niet getoond: { $count }
goto-anything-limit = Alleen de eerste { $max } bestanden in { $folder } worden getoond.
folder-search-no-access = Geen toegang tot { $folder }. Kies de map om erin te kunnen zoeken.
folder-access-message = Kies { $folder } om Text³ toegang tot de bestanden te geven.
goto-anything-no-access = Geen toegang tot { $folder }. Kies de map om de bestanden te tonen.
folder-choose = Map kiezen…
goto-anything-symbols-none = Geen symbolen in dit document.
goto-anything-matches-none = Geen resultaten in dit document.
format-xml = XML
format-yaml = YAML
tools-tree-error = Ongeldige { $format } op regel { $line }, kolom { $column }: { $reason }
edit-select-next-occurrence = Selecteer volgende overeenkomst
tools-record-macro = Macro-opname starten of stoppen
tools-play-macro = Macro afspelen
macro-recording = Macro wordt opgenomen
macro-recorded = { $count ->
    [one] Macro opgenomen: 1 stap.
   *[other] Macro opgenomen: { $count } stappen.
    }
tools-compare-saved = Vergelijk met opgeslagen versie
tools-compare-clipboard = Vergelijk met klembord
compare-saved-label = { $name } (op schijf)
compare-clipboard-label = Klembord
compare-saved-failed = Kan het opgeslagen bestand niet lezen: { $reason }
compare-clipboard-empty = Het klembord bevat geen tekst om te vergelijken.
error-save-disk-full = { $name } is niet bewaard: de schijf is vol. Het bestand op schijf is ongewijzigd en je tekst staat er nog. Maak ruimte vrij of gebruik Bewaar als om het ergens anders op te slaan.
error-save-permission = { $name } is niet bewaard: je hebt geen toestemming om daar te schrijven. Het bestand op schijf is ongewijzigd. Gebruik Bewaar als om het ergens anders op te slaan.
error-save-read-only-volume = { $name } is niet bewaard: de schijf is alleen-lezen. Het bestand op schijf is ongewijzigd. Gebruik Bewaar als om het ergens anders op te slaan.
auto-save-refused = Niet automatisch bewaard: { $reason }
auto-save-changed = gewijzigd op schijf
auto-save-read-only = alleen-lezen
auto-save-disk-full = schijf vol
auto-save-permission = geen schrijfrechten
auto-save-missing = niet meer op schijf
auto-save-encoding = een teken komt niet voor in { $encoding }
disk-reloaded = { $name } is op schijf gewijzigd en opnieuw geladen. Herstel maakt het ongedaan.
disk-changed = Gewijzigd op schijf
disk-unreadable = Kan niet van schijf lezen
disk-gone = Niet meer op schijf
disk-keep = Mijn versie behouden
replace-preview-title = { $count ->
    [one] 1 overeenkomst vervangen?
   *[other] { $count } overeenkomsten vervangen?
    }
replace-preview-confirm = { $count ->
    [one] 1 vervangen
   *[other] { $count } vervangen
    }
replace-preview-more = Alleen de eerste 200 gewijzigde regels worden getoond.
replace-preview-stale = Het document is gewijzigd; er is niets vervangen. Voer Vervang alles opnieuw uit.
encoding-detected = Geopend als { $encoding } (gedetecteerd uit de inhoud van het bestand).
encoding-suggested = Voorgesteld op basis van de inhoud van het bestand: { $encoding }. Controleer het voorbeeld voordat u opent.
app-about = Over Text³
menu-help = Help
app-help = Text³ Help
app-keyboard-shortcuts = Toetscombinaties
app-report-problem = Een probleem melden
about-version = Versie { $version }
about-license = Vrij en open source onder de Mozilla Public License 2.0.
about-ai = Ontwikkeld met hulp van AI (Claude van Anthropic) onder leiding van de beheerder.
about-notices = Componenten van derden en hun licenties staan vermeld in THIRD_PARTY_NOTICES, dat bij elke release wordt meegeleverd.
about-source = Broncode en meldingen op GitHub
about-privacy = Privacybeleid
about-sponsor = Text³ sponsoren op GitHub
about-support = Text³ is gratis, werkt offline en heeft geen advertenties of tracking. De ontwikkeling wordt gefinancierd door sponsoring.
about-support-store = Text³ is gratis en werkt offline, zonder advertenties of tracking.
about-star = Geef Text³ een ster op GitHub
support-title = Steun Text³
support-sponsor = Sponsor op GitHub
support-star = Geef een ster op GitHub
support-thanks = Bedankt voor het gebruiken van Text³.
support-done = Klaar
support-dont-show = Niet meer tonen
settings-support-note = Toon de steunmelding na updates
support-link-hint = Opent github.com in je browser
# The optional support purchase of the store builds. "Support" means backing
# the project, not technical help; do not write "donate". $price is the
# store's own price text, such as "4.99 €".
app-support = Text³ steunen…
support-once = Een steunaankoop is een eenmalige betaling. Hij is vrijwillig en ontgrendelt niets.
support-buy = Steunen met { $price }
support-loading = Prijzen ophalen bij de winkel.
support-unreachable = Kan de winkel niet bereiken.
support-retry = Opnieuw proberen
support-disabled = Aankopen zijn uitgeschakeld op dit apparaat.
support-working = Wachten op de winkel.
support-pending = Wachten op goedkeuring.
support-failed = De aankoop is niet gelukt.
support-bought = Bedankt voor je steun.
tools-xml-validate = Valideer XML
tools-yaml-validate = Valideer YAML
tools-markup-valid = { $format } is geldig
file-open-recent = Open recent…
file-save-all = Bewaar alles
file-revert = Zet terug naar bewaarde versie
recent-hint = Typ om recente bestanden te filteren
recent-none = Nog geen recente bestanden.
revert-title = Wijzigingen in { $name } weggooien?
revert-body = Het bestand wordt opnieuw van schijf geladen. Herstel haalt je wijzigingen terug.
revert-confirm = Gooi weg en laad opnieuw
revert-done = { $name } is opnieuw van schijf geladen.
status-saved-all = { $count ->
    [0] Niets om te bewaren.
    [one] 1 bestand bewaard.
   *[other] { $count } bestanden bewaard.
    }
edit-toggle-comment = Schakel regelcommentaar in/uit
edit-complete-word = Woord aanvullen
menu-bookmarks = Bladwijzers
edit-toggle-bookmark = Bladwijzer aan/uit
edit-next-bookmark = Volgende bladwijzer
edit-prev-bookmark = Vorige bladwijzer
edit-go-to-bookmark = Ga naar bladwijzer…
edit-clear-bookmarks = Bladwijzers wissen
bookmark-added = Bladwijzer toegevoegd op regel { $line }.
bookmark-removed = Bladwijzer verwijderd van regel { $line }.
bookmark-wrapped-first = Verder bij de eerste bladwijzer.
bookmark-wrapped-last = Verder bij de laatste bladwijzer.
bookmark-none = Dit document heeft geen bladwijzers.
bookmark-cleared = Bladwijzers gewist.
bookmark-hint = Typ om bladwijzers te filteren
bookmark-line = Regel { $line }
menu-markdown = Markdown
edit-md-bold = Vet
edit-md-italic = Cursief
edit-md-code = Code in tekst
edit-md-link = Koppeling
edit-md-heading = Kop
edit-md-bullet = Lijst met opsommingstekens
edit-md-numbered = Genummerde lijst
edit-md-task = Takenlijst
edit-md-quote = Citaat
md-heading-level = Kopniveau { $level }.
md-heading-removed = Kop verwijderd.
edit-indent = Laat regels inspringen
edit-outdent = Verklein inspringing van regels
comment-unsupported = Dit bestandstype heeft geen regelcommentaar.
completion-list = Suggesties
completion-count = { $count ->
    [one] Eén suggestie
   *[other] { $count } suggesties
    }
completion-none = Geen suggesties
tab-close-others = Sluit andere tabbladen
tab-close-all = Sluit alle tabbladen
file-copy-path = Kopieer bestandspad
file-reveal-macos = Toon in Finder
file-reveal-windows = Weergeven in Verkenner
file-reveal-other = Toon in bestandsbeheer
status-path-copied = Bestandspad gekopieerd.
tabs-kept-unsaved = { $count ->
    [one] 1 tabblad met niet-opgeslagen wijzigingen is open gelaten.
   *[other] { $count } tabbladen met niet-opgeslagen wijzigingen zijn open gelaten.
    }
status-indent-tabs = Tabs
status-indent-spaces = Spaties: { $count }
find-searching = Zoeken…
compare-ignore-whitespace = Negeer witruimte
tools-compare-file = Vergelijk met bestand…
compare-file-failed = Kan niet vergelijken met { $name }: { $reason }
cli-help =
    Gebruik:
      text3 [BESTAND…]              bestanden openen
      text3 BESTAND:12:5            een bestand op een regel en kolom openen
      text3 --wait BESTAND          wachten tot de bestanden zijn gesloten
      text3 -                       de uitvoer van een ander programma openen
      text3 --diff LINKS RECHTS     twee bestanden naast elkaar vergelijken
      text3 --version               de versie tonen
      text3 --help                  deze hulp tonen
    Gebruik -- vóór bestandsnamen die met een streepje beginnen.
input-too-large = De invoer is groter dan { $size } MB en is niet geopend.
input-unreadable = De invoer kan niet als UTF-8- of UTF-16-tekst worden gelezen.
cli-unknown-option = Onbekende optie { $option }.
cli-diff-needs-two = --diff heeft twee bestanden nodig: text3 --diff LINKS RECHTS
window-move-tab-left = Tabblad naar links verplaatsen
window-move-tab-right = Tabblad naar rechts verplaatsen
edit-skip-occurrence = Spring naar volgende overeenkomst
edit-select-all-occurrences = Alle overeenkomsten selecteren
too-many-cursors = Er zouden meer dan 10.000 cursors nodig zijn. Er is niets geselecteerd.
no-word-at-cursor = Geen woord bij de cursor.
edit-insert-at-cursors = Tekst of getallen invoegen…
insert-at-cursors-hint = Tekst, of getallen zoals 1, 10+5, 001, 0x0A
insert-at-cursors-empty = Typ tekst, of een startgetal met een optionele +stap of -stap. Begin met een apostrof om een getal als tekst in te voegen.
insert-at-cursors-numbers = Voegt { $values } in bij { $count ->
        [one] 1 cursor
       *[other] { $count } cursors
    }
insert-at-cursors-text = Voegt ‘{ $text }’ in bij { $count ->
        [one] 1 cursor
       *[other] { $count } cursors
    }
insert-at-cursors-below-zero = De reeks komt onder 0 bij cursor { $n }. Gebruik een kleinere stap.
insert-at-cursors-too-large = De reeks wordt te groot bij cursor { $n }. Gebruik een kleinere start of stap.
insert-at-cursors-nothing = Er is niets ingevoegd.
tools-play-macro-times = Macro meerdere keren afspelen…
macro-times-hint = Aantal keren
macro-times-note = Van 1 tot en met { $max }
macro-times-invalid = Voer een getal in van 1 tot en met { $max }.
view-outline = Overzicht
view-distraction-free = Afleidingsvrije modus
focus-mode-on = Afleidingsvrije modus. Druk op Esc om te stoppen.
focus-mode-off = Afleidingsvrije modus uit
view-log-follow = Log volgen
view-compare-ignore-whitespace = Witruimte negeren bij vergelijken
outline-empty = Geen koppen in dit document.
outline-close = Overzicht sluiten
folder-replace-placeholder = Vervang door
folder-replace-name = Vervang in map door
folder-replace-run = Vervang in bestanden…
replace-files-title = { $count ->
    [one] 1 overeenkomst
   *[other] { $count } overeenkomsten
    } in { $files ->
    [one] 1 bestand
   *[other] { $files } bestanden
    } vervangen?
replace-files-body = Bestanden die in een tabblad open zijn, worden daar gewijzigd en dat kan ongedaan worden gemaakt; sla ze zelf op. Andere bestanden worden nu opgeslagen en hun vorige inhoud blijft bewaard in de lokale geschiedenis als die is ingeschakeld. Een bestand dat intussen op schijf is gewijzigd, wordt overgeslagen.
replace-files-confirm = { $files ->
    [one] Vervang in { $files } bestand
   *[other] Vervang in { $files } bestanden
}
replace-files-no-history = Lokale geschiedenis staat uit, dus nu opgeslagen bestanden kunnen niet worden hersteld.
replace-files-done = { $count ->
    [one] 1 overeenkomst
   *[other] { $count } overeenkomsten
    } vervangen in { $files ->
    [one] 1 bestand
   *[other] { $files } bestanden
    } (open in tabbladen: { $open }, niet opgeslagen).
replace-files-failed = { $failed ->
    [one] 1 bestand is niet gewijzigd:
   *[other] { $failed } bestanden zijn niet gewijzigd; eerste:
    } { $first }
image-outside = Deze afbeelding staat buiten de map van het document.
image-allow = Afbeeldingen uit deze map tonen
cli-help-integration =
    Integratie met het bestandsbeheer (alleen huidige gebruiker):
      text3 --register            Text³ toevoegen aan ‘Openen met’ (Linux, Windows)
      text3 --unregister          weer verwijderen
      text3 --default-apps[=plain,markdown,code,data,web]
                                  Text³ de standaard-app voor deze bestanden maken
cli-registered = Text³ is toegevoegd aan ‘Openen met’. { $place }
cli-unregistered = Text³ is verwijderd uit ‘Openen met’.
cli-register-failed = De integratie met het bestandsbeheer kon niet worden gewijzigd: { $reason }
cli-register-macos = Op macOS hoeft niets te worden geregistreerd: zodra Text³.app in de map Apps staat, biedt de Finder het aan onder ‘Openen met’.
cli-register-store-windows = De Microsoft Store-versie hoeft niet te worden geregistreerd: Windows biedt Text³ aan onder Openen met, en standaard-apps kiest u in Instellingen › Apps › Standaard-apps.
cli-default-apps-set = Text³ opent nu deze bestandstypen: { $types }
cli-default-apps-unknown = Onbekende groep bestandstypen: { $group }. Bekende groepen: plain, markdown, code, data, web.
setup-title = Text³ instellen
default-apps-title = Bestanden openen met Text³
default-apps-body = Text³ kan de app zijn die deze bestanden opent als je erop dubbelklikt. Je kunt dit later wijzigen in Instellingen › Algemeen.
default-apps-body-windows = In Windows kies je de standaard-apps zelf: Text³ opent Instellingen › Standaard-apps, waar je Text³ kiest voor elk bestandstype.
default-apps-unavailable = Deze kopie van Text³ kan de standaard-apps niet wijzigen: het is een draagbare kopie, of op macOS is hij niet gestart vanuit Text³.app.
# Do not translate xdg-mime and xdg-utils (program and package names).
default-apps-unavailable-xdg = Text³ kan de standaard-apps niet wijzigen: het programma xdg-mime ontbreekt. Installeer het pakket xdg-utils en open dit venster daarna opnieuw.
default-apps-stopped = De achtergrondtaak is gestopt.
default-apps-plain = Tekst en logbestanden
default-apps-markdown = Markdown
default-apps-code = Broncode en scripts
default-apps-data = Gegevens en configuratie
default-apps-web = Webpagina's en stijlen
default-apps-is-default = al Text³
default-apps-apply = Text³ als standaard instellen
default-apps-open-settings = Windows-instellingen openen
default-apps-not-now = Niet nu
default-apps-close = Sluiten
window-close = Sluiten
default-apps-done = Text³ opent nu de gekozen bestandstypen.
default-apps-settings-opened = Windows-instellingen zijn geopend: kies Text³ voor de bestandstypen die het moet openen.
default-apps-failed = De standaard-apps konden niet worden gewijzigd: { $reason }
settings-default-apps = Standaard-apps
settings-default-apps-button = Bestandstypen kiezen…
settings-tab-general = Algemeen
settings-tab-editor = Editor
settings-tab-appearance = Weergave
settings-shortcut-search = Zoek opdrachten of toetsen
settings-font = Lettertype
settings-font-default = Ingebouwd monospace
settings-font-filter = Lettertypen filteren
settings-font-none = Geen overeenkomende lettertypen
settings-font-count = { $count ->
    [one] 1 lettertype
   *[other] { $count } lettertypen
    }
settings-font-loading = Geïnstalleerde lettertypen zoeken…
settings-font-missing = Het lettertype { $font } is niet gevonden; het ingebouwde lettertype wordt gebruikt.
language-auto = Automatisch detecteren
language-choose = Kies de syntaxtaal van dit tabblad
tools-xml-format = Formatteer XML
tools-save-macro = Macro opslaan…
tools-play-saved-macro = Opgeslagen macro afspelen…
tools-delete-saved-macro = Opgeslagen macro verwijderen…
macro-save-hint = Naam van de macro
macro-save-note = Een opgeslagen macro met dezelfde naam wordt vervangen.
macro-save-empty = Niets om op te slaan: neem eerst een macro op.
macro-saved = Macro opgeslagen: { $name }
macro-deleted = Macro verwijderd: { $name }
macro-name-invalid = Voer een naam van 1 tot { $max } tekens op één regel in.
macro-save-too-large = Deze macro is te lang om op te slaan.
macro-save-full = Er kunnen maximaal { $max } macro’s worden opgeslagen. Verwijder er eerst een.
macro-save-failed = Kan de macro’s niet opslaan: { $error }
macro-saved-hint = Typ om opgeslagen macro’s te filteren
macro-saved-none = Nog geen opgeslagen macro’s.
settings-shortcut-import-npp = Importeren uit Notepad++…
settings-shortcut-import-npp-hint = Kies een shortcuts.xml van Notepad++. Op Windows staat die in %AppData%\Notepad++\shortcuts.xml.
settings-shortcut-import-npp-done = Geïmporteerd uit Notepad++: { $imported }. Overgeslagen: { $skipped }. Resterende conflicten: { $conflicts }.
settings-shortcut-import-npp-failed = Kan { $name } niet importeren: { $reason }
settings-shortcut-import-npp-too-large = Het bestand is groter dan 1 MiB.
settings-shortcut-import-npp-invalid = Het bestand is geen geldige shortcuts.xml van Notepad++.
view-split-right = Rechts splitsen
view-split-down = Omlaag splitsen
view-close-pane = Deelvenster sluiten
view-focus-next-pane = Volgend deelvenster
view-focus-prev-pane = Vorig deelvenster
view-focus-next-region = Volgend venstergebied
view-focus-prev-region = Vorig venstergebied
status-pane-limit = Maximumaantal deelvensters bereikt (hoogstens { $max }).
a11y-csv-grid = CSV-tabel
a11y-log-lines = Logregels
a11y-grid-cell = Rij { $row }, kolom { $column }: { $name }
a11y-grid-cell-plain = Rij { $row }, kolom { $column }
a11y-grid-column-header = Kop van kolom { $column }
a11y-grid-row-header = Rij { $row }
a11y-edit-field = Bewerken: { $item }
a11y-json-tree = JSON-boom
a11y-xml-tree = XML-boom
a11y-yaml-tree = YAML-boom
a11y-tree-item = Niveau { $level }
a11y-tree-item-expanded = Niveau { $level }, uitgevouwen
a11y-tree-item-collapsed = Niveau { $level }, samengevouwen
a11y-tree-object = Object, items: { $count }
a11y-tree-list = Lijst, elementen: { $count }
a11y-tree-element = Element { $name }
a11y-tree-attribute = Attribuut { $name }
a11y-tree-text = Tekst
a11y-pane = Deelvenster { $pane } van { $count }: { $name }
a11y-pane-active = Deelvenster { $pane } van { $count }: { $name }, actief
a11y-pane-editor = Teksteditor, deelvenster { $pane } van { $count }: { $name }
a11y-mermaid-flowchart = Stroomdiagram. Knooppunten: { $nodes }, verbindingen: { $links }.
a11y-mermaid-sequence = Sequentiediagram. Deelnemers: { $participants }, berichten: { $messages }.
a11y-mermaid-state = Toestandsdiagram. Toestanden: { $states }, overgangen: { $transitions }.
a11y-mermaid-class = Klassendiagram. Klassen: { $classes }, relaties: { $relations }.
a11y-mermaid-er = ER-diagram. Entiteiten: { $entities }, relaties: { $relations }.
a11y-mermaid-gantt = Gantt-diagram, { $title }. Secties: { $sections }, taken: { $tasks }, van { $start } tot { $end }.
a11y-mermaid-gantt-untitled = Gantt-diagram. Secties: { $sections }, taken: { $tasks }, van { $start } tot { $end }.
preview-mermaid-gantt-excludes = Uitgesloten dagen worden genegeerd; duur telt kalenderdagen.
a11y-mermaid-pie = Cirkeldiagram, { $title }. { $list }.
a11y-mermaid-pie-untitled = Cirkeldiagram. { $list }.
a11y-mermaid-journey = Gebruikersreis, { $title }. Secties: { $sections }, taken: { $tasks }.
a11y-mermaid-journey-untitled = Gebruikersreis. Secties: { $sections }, taken: { $tasks }.
preview-mermaid-journey-score = { $score }/5
a11y-mermaid-timeline = Tijdlijn, { $title }. Perioden: { $periods }, gebeurtenissen: { $events }.
a11y-mermaid-timeline-untitled = Tijdlijn. Perioden: { $periods }, gebeurtenissen: { $events }.
a11y-mermaid-mindmap = Mindmap, { $root }. Ideeën: { $ideas }.
a11y-mermaid-quadrant = Kwadrantdiagram, { $title }. Punten: { $list }.
a11y-mermaid-quadrant-untitled = Kwadrantdiagram. Punten: { $list }.
preview-mermaid-pie-ignored = Segmenten met nul of negatieve waarden worden niet getoond.
a11y-task-empty = Lege taak
a11y-shortcut-change = Sneltoets voor { $command } wijzigen
a11y-shortcut-change-current = Sneltoets voor { $command } wijzigen, nu { $keys }
a11y-shortcut-reset = Sneltoets voor { $command } herstellen
status-line-ending-choose = Regeleinden van dit bestand wijzigen
status-encoding-choose = Opnieuw openen of opslaan met een andere codering
status-indent-choose = De inspringing van dit bestand wijzigen
status-position-choose = Ga naar regel
a11y-settings-sections = Instellingsonderdelen
a11y-tab-strip = Geopende bestanden
a11y-tab-unsaved = { $name }, niet-opgeslagen wijzigingen
a11y-tab-log = { $name }, logweergave, alleen-lezen
a11y-tab-compare = { $left } vergeleken met { $right }
migration-copied = Instellingen en gegevens van een eerdere versie zijn naar Text³ gekopieerd. De oude mappen zijn ongewijzigd gebleven.

# Character and word count (status bar)
# How one thousand is written with digit grouping: the characters between
# 1 and 000 separate groups of three digits.
number-thousand = 1{ "." }000
count-status = Tekens: { $chars } · Woorden: { $words }
count-status-selection = Tekens: { $chars } van { $total-chars } · Woorden: { $words } van { $total-words }
count-choose = Aantal tekens, woorden, regels en bytes
count-a11y-pending = Tekens en woorden: nog niet geteld. Open om te tellen.
count-heading-selection = Selectie
count-heading-document = Document
count-characters = Tekens
count-characters-no-spaces = Tekens (zonder spaties)
count-words = Woorden
count-lines = Regels
count-bytes = Bytes ({ $encoding })
count-unencodable = Sommige tekens kunnen niet als { $encoding } worden opgeslagen.
count-counting = Tellen…
settings-show-counts = Aantal tekens en woorden tonen in de statusbalk
view-folder-sidebar = Mapzijbalk
file-open-folder = Map openen…
view-reveal-in-sidebar = Actief bestand tonen in zijbalk
sidebar-refresh = Vernieuwen
sidebar-close = Mapzijbalk sluiten
sidebar-name = Mapzijbalk: { $folder }
sidebar-name-empty = Mapzijbalk
sidebar-empty-title = Geen map geopend
sidebar-empty-body = Open een map om de bestanden hier te zien.
sidebar-loading = Laden…
sidebar-more = { $count ->
    [one] … en nog 1
   *[other] … en nog { $count }
    }
sidebar-failed = De map kon niet worden gelezen: { $reason }
sidebar-open = Openen
sidebar-open-other-pane = Openen in het andere paneel
sidebar-new-file = Nieuw bestand
sidebar-new-folder = Nieuwe map
sidebar-rename = Naam wijzigen
sidebar-trash = Naar de prullenbak verplaatsen
sidebar-name-field = Naam
sidebar-trashed = { $name } verplaatst naar de { $bin }
sidebar-bin-macos = prullenbak
sidebar-bin-windows = prullenbak
sidebar-bin-other = prullenbak
sidebar-trash-title = { $name } naar de { $bin } verplaatsen?
sidebar-trash-body = Onderdelen erin: { $count }. Je kunt de map herstellen vanuit de { $bin }.
sidebar-err-exists = { $name } bestaat hier al.
sidebar-err-invalid = Een naam mag niet leeg zijn of een van deze tekens bevatten: \ : * ? { "\"" } < > |.
sidebar-err-outside = Dat valt buiten de geopende map.
sidebar-err-rename = { $name } kon niet worden hernoemd: { $reason }. Er is niets gewijzigd.
sidebar-err-create = { $name } kon niet worden aangemaakt: { $reason }. Er is niets gewijzigd.
sidebar-err-trash = { $name } kon niet naar de { $bin } worden verplaatst: { $reason }. Het is niet verwijderd.
sidebar-renamed = Hernoemd: { $name }
sidebar-created = Aangemaakt: { $name }
file-rename = Bestand hernoemen
goto-anything-no-folder = Sla het bestand op of open een map om de bestanden te tonen.

language-open-folder = Map met taaldefinities openen
language-folder-failed = De map met taaldefinities kan niet worden geopend: { $reason }
language-loaded = Taal ‘{ $name }’ geladen.
language-error-line = { $file }, regel { $line }: { $reason }
language-error-format = sleutel = waarde verwacht
language-error-key = onbekende sleutel ‘{ $key }’
language-error-value = ‘{ $key }’ heeft een waarde die niet is toegestaan
language-error-limit = ‘{ $key }’ heeft meer dan { $max } items
language-error-name = { $file }: de naam ontbreekt of wordt al door een andere taal gebruikt
language-error-size = { $file } is groter dan { $max } KB
language-error-read = { $file } kan niet worden gelezen: { $reason }
language-error-encoding = { $file } is geen UTF-8-tekst
language-error-too-many = { $file } is niet gelezen: alleen de eerste { $max } taalbestanden worden gelezen
language-error-skipped = { $error }. Dit bestand is niet geladen; andere talen werken nog. Corrigeer het en sla het opnieuw op.

language-pick-hint = Typ om syntaxtalen te filteren
theme-error-line = { $file }, regel { $line }: { $reason }
theme-error-format = sleutel = waarde verwacht
theme-error-key = onbekende sleutel ‘{ $key }’
theme-error-color = ‘{ $key }’ is geen #RRGGBB-kleur
theme-error-style = ‘{ $key }’ mag na de kleur alleen bold, italic of underline hebben
theme-error-name = { $file }: de naam ontbreekt
theme-error-size = { $file } is groter dan { $max } KB
theme-error-encoding = { $file } is geen UTF-8-tekst
theme-error-read = { $file } kan niet worden gelezen: { $reason }
theme-error-too-many = { $file } is niet gelezen: alleen de eerste { $max } themabestanden worden gelezen
theme-error-kept = { $error }. Het thema behoudt zijn huidige uiterlijk; corrigeer het bestand en sla het opnieuw op.
theme-file-missing = Het themabestand ontbreekt of is leeg. Het thema behoudt zijn huidige uiterlijk; herstel het bestand en sla het op.
theme-contrast-low = Laag contrast: ‘{ $key }’ op ‘{ $background }’ is { $ratio }:1. Minimaal { $needed }:1 wordt aanbevolen.

file-print = Afdrukken…
file-export-pdf = Exporteren als PDF…
print-line-numbers = Regelnummers
print-syntax-colors = Syntaxiskleuren
print-header-footer = Kop- en voettekst
print-range = Af te drukken tekst
print-range-all = Alle tekst
print-range-selection = Selectie
print-markdown-label = Markdown:
print-markdown = Markdown
print-markdown-source = Bron
print-markdown-preview = Voorvertoning
print-page-of = Pagina { $page } van { $pages }
print-preparing = { $name } wordt voorbereid voor afdrukken
print-failed = { $name } is niet afgedrukt. Je tekst is niet gewijzigd.
print-quit-waiting = Text³ sluit af zodra { $name } naar de printer is gestuurd. Sluit nogmaals af om nu te stoppen.
print-quit-waiting-export = Text³ sluit af zodra { $pdf } is opgeslagen. Sluit nogmaals af om nu zonder te stoppen.
pdf-export-title = Exporteren als PDF
pdf-export-button = Exporteren
pdf-export-selection = Alleen selectie
pdf-exporting = { $pdf } wordt geëxporteerd. Druk op Esc om te stoppen.
pdf-exported = { $pdf } geëxporteerd
pdf-export-failed = { $pdf } is niet opgeslagen: { $reason }. Je tekst is ongewijzigd. Kies een andere plek en probeer het opnieuw.
pdf-export-tab-closed = { $pdf } is niet geëxporteerd: het tabblad is gesloten.
pdf-reason-denied = je mag niet opslaan in die map
pdf-reason-full = de schijf is vol
pdf-reason-no-printer = de printer ‘Microsoft Print to PDF’ is uitgeschakeld in Windows-onderdelen of niet geïnstalleerd
pdf-reason-printer = de printer ‘Microsoft Print to PDF’ meldde een probleem met de taak
pdf-reason-other = het systeem kon de PDF niet schrijven
pdf-reason-open = dat bestand is geopend in Text³
pdf-export-in-use = { $pdf } wordt door een andere app gebruikt en is daarom niet vervangen. De nieuwe PDF is { $kept }.
pdf-export-appeared = Tijdens de export verscheen een bestand met de naam { $pdf }, dat daarom niet is vervangen. De nieuwe PDF is { $kept }.
goto-anything-moved = Deze sneltoets drukt nu af. Ga naar alles is { $shortcut }.
macos-local-network-usage = Hiermee vindt het afdrukvenster printers op je lokale netwerk. Text³ gebruikt dit nergens anders voor.

# Toolbar (#548)
view-toolbar = Werkbalk
menu-show = Weergeven
settings-tab-toolbar = Werkbalk
settings-toolbar-show = Werkbalk weergeven
settings-toolbar-items = Werkbalkitems
settings-toolbar-move-up = Omhoog
settings-toolbar-move-down = Omlaag
settings-toolbar-remove = Verwijderen
settings-toolbar-add-command = Opdracht toevoegen…
settings-toolbar-add-separator = Scheidingslijn toevoegen
settings-toolbar-reset = Standaard herstellen
settings-toolbar-hint = Opdrachten worden na het geselecteerde item toegevoegd. Sleep items om de volgorde te wijzigen.
settings-toolbar-separator = Scheidingslijn
settings-toolbar-empty = De werkbalk heeft geen items. Voeg een opdracht toe of herstel de standaard.
settings-toolbar-moved = { $command }, positie { $position } van { $count }
toolbar-customize = Werkbalk aanpassen…
toolbar-hide = Werkbalk verbergen
toolbar-remove-item = Verwijderen uit werkbalk
toolbar-more = Meer werkbalkopdrachten
a11y-toolbar = Werkbalk
palette-add-to-toolbar = Kies een opdracht om aan de werkbalk toe te voegen
palette-on-toolbar = Op de werkbalk

# Toolbar appearance (#780)
toolbar-display = Tonen
toolbar-icons-only = Alleen pictogrammen
toolbar-icons-text = Pictogrammen en tekst
toolbar-text-only = Alleen tekst
toolbar-icon-size = Pictogramgrootte
toolbar-icon-small = Klein
toolbar-icon-large = Groot
toolbar-change-icon = Pictogram wijzigen…
toolbar-reset-icon = Pictogram herstellen

# Change marks against the committed version (#466)
tools-compare-committed = Vergelijken met gecommitte versie
compare-committed-label = Gecommitte versie
edit-next-change = Volgende wijziging
edit-prev-change = Vorige wijziging
edit-stage-change = Wijziging stagen
edit-discard-change = Wijziging verwerpen
change-staged = Wijziging { $index } van { $total } gestaged.
change-staged-unsaved = Wijziging { $index } van { $total } gestaged vanuit de tekst in de editor (nog niet opgeslagen).
change-discarded = Wijziging { $index } van { $total } verworpen.
change-already-staged = Wijziging { $index } is al gestaged.
change-none-here = Er is geen wijziging bij de cursor.
change-err-no-git = Git is niet gevonden. Er is niets gewijzigd.
change-err-locked = Git is bezig met een andere bewerking (index.lock). Probeer het zo opnieuw.
change-err-conflict = Dit bestand heeft samenvoegconflicten. Los ze eerst op.
change-err-failed = De wijziging kon niet worden gestaged: { $reason }. Uw tekst is ongewijzigd.
change-err-encoding = Alleen UTF-8-bestanden kunnen worden gestaged. Er is niets gewijzigd.
settings-change-marks = Gewijzigde regels in de marge markeren
change-added = Wijziging { $index } van { $total }, { $count ->
    [1] regel { $first }
   *[other] regels { $first } tot { $last }
    }, toegevoegd
change-changed = Wijziging { $index } van { $total }, { $count ->
    [1] regel { $first }
   *[other] regels { $first } tot { $last }
    }, gewijzigd
change-deleted = Wijziging { $index } van { $total }, verwijderd vóór regel { $line }
change-deleted-end = Wijziging { $index } van { $total }, verwijderd aan het einde
change-none = Geen wijzigingen sinds de laatste commit.
change-not-committed = Dit bestand heeft geen gecommitte versie.
change-too-large = Bestand te groot voor wijzigingsmarkeringen.
compare-committed-unavailable = Het lezen van de gecommitte versie kon niet worden gestart.
change-tip-added = Toegevoegde regel
change-tip-changed = Gewijzigde regel
change-tip-deleted = Verwijderde regels hierboven
settings-keymode = Toetsenmodus
settings-keymode-standard = Standaard
settings-keymode-vim = Vim
view-vim-mode = Vim-toetsen
vim-mode-normal = NORMAAL
vim-mode-insert = INVOEGEN
vim-mode-visual = VISUEEL
vim-mode-visual-line = VISUELE REGEL
vim-announce-normal = Normale modus
vim-announce-insert = Invoegmodus
vim-announce-visual = Visuele modus
vim-announce-visual-line = Visuele regelmodus
vim-too-large = Dat aantal zou te veel tekst opleveren. Er is niets gewijzigd.
vim-label-search = Zoeken
vim-label-search-back = Achterwaarts zoeken
vim-label-command = Opdrachtregel
vim-not-found = Patroon niet gevonden: { $pattern }
vim-no-search = Geen eerdere zoekopdracht
vim-not-a-command = Geen Text³-opdracht: { $text }
vim-press-esc = Er is niets gewijzigd. Druk op Esc om door te gaan.
vim-macro-not-kept = Macro { $name } is niet opgenomen: de muis, menu’s en zoekopdrachten kunnen niet worden afgespeeld.
vim-macro-none-yet = Er is geen macro om te herhalen.
vim-macro-missing = Er is geen macro { $name }.
vim-macro-ended = De macro is gestopt: hij duurde te lang of maakte te veel tekst. Ongedaan maken draait alles terug.

# Extension packages, data only (#942). A package is a folder in the
# extensions folder; “package” and “extension” mean that, not a software
# update or a spelling dictionary.
extensions-open-folder = Map met extensies openen
extensions-folder-failed = De map met extensies kon niet worden geopend: { $reason }
menu-extensions = Extensies
extensions-install-folder = Extensie installeren uit map…
extensions-install-file = Extensie installeren uit bestand…
extensions-file-filter = Extensie-archief
extensions-manage = Extensies beheren…
extensions-use = Extensies gebruiken
extensions-none = Geen extensies geïnstalleerd.
extension-not-loaded = Niet geladen: { $reason }
extension-remove = Verwijderen…
extension-remove-name = “{ $name }” verwijderen…
extension-install-title = “{ $name }” installeren?
extension-replace-title = “{ $name }” vervangen?
extension-install-version = Versie { $version }
extension-install-author = Auteur: { $author }
extension-install-description = Beschrijving: { $description }
extension-install-contents = Talen: { $languages }, thema’s: { $themes }, recepten: { $recipes }
extension-install-data-only = Bevat alleen gegevens. Er wordt geen code uitgevoerd.
extension-install-commands = Opdrachten: { $names }
extension-command-name = “{ $name }”
extension-code-unavailable = Deze versie van Text³ voert geen code van extensies uit, dus de opdrachten zijn niet beschikbaar.
extension-install-hash = SHA-256
extension-replace-installed = Geïnstalleerd: versie { $version }
extension-replace-new = Nieuw: versie { $version }
extension-replace-note = De geïnstalleerde bestanden worden verwijderd.
extension-replace-unreadable = De geïnstalleerde versie kan niet worden gelezen.
extension-install-confirm = Installeer
extension-replace-confirm = Vervang
extension-installed = Extensie geïnstalleerd: { $name }
extension-preparing = Extensie controleren…
extension-same = Deze extensie is al geïnstalleerd.
extension-install-failed = Niet geïnstalleerd: { $reason }. Er is niets gewijzigd.
extension-error-archive = het archief is beschadigd of kan niet worden gelezen
extension-error-entry = “{ $file }” heeft een niet-toegestaan pad
extension-error-duplicate = “{ $file }” komt twee keer voor
extension-error-archive-size = het archief bevat uitgepakt te veel gegevens
extension-error-write = de bestanden konden niet worden geschreven
extension-error-changed = de geïnstalleerde extensie is gewijzigd nadat het venster werd getoond
extension-error-read = de bestanden konden niet worden gelezen
extension-what-mb = MB
extension-error-package = { $package }: { $reason }
extension-error-manifest = package.toml ontbreekt of is ongeldig
extension-error-id = de mapnaam mag alleen a-z, 0-9 en “-” bevatten, hoogstens 32 tekens
extension-error-file-id = de bestandsnaam mag alleen a-z, 0-9 en “-” bevatten, hoogstens 32 tekens
extension-error-limit = meer dan { $max } { $what }
extension-what-packages = pakketten
extension-what-files = bestanden
extension-error-link = “{ $file }” is een koppeling; koppelingen worden niet gevolgd
extension-error-recipe = { $file } is geen UTF-8-tekst van hoogstens { $max } KB
extension-error-module = { $file } ontbreekt of is groter dan { $max } MB
extension-error-wasm = { $file } is geen WebAssembly-module
extension-error-api = package.toml vraagt om een ‘api’ die deze versie van Text³ niet heeft
extension-error-commands = opdrachten vereisen ‘api = 1’, de sleutels ‘command.1’ tot en met ‘command.16’, elk met een naam van 1 tot 40 tekens zonder aanhalingstekens, en het bestand { $file }
extension-error-clash = “{ $name }” is al in gebruik; deze is niet geladen
extension-error-claimed = “{ $name }” gebruikt bestandstypen die een ingebouwde taal al afhandelt; deze is niet geladen
extension-error-more = en nog { $count } problemen
tools-run-extension-command = Extensieopdracht uitvoeren…
extension-command-entry = Extensie “{ $package }”: { $command }
extension-command-hint = Kies een extensieopdracht
extension-command-none = Geen extensieopdrachten. Installeer een extensie die ze heeft.
extension-command-done = { $name } is klaar.
extension-command-failed = { $name } is niet uitgevoerd: { $reason }. Je tekst is niet gewijzigd.
extension-command-message = { $name } heeft niets gewijzigd. Bericht van de extensie: { $message }
extension-command-stale = Het tabblad of de tekst is gewijzigd terwijl { $name } liep. Je tekst is niet gewijzigd.
extension-command-dialog = Er was een dialoogvenster open toen { $name } klaar was. Je tekst is niet gewijzigd.
extension-reason-limit = er is meer tijd of geheugen nodig dan een extensie mag gebruiken
extension-reason-input = de tekst is groter dan { $max } MB
extension-reason-result = het resultaat is te groot
extension-reason-code = de code kon niet worden uitgevoerd
extension-reason-changed = de bestanden zijn gewijzigd; kies de opdracht opnieuw
extension-reason-encoding = dit bestand is geen UTF-8
extension-reason-cancelled = de opdracht is geannuleerd
extension-reason-gone = de extensie is uitgeschakeld of verwijderd
extension-turned-off = Extensie “{ $name }” is uitgeschakeld nadat ze drie keer een limiet bereikte. Je kunt haar inschakelen in Instellingen › Extensies.
extension-install-code = Bevat code: { $count ->
        [one] 1 tekstopdracht
       *[other] { $count } tekstopdrachten
    }. De code krijgt alleen de tekst waarop je haar uitvoert en enkele gegevens daarover (taal, regeleinde, tabbreedte). Ze heeft geen toegang tot je bestanden of het netwerk.
extension-what-recipe-mb = MB aan receptbestanden

settings-icons = Pictogrammen
settings-icons-default = Text³ (standaard)
icon-pack-error-size = Pictogrammenset “{ $name }” is groter dan { $max } KB; de ingebouwde pictogrammen worden gebruikt
icon-pack-error-encoding = Pictogrammenset “{ $name }” is geen UTF-8-tekst; de ingebouwde pictogrammen worden gebruikt
icon-pack-error-read = Pictogrammenset “{ $name }” kon niet worden gelezen: { $reason }
icon-pack-skipped = Pictogrammenset “{ $name }”: { $count } niet gebruikt, de ingebouwde pictogrammen worden getekend. Eerste probleem op regel { $line }: { $reason }
icon-pack-why-syntax = niet begrepen
icon-pack-why-range = een getal valt buiten -2 tot 18 (cirkelstraal 0,1 tot 10)
icon-pack-why-size = te veel segmenten of punten
icon-pack-why-duplicate = het pictogram is twee keer gedefinieerd
icon-pack-why-many = alleen de eerste 200 pictogrammen worden gelezen

# Recipes (#956)
menu-recipes = Recepten
tools-run-recipe = Recept uitvoeren…
tools-open-recipes-folder = Receptenmap openen
recipe-palette-entry = Recept: { $name }
recipe-pick-hint = Kies een recept om uit te voeren
recipe-pick-none = Nog geen recepten. Zet .t3recipe.json-bestanden in de receptenmap (Hulpmiddelen › Recepten › Receptenmap openen).
recipe-error-step-failed = Stap { $n } ({ $action }) kon niet worden uitgevoerd: { $reason }. Je tekst is niet gewijzigd.
recipe-error-unknown-step = Dit recept gebruikt een actie die Text³ niet heeft ({ $id }). Het is niet uitgevoerd.
recipe-error-invalid = Dit receptbestand is ongeldig. Je tekst is niet gewijzigd.
recipe-cancelled = Recept geannuleerd. Je tekst is niet gewijzigd.
recipe-done = Recept klaar. Stappen: { $count }. Ongedaan maken herstelt het.
recipe-stale = De tekst is gewijzigd terwijl het recept liep. Je tekst is niet gewijzigd.
recipe-reason-too-large = het resultaat is groter dan 64 MB
recipe-running = { $name } wordt uitgevoerd…
recipe-preview-title = Voorbeeld: { $name }
recipe-preview-confirm = Recept toepassen
recipe-folder-failed = De receptenmap kon niet worden geopend: { $reason }
recipe-loading = Recepten zoeken…
recipe-error-crashed = Het recept is onverwacht gestopt. Je tekst is niet gewijzigd.
recipe-example-tidy-lines = Regels opruimen
recipe-example-unique-sorted = Unieke gesorteerde regels
recipe-example-base64-json = Base64 decoderen naar leesbare JSON
recipe-example-json-url = JSON minimaliseren voor een URL
recipe-example-spaces-lf = Spaties en LF
recipe-example-label = { $name } (voorbeeld)
tools-copy-example-recipe = Voorbeeldrecept kopiëren…
recipe-copy-hint = Kies een voorbeeld om te kopiëren
recipe-copied = Gekopieerd naar je recepten: { $name }
recipe-copy-failed = Het voorbeeld kon niet worden gekopieerd: { $reason }
tools-save-recipe = Laatste acties opslaan als recept…
recipe-save-hint = Naam van het recept
recipe-save-note = Stappen: { $steps }. Een eigen recept met dezelfde naam wordt vervangen.
recipe-save-empty = Niets om op te slaan. Gebruik eerst een actie uit Hulpmiddelen, zoals „Sorteer regels”.
recipe-save-too-long = Er kunnen maximaal { $max } acties worden opgeslagen. Er is niets opgeslagen.
recipe-save-full = Er kunnen maximaal { $max } recepten worden opgeslagen. Verwijder er eerst een.
recipe-saved = Recept opgeslagen: { $name }
recipe-save-failed = Het recept kon niet worden opgeslagen: { $reason }
tools-new-recipe = Nieuw recept…
tools-edit-recipe = Recept bewerken…
recipe-editor-title = Recepteditor
recipe-edit-hint = Kies een recept om te bewerken
recipe-steps = Stappen
recipe-add-step = Stap toevoegen…
recipe-no-steps = Nog geen stappen. Voeg een stap toe.
recipe-step-remove-empty = Verwijder lege regels
recipe-step-reverse = Keer de volgorde van regels om
recipe-name-taken = Er bestaat al een recept met deze naam.
settings-editor-example-recipes = Voorbeeldrecepten tonen
save-cut-title = Het bewaren van { $name } is niet voltooid
save-cut-incomplete = Het bestand is mogelijk onvolledig.
save-cut-missing = Het bestand staat niet meer op de schijf.
save-cut-unchecked = Text³ kan het bestand nu niet lezen, dus het is mogelijk onvolledig.
save-cut-kept = Text³ heeft een kopie bewaard van de tekst van vóór die bewaaractie ({ $date }).
save-cut-newer = Je nieuwere, niet-bewaarde tekst is ook hersteld, in het tabblad van dit bestand.
save-cut-stays = De kopie blijft staan tot je haar verwijdert.
save-cut-bad-copy = Text³ kan de kopie van de eerdere tekst niet lezen.
save-cut-open = Open oude tekst
save-cut-later = Later
save-cut-delete = Verwijder oude tekst
save-cut-tab = { $name } (oude tekst)
save-cut-conflict-body = De laatste keer bewaren van dit bestand is niet voltooid. Overschrijven vervangt wat er nu in staat.
save-cut-delete-failed = De oude tekst kan niet worden verwijderd: { $reason }
error-file-dialog-unavailable = Geen bestandsdialoog gevonden. Installeer xdg-desktop-portal-gtk of zenity; je wijzigingen blijven open.
