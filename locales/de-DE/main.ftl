# Machine translation by Claude (AI); review by a native speaker required before release.
app-name = Text³
menu-file = Datei
file-open = Öffnen…
file-save = Sichern
status-tabs = { $count ->
    [one] Ein Tab
   *[other] { $count } Tabs
    }
error-open = { $name } konnte nicht geöffnet werden.
menu-edit = Bearbeiten
file-new = Neuer Tab
file-save-as = Sichern unter…
edit-undo = Widerrufen
edit-redo = Wiederholen
edit-select-all = Alles auswählen
untitled = Unbenannt
window-title = { $dirty ->
    [yes] ● { $name } — Text³
   *[no] { $name } — Text³
    }
status-position = Z. { $line }, Sp. { $column }
status-selections = { $count ->
    [one] 1 Auswahl
   *[other] { $count } Auswahlen
    }
status-saved = { $name } gesichert
encoding-utf8 = UTF-8
encoding-utf8-bom = UTF-8 mit BOM
encoding-utf16le = UTF-16 LE
encoding-utf16be = UTF-16 BE
line-ending-lf = LF
line-ending-crlf = CRLF
line-ending-cr = CR
line-ending-mixed = Gemischte Zeilenenden
editor-accessible-name = Texteditor
button-save = Sichern
button-dont-save = Nicht sichern
button-cancel = Abbrechen
button-apply = Anwenden
button-ok = OK
button-overwrite = Überschreiben
button-save-as = Sichern unter…
dialog-unsaved-title = Änderungen an { $name } sichern?
dialog-unsaved-body = Ihre Änderungen gehen verloren, wenn Sie sie nicht sichern.
dialog-conflict-title = { $name } wurde auf dem Datenträger geändert
dialog-conflict-body = Ein anderes Programm hat diese Datei geändert, nachdem Sie sie geöffnet haben. Beim Überschreiben gehen diese Änderungen verloren.
dialog-readonly-title = { $name } ist schreibgeschützt
dialog-readonly-body = Sichern Sie stattdessen eine Kopie unter einem anderen Namen.
error-open-encoding = { $name } ist kein UTF-8- oder UTF-16-Text. Die Datei wurde nicht geöffnet, ihr Inhalt ist unverändert. Wählen Sie die Codierung unter Datei > Mit Codierung erneut öffnen.
error-save = { $name } konnte nicht gesichert werden: { $reason }
menu-window = Fenster
edit-cut = Ausschneiden
edit-copy = Kopieren
edit-paste = Einsetzen
app-quit = Text³ beenden
app-hide = Text³ ausblenden
app-hide-others = Andere ausblenden
app-show-all = Alle einblenden
window-minimize = Im Dock ablegen
window-zoom = Zoomen
status-recovered = Nicht gesicherte Änderungen der letzten Sitzung wiederhergestellt
status-recovery-failed = Wiederherstellungskopie konnte nicht gesichert werden: { $reason }
status-hot-exit-failed = Ungespeicherte Änderungen konnten nicht für den nächsten Start behalten werden ({ $reason }); stattdessen wird nachgefragt.
status-hot-exit-too-large = { $name } ist zu groß, um für den nächsten Start behalten zu werden; stattdessen wird nachgefragt.
end-session-saving = Ungespeicherte Änderungen werden für den nächsten Start aufbewahrt
quit-waiting-unsaved = Text³ wird beendet, sobald Ihre ungespeicherten Änderungen für den nächsten Start aufbewahrt sind.
quit-waiting-history = Text³ wird beendet, sobald { $name } im lokalen Verlauf ist. Erneut beenden, um sofort zu beenden.
quit-waiting-history-clear = Text³ wird beendet, sobald der lokale Verlauf gelöscht ist. Erneut beenden, um sofort zu beenden.
status-restored-changed = { $name } wurde auf dem Datenträger geändert, nachdem Ihre ungespeicherten Änderungen behalten wurden. Ihr Text ist im Tab; die Datei blieb unverändert.
status-restored-missing = { $name } ist nicht mehr auf dem Datenträger. Der ungespeicherte Text bleibt im Tab; beim Speichern wird die Datei neu angelegt.
edit-duplicate-line = Zeile duplizieren
edit-delete-line = Zeile löschen
edit-join-lines = Zeilen verbinden
edit-move-line-up = Zeile nach oben verschieben
edit-move-line-down = Zeile nach unten verschieben
file-close-tab = Tab schließen
file-reopen-tab = Geschlossenen Tab erneut öffnen
window-next-tab = Nächster Tab
window-prev-tab = Vorheriger Tab
tab-close = Tab schließen
tab-missing-on-disk = Auf dem Datenträger nicht gefunden
tab-read-only = Schreibgeschützt
# Tooltip and accessible name of the arrow buttons at the left of the tab row.
# They scroll the row; they do not switch to another tab.
tabs-scroll-left = Tabs nach links blättern
tabs-scroll-right = Tabs nach rechts blättern
edit-find = Suchen…
edit-find-next = Weitersuchen
edit-find-prev = Rückwärts suchen
edit-replace = Ersetzen…
find-placeholder = Suchen
replace-placeholder = Ersetzen durch
find-match-case = Groß-/Kleinschreibung beachten
find-whole-word = Ganzes Wort
find-regex = Regulärer Ausdruck
find-no-results = Keine Ergebnisse
find-count = { $total ->
    [one] 1 Treffer
   *[other] { $total } Treffer
    }
find-count-current = { $current } von { $total }
find-prev = Vorheriger Treffer
find-next = Nächster Treffer
find-close = Suche schließen
folder-close = Ordnersuche schließen
replace-one = Ersetzen
replace-all = Alle ersetzen
status-replaced = { $count ->
    [one] 1 Treffer ersetzt
   *[other] { $count } Treffer ersetzt
    }
language-plain = Reiner Text
menu-view = Ansicht
app-settings = Einstellungen…
menu-zoom = Zoom
view-zoom-in = Vergrößern
view-zoom-out = Verkleinern
view-zoom-reset = Originalgröße
settings-title = Einstellungen
settings-font-size = Schriftgröße
settings-font-size-value = { $size } pt
settings-tab-width = Tabulatorbreite
settings-insert-spaces = Leerzeichen beim Drücken von Tab einfügen
settings-theme = Design
settings-theme-system = Wie System
settings-theme-system-detail = Folgt den Systemeinstellungen für hell, dunkel und hohen Kontrast.
settings-theme-open-folder = Designordner öffnen
settings-theme-import = Design importieren…
settings-theme-import-hint = Wählen Sie ein TextMate-.tmTheme oder ein VS-Code-Farbdesign (.json). Es wird einmalig in eine .theme-Datei im Designordner umgewandelt.
settings-theme-import-done = Importiert als { $file }. Farben: { $colours }. Nicht verwendete Einstellungen: { $dropped }.
settings-theme-import-failed = { $name } konnte nicht importiert werden: { $reason }
settings-theme-import-too-large = Die Datei ist größer als 1 MiB.
settings-theme-import-invalid = Die Datei ist weder ein TextMate-.tmTheme noch ein VS-Code-Farbdesign.
settings-theme-import-no-colours = Das Design enthält keine Farben, die Text³ verwenden kann.
settings-theme-import-no-folder = Es gibt keinen Einstellungsordner.
# Settings › Appearance check box. The arrows scroll the row of open-file tabs sideways.
settings-tab-scroll-arrows = Pfeile zum Blättern der Tabs anzeigen
settings-tab-scroll-arrows-detail = Die Pfeile erscheinen links von den Tabs, wenn nicht alle Tabs Platz haben.
settings-theme-folder-failed = Der Designordner konnte nicht geöffnet werden: { $reason }
settings-theme-light = Hell
settings-theme-dark = Dunkel
settings-restore-session = Dateien der letzten Sitzung erneut öffnen
settings-hot-exit = Ungespeicherte Änderungen beim Beenden behalten
settings-hot-exit-detail = Beenden, ohne zu jedem ungespeicherten Tab gefragt zu werden. Ungespeicherte und unbenannte Tabs kommen beim nächsten Start mit ihrem Text zurück, auch wenn das erneute Öffnen der Dateien der letzten Sitzung ausgeschaltet ist. Beim Schließen eines einzelnen Tabs wird weiterhin gefragt.
settings-auto-save = Dateien automatisch sichern
settings-auto-save-detail = Sichert eine Datei, die bereits einen Namen hat, wenn Sie ihren Tab oder das Fenster verlassen und nach einer kurzen Schreibpause. Eine auf dem Datenträger geänderte Datei wird nie ersetzt.
settings-language = Sprache
settings-language-system = Wie System
settings-language-note = Sprachänderungen werden nach einem Neustart von Text³ wirksam.
settings-save-failed = Einstellungen konnten nicht gesichert werden: { $reason }
tools-export-settings = Einstellungen exportieren …
tools-import-settings = Einstellungen importieren …
settings-file-filter = Text³-Einstellungen
settings-exported = Einstellungen exportiert.
settings-exported-macros = Einstellungen exportiert. Makros enthalten den Text, der bei der Aufnahme eingegeben wurde.
settings-export-failed = Einstellungen nicht exportiert: { $reason }
settings-import-failed = Einstellungen nicht importiert: { $reason }
settings-import-other = die Datei ist beschädigt oder keine exportierte Einstellungsdatei
settings-import-newer = die Datei stammt aus einer neueren Version von Text³
settings-import-macros-full = es wären zu viele Makros
settings-import-same = Diese Einstellungen werden bereits verwendet.
settings-import-title = Einstellungen importieren?
settings-import-button = Importieren
settings-import-changes = Einstellungen, die sich ändern: { $count }
settings-import-change = { $name }: { $old } → { $new }
settings-import-more = und { $count } weitere
settings-import-shortcuts = Tastenkürzel, die sich ändern: { $count }
settings-import-themes = Designs: { $added } hinzugefügt, { $replaced } ersetzt
settings-import-languages = Sprachen: { $added } hinzugefügt, { $replaced } ersetzt
settings-import-recipes = Rezepte: { $added } hinzugefügt, { $replaced } ersetzt
settings-import-macros = Makros: { $added } hinzugefügt, { $replaced } ersetzt
settings-import-note = Es wird nichts gelöscht. Die Datei enthält nur Daten. Es wird kein Code ausgeführt.
settings-import-backup = Die jetzigen Einstellungen werden zuerst als { $file } gesichert. Importieren Sie diese Datei, um zurückzukehren. Hinzugefügtes bleibt.
settings-import-no-backup = die jetzigen Einstellungen konnten nicht zuerst gesichert werden: { $reason }
settings-import-left = { $reason }. Bereits geändert: { $items }
settings-imported = Einstellungen importiert.
settings-value-on = Ein
settings-value-off = Aus
view-command-palette = Befehlspalette…
palette-placeholder = Befehl eingeben
view-markdown-source = Markdown-Quelltext
view-markdown-split = Markdown-Quelltext und Vorschau
view-markdown-preview = Markdown-Vorschau
preview-too-large = Dieses Dokument ist für eine Vorschau zu groß.
preview-mermaid-unsupported-type = Diagrammtyp wird nicht unterstützt; der Quelltext wird angezeigt.
preview-mermaid-unsupported-syntax = Das Diagramm verwendet Syntax, die nicht gezeichnet werden kann; der Quelltext wird angezeigt.
preview-mermaid-too-large = Das Diagramm ist zu groß zum Zeichnen; der Quelltext wird angezeigt.
menu-tools = Werkzeuge
menu-encoding = Kodierung
menu-format = Formatieren & Prüfen
menu-clean-lines = Zeilen sortieren & bereinigen
menu-case = Groß-/Kleinschreibung
menu-convert = Konvertieren
menu-line-endings = Zeilenenden
menu-indentation = Einrückung
menu-compare = Vergleichen
menu-macros = Makros
menu-folding = Falten
menu-panes = Bereiche
menu-lines = Zeilen
menu-cursors = Mehrere Cursor
menu-record-macro = Makro aufzeichnen
menu-stop-macro = Makroaufzeichnung beenden
menu-line-ending-lf = LF (Unix/macOS)
menu-line-ending-crlf = CRLF (Windows)
tools-json-validate = JSON prüfen
tools-json-format = JSON formatieren
tools-json-minify = JSON minimieren
tools-sort-lines = Zeilen sortieren
tools-sort-lines-desc = Zeilen absteigend sortieren
tools-sort-lines-natural = Zeilen in natürlicher Reihenfolge sortieren
tools-sort-lines-ignoring-case = Zeilen ohne Beachtung der Groß-/Kleinschreibung sortieren
tools-unique-lines = Doppelte Zeilen entfernen
tools-trim-trailing = Leerraum am Zeilenende entfernen
tools-upper-case = Großbuchstaben
tools-lower-case = Kleinbuchstaben
tools-title-case = Große Anfangsbuchstaben
# The next five are written in the style they name, in every language.
tools-camel-case = camelCase
tools-pascal-case = PascalCase
tools-snake-case = snake_case
tools-kebab-case = kebab-case
tools-constant-case = CONSTANT_CASE
tools-base64-encode = Base64 kodieren
tools-base64-decode = Base64 dekodieren
tools-url-encode = URL kodieren
tools-url-decode = URL dekodieren
tools-timestamp-utc = Zeitstempel umwandeln (UTC)
tools-timestamp-local = Zeitstempel umwandeln (lokal)
tools-uuid-insert = UUID einfügen
tools-base64-error = Kein gültiges Base64: unerwartetes Zeichen an Position { $position }
tools-base64-not-text = Das dekodierte Base64 ist kein gültiger UTF-8-Text
tools-url-error = Keine gültige Prozentkodierung an Position { $position }
tools-timestamp-error = Kein Unix-Zeitstempel und kein ISO-8601-Datum
tools-convert-partial = { $count ->
    [one] 1 Auswahl konnte nicht umgewandelt werden; nichts geändert
   *[other] { $count } Auswahlen konnten nicht umgewandelt werden; nichts geändert
}
tools-too-large = Die Auswahl ist zu groß zum Umwandeln (Grenze 10 MB)
tools-timestamp-done = Umgewandelt mit { $zone }
tools-zone-local = Ortszeit (UTC{ $offset })
tools-to-lf = Zeilenenden in LF umwandeln
tools-to-crlf = Zeilenenden in CRLF umwandeln
tools-indent-default = Standardeinrückung verwenden
tools-indent-spaces = Mit Leerzeichen einrücken
tools-indent-tabs = Mit Tabulatoren einrücken
tools-indent-width-2 = Tabulatorbreite: 2
tools-indent-width-4 = Tabulatorbreite: 4
tools-indent-width-8 = Tabulatorbreite: 8
tools-indent-to-spaces = Einrückung in Leerzeichen umwandeln
tools-indent-to-tabs = Einrückung in Tabulatoren umwandeln
tools-indent-settings = Einstellungen für Einrückung…
tools-choose-language = Syntaxsprache auswählen…
tools-open-link = Link öffnen…
tools-json-valid = JSON ist gültig
tools-done = Fertig. Widerrufen macht es rückgängig.
tools-no-change = Nichts zu ändern
tools-json-error = Ungültiges JSON in Zeile { $line }, Spalte { $column }: { $reason }
json-reason-unterminated-string = nicht abgeschlossene Zeichenkette
json-reason-invalid-u-escape = ungültige \u-Escape-Sequenz
json-reason-invalid-escape = ungültige Escape-Sequenz
json-reason-control-character-in-string = Steuerzeichen in Zeichenkette
json-reason-invalid-number = ungültige Zahl
json-reason-unexpected-character = unerwartetes Zeichen
json-reason-unexpected-content-after-the-value = unerwarteter Inhalt nach dem Wert
json-reason-unexpected-comma = unerwartetes Komma
json-reason-expected-a-string-key = Zeichenkettenschlüssel erwartet
json-reason-expected = ':' erwartet
json-reason-expected-or-a-closing-bracket = ',' oder schließende Klammer erwartet
json-reason-expected-a-value = Wert erwartet
json-reason-empty-document = leeres Dokument
json-reason-unexpected-end-of-input = unerwartetes Ende der Eingabe
json-reason-too-deeply-nested-to-format = zu tief verschachtelt zum Formatieren
tools-compare = Vergleichen mit…
compare-need-two = Öffnen Sie einen weiteren Tab zum Vergleichen.
compare-pick-placeholder = { $name } vergleichen mit
compare-count = { $count ->
    [0] Keine Unterschiede
    [one] 1 Änderung
   *[other] { $count } Änderungen
    }
compare-to-left = Diese Änderung nach links kopieren
compare-to-right = Diese Änderung nach rechts kopieren
compare-stale = Ein Dokument wurde während des Vergleichs geändert. Der Vergleich wurde aktualisiert; versuchen Sie es erneut.
view-structured = Strukturierte Ansicht (CSV, JSON, XML, YAML)
csv-delimiter = Trennzeichen
csv-delimiter-comma = Komma
csv-delimiter-semicolon = Semikolon
csv-delimiter-tab = Tabulator
csv-delimiter-pipe = Senkrechter Strich
csv-rows = { $count ->
    [one] 1 Zeile
   *[other] { $count } Zeilen
    }
csv-unterminated = Nicht abgeschlossenes Anführungszeichen ab Zeile { $line }
csv-truncated = Die ersten 200.000 Zeilen werden angezeigt
csv-edit-cell = Zelle bearbeiten
csv-insert-row-below = Zeile darunter einfügen
csv-delete-row = Zeile löschen
csv-read-only = Schreibgeschützte Datei: Das Raster kann nicht bearbeitet werden
json-more = … { $count } weitere
json-edit-value = Wert bearbeiten
json-rename-key = Schlüssel umbenennen
json-add-after = Danach einfügen
json-add-inside = Darin einfügen
json-delete-node = Löschen
json-read-only = Schreibgeschützte Datei: Der Baum kann nicht bearbeitet werden
json-invalid-value = Kein gültiger JSON-Wert
json-duplicate-key = Das Objekt hat bereits einen Schlüssel mit diesem Namen
xml-edit-value = Wert bearbeiten
xml-edit-text = Text bearbeiten
xml-rename = Umbenennen
xml-add-attribute = Attribut hinzufügen
xml-add-child = Kindelement hinzufügen
xml-add-after = Danach einfügen
xml-delete = Löschen
xml-invalid-name = Kein gültiger XML-Name
xml-duplicate-attribute = Das Element hat bereits ein Attribut mit diesem Namen
xml-not-well-formed = Diese Änderung würde das XML ungültig machen
yaml-not-preserved = Diese Änderung würde andere Teile des YAML verändern
yaml-key-too-long = Ein Schlüssel darf höchstens 1024 Zeichen lang sein
yaml-read-only-flow = Flow-Stil (in Klammern geschrieben) kann im Baum noch nicht bearbeitet werden
yaml-read-only-anchor = Werte mit Anker (&) können im Baum nicht bearbeitet werden
yaml-read-only-tag = Werte mit Tag (!) können im Baum nicht bearbeitet werden
yaml-read-only-alias = Aliasse (*) können im Baum nicht bearbeitet werden
yaml-read-only-block-scalar = Textblöcke (| oder >) können im Baum noch nicht bearbeitet werden
yaml-read-only-complex-key = Komplexe Schlüssel können im Baum nicht bearbeitet werden
yaml-read-only-document = Im Baum kann nur das erste Dokument bearbeitet werden
yaml-read-only-layout = Dieser Eintrag teilt seine Zeilen mit anderem Inhalt und kann hier nicht geändert werden
yaml-read-only-only-child = Der einzige Eintrag kann nicht entfernt werden
dialog-open-link-title = Diesen Link im Webbrowser öffnen?
dialog-open-mail-title = Diese Adresse in Ihrem E-Mail-Programm öffnen?
dialog-open-link-host = Führt zu: { $host }
button-open = Öffnen
link-blocked = Links dieser Art werden aus Sicherheitsgründen nicht geöffnet.
open-link-none = An der Schreibmarke steht keine Web- oder E-Mail-Adresse.
link-not-found = Verlinkte Datei nicht gefunden: { $target }
enc-windows-1252 = Westeuropäisch
enc-iso-8859-15 = Westeuropäisch
enc-windows-1250 = Mitteleuropäisch
enc-iso-8859-2 = Mitteleuropäisch
enc-windows-1251 = Kyrillisch
enc-koi8-r = Kyrillisch
enc-windows-1253 = Griechisch
enc-windows-1254 = Türkisch
enc-windows-1255 = Hebräisch
enc-windows-1256 = Arabisch
enc-windows-1257 = Baltisch
enc-windows-874 = Thailändisch
enc-shift_jis = Japanisch
enc-euc-jp = Japanisch
enc-gb18030 = Chinesisch, vereinfacht
enc-big5 = Chinesisch, traditionell
enc-euc-kr = Koreanisch
file-reopen-encoding = Mit Codierung erneut öffnen…
file-save-encoding = Mit Codierung sichern…
encoding-reopen-title = Mit Codierung erneut öffnen
encoding-save-title = Mit Codierung sichern
encoding-not-exact = Mit dieser Codierung kann die Datei nicht unverändert geöffnet werden: { $reason }
encoding-unencodable = „{ $character }“ kann nicht als { $encoding } gesichert werden. Wählen Sie eine andere Codierung oder ändern Sie den Text; es wurde nichts geschrieben.
encoding-save-first = Sichern oder widerrufen Sie Ihre Änderungen, bevor Sie mit einer anderen Codierung erneut öffnen.
image-remote = Externe Bilder werden nicht geladen.
image-blocked = Es werden nur Bilder aus dem Ordner dieses Dokuments angezeigt.
image-unsupported = Nicht unterstütztes Bildformat.
image-too-large = Das Bild ist zu groß für die Anzeige.
image-unreadable = Das Bild konnte nicht gelesen werden.
settings-theme-high-contrast = Hoher Kontrast, dunkel
settings-theme-high-contrast-light = Hoher Kontrast, hell
view-fold = Einklappen
view-unfold = Ausklappen
view-unfold-all = Alle ausklappen
settings-shortcuts = Tastenkürzel
settings-keymap-preset = Vorlage
settings-keymap-default = Text³
settings-keymap-notepadpp = Notepad++
settings-shortcut-change = Ändern
settings-shortcut-reset = Zurücksetzen
settings-shortcut-press = Tastenkürzel drücken… (Esc bricht ab)
settings-shortcut-moved = Tastenkürzel verschoben von:
edit-find-in-folder = In Ordner suchen…
folder-search-placeholder = In Ordner suchen
folder-search-ignored = Ignorierte Dateien durchsuchen
folder-search-ignored-detail = Durchsucht auch, was .gitignore nennt, und Build-Ordner wie target. Versteckte Dateien werden weiterhin übersprungen.
folder-search-ignored-count = Nicht durchsuchte ignorierte Objekte: { $count }
folder-search-run = Suchen
folder-search-stop = Stoppen
folder-search-no-folder = Ordner auswählen
folder-search-summary = { $count ->
    [one] 1 Treffer
   *[other] { $count } Treffer
    } in { $files ->
    [one] 1 Datei
   *[other] { $files } Dateien
    }
app-check-updates = Nach Updates suchen…
update-checking = Suche nach Updates…
update-up-to-date = Text³ { $version } ist die neueste Version.
update-no-releases = Es wurden noch keine Text³-Versionen veröffentlicht.
update-failed = Suche nach Updates fehlgeschlagen: { $reason }
update-invalid = unerwartete Antwort
update-available-title = Text³ { $version } ist verfügbar
update-available-body = Öffnen Sie die Download-Seite, um es zu erhalten. Text³ lädt und installiert nichts selbstständig.
update-open-page = Download-Seite öffnen
update-later = Später
settings-check-updates = Nach Updates suchen
settings-check-updates-detail = Fragt github.com einmal am Tag nach dem neuesten Build dieses Kanals. Sonst wird nichts gesendet.
first-run-check-updates = Einmal täglich nach Updates suchen
first-run-check-updates-detail = Fragt github.com nach der neuesten Version. Sonst wird nichts gesendet. Du kannst das später unter Einstellungen › Allgemein ändern.
first-run-check-updates-nightly-detail = Sucht nach Nightly-Builds, die aus jeder Änderung entstehen und nicht wie Versionen getestet werden. Fragt github.com einmal am Tag. Sonst wird nichts gesendet. Du kannst das später unter Einstellungen › Allgemein ändern.
settings-updates-off = Aus
settings-updates-stable = Stabile Versionen
settings-updates-nightly = Nightly-Builds
settings-updates-nightly-detail = Nightly-Builds entstehen aus jeder Änderung und werden nicht wie Versionen getestet. Fragt github.com einmal am Tag. Sonst wird nichts gesendet.
update-status-available = Text³ { $version } ist verfügbar
update-status-nightly = Ein neuerer Nightly-Build ist verfügbar ({ $date })
update-nightly-title = Ein neuerer Nightly-Build ist verfügbar
update-nightly-body = Erstellt am { $date }. Öffnen Sie die Download-Seite, um es zu erhalten. Text³ lädt und installiert nichts selbstständig.
file-local-history = Lokaler Verlauf…
menu-local-history = Lokaler Verlauf
file-clear-history = Lokalen Verlauf löschen…
history-title = Lokaler Verlauf von { $name }
history-open = Öffnen
history-restore = Wiederherstellen
history-empty = Noch keine gesicherten Versionen. Bei jedem Sichern wird eine Kopie aufbewahrt.
history-unreadable = Diese Version konnte nicht gelesen werden.
history-just-now = Gerade eben
history-minutes-ago = { $count ->
    [one] vor 1 Minute
   *[other] vor { $count } Minuten
    }
history-hours-ago = { $count ->
    [one] vor 1 Stunde
   *[other] vor { $count } Stunden
    }
history-days-ago = { $count ->
    [one] vor 1 Tag
   *[other] vor { $count } Tagen
    }
history-purge-title = Gesamten lokalen Verlauf löschen?
history-purge-body = Gesicherte Kopien aller Dateien werden von diesem Computer entfernt. Die Dateien selbst werden nicht verändert.
history-purge-confirm = Verlauf löschen
history-purged = Lokaler Verlauf gelöscht.
settings-local-history = Lokalen Verlauf gesicherter Dateien aufbewahren
settings-local-history-detail = Bewahrt bis zu 50 Versionen pro Datei für 30 Tage auf, nur auf diesem Computer.
file-open-log = In Protokollanzeige öffnen…
log-lines = { $count ->
    [one] 1 Zeile
   *[other] { $count } Zeilen
    }
log-indexing = Wird gelesen… { $percent } %
log-matches = { $count ->
    [one] 1 passende Zeile
   *[other] { $count } passende Zeilen
    }
log-filter-hint = Zeilen filtern
log-bad-pattern = Ungültiges Muster
log-follow = Folgen
log-opened-large = { $name } ist groß und wurde daher schreibgeschützt in der Protokollanzeige geöffnet.
tab-pin = Tab anheften
tab-unpin = Tab lösen
edit-add-cursor-above = Cursor oberhalb hinzufügen
edit-add-cursor-below = Cursor unterhalb hinzufügen
edit-add-cursors-to-line-ends = Cursor an den Zeilenenden hinzufügen
view-word-wrap = Zeilenumbruch
view-check-spelling = Rechtschreibung prüfen
menu-go-to = Gehe zu
edit-next-spelling-error = Nächster Rechtschreibfehler
edit-prev-spelling-error = Vorheriger Rechtschreibfehler
spell-no-suggestions = Keine Vorschläge
spell-add = Zum Wörterbuch hinzufügen
spell-ignore = In diesem Dokument ignorieren
spell-no-errors = Keine Rechtschreibfehler.
spell-dictionary-add-failed = Das Wort konnte nicht hinzugefügt werden: { $error }. Gespeicherte Wörter sind unverändert. Prüfen Sie die Datei des persönlichen Wörterbuchs und versuchen Sie es erneut.
spell-search-paused = Die Suche nach Rechtschreibfehlern läuft noch. Drücken Sie erneut { $shortcut }, um fortzufahren.
spell-search-paused-no-shortcut = Die Suche nach Rechtschreibfehlern läuft noch. Wählen Sie erneut { $command }, um fortzufahren.
spell-misspelled = Falsch geschrieben: { $word }. Vorschläge: { $suggestions }.
spell-misspelled-no-suggestions = Falsch geschrieben: { $word }. Keine Vorschläge.
spell-needs-dictionary = Die Rechtschreibprüfung braucht ein Hunspell-Wörterbuch. Installieren Sie eines für Ihre Sprache (zum Beispiel hunspell-de-de).
spell-needs-windows-language = Die Rechtschreibprüfung braucht eine Windows-Sprache mit Rechtschreibung. Fügen Sie eine unter Einstellungen › Zeit und Sprache › Sprache und Region hinzu.
spell-unavailable = Die Rechtschreibprüfung ist auf diesem System noch nicht verfügbar.
settings-spelling-language = Sprache der Rechtschreibprüfung
settings-spelling-match = Auto (Ihre Sprachen)
view-minimap = Minikarte
view-invisible-characters = Unsichtbare Zeichen
status-invisibles-on = Unsichtbare Zeichen werden angezeigt.
status-invisibles-off = Unsichtbare Zeichen sind ausgeblendet.
view-indent-guides = Einzugslinien
status-indent-guides-on = Einzugslinien werden angezeigt.
status-indent-guides-off = Einzugslinien sind ausgeblendet.
view-column-guide = Spaltenlinie
status-wrap-on = Lange Zeilen werden jetzt an der Fensterbreite umbrochen.
status-wrap-off = Lange Zeilen werden nicht mehr umbrochen.
settings-word-wrap = Lange Zeilen umbrechen
settings-minimap = Minikarte anzeigen
settings-invisibles = Unsichtbare Zeichen anzeigen
settings-indent-guides = Einzugslinien anzeigen
settings-indent-guides-detail = In Code-, Konfigurations- und Datendateien.
settings-color-swatches = Farbmuster anzeigen
settings-column-guide = Spaltenlinie anzeigen
settings-guide-column = Spalte der Linie
settings-suggest-words = Beim Schreiben von Code Wörter vorschlagen
settings-suggest-words-detail = Zeigt nach drei Buchstaben passende Wörter aus deinen offenen Tabs und die Schlüsselwörter der Sprache. In Markdown und reinem Text nutze „Wort vervollständigen“ im Menü „Bearbeiten“.
settings-close-pairs = Klammern und Anführungszeichen automatisch schließen
settings-close-pairs-detail = In Code-, Konfigurations- und Datendateien. Schließt auch HTML- und XML-Tags. Ist Text ausgewählt, umschließt ihn eine getippte Klammer oder ein Anführungszeichen.
settings-mark-word = Andere Stellen des ausgewählten Worts markieren
edit-go-to-line = Gehe zu Zeile…
edit-go-to-heading = Gehe zu Überschrift…
edit-go-to-matching-bracket = Zur passenden Klammer springen
edit-select-inside-brackets = Inhalt zwischen Klammern auswählen
bracket-no-match = Keine passende Klammer gefunden.
goto-line-hint = Zeile oder Zeile:Spalte
goto-line-note = { $count ->
    [one] Das Dokument hat 1 Zeile.
   *[other] Das Dokument hat { $count } Zeilen.
    }
goto-line-invalid = Geben Sie eine Zeilennummer ein, optional gefolgt von :Spalte.
goto-heading-hint = Tippen, um Überschriften zu filtern
goto-heading-none = Dieses Dokument hat keine Überschriften.
edit-goto-anything = Gehe zu beliebigem Ziel…
goto-anything-hint = Dateiname, oder :Zeile, @Symbol, #Text
goto-anything-line = Gehe zu Zeile { $line }
goto-anything-open = offen
goto-anything-scanning = Dateien in { $folder } werden aufgelistet…
goto-anything-scanned = Dateien in { $folder }: { $count }
goto-anything-ignored = Nicht aufgelistete ignorierte Objekte: { $count }
goto-anything-limit = Nur die ersten { $max } Dateien in { $folder } werden aufgelistet.
folder-search-no-access = Kein Zugriff auf { $folder }. Wählen Sie den Ordner aus, um darin zu suchen.
folder-access-message = Wählen Sie { $folder } aus, um Text³ Zugriff auf die Dateien zu geben.
goto-anything-no-access = Kein Zugriff auf { $folder }. Wählen Sie den Ordner aus, um seine Dateien aufzulisten.
folder-choose = Ordner auswählen…
goto-anything-symbols-none = Keine Symbole in diesem Dokument.
goto-anything-matches-none = Keine Treffer in diesem Dokument.
format-xml = XML
format-yaml = YAML
tools-tree-error = Ungültiges { $format } in Zeile { $line }, Spalte { $column }: { $reason }
edit-select-next-occurrence = Nächstes Vorkommen auswählen
tools-record-macro = Makroaufzeichnung starten oder beenden
tools-play-macro = Makro abspielen
macro-recording = Makro wird aufgezeichnet
macro-recorded = { $count ->
    [one] Makro aufgezeichnet: 1 Schritt.
   *[other] Makro aufgezeichnet: { $count } Schritte.
    }
tools-compare-saved = Mit gespeicherter Version vergleichen
tools-compare-clipboard = Mit Zwischenablage vergleichen
compare-saved-label = { $name } (auf dem Datenträger)
compare-clipboard-label = Zwischenablage
compare-saved-failed = Die gespeicherte Datei konnte nicht gelesen werden: { $reason }
compare-clipboard-empty = Die Zwischenablage enthält keinen Text zum Vergleichen.
error-save-disk-full = { $name } wurde nicht gesichert: Der Datenträger ist voll. Die Datei auf dem Datenträger ist unverändert, und Ihr Text ist noch hier. Geben Sie Speicherplatz frei, oder verwenden Sie „Sichern unter“, um sie an einem anderen Ort zu sichern.
error-save-permission = { $name } wurde nicht gesichert: Sie haben keine Berechtigung, an diesem Ort zu schreiben. Die Datei auf dem Datenträger ist unverändert. Verwenden Sie „Sichern unter“, um sie an einem anderen Ort zu sichern.
error-save-read-only-volume = { $name } wurde nicht gesichert: Der Datenträger ist schreibgeschützt. Die Datei auf dem Datenträger ist unverändert. Verwenden Sie „Sichern unter“, um sie an einem anderen Ort zu sichern.
auto-save-refused = Nicht automatisch gesichert: { $reason }
auto-save-changed = auf dem Datenträger geändert
auto-save-read-only = schreibgeschützt
auto-save-disk-full = Datenträger voll
auto-save-permission = keine Schreibberechtigung
auto-save-missing = nicht mehr auf dem Datenträger
auto-save-encoding = ein Zeichen fehlt in { $encoding }
disk-reloaded = { $name } wurde auf dem Datenträger geändert und neu geladen. Widerrufen macht es rückgängig.
disk-changed = Auf dem Datenträger geändert
disk-unreadable = Konnte nicht vom Datenträger gelesen werden
disk-gone = Nicht mehr auf dem Datenträger
disk-keep = Meine Version behalten
replace-preview-title = { $count ->
    [one] 1 Treffer ersetzen?
   *[other] { $count } Treffer ersetzen?
    }
replace-preview-confirm = { $count ->
    [one] 1 ersetzen
   *[other] { $count } ersetzen
    }
replace-preview-more = Nur die ersten 200 geänderten Zeilen werden angezeigt.
replace-preview-stale = Das Dokument wurde geändert; nichts wurde ersetzt. Führen Sie „Alle ersetzen“ erneut aus.
encoding-detected = Als { $encoding } geöffnet (aus dem Dateiinhalt erkannt).
encoding-suggested = Aus dem Dateiinhalt vorgeschlagen: { $encoding }. Prüfen Sie vor dem Öffnen die Vorschau.
app-about = Über Text³
menu-help = Hilfe
app-help = Text³-Hilfe
app-keyboard-shortcuts = Tastenkürzel
app-report-problem = Problem melden
about-version = Version { $version }
about-license = Freie und quelloffene Software unter der Mozilla Public License 2.0.
about-ai = Mit KI-Unterstützung (Claude von Anthropic) unter der Leitung des Maintainers entwickelt.
about-notices = Komponenten von Drittanbietern und ihre Lizenzen sind in THIRD_PARTY_NOTICES aufgeführt, das jeder Version beiliegt.
about-source = Quellcode und Fehlermeldungen auf GitHub
about-privacy = Datenschutzerklärung
about-sponsor = Text³ auf GitHub unterstützen
about-support = Text³ ist kostenlos, funktioniert offline und hat weder Werbung noch Tracking. Die Entwicklung wird durch Sponsoring finanziert.
about-support-store = Text³ ist kostenlos und funktioniert offline, ohne Werbung und ohne Tracking.
about-star = Text³ auf GitHub mit einem Stern markieren
support-title = Text³ unterstützen
support-sponsor = Auf GitHub sponsern
support-star = Auf GitHub mit einem Stern markieren
support-thanks = Danke, dass du Text³ verwendest.
support-done = Fertig
support-dont-show = Nicht mehr anzeigen
settings-support-note = Unterstützungshinweis nach Updates anzeigen
support-link-hint = Öffnet github.com im Browser
# The optional support purchase of the store builds. "Support" means backing
# the project, not technical help; do not write "donate". $price is the
# store's own price text, such as "4.99 €".
app-support = Text³ unterstützen…
support-once = Ein Unterstützungskauf ist eine einmalige Zahlung. Er ist freiwillig und schaltet nichts frei.
support-buy = Mit { $price } unterstützen
support-loading = Preise werden vom Store abgerufen.
support-unreachable = Der Store ist nicht erreichbar.
support-retry = Erneut versuchen
support-disabled = Käufe sind auf diesem Gerät deaktiviert.
support-working = Warten auf den Store.
support-pending = Warten auf Genehmigung.
support-failed = Der Kauf ist nicht zustande gekommen.
support-bought = Danke für deine Unterstützung.
tools-xml-validate = XML prüfen
tools-yaml-validate = YAML prüfen
tools-markup-valid = { $format } ist gültig
file-open-recent = Zuletzt verwendet öffnen…
file-save-all = Alle sichern
file-revert = Auf gesicherte Version zurücksetzen
recent-hint = Tippen, um zuletzt verwendete Dateien zu filtern
recent-none = Noch keine zuletzt verwendeten Dateien.
revert-title = Änderungen an { $name } verwerfen?
revert-body = Die Datei wird erneut vom Datenträger geladen. Widerrufen holt Ihre Änderungen zurück.
revert-confirm = Verwerfen und neu laden
revert-done = { $name } wurde erneut vom Datenträger geladen.
status-saved-all = { $count ->
    [0] Nichts zu sichern.
    [one] 1 Datei gesichert.
   *[other] { $count } Dateien gesichert.
    }
edit-toggle-comment = Zeilenkommentar umschalten
edit-complete-word = Wort vervollständigen
menu-bookmarks = Lesezeichen
edit-toggle-bookmark = Lesezeichen umschalten
edit-next-bookmark = Nächstes Lesezeichen
edit-prev-bookmark = Vorheriges Lesezeichen
edit-go-to-bookmark = Gehe zu Lesezeichen…
edit-clear-bookmarks = Lesezeichen löschen
bookmark-added = Lesezeichen in Zeile { $line } gesetzt.
bookmark-removed = Lesezeichen in Zeile { $line } entfernt.
bookmark-wrapped-first = Weiter beim ersten Lesezeichen.
bookmark-wrapped-last = Weiter beim letzten Lesezeichen.
bookmark-none = Dieses Dokument hat keine Lesezeichen.
bookmark-cleared = Lesezeichen gelöscht.
bookmark-hint = Tippen, um Lesezeichen zu filtern
bookmark-line = Zeile { $line }
menu-markdown = Markdown
edit-md-bold = Fett
edit-md-italic = Kursiv
edit-md-code = Code im Text
edit-md-link = Link
edit-md-heading = Überschrift
edit-md-bullet = Aufzählung
edit-md-numbered = Nummerierte Liste
edit-md-task = Aufgabenliste
edit-md-quote = Zitat
md-heading-level = Überschrift Ebene { $level }.
md-heading-removed = Überschrift entfernt.
edit-indent = Zeilen einrücken
edit-outdent = Zeileneinzug verringern
comment-unsupported = Dieser Dateityp hat keine Zeilenkommentare.
completion-list = Vorschläge
completion-count = { $count ->
    [one] Ein Vorschlag
   *[other] { $count } Vorschläge
    }
completion-none = Keine Vorschläge
tab-close-others = Andere Tabs schließen
tab-close-all = Alle Tabs schließen
file-copy-path = Dateipfad kopieren
file-reveal-macos = Im Finder anzeigen
file-reveal-windows = Im Explorer anzeigen
file-reveal-other = Im Dateimanager anzeigen
status-path-copied = Dateipfad kopiert.
tabs-kept-unsaved = { $count ->
    [one] 1 Tab mit ungespeicherten Änderungen wurde offen gelassen.
   *[other] { $count } Tabs mit ungespeicherten Änderungen wurden offen gelassen.
    }
status-indent-tabs = Tabs
status-indent-spaces = Leerzeichen: { $count }
find-searching = Suche läuft…
compare-ignore-whitespace = Leerraum ignorieren
tools-compare-file = Mit Datei vergleichen…
compare-file-failed = Vergleich mit { $name } nicht möglich: { $reason }
cli-help =
    Verwendung:
      text3 [DATEI…]                Dateien öffnen
      text3 DATEI:12:5              Datei an Zeile und Spalte öffnen
      text3 --wait DATEI            warten, bis die Dateien geschlossen sind
      text3 -                       Ausgabe eines anderen Programms öffnen
      text3 --diff LINKS RECHTS     zwei Dateien nebeneinander vergleichen
      text3 --version               Version anzeigen
      text3 --help                  diese Hilfe anzeigen
    Verwenden Sie -- vor Dateinamen, die mit einem Bindestrich beginnen.
input-too-large = Die Eingabe ist größer als { $size } MB und wurde nicht geöffnet.
input-unreadable = Die Eingabe konnte nicht als UTF-8- oder UTF-16-Text gelesen werden.
cli-unknown-option = Unbekannte Option { $option }.
cli-diff-needs-two = --diff benötigt zwei Dateien: text3 --diff LINKS RECHTS
window-move-tab-left = Tab nach links verschieben
window-move-tab-right = Tab nach rechts verschieben
edit-skip-occurrence = Zum nächsten Vorkommen springen
edit-select-all-occurrences = Alle Vorkommen auswählen
too-many-cursors = Dafür wären mehr als 10.000 Cursor nötig. Nichts wurde ausgewählt.
no-word-at-cursor = Kein Wort am Cursor.
edit-insert-at-cursors = Text oder Zahlen einfügen…
insert-at-cursors-hint = Text oder Zahlen wie 1, 10+5, 001, 0x0A
insert-at-cursors-empty = Text eingeben oder eine Startzahl mit optionalem +Schritt oder -Schritt. Mit einem Apostroph beginnen, um eine Zahl als Text einzufügen.
insert-at-cursors-numbers = Fügt { $values } an { $count ->
        [one] 1 Cursor
       *[other] { $count } Cursorn
    } ein
insert-at-cursors-text = Fügt „{ $text }“ an { $count ->
        [one] 1 Cursor
       *[other] { $count } Cursorn
    } ein
insert-at-cursors-below-zero = Die Folge wird bei Cursor { $n } kleiner als 0. Kleineren Schritt verwenden.
insert-at-cursors-too-large = Die Folge wird bei Cursor { $n } zu groß. Kleineren Start oder Schritt verwenden.
insert-at-cursors-nothing = Es wurde nichts eingefügt.
tools-play-macro-times = Makro mehrfach abspielen…
macro-times-hint = Anzahl der Wiederholungen
macro-times-note = Von 1 bis { $max }
macro-times-invalid = Geben Sie eine Zahl von 1 bis { $max } ein.
view-outline = Gliederung
view-distraction-free = Ablenkungsfreier Modus
focus-mode-on = Ablenkungsfreier Modus. Mit Esc verlassen.
focus-mode-off = Ablenkungsfreier Modus aus
view-log-follow = Protokoll folgen
view-compare-ignore-whitespace = Leerraum beim Vergleich ignorieren
outline-empty = Keine Überschriften in diesem Dokument.
outline-close = Gliederung schließen
folder-replace-placeholder = Ersetzen durch
folder-replace-name = Im Ordner ersetzen durch
folder-replace-run = In Dateien ersetzen…
replace-files-title = { $count ->
    [one] 1 Treffer
   *[other] { $count } Treffer
    } in { $files ->
    [one] 1 Datei
   *[other] { $files } Dateien
    } ersetzen?
replace-files-body = Dateien, die in einem Tab geöffnet sind, werden dort geändert und können rückgängig gemacht werden; speichern Sie sie selbst. Andere Dateien werden sofort gespeichert, und ihr vorheriger Inhalt bleibt im lokalen Verlauf erhalten, wenn dieser aktiviert ist. Eine Datei, die sich inzwischen auf dem Datenträger geändert hat, wird übersprungen.
replace-files-confirm = { $files ->
    [one] In { $files } Datei ersetzen
   *[other] In { $files } Dateien ersetzen
}
replace-files-no-history = Der lokale Verlauf ist aus; jetzt gespeicherte Dateien lassen sich nicht wiederherstellen.
replace-files-done = { $count ->
    [one] 1 Treffer
   *[other] { $count } Treffer
    } in { $files ->
    [one] 1 Datei
   *[other] { $files } Dateien
    } ersetzt (in Tabs geöffnet: { $open }, nicht gespeichert).
replace-files-failed = { $failed ->
    [one] 1 Datei wurde nicht geändert:
   *[other] { $failed } Dateien wurden nicht geändert; erste:
    } { $first }
image-outside = Dieses Bild liegt außerhalb des Ordners des Dokuments.
image-allow = Bilder aus diesem Ordner anzeigen
cli-help-integration =
    Integration in den Dateimanager (nur für den aktuellen Benutzer):
      text3 --register            Text³ zu „Öffnen mit“ hinzufügen (Linux, Windows)
      text3 --unregister          wieder entfernen
      text3 --default-apps[=plain,markdown,code,data,web]
                                  Text³ als Standard-App für diese Dateien festlegen
cli-registered = Text³ wurde zu „Öffnen mit“ hinzugefügt. { $place }
cli-unregistered = Text³ wurde aus „Öffnen mit“ entfernt.
cli-register-failed = Die Integration in den Dateimanager konnte nicht geändert werden: { $reason }
cli-register-macos = Unter macOS muss nichts registriert werden: Sobald sich Text³.app im Ordner „Programme“ befindet, bietet der Finder es unter „Öffnen mit“ an.
cli-register-store-windows = Die Microsoft-Store-Version muss nicht registriert werden: Windows bietet Text³ unter „Öffnen mit“ an, und Standard-Apps wählen Sie unter Einstellungen › Apps › Standard-Apps.
cli-default-apps-set = Text³ öffnet jetzt diese Dateitypen: { $types }
cli-default-apps-unknown = Unbekannte Dateitypgruppe: { $group }. Bekannte Gruppen: plain, markdown, code, data, web.
setup-title = Text³ einrichten
default-apps-title = Dateien mit Text³ öffnen
default-apps-body = Text³ kann die App sein, die diese Dateien bei einem Doppelklick öffnet. Du kannst das später unter Einstellungen › Allgemein ändern.
default-apps-body-windows = Unter Windows wählst du die Standard-Apps selbst: Text³ öffnet Einstellungen › Standard-Apps, wo du Text³ für jeden Dateityp auswählst.
default-apps-unavailable = Diese Kopie von Text³ kann die Standard-Apps nicht ändern: Sie ist eine portable Kopie oder wurde unter macOS nicht aus Text³.app gestartet.
# Do not translate xdg-mime and xdg-utils (program and package names).
default-apps-unavailable-xdg = Text³ kann die Standard-Apps nicht ändern: Das Programm xdg-mime fehlt. Installieren Sie das Paket xdg-utils und öffnen Sie dieses Fenster dann erneut.
default-apps-stopped = Die Hintergrundaufgabe wurde beendet.
default-apps-plain = Text und Protokolle
default-apps-markdown = Markdown
default-apps-code = Quellcode und Skripte
default-apps-data = Daten und Konfiguration
default-apps-web = Webseiten und Stile
default-apps-is-default = bereits Text³
default-apps-apply = Text³ als Standard festlegen
default-apps-open-settings = Windows-Einstellungen öffnen
default-apps-not-now = Nicht jetzt
default-apps-close = Schließen
window-close = Schließen
default-apps-done = Text³ öffnet jetzt die gewählten Dateitypen.
default-apps-settings-opened = Die Windows-Einstellungen sind geöffnet: Wähle Text³ für die Dateitypen, die es öffnen soll.
default-apps-failed = Die Standard-Apps konnten nicht geändert werden: { $reason }
settings-default-apps = Standard-Apps
settings-default-apps-button = Dateitypen wählen…
settings-tab-general = Allgemein
settings-tab-editor = Editor
settings-tab-appearance = Erscheinungsbild
settings-shortcut-search = Befehle oder Tasten suchen
settings-font = Schriftart
settings-font-default = Integrierte Festbreitenschrift
settings-font-filter = Schriften filtern
settings-font-none = Keine passenden Schriften
settings-font-count = { $count ->
    [one] 1 Schrift
   *[other] { $count } Schriften
    }
settings-font-loading = Installierte Schriftarten werden gesucht…
settings-font-missing = Die Schriftart { $font } wurde nicht gefunden; die integrierte Schriftart wird verwendet.
language-auto = Automatisch erkennen
language-choose = Syntaxsprache dieses Tabs auswählen
tools-xml-format = XML formatieren
tools-save-macro = Makro speichern…
tools-play-saved-macro = Gespeichertes Makro abspielen…
tools-delete-saved-macro = Gespeichertes Makro löschen…
macro-save-hint = Makroname
macro-save-note = Ein gespeichertes Makro mit demselben Namen wird ersetzt.
macro-save-empty = Nichts zu speichern: Zeichnen Sie zuerst ein Makro auf.
macro-saved = Makro gespeichert: { $name }
macro-deleted = Makro gelöscht: { $name }
macro-name-invalid = Geben Sie einen Namen mit 1 bis { $max } Zeichen in einer Zeile ein.
macro-save-too-large = Dieses Makro ist zu lang zum Speichern.
macro-save-full = Es können höchstens { $max } Makros gespeichert werden. Löschen Sie zuerst eines.
macro-save-failed = Die Makros konnten nicht gespeichert werden: { $error }
macro-saved-hint = Tippen, um gespeicherte Makros zu filtern
macro-saved-none = Noch keine gespeicherten Makros.
settings-shortcut-import-npp = Aus Notepad++ importieren…
settings-shortcut-import-npp-hint = Wählen Sie eine shortcuts.xml von Notepad++. Unter Windows liegt sie in %AppData%\Notepad++\shortcuts.xml.
settings-shortcut-import-npp-done = Aus Notepad++ importiert: { $imported }. Übersprungen: { $skipped }. Verbleibende Konflikte: { $conflicts }.
settings-shortcut-import-npp-failed = { $name } konnte nicht importiert werden: { $reason }
settings-shortcut-import-npp-too-large = Die Datei ist größer als 1 MiB.
settings-shortcut-import-npp-invalid = Die Datei ist keine gültige shortcuts.xml von Notepad++.
view-split-right = Rechts teilen
view-split-down = Unten teilen
view-close-pane = Bereich schließen
view-focus-next-pane = Nächster Bereich
view-focus-prev-pane = Vorheriger Bereich
view-focus-next-region = Zum nächsten Fensterteil
view-focus-prev-region = Zum vorherigen Fensterteil
status-pane-limit = Maximale Anzahl an Bereichen erreicht (höchstens { $max }).
a11y-csv-grid = CSV-Tabelle
a11y-log-lines = Protokollzeilen
a11y-grid-cell = Zeile { $row }, Spalte { $column }: { $name }
a11y-grid-cell-plain = Zeile { $row }, Spalte { $column }
a11y-grid-column-header = Spaltenkopf { $column }
a11y-grid-row-header = Zeile { $row }
a11y-edit-field = Bearbeitung: { $item }
a11y-json-tree = JSON-Baum
a11y-xml-tree = XML-Baum
a11y-yaml-tree = YAML-Baum
a11y-tree-item = Ebene { $level }
a11y-tree-item-expanded = Ebene { $level }, erweitert
a11y-tree-item-collapsed = Ebene { $level }, reduziert
a11y-tree-object = Objekt, Einträge: { $count }
a11y-tree-list = Liste, Elemente: { $count }
a11y-tree-element = Element { $name }
a11y-tree-attribute = Attribut { $name }
a11y-tree-text = Text
a11y-pane = Bereich { $pane } von { $count }: { $name }
a11y-pane-active = Bereich { $pane } von { $count }: { $name }, aktiv
a11y-pane-editor = Texteditor, Bereich { $pane } von { $count }: { $name }
a11y-mermaid-flowchart = Flussdiagramm. Knoten: { $nodes }, Verbindungen: { $links }.
a11y-mermaid-sequence = Sequenzdiagramm. Teilnehmer: { $participants }, Nachrichten: { $messages }.
a11y-mermaid-state = Zustandsdiagramm. Zustände: { $states }, Übergänge: { $transitions }.
a11y-mermaid-class = Klassendiagramm. Klassen: { $classes }, Beziehungen: { $relations }.
a11y-mermaid-er = ER-Diagramm. Entitäten: { $entities }, Beziehungen: { $relations }.
a11y-mermaid-gantt = Gantt-Diagramm, { $title }. Abschnitte: { $sections }, Aufgaben: { $tasks }, von { $start } bis { $end }.
a11y-mermaid-gantt-untitled = Gantt-Diagramm. Abschnitte: { $sections }, Aufgaben: { $tasks }, von { $start } bis { $end }.
preview-mermaid-gantt-excludes = Ausgeschlossene Tage werden ignoriert; Dauern zählen Kalendertage.
a11y-mermaid-pie = Kreisdiagramm, { $title }. { $list }.
a11y-mermaid-pie-untitled = Kreisdiagramm. { $list }.
a11y-mermaid-journey = User Journey, { $title }. Abschnitte: { $sections }, Aufgaben: { $tasks }.
a11y-mermaid-journey-untitled = User Journey. Abschnitte: { $sections }, Aufgaben: { $tasks }.
preview-mermaid-journey-score = { $score }/5
a11y-mermaid-timeline = Zeitleiste, { $title }. Zeiträume: { $periods }, Ereignisse: { $events }.
a11y-mermaid-timeline-untitled = Zeitleiste. Zeiträume: { $periods }, Ereignisse: { $events }.
a11y-mermaid-mindmap = Mindmap, { $root }. Ideen: { $ideas }.
a11y-mermaid-quadrant = Quadrantendiagramm, { $title }. Punkte: { $list }.
a11y-mermaid-quadrant-untitled = Quadrantendiagramm. Punkte: { $list }.
preview-mermaid-pie-ignored = Segmente mit null oder negativen Werten werden nicht angezeigt.
a11y-task-empty = Leere Aufgabe
a11y-shortcut-change = Tastenkürzel für { $command } ändern
a11y-shortcut-change-current = Tastenkürzel für { $command } ändern, derzeit { $keys }
a11y-shortcut-reset = Tastenkürzel für { $command } zurücksetzen
status-line-ending-choose = Zeilenenden dieser Datei ändern
status-encoding-choose = Mit anderer Kodierung erneut öffnen oder speichern
status-indent-choose = Einrückung dieser Datei ändern
status-position-choose = Gehe zu Zeile
a11y-settings-sections = Einstellungsbereiche
a11y-tab-strip = Geöffnete Dateien
a11y-tab-unsaved = { $name }, ungespeicherte Änderungen
a11y-tab-log = { $name }, Protokollansicht, schreibgeschützt
a11y-tab-compare = { $left } verglichen mit { $right }
migration-copied = Einstellungen und Daten einer früheren Version wurden nach Text³ kopiert. Die alten Ordner bleiben unverändert.

# Character and word count (status bar)
# How one thousand is written with digit grouping: the characters between
# 1 and 000 separate groups of three digits.
number-thousand = 1{ "." }000
count-status = Zeichen: { $chars } · Wörter: { $words }
count-status-selection = Zeichen: { $chars } von { $total-chars } · Wörter: { $words } von { $total-words }
count-choose = Anzahl der Zeichen, Wörter, Zeilen und Bytes
count-a11y-pending = Zeichen und Wörter: noch nicht gezählt. Zum Zählen öffnen.
count-heading-selection = Auswahl
count-heading-document = Dokument
count-characters = Zeichen
count-characters-no-spaces = Zeichen (ohne Leerzeichen)
count-words = Wörter
count-lines = Zeilen
count-bytes = Bytes ({ $encoding })
count-unencodable = Einige Zeichen können nicht als { $encoding } gespeichert werden.
count-counting = Wird gezählt…
settings-show-counts = Zeichen- und Wortanzahl in der Statusleiste anzeigen
view-folder-sidebar = Ordner-Seitenleiste
file-open-folder = Ordner öffnen…
view-reveal-in-sidebar = Aktive Datei in der Seitenleiste zeigen
sidebar-refresh = Aktualisieren
sidebar-close = Ordner-Seitenleiste schließen
sidebar-name = Ordner-Seitenleiste: { $folder }
sidebar-name-empty = Ordner-Seitenleiste
sidebar-empty-title = Kein Ordner geöffnet
sidebar-empty-body = Öffne einen Ordner, um seine Dateien hier zu sehen.
sidebar-loading = Wird geladen…
sidebar-more = { $count ->
    [one] … und 1 weitere
   *[other] … und { $count } weitere
    }
sidebar-failed = Der Ordner konnte nicht gelesen werden: { $reason }
sidebar-open = Öffnen
sidebar-open-other-pane = Im anderen Bereich öffnen
sidebar-new-file = Neue Datei
sidebar-new-folder = Neuer Ordner
sidebar-rename = Umbenennen
sidebar-trash = In den Papierkorb legen
sidebar-name-field = Name
sidebar-trashed = { $name } in den { $bin } gelegt
sidebar-bin-macos = Papierkorb
sidebar-bin-windows = Papierkorb
sidebar-bin-other = Papierkorb
sidebar-trash-title = { $name } in den { $bin } legen?
sidebar-trash-body = Objekte darin: { $count }. Wiederherstellen ist aus dem { $bin } möglich.
sidebar-err-exists = { $name } ist hier bereits vorhanden.
sidebar-err-invalid = Ein Name darf nicht leer sein und nicht \ : * ? { "\"" } < > | enthalten.
sidebar-err-outside = Das liegt außerhalb des geöffneten Ordners.
sidebar-err-rename = { $name } konnte nicht umbenannt werden: { $reason }. Es wurde nichts geändert.
sidebar-err-create = { $name } konnte nicht angelegt werden: { $reason }. Es wurde nichts geändert.
sidebar-err-trash = { $name } konnte nicht in den { $bin } gelegt werden: { $reason }. Es wurde nicht gelöscht.
sidebar-renamed = Umbenannt: { $name }
sidebar-created = Angelegt: { $name }
file-rename = Datei umbenennen
goto-anything-no-folder = Speichere die Datei oder öffne einen Ordner, um seine Dateien aufzulisten.

language-open-folder = Ordner für Sprachdefinitionen öffnen
language-folder-failed = Der Ordner für Sprachdefinitionen konnte nicht geöffnet werden: { $reason }
language-loaded = Sprache „{ $name }“ geladen.
language-error-line = { $file }, Zeile { $line }: { $reason }
language-error-format = Schlüssel = Wert erwartet
language-error-key = unbekannter Schlüssel „{ $key }“
language-error-value = „{ $key }“ hat einen unzulässigen Wert
language-error-limit = „{ $key }“ hat mehr als { $max } Einträge
language-error-name = { $file }: Der Name fehlt oder wird schon von einer anderen Sprache verwendet
language-error-size = { $file } ist größer als { $max } KB
language-error-read = { $file } konnte nicht gelesen werden: { $reason }
language-error-encoding = { $file } ist kein UTF-8-Text
language-error-too-many = { $file } wurde nicht gelesen: Nur die ersten { $max } Sprachdateien werden gelesen
language-error-skipped = { $error }. Diese Datei wurde nicht geladen; andere Sprachen funktionieren weiterhin. Korrigiere sie und speichere erneut.

language-pick-hint = Tippen, um Syntaxsprachen zu filtern
theme-error-line = { $file }, Zeile { $line }: { $reason }
theme-error-format = Schlüssel = Wert erwartet
theme-error-key = unbekannter Schlüssel „{ $key }“
theme-error-color = „{ $key }“ ist keine #RRGGBB-Farbe
theme-error-style = „{ $key }“ darf nach der Farbe nur bold, italic oder underline enthalten
theme-error-name = { $file }: Der Name fehlt
theme-error-size = { $file } ist größer als { $max } KB
theme-error-encoding = { $file } ist kein UTF-8-Text
theme-error-read = { $file } konnte nicht gelesen werden: { $reason }
theme-error-too-many = { $file } wurde nicht gelesen: Nur die ersten { $max } Designdateien werden gelesen
theme-error-kept = { $error }. Das Design behält sein aktuelles Aussehen; korrigiere die Datei und speichere erneut.
theme-file-missing = Die Designdatei fehlt oder ist leer. Das Design behält sein aktuelles Aussehen; stelle die Datei wieder her und speichere sie.
theme-contrast-low = Geringer Kontrast: „{ $key }“ auf „{ $background }“ erreicht { $ratio }:1. Empfohlen sind mindestens { $needed }:1.

file-print = Drucken…
file-export-pdf = Als PDF exportieren…
print-line-numbers = Zeilennummern
print-syntax-colors = Syntaxfarben
print-header-footer = Kopf- und Fußzeile
print-range = Zu druckender Text
print-range-all = Gesamter Text
print-range-selection = Auswahl
print-markdown-label = Markdown:
print-markdown = Markdown
print-markdown-source = Quelltext
print-markdown-preview = Vorschau
print-page-of = Seite { $page } von { $pages }
print-preparing = { $name } wird für den Druck vorbereitet
print-failed = { $name } wurde nicht gedruckt. Ihr Text ist unverändert.
print-quit-waiting = Text³ wird beendet, sobald { $name } an den Drucker gesendet ist. Erneut beenden, um sofort zu beenden.
print-quit-waiting-export = Text³ wird beendet, sobald { $pdf } gespeichert ist. Erneut beenden, um sofort ohne es zu beenden.
pdf-export-title = Als PDF exportieren
pdf-export-button = Exportieren
pdf-export-selection = Nur Auswahl
pdf-exporting = { $pdf } wird exportiert. Mit Esc abbrechen.
pdf-exported = { $pdf } exportiert
pdf-export-failed = { $pdf } wurde nicht gespeichert: { $reason }. Ihr Text ist unverändert. Wählen Sie einen anderen Ort und versuchen Sie es erneut.
pdf-export-tab-closed = { $pdf } wurde nicht exportiert: Der Tab wurde geschlossen.
pdf-reason-denied = Sie dürfen in diesem Ordner nicht speichern
pdf-reason-full = der Datenträger ist voll
pdf-reason-no-printer = der Drucker „Microsoft Print to PDF“ ist in den Windows-Features deaktiviert oder nicht installiert
pdf-reason-printer = der Drucker „Microsoft Print to PDF“ hat ein Problem mit dem Auftrag gemeldet
pdf-reason-other = das System konnte das PDF nicht schreiben
pdf-reason-open = diese Datei ist in Text³ geöffnet
pdf-export-in-use = { $pdf } wird von einer anderen App verwendet und wurde daher nicht ersetzt. Das neue PDF ist { $kept }.
pdf-export-appeared = Eine Datei namens { $pdf } ist während des Exports aufgetaucht und wurde daher nicht ersetzt. Das neue PDF ist { $kept }.
goto-anything-moved = Dieses Tastenkürzel druckt jetzt. Gehe zu beliebigem Ziel ist { $shortcut }.
macos-local-network-usage = Damit findet der Druckdialog Drucker in Ihrem lokalen Netzwerk. Text³ nutzt dies für nichts anderes.

# Toolbar (#548)
view-toolbar = Symbolleiste
menu-show = Anzeigen
settings-tab-toolbar = Symbolleiste
settings-toolbar-show = Symbolleiste anzeigen
settings-toolbar-items = Elemente der Symbolleiste
settings-toolbar-move-up = Nach oben verschieben
settings-toolbar-move-down = Nach unten verschieben
settings-toolbar-remove = Entfernen
settings-toolbar-add-command = Befehl hinzufügen…
settings-toolbar-add-separator = Trennlinie hinzufügen
settings-toolbar-reset = Auf Standard zurücksetzen
settings-toolbar-hint = Befehle werden nach dem ausgewählten Element eingefügt. Elemente zum Neuordnen ziehen.
settings-toolbar-separator = Trennlinie
settings-toolbar-empty = Die Symbolleiste enthält keine Elemente. Fügen Sie einen Befehl hinzu oder setzen Sie sie auf den Standard zurück.
settings-toolbar-moved = { $command }, Position { $position } von { $count }
toolbar-customize = Symbolleiste anpassen…
toolbar-hide = Symbolleiste ausblenden
toolbar-remove-item = Aus Symbolleiste entfernen
toolbar-more = Weitere Befehle der Symbolleiste
a11y-toolbar = Symbolleiste
palette-add-to-toolbar = Befehl zum Hinzufügen zur Symbolleiste wählen
palette-on-toolbar = In der Symbolleiste

# Toolbar appearance (#780)
toolbar-display = Anzeigen
toolbar-icons-only = Nur Symbole
toolbar-icons-text = Symbole und Text
toolbar-text-only = Nur Text
toolbar-icon-size = Symbolgröße
toolbar-icon-small = Klein
toolbar-icon-large = Groß
toolbar-change-icon = Symbol ändern…
toolbar-reset-icon = Symbol zurücksetzen

# Change marks against the committed version (#466)
tools-compare-committed = Mit committeter Version vergleichen
compare-committed-label = Committete Version
edit-next-change = Nächste Änderung
edit-prev-change = Vorherige Änderung
edit-stage-change = Änderung vormerken
edit-discard-change = Änderung verwerfen
change-staged = Änderung { $index } von { $total } vorgemerkt.
change-staged-unsaved = Änderung { $index } von { $total } aus dem Text im Editor vorgemerkt (noch nicht gespeichert).
change-discarded = Änderung { $index } von { $total } verworfen.
change-already-staged = Änderung { $index } ist schon vorgemerkt.
change-none-here = An der Schreibmarke gibt es keine Änderung.
change-err-no-git = Git wurde nicht gefunden. Es wurde nichts geändert.
change-err-locked = Git ist mit einem anderen Vorgang beschäftigt (index.lock). Versuchen Sie es gleich noch einmal.
change-err-conflict = Diese Datei hat Merge-Konflikte. Lösen Sie sie zuerst.
change-err-failed = Die Änderung konnte nicht vorgemerkt werden: { $reason }. Ihr Text ist unverändert.
change-err-encoding = Nur UTF-8-Dateien können vorgemerkt werden. Es wurde nichts geändert.
settings-change-marks = Geänderte Zeilen am Rand markieren
change-added = Änderung { $index } von { $total }, { $count ->
    [1] Zeile { $first }
   *[other] Zeilen { $first } bis { $last }
    }, hinzugefügt
change-changed = Änderung { $index } von { $total }, { $count ->
    [1] Zeile { $first }
   *[other] Zeilen { $first } bis { $last }
    }, geändert
change-deleted = Änderung { $index } von { $total }, gelöscht vor Zeile { $line }
change-deleted-end = Änderung { $index } von { $total }, gelöscht am Ende
change-none = Keine Änderungen seit dem letzten Commit.
change-not-committed = Diese Datei hat keine committete Version.
change-too-large = Datei zu groß für Änderungsmarkierungen.
compare-committed-unavailable = Das Lesen der committeten Version konnte nicht gestartet werden.
change-tip-added = Hinzugefügte Zeile
change-tip-changed = Geänderte Zeile
change-tip-deleted = Darüber gelöschte Zeilen
settings-keymode = Tastenmodus
settings-keymode-standard = Standard
settings-keymode-vim = Vim
view-vim-mode = Vim-Tastenmodus
vim-mode-normal = NORMAL
vim-mode-insert = EINFÜGEN
vim-mode-visual = VISUELL
vim-mode-visual-line = VISUELLE ZEILE
vim-announce-normal = Normalmodus
vim-announce-insert = Einfügemodus
vim-announce-visual = Visueller Modus
vim-announce-visual-line = Visueller Zeilenmodus
vim-too-large = Diese Anzahl würde zu viel Text erzeugen. Es wurde nichts geändert.
vim-label-search = Suchen
vim-label-search-back = Rückwärts suchen
vim-label-command = Befehlszeile
vim-not-found = Muster nicht gefunden: { $pattern }
vim-no-search = Keine vorherige Suche
vim-not-a-command = Kein Text³-Befehl: { $text }
vim-press-esc = Es wurde nichts geändert. Drücken Sie Esc, um fortzufahren.
vim-macro-not-kept = Makro { $name } wurde nicht aufgezeichnet: Maus, Menüs und Suchen können nicht wiedergegeben werden.
vim-macro-none-yet = Es gibt kein Makro zum Wiederholen.
vim-macro-missing = Es gibt kein Makro { $name }.
vim-macro-ended = Das Makro wurde angehalten: Es lief zu lange oder erzeugte zu viel Text. Rückgängig nimmt alles zurück.

# Extension packages, data only (#942). A package is a folder in the
# extensions folder; “package” and “extension” mean that, not a software
# update or a spelling dictionary.
extensions-open-folder = Erweiterungsordner öffnen
extensions-folder-failed = Der Erweiterungsordner konnte nicht geöffnet werden: { $reason }
menu-extensions = Erweiterungen
extensions-install-folder = Erweiterung aus Ordner installieren…
extensions-install-file = Erweiterung aus Datei installieren…
extensions-file-filter = Erweiterungsarchiv
extensions-manage = Erweiterungen verwalten…
extensions-use = Erweiterungen verwenden
extensions-none = Keine Erweiterungen installiert.
extension-not-loaded = Nicht geladen: { $reason }
extension-remove = Entfernen…
extension-remove-name = „{ $name }“ entfernen…
extension-install-title = „{ $name }“ installieren?
extension-replace-title = „{ $name }“ ersetzen?
extension-install-version = Version { $version }
extension-install-author = Autor: { $author }
extension-install-description = Beschreibung: { $description }
extension-install-contents = Sprachen: { $languages }, Themes: { $themes }, Rezepte: { $recipes }
extension-install-data-only = Sie enthält nur Daten. Es wird kein Code ausgeführt.
extension-install-commands = Befehle: { $names }
extension-command-name = „{ $name }“
extension-code-unavailable = Diese Version von Text³ führt keinen Erweiterungscode aus, daher sind die Befehle der Erweiterung nicht verfügbar.
extension-install-hash = SHA-256
extension-replace-installed = Installiert: Version { $version }
extension-replace-new = Neu: Version { $version }
extension-replace-note = Die installierten Dateien werden entfernt.
extension-replace-unreadable = Die installierte Version kann nicht gelesen werden.
extension-install-confirm = Installieren
extension-replace-confirm = Ersetzen
extension-installed = Erweiterung installiert: { $name }
extension-preparing = Erweiterung wird geprüft…
extension-same = Diese Erweiterung ist bereits installiert.
extension-install-failed = Nicht installiert: { $reason }. Nichts wurde geändert.
extension-error-archive = das Archiv ist beschädigt oder kann nicht gelesen werden
extension-error-entry = „{ $file }“ hat einen nicht erlaubten Pfad
extension-error-duplicate = „{ $file }“ kommt zweimal vor
extension-error-archive-size = das Archiv ergibt entpackt zu viele Daten
extension-error-write = die Dateien konnten nicht geschrieben werden
extension-error-changed = die installierte Erweiterung wurde geändert, nachdem der Dialog angezeigt wurde
extension-error-read = die Dateien konnten nicht gelesen werden
extension-what-mb = MB
extension-error-package = { $package }: { $reason }
extension-error-manifest = package.toml fehlt oder ist ungültig
extension-error-id = der Ordnername darf nur a-z, 0-9 und „-“ enthalten, höchstens 32 Zeichen
extension-error-file-id = der Dateiname darf nur a-z, 0-9 und „-“ enthalten, höchstens 32 Zeichen
extension-error-limit = mehr als { $max } { $what }
extension-what-packages = Pakete
extension-what-files = Dateien
extension-error-link = „{ $file }“ ist ein Link; Links werden nicht verfolgt
extension-error-recipe = { $file } ist kein UTF-8-Text mit höchstens { $max } KB
extension-error-module = { $file } fehlt oder ist größer als { $max } MB
extension-error-wasm = { $file } ist kein WebAssembly-Modul
extension-error-api = package.toml verlangt eine „api“, die diese Version von Text³ nicht hat
extension-error-commands = Befehle brauchen „api = 1“, die Schlüssel „command.1“ bis „command.16“ mit je einem Namen aus 1 bis 40 Zeichen ohne Anführungszeichen und die Datei { $file }
extension-error-clash = „{ $name }“ wird bereits verwendet; dieses wurde nicht geladen
extension-error-claimed = „{ $name }“ nutzt Dateitypen, die eine eingebaute Sprache schon abdeckt; diese wurde nicht geladen
extension-error-more = und { $count } weitere Probleme
tools-run-extension-command = Erweiterungsbefehl ausführen…
extension-command-entry = Erweiterung „{ $package }“: { $command }
extension-command-hint = Erweiterungsbefehl wählen
extension-command-none = Keine Erweiterungsbefehle. Installieren Sie eine Erweiterung, die welche enthält.
extension-command-done = { $name } abgeschlossen.
extension-command-failed = { $name } wurde nicht ausgeführt: { $reason }. Ihr Text wurde nicht geändert.
extension-command-message = { $name } hat nichts geändert. Meldung der Erweiterung: { $message }
extension-command-stale = Der Tab oder der Text hat sich geändert, während { $name } lief. Ihr Text wurde nicht geändert.
extension-command-dialog = Als { $name } fertig war, war ein Dialog geöffnet. Ihr Text wurde nicht geändert.
extension-reason-limit = der Befehl braucht mehr Zeit oder Speicher, als eine Erweiterung nutzen darf
extension-reason-input = der Text ist größer als { $max } MB
extension-reason-result = das Ergebnis ist zu groß
extension-reason-code = der Code konnte nicht ausgeführt werden
extension-reason-changed = die Dateien wurden geändert; wählen Sie den Befehl erneut
extension-reason-encoding = diese Datei ist nicht UTF-8
extension-reason-cancelled = der Befehl wurde abgebrochen
extension-reason-gone = die Erweiterung wurde ausgeschaltet oder entfernt
extension-turned-off = Die Erweiterung „{ $name }“ wurde ausgeschaltet, nachdem sie dreimal ein Limit erreicht hatte. Sie können sie unter Einstellungen › Erweiterungen wieder einschalten.
extension-install-code = Sie enthält Code: { $count ->
        [one] 1 Textbefehl
       *[other] { $count } Textbefehle
    }. Der Code erhält nur den Text, auf dem Sie ihn ausführen, und einige Angaben dazu (Sprache, Zeilenende, Tabulatorbreite). Er hat keinen Zugriff auf Ihre Dateien oder das Netzwerk.
extension-what-recipe-mb = MB Rezeptdateien

settings-icons = Symbole
settings-icons-default = Text³ (Standard)
icon-pack-error-size = Symbolpaket „{ $name }“ ist größer als { $max } KB; die eingebauten Symbole werden verwendet
icon-pack-error-encoding = Symbolpaket „{ $name }“ ist kein UTF-8-Text; die eingebauten Symbole werden verwendet
icon-pack-error-read = Symbolpaket „{ $name }“ konnte nicht gelesen werden: { $reason }
icon-pack-skipped = Symbolpaket „{ $name }“: { $count } nicht verwendet, stattdessen werden die eingebauten Symbole gezeichnet. Erstes Problem in Zeile { $line }: { $reason }
icon-pack-why-syntax = nicht verstanden
icon-pack-why-range = eine Zahl liegt außerhalb von -2 bis 18 (Kreisradius 0,1 bis 10)
icon-pack-why-size = zu viele Segmente oder Punkte
icon-pack-why-duplicate = das Symbol ist doppelt definiert
icon-pack-why-many = nur die ersten 200 Symbole werden gelesen

# Recipes (#956)
menu-recipes = Rezepte
tools-run-recipe = Rezept ausführen…
tools-open-recipes-folder = Rezeptordner öffnen
recipe-palette-entry = Rezept: { $name }
recipe-pick-hint = Rezept zum Ausführen wählen
recipe-pick-none = Noch keine Rezepte. Lege .t3recipe.json-Dateien im Rezeptordner ab (Werkzeuge › Rezepte › Rezeptordner öffnen).
recipe-error-step-failed = Schritt { $n } ({ $action }) konnte nicht ausgeführt werden: { $reason }. Dein Text wurde nicht geändert.
recipe-error-unknown-step = Dieses Rezept nutzt eine Aktion, die Text³ nicht kennt ({ $id }). Es wurde nicht ausgeführt.
recipe-error-invalid = Diese Rezeptdatei ist ungültig. Dein Text wurde nicht geändert.
recipe-cancelled = Rezept abgebrochen. Dein Text wurde nicht geändert.
recipe-done = Rezept abgeschlossen. Schritte: { $count }. Rückgängig macht es ungeschehen.
recipe-stale = Der Text hat sich während des Rezepts geändert. Dein Text wurde nicht geändert.
recipe-reason-too-large = das Ergebnis ist größer als 64 MB
recipe-running = { $name } läuft…
recipe-preview-title = Vorschau: { $name }
recipe-preview-confirm = Rezept anwenden
recipe-folder-failed = Der Rezeptordner konnte nicht geöffnet werden: { $reason }
recipe-loading = Rezepte werden gesucht…
recipe-error-crashed = Das Rezept wurde unerwartet beendet. Dein Text wurde nicht geändert.
recipe-example-tidy-lines = Zeilen aufräumen
recipe-example-unique-sorted = Eindeutige sortierte Zeilen
recipe-example-base64-json = Base64 in lesbares JSON dekodieren
recipe-example-json-url = JSON für eine URL minimieren
recipe-example-spaces-lf = Leerzeichen und LF
recipe-example-label = { $name } (Beispiel)
tools-copy-example-recipe = Beispielrezept kopieren…
recipe-copy-hint = Beispiel zum Kopieren wählen
recipe-copied = In Ihre Rezepte kopiert: { $name }
recipe-copy-failed = Das Beispiel konnte nicht kopiert werden: { $reason }
tools-save-recipe = Letzte Aktionen als Rezept speichern…
recipe-save-hint = Rezeptname
recipe-save-note = Schritte: { $steps }. Ein eigenes Rezept mit demselben Namen wird ersetzt.
recipe-save-empty = Nichts zu speichern. Verwende zuerst eine Aktion aus „Werkzeuge“, etwa „Zeilen sortieren“.
recipe-save-too-long = Es können höchstens { $max } Aktionen gespeichert werden. Nichts wurde gespeichert.
recipe-save-full = Es können höchstens { $max } Rezepte gespeichert werden. Lösche zuerst eines.
recipe-saved = Rezept gespeichert: { $name }
recipe-save-failed = Das Rezept konnte nicht gespeichert werden: { $reason }
tools-new-recipe = Neues Rezept…
tools-edit-recipe = Rezept bearbeiten…
recipe-editor-title = Rezepteditor
recipe-edit-hint = Rezept zum Bearbeiten wählen
recipe-steps = Schritte
recipe-add-step = Schritt hinzufügen…
recipe-no-steps = Noch keine Schritte. Füge einen Schritt hinzu.
recipe-step-remove-empty = Leere Zeilen entfernen
recipe-step-reverse = Zeilenreihenfolge umkehren
recipe-name-taken = Ein Rezept mit diesem Namen gibt es schon.
settings-editor-example-recipes = Beispielrezepte anzeigen
save-cut-title = Das Sichern von { $name } wurde nicht abgeschlossen
save-cut-incomplete = Die Datei ist möglicherweise unvollständig.
save-cut-missing = Die Datei ist nicht mehr auf dem Datenträger.
save-cut-unchecked = Text³ kann die Datei derzeit nicht lesen, sie ist daher möglicherweise unvollständig.
save-cut-kept = Text³ hat eine Kopie des Texts behalten, den die Datei vor diesem Sichern enthielt ({ $date }).
save-cut-newer = Ihr neuerer, nicht gesicherter Text ist ebenfalls wiederhergestellt, im Tab dieser Datei.
save-cut-stays = Die Kopie bleibt erhalten, bis Sie sie löschen.
save-cut-bad-copy = Text³ kann die Kopie des früheren Texts nicht lesen.
save-cut-open = Alten Text öffnen
save-cut-later = Später
save-cut-delete = Alten Text löschen
save-cut-tab = { $name } (alter Text)
save-cut-conflict-body = Das letzte Sichern dieser Datei wurde nicht abgeschlossen. Beim Überschreiben wird ihr jetziger Inhalt ersetzt.
save-cut-delete-failed = Der alte Text konnte nicht gelöscht werden: { $reason }
error-file-dialog-unavailable = Kein Dateidialog gefunden. Installieren Sie xdg-desktop-portal-gtk oder zenity; Ihre Änderungen bleiben geöffnet.
