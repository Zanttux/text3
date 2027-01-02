# Machine translation by Claude (AI); review by a native speaker required before release.
app-name = Text³
menu-file = File
file-open = Apri…
file-save = Salva
status-tabs = { $count ->
    [one] Una scheda
   *[other] { $count } schede
    }
error-open = Impossibile aprire { $name }.
menu-edit = Modifica
file-new = Nuova scheda
file-save-as = Salva con nome…
edit-undo = Annulla
edit-redo = Ripeti
edit-select-all = Seleziona tutto
untitled = Senza titolo
window-title = { $dirty ->
    [yes] ● { $name } — Text³
   *[no] { $name } — Text³
    }
status-position = Riga { $line }, col. { $column }
status-selections = { $count ->
    [one] 1 selezione
   *[other] { $count } selezioni
    }
status-saved = { $name } salvato
encoding-utf8 = UTF-8
encoding-utf8-bom = UTF-8 con BOM
encoding-utf16le = UTF-16 LE
encoding-utf16be = UTF-16 BE
line-ending-lf = LF
line-ending-crlf = CRLF
line-ending-cr = CR
line-ending-mixed = Fine riga miste
editor-accessible-name = Editor di testo
button-save = Salva
button-dont-save = Non salvare
button-cancel = Annulla
button-apply = Applica
button-ok = OK
button-overwrite = Sovrascrivi
button-save-as = Salva con nome…
dialog-unsaved-title = Salvare le modifiche a { $name }?
dialog-unsaved-body = Se non le salvi, le modifiche andranno perse.
dialog-conflict-title = { $name } è stato modificato sul disco
dialog-conflict-body = Un altro programma ha modificato questo file dopo che lo hai aperto. Sovrascrivendolo, quelle modifiche verranno sostituite.
dialog-readonly-title = { $name } è di sola lettura
dialog-readonly-body = Salva invece una copia con un altro nome.
error-open-encoding = { $name } non è testo UTF-8 o UTF-16. Non è stato aperto, quindi il contenuto è invariato. Usa File > Riapri con codifica per sceglierne la codifica.
error-save = Impossibile salvare { $name }: { $reason }
menu-window = Finestra
edit-cut = Taglia
edit-copy = Copia
edit-paste = Incolla
app-quit = Esci da Text³
app-hide = Nascondi Text³
app-hide-others = Nascondi altre
app-show-all = Mostra tutte
window-minimize = Contrai
window-zoom = Zoom
status-recovered = Ripristinate le modifiche non salvate dell’ultima sessione
status-recovery-failed = Impossibile salvare una copia di ripristino: { $reason }
status-hot-exit-failed = Impossibile conservare le modifiche non salvate per il prossimo avvio ({ $reason }); verrà chiesto invece.
status-hot-exit-too-large = { $name } è troppo grande per essere conservato fino al prossimo avvio; verrà chiesto invece.
end-session-saving = Conservazione delle modifiche non salvate per il prossimo avvio
quit-waiting-unsaved = Text³ si chiuderà quando le modifiche non salvate saranno conservate per il prossimo avvio.
quit-waiting-history = Text³ si chiuderà quando { $name } sarà nella cronologia locale. Esci di nuovo per chiudere subito.
quit-waiting-history-clear = Text³ si chiuderà quando la cronologia locale sarà cancellata. Esci di nuovo per chiudere subito.
status-restored-changed = { $name } è cambiato sul disco dopo che le tue modifiche non salvate erano state conservate. Il tuo testo è nella scheda; il file non è stato toccato.
status-restored-missing = { $name } non è più sul disco. Il suo testo non salvato resta nella scheda; salvando, il file viene ricreato.
edit-duplicate-line = Duplica riga
edit-delete-line = Elimina riga
edit-join-lines = Unisci righe
edit-move-line-up = Sposta riga in alto
edit-move-line-down = Sposta riga in basso
file-close-tab = Chiudi scheda
file-reopen-tab = Riapri scheda chiusa
window-next-tab = Scheda successiva
window-prev-tab = Scheda precedente
tab-close = Chiudi scheda
tab-missing-on-disk = Non trovato sul disco
tab-read-only = Sola lettura
# Tooltip and accessible name of the arrow buttons at the left of the tab row.
# They scroll the row; they do not switch to another tab.
tabs-scroll-left = Scorri le schede a sinistra
tabs-scroll-right = Scorri le schede a destra
edit-find = Trova…
edit-find-next = Trova successivo
edit-find-prev = Trova precedente
edit-replace = Sostituisci…
find-placeholder = Trova
replace-placeholder = Sostituisci con
find-match-case = Maiuscole/minuscole
find-whole-word = Parola intera
find-regex = Espressione regolare
find-no-results = Nessun risultato
find-count = { $total ->
    [one] 1 corrispondenza
   *[other] { $total } corrispondenze
    }
find-count-current = { $current } di { $total }
find-prev = Corrispondenza precedente
find-next = Corrispondenza successiva
find-close = Chiudi ricerca
folder-close = Chiudi ricerca nella cartella
replace-one = Sostituisci
replace-all = Sostituisci tutto
status-replaced = { $count ->
    [one] 1 corrispondenza sostituita
   *[other] { $count } corrispondenze sostituite
    }
language-plain = Testo semplice
menu-view = Vista
app-settings = Impostazioni…
menu-zoom = Zoom
view-zoom-in = Ingrandisci
view-zoom-out = Riduci
view-zoom-reset = Dimensioni effettive
settings-title = Impostazioni
settings-font-size = Dimensione carattere
settings-font-size-value = { $size } pt
settings-tab-width = Larghezza tabulazione
settings-insert-spaces = Inserisci spazi premendo Tab
settings-theme = Tema
settings-theme-system = Come il sistema
settings-theme-system-detail = Segue le impostazioni chiaro, scuro e contrasto elevato del sistema.
settings-theme-open-folder = Apri cartella temi
settings-theme-import = Importa tema…
settings-theme-import-hint = Scegli un .tmTheme di TextMate o un tema colore di VS Code (.json). Viene convertito una volta in un file .theme nella cartella dei temi.
settings-theme-import-done = Importato come { $file }. Colori: { $colours }. Impostazioni non usate: { $dropped }.
settings-theme-import-failed = Impossibile importare { $name }: { $reason }
settings-theme-import-too-large = Il file supera 1 MiB.
settings-theme-import-invalid = Il file non è un .tmTheme di TextMate né un tema colore di VS Code.
settings-theme-import-no-colours = Il tema non ha colori utilizzabili da Text³.
settings-theme-import-no-folder = La cartella delle impostazioni non esiste.
# Settings › Appearance check box. The arrows scroll the row of open-file tabs sideways.
settings-tab-scroll-arrows = Mostra frecce per scorrere le schede
settings-tab-scroll-arrows-detail = Le frecce compaiono a sinistra delle schede quando non ci stanno tutte.
settings-theme-folder-failed = Impossibile aprire la cartella dei temi: { $reason }
settings-theme-light = Chiaro
settings-theme-dark = Scuro
settings-restore-session = Riapri i file dell’ultima sessione
settings-hot-exit = Ricorda le modifiche non salvate all’uscita
settings-hot-exit-detail = Esci senza che venga chiesto nulla per ogni scheda non salvata. Le schede non salvate e senza titolo tornano con il loro testo al prossimo avvio, anche se la riapertura dei file dell’ultima sessione è disattivata. La chiusura di una singola scheda chiede comunque.
settings-auto-save = Salva i file automaticamente
settings-auto-save-detail = Salva un file che ha già un nome quando lasci il suo pannello o la finestra e dopo una breve pausa nella digitazione. Un file modificato sul disco non viene mai sostituito.
settings-language = Lingua
settings-language-system = Come il sistema
settings-language-note = Le modifiche alla lingua hanno effetto dopo il riavvio di Text³.
settings-save-failed = Impossibile salvare le impostazioni: { $reason }
tools-export-settings = Esporta impostazioni…
tools-import-settings = Importa impostazioni…
settings-file-filter = Impostazioni di Text³
settings-exported = Impostazioni esportate.
settings-exported-macros = Impostazioni esportate. Le macro includono il testo digitato durante la registrazione.
settings-export-failed = Impostazioni non esportate: { $reason }
settings-import-failed = Impostazioni non importate: { $reason }
settings-import-other = il file è danneggiato o non è un file di impostazioni esportato
settings-import-newer = il file è stato esportato da una versione successiva di Text³
settings-import-macros-full = le macro sarebbero troppe
settings-import-same = Queste impostazioni sono già in uso.
settings-import-title = Importare le impostazioni?
settings-import-button = Importa
settings-import-changes = Impostazioni che cambiano: { $count }
settings-import-change = { $name }: { $old } → { $new }
settings-import-more = e altre { $count }
settings-import-shortcuts = Scorciatoie che cambiano: { $count }
settings-import-themes = Temi: { $added } da aggiungere, { $replaced } da sostituire
settings-import-languages = Linguaggi: { $added } da aggiungere, { $replaced } da sostituire
settings-import-recipes = Ricette: { $added } da aggiungere, { $replaced } da sostituire
settings-import-macros = Macro: { $added } da aggiungere, { $replaced } da sostituire
settings-import-note = Non viene eliminato nulla. Contiene solo dati. Non viene eseguito alcun codice.
settings-import-backup = Le impostazioni attuali vengono prima salvate come { $file }. Per tornare indietro, importa quel file. Gli elementi aggiunti restano.
settings-import-no-backup = non è stato possibile salvare prima le impostazioni attuali: { $reason }
settings-import-left = { $reason }. Già modificato: { $items }
settings-imported = Impostazioni importate.
settings-value-on = Sì
settings-value-off = No
view-command-palette = Tavolozza comandi…
palette-placeholder = Digita un comando
view-markdown-source = Sorgente Markdown
view-markdown-split = Sorgente e anteprima Markdown
view-markdown-preview = Anteprima Markdown
preview-too-large = Questo documento è troppo grande per l’anteprima.
preview-mermaid-unsupported-type = Tipo di diagramma non supportato; viene mostrato il sorgente.
preview-mermaid-unsupported-syntax = Il diagramma usa una sintassi che non può essere disegnata; viene mostrato il sorgente.
preview-mermaid-too-large = Il diagramma è troppo grande da disegnare; viene mostrato il sorgente.
menu-tools = Strumenti
menu-encoding = Codifica
menu-format = Formatta e convalida
menu-clean-lines = Ordina e pulisci righe
menu-case = Maiuscole/minuscole
menu-convert = Converti
menu-line-endings = Fine riga
menu-indentation = Rientro
menu-compare = Confronta
menu-macros = Macro
menu-folding = Riduzione
menu-panes = Riquadri
menu-lines = Righe
menu-cursors = Cursori multipli
menu-record-macro = Registra macro
menu-stop-macro = Interrompi registrazione macro
menu-line-ending-lf = LF (Unix/macOS)
menu-line-ending-crlf = CRLF (Windows)
tools-json-validate = Convalida JSON
tools-json-format = Formatta JSON
tools-json-minify = Minimizza JSON
tools-sort-lines = Ordina righe
tools-sort-lines-desc = Ordina righe in ordine decrescente
tools-sort-lines-natural = Ordina righe in ordine naturale
tools-sort-lines-ignoring-case = Ordina righe ignorando maiuscole/minuscole
tools-unique-lines = Rimuovi righe duplicate
tools-trim-trailing = Rimuovi spazi a fine riga
tools-upper-case = Maiuscole
tools-lower-case = Minuscole
tools-title-case = Iniziali maiuscole
# The next five are written in the style they name, in every language.
tools-camel-case = camelCase
tools-pascal-case = PascalCase
tools-snake-case = snake_case
tools-kebab-case = kebab-case
tools-constant-case = CONSTANT_CASE
tools-base64-encode = Codifica Base64
tools-base64-decode = Decodifica Base64
tools-url-encode = Codifica URL
tools-url-decode = Decodifica URL
tools-timestamp-utc = Converti timestamp (UTC)
tools-timestamp-local = Converti timestamp (locale)
tools-uuid-insert = Inserisci UUID
tools-base64-error = Base64 non valido: carattere imprevisto alla posizione { $position }
tools-base64-not-text = Il Base64 decodificato non è testo UTF-8 valido
tools-url-error = Codifica percentuale non valida alla posizione { $position }
tools-timestamp-error = Non è un timestamp Unix né una data ISO 8601
tools-convert-partial = { $count ->
    [one] Impossibile convertire 1 selezione; nulla è cambiato
   *[other] Impossibile convertire { $count } selezioni; nulla è cambiato
}
tools-too-large = La selezione è troppo grande per essere convertita (limite 10 MB)
tools-timestamp-done = Convertito con { $zone }
tools-zone-local = ora locale (UTC{ $offset })
tools-to-lf = Converti fine riga in LF
tools-to-crlf = Converti fine riga in CRLF
tools-indent-default = Usa il rientro predefinito
tools-indent-spaces = Rientra con spazi
tools-indent-tabs = Rientra con tabulazioni
tools-indent-width-2 = Larghezza tabulazione: 2
tools-indent-width-4 = Larghezza tabulazione: 4
tools-indent-width-8 = Larghezza tabulazione: 8
tools-indent-to-spaces = Converti il rientro in spazi
tools-indent-to-tabs = Converti il rientro in tabulazioni
tools-indent-settings = Impostazioni del rientro…
tools-choose-language = Scegli linguaggio di sintassi…
tools-open-link = Apri collegamento…
tools-json-valid = Il JSON è valido
tools-done = Fatto. Annulla ripristina lo stato precedente.
tools-no-change = Nulla da modificare
tools-json-error = JSON non valido alla riga { $line }, colonna { $column }: { $reason }
json-reason-unterminated-string = stringa non terminata
json-reason-invalid-u-escape = sequenza di escape \u non valida
json-reason-invalid-escape = sequenza di escape non valida
json-reason-control-character-in-string = carattere di controllo nella stringa
json-reason-invalid-number = numero non valido
json-reason-unexpected-character = carattere imprevisto
json-reason-unexpected-content-after-the-value = contenuto imprevisto dopo il valore
json-reason-unexpected-comma = virgola imprevista
json-reason-expected-a-string-key = prevista una chiave di tipo stringa
json-reason-expected = previsto ':'
json-reason-expected-or-a-closing-bracket = previsto ',' o una parentesi di chiusura
json-reason-expected-a-value = previsto un valore
json-reason-empty-document = documento vuoto
json-reason-unexpected-end-of-input = fine dell’input imprevista
json-reason-too-deeply-nested-to-format = annidamento troppo profondo per la formattazione
tools-compare = Confronta con…
compare-need-two = Apri un’altra scheda per il confronto.
compare-pick-placeholder = Confronta { $name } con
compare-count = { $count ->
    [0] Nessuna differenza
    [one] 1 modifica
   *[other] { $count } modifiche
    }
compare-to-left = Copia questa modifica a sinistra
compare-to-right = Copia questa modifica a destra
compare-stale = Un documento è cambiato durante il confronto. Il confronto è stato aggiornato; riprova.
view-structured = Vista strutturata (CSV, JSON, XML, YAML)
csv-delimiter = Delimitatore
csv-delimiter-comma = Virgola
csv-delimiter-semicolon = Punto e virgola
csv-delimiter-tab = Tabulazione
csv-delimiter-pipe = Barra verticale
csv-rows = { $count ->
    [one] 1 riga
   *[other] { $count } righe
    }
csv-unterminated = Virgolette non chiuse a partire dalla riga { $line }
csv-truncated = Vengono mostrate le prime 200.000 righe
csv-edit-cell = Modifica cella
csv-insert-row-below = Inserisci riga sotto
csv-delete-row = Elimina riga
csv-read-only = File di sola lettura: la griglia non può essere modificata
json-more = … altri { $count }
json-edit-value = Modifica valore
json-rename-key = Rinomina chiave
json-add-after = Aggiungi dopo
json-add-inside = Aggiungi all’interno
json-delete-node = Elimina
json-read-only = File di sola lettura: l’albero non può essere modificato
json-invalid-value = Valore JSON non valido
json-duplicate-key = L’oggetto ha già una chiave con questo nome
xml-edit-value = Modifica valore
xml-edit-text = Modifica testo
xml-rename = Rinomina
xml-add-attribute = Aggiungi attributo
xml-add-child = Aggiungi elemento figlio
xml-add-after = Aggiungi dopo
xml-delete = Elimina
xml-invalid-name = Nome XML non valido
xml-duplicate-attribute = L’elemento ha già un attributo con questo nome
xml-not-well-formed = Questa modifica renderebbe l’XML non valido
yaml-not-preserved = Questa modifica altererebbe altre parti dello YAML
yaml-key-too-long = Una chiave può essere lunga al massimo 1024 caratteri
yaml-read-only-flow = Lo stile flow (scritto tra parentesi) non si può ancora modificare nell'albero
yaml-read-only-anchor = I valori con un'àncora (&) non si possono modificare nell'albero
yaml-read-only-tag = I valori con un tag (!) non si possono modificare nell'albero
yaml-read-only-alias = Gli alias (*) non si possono modificare nell'albero
yaml-read-only-block-scalar = I blocchi di testo (| o >) non si possono ancora modificare nell'albero
yaml-read-only-complex-key = Le chiavi complesse non si possono modificare nell'albero
yaml-read-only-document = Nell'albero si può modificare solo il primo documento
yaml-read-only-layout = Questa voce condivide le righe con altro contenuto e non si può modificare qui
yaml-read-only-only-child = L'unica voce non si può rimuovere
dialog-open-link-title = Aprire questo link nel browser web?
dialog-open-mail-title = Aprire questo indirizzo nel programma di posta?
dialog-open-link-host = Porta a: { $host }
button-open = Apri
link-blocked = Per sicurezza, questo tipo di link non viene aperto.
open-link-none = Nessun indirizzo web o di posta in corrispondenza del cursore.
link-not-found = File collegato non trovato: { $target }
enc-windows-1252 = Europa occidentale
enc-iso-8859-15 = Europa occidentale
enc-windows-1250 = Europa centrale
enc-iso-8859-2 = Europa centrale
enc-windows-1251 = Cirillico
enc-koi8-r = Cirillico
enc-windows-1253 = Greco
enc-windows-1254 = Turco
enc-windows-1255 = Ebraico
enc-windows-1256 = Arabo
enc-windows-1257 = Baltico
enc-windows-874 = Thailandese
enc-shift_jis = Giapponese
enc-euc-jp = Giapponese
enc-gb18030 = Cinese semplificato
enc-big5 = Cinese tradizionale
enc-euc-kr = Coreano
file-reopen-encoding = Riapri con codifica…
file-save-encoding = Salva con codifica…
encoding-reopen-title = Riapri con codifica
encoding-save-title = Salva con codifica
encoding-not-exact = Questa codifica non può aprire il file senza modificarlo: { $reason }
encoding-unencodable = «{ $character }» non può essere salvato come { $encoding }. Scegli un’altra codifica o modifica il testo; non è stato scritto nulla.
encoding-save-first = Salva o annulla le modifiche prima di riaprire con un’altra codifica.
image-remote = Le immagini remote non vengono caricate.
image-blocked = Vengono mostrate solo le immagini nella cartella di questo documento.
image-unsupported = Formato immagine non supportato.
image-too-large = L’immagine è troppo grande per essere mostrata.
image-unreadable = Impossibile leggere l’immagine.
settings-theme-high-contrast = Contrasto elevato scuro
settings-theme-high-contrast-light = Contrasto elevato chiaro
view-fold = Comprimi
view-unfold = Espandi
view-unfold-all = Espandi tutto
settings-shortcuts = Scorciatoie da tastiera
settings-keymap-preset = Preimpostazione
settings-keymap-default = Text³
settings-keymap-notepadpp = Notepad++
settings-shortcut-change = Cambia
settings-shortcut-reset = Ripristina
settings-shortcut-press = Premi una scorciatoia… (Esc per annullare)
settings-shortcut-moved = Scorciatoia spostata da:
edit-find-in-folder = Trova nella cartella…
folder-search-placeholder = Trova nella cartella
folder-search-ignored = Cerca nei file ignorati
folder-search-ignored-detail = Cerca anche in ciò che indica .gitignore e nelle cartelle di build come target. I file nascosti restano esclusi.
folder-search-ignored-count = Elementi ignorati non esaminati: { $count }
folder-search-run = Cerca
folder-search-stop = Interrompi
folder-search-no-folder = Scegli cartella
folder-search-summary = { $count ->
    [one] 1 corrispondenza
   *[other] { $count } corrispondenze
    } in { $files ->
    [one] 1 file
   *[other] { $files } file
    }
app-check-updates = Verifica aggiornamenti…
update-checking = Verifica degli aggiornamenti in corso…
update-up-to-date = Text³ { $version } è la versione più recente.
update-no-releases = Non è ancora stata pubblicata alcuna versione di Text³.
update-failed = Impossibile verificare gli aggiornamenti: { $reason }
update-invalid = risposta imprevista
update-available-title = Text³ { $version } è disponibile
update-available-body = Apri la pagina di download per ottenerlo. Text³ non scarica né installa nulla da solo.
update-open-page = Apri pagina di download
update-later = Più tardi
settings-check-updates = Cerca aggiornamenti
settings-check-updates-detail = Chiede a github.com una volta al giorno la build più recente di questo canale. Non viene inviato nient’altro.
first-run-check-updates = Verifica aggiornamenti una volta al giorno
first-run-check-updates-detail = Chiede a github.com l’ultima versione pubblicata. Non viene inviato nient’altro. Puoi cambiarlo in seguito in Impostazioni › Generali.
first-run-check-updates-nightly-detail = Cerca build notturne, create a ogni modifica e non collaudate come le versioni. Chiede a github.com una volta al giorno. Non viene inviato nient’altro. Puoi cambiarlo in seguito in Impostazioni › Generali.
settings-updates-off = Disattivato
settings-updates-stable = Versioni stabili
settings-updates-nightly = Build notturne
settings-updates-nightly-detail = Le build notturne vengono create a ogni modifica e non sono collaudate come le versioni. Chiede a github.com una volta al giorno. Non viene inviato nient’altro.
update-status-available = Text³ { $version } è disponibile
update-status-nightly = È disponibile una build notturna più recente ({ $date })
update-nightly-title = È disponibile una build notturna più recente
update-nightly-body = Creata il { $date }. Apri la pagina di download per ottenerlo. Text³ non scarica né installa nulla da solo.
file-local-history = Cronologia locale…
menu-local-history = Cronologia locale
file-clear-history = Cancella cronologia locale…
history-title = Cronologia locale di { $name }
history-open = Apri
history-restore = Ripristina
history-empty = Nessuna versione salvata. Viene conservata una copia a ogni salvataggio.
history-unreadable = Impossibile leggere questa versione.
history-just-now = Proprio ora
history-minutes-ago = { $count ->
    [one] 1 minuto fa
   *[other] { $count } minuti fa
    }
history-hours-ago = { $count ->
    [one] 1 ora fa
   *[other] { $count } ore fa
    }
history-days-ago = { $count ->
    [one] 1 giorno fa
   *[other] { $count } giorni fa
    }
history-purge-title = Eliminare tutta la cronologia locale?
history-purge-body = Le copie salvate di tutti i file vengono rimosse da questo computer. I file stessi non vengono modificati.
history-purge-confirm = Elimina cronologia
history-purged = Cronologia locale eliminata.
settings-local-history = Conserva la cronologia locale dei file salvati
settings-local-history-detail = Conserva fino a 50 versioni per file per 30 giorni, solo su questo computer.
file-open-log = Apri nel visualizzatore di log…
log-lines = { $count ->
    [one] 1 riga
   *[other] { $count } righe
    }
log-indexing = Lettura… { $percent }%
log-matches = { $count ->
    [one] 1 riga corrispondente
   *[other] { $count } righe corrispondenti
    }
log-filter-hint = Filtra righe
log-bad-pattern = Schema non valido
log-follow = Segui
log-opened-large = { $name } è grande, quindi è stato aperto in sola lettura nel visualizzatore di log.
tab-pin = Blocca scheda
tab-unpin = Sblocca scheda
edit-add-cursor-above = Aggiungi cursore sopra
edit-add-cursor-below = Aggiungi cursore sotto
edit-add-cursors-to-line-ends = Aggiungi cursori a fine riga
view-word-wrap = A capo automatico
view-check-spelling = Controlla ortografia
menu-go-to = Vai a
edit-next-spelling-error = Errore ortografico successivo
edit-prev-spelling-error = Errore ortografico precedente
spell-no-suggestions = Nessun suggerimento
spell-add = Aggiungi al dizionario
spell-ignore = Ignora in questo documento
spell-no-errors = Nessun errore ortografico.
spell-dictionary-add-failed = Impossibile aggiungere la parola: { $error }. Le parole salvate non sono cambiate. Controlla il file del dizionario personale e riprova.
spell-search-paused = Ricerca degli errori ortografici ancora in corso. Premi di nuovo { $shortcut } per continuare.
spell-search-paused-no-shortcut = Ricerca degli errori ortografici ancora in corso. Scegli di nuovo { $command } per continuare.
spell-misspelled = Errore: { $word }. Suggerimenti: { $suggestions }.
spell-misspelled-no-suggestions = Errore: { $word }. Nessun suggerimento.
spell-needs-dictionary = Il controllo ortografico richiede un dizionario Hunspell. Installane uno per la tua lingua (per esempio hunspell-it).
spell-needs-windows-language = Il controllo ortografico richiede una lingua di Windows con ortografia. Aggiungine una in Impostazioni › Data/ora e lingua › Lingua e area geografica.
spell-unavailable = Il controllo ortografico non è ancora disponibile su questo sistema.
settings-spelling-language = Lingua dell’ortografia
settings-spelling-match = Automatico (le tue lingue)
view-minimap = Minimappa
view-invisible-characters = Caratteri invisibili
status-invisibles-on = Caratteri invisibili mostrati.
status-invisibles-off = Caratteri invisibili nascosti.
view-indent-guides = Guide di rientro
status-indent-guides-on = Guide di rientro mostrate.
status-indent-guides-off = Guide di rientro nascoste.
view-column-guide = Guida di colonna
status-wrap-on = Le righe lunghe ora vanno a capo alla larghezza della finestra.
status-wrap-off = Le righe lunghe non vanno più a capo.
settings-word-wrap = Manda a capo le righe lunghe
settings-minimap = Mostra minimappa
settings-invisibles = Mostra caratteri invisibili
settings-indent-guides = Mostra guide di rientro
settings-indent-guides-detail = Nei file di codice, configurazione e dati.
settings-color-swatches = Mostra campioni di colore
settings-column-guide = Mostra una guida di colonna
settings-guide-column = Colonna della guida
settings-suggest-words = Suggerisci parole durante la scrittura di codice
settings-suggest-words-detail = Dopo tre lettere mostra le parole corrispondenti delle schede aperte e le parole chiave del linguaggio. In Markdown e nel testo semplice usa Completa parola nel menu Modifica.
settings-close-pairs = Chiudi automaticamente parentesi e virgolette
settings-close-pairs-detail = Nei file di codice, configurazione e dati. Chiude anche i tag HTML e XML. Con del testo selezionato, la parentesi o le virgolette digitate lo racchiudono.
settings-mark-word = Evidenzia le altre occorrenze della parola selezionata
edit-go-to-line = Vai alla riga…
edit-go-to-heading = Vai al titolo…
edit-go-to-matching-bracket = Vai alla parentesi corrispondente
edit-select-inside-brackets = Seleziona il contenuto tra parentesi
bracket-no-match = Nessuna parentesi corrispondente trovata.
goto-line-hint = Riga o riga:colonna
goto-line-note = { $count ->
    [one] Il documento ha 1 riga.
   *[other] Il documento ha { $count } righe.
    }
goto-line-invalid = Inserisci un numero di riga, eventualmente seguito da :colonna.
goto-heading-hint = Digita per filtrare i titoli
goto-heading-none = Questo documento non ha titoli.
edit-goto-anything = Vai a qualsiasi cosa…
goto-anything-hint = Nome file, oppure :riga, @simbolo, #testo
goto-anything-line = Vai alla riga { $line }
goto-anything-open = aperto
goto-anything-scanning = Elenco dei file in { $folder }…
goto-anything-scanned = File in { $folder }: { $count }
goto-anything-ignored = Elementi ignorati non elencati: { $count }
goto-anything-limit = Sono elencati solo i primi { $max } file in { $folder }.
folder-search-no-access = Nessun accesso a { $folder }. Scegli la cartella per poterci cercare.
folder-access-message = Scegli { $folder } per dare a Text³ l’accesso ai suoi file.
goto-anything-no-access = Nessun accesso a { $folder }. Scegli la cartella per elencarne i file.
folder-choose = Scegli cartella…
goto-anything-symbols-none = Nessun simbolo in questo documento.
goto-anything-matches-none = Nessuna corrispondenza in questo documento.
format-xml = XML
format-yaml = YAML
tools-tree-error = { $format } non valido alla riga { $line }, colonna { $column }: { $reason }
edit-select-next-occurrence = Seleziona occorrenza successiva
tools-record-macro = Avvia o interrompi registrazione macro
tools-play-macro = Esegui macro
macro-recording = Registrazione macro in corso
macro-recorded = { $count ->
    [one] Macro registrata: 1 passaggio.
   *[other] Macro registrata: { $count } passaggi.
    }
tools-compare-saved = Confronta con la versione salvata
tools-compare-clipboard = Confronta con gli appunti
compare-saved-label = { $name } (su disco)
compare-clipboard-label = Appunti
compare-saved-failed = Impossibile leggere il file salvato: { $reason }
compare-clipboard-empty = Gli appunti non contengono testo da confrontare.
error-save-disk-full = { $name } non è stato salvato: il disco è pieno. Il file sul disco non è cambiato e il tuo testo è ancora qui. Libera spazio oppure usa Salva con nome per salvarlo altrove.
error-save-permission = { $name } non è stato salvato: non hai l’autorizzazione per scrivere in quella posizione. Il file sul disco non è cambiato. Usa Salva con nome per salvarlo altrove.
error-save-read-only-volume = { $name } non è stato salvato: il disco è di sola lettura. Il file sul disco non è cambiato. Usa Salva con nome per salvarlo altrove.
auto-save-refused = Non salvato automaticamente: { $reason }
auto-save-changed = modificato sul disco
auto-save-read-only = sola lettura
auto-save-disk-full = disco pieno
auto-save-permission = nessun permesso di scrittura
auto-save-missing = non è più sul disco
auto-save-encoding = un carattere non esiste in { $encoding }
disk-reloaded = { $name } è stato modificato sul disco e ricaricato. Annulla ripristina lo stato precedente.
disk-changed = Modificato sul disco
disk-unreadable = Impossibile leggere dal disco
disk-gone = Non è più sul disco
disk-keep = Mantieni la mia versione
replace-preview-title = { $count ->
    [one] Sostituire 1 corrispondenza?
   *[other] Sostituire { $count } corrispondenze?
    }
replace-preview-confirm = { $count ->
    [one] Sostituisci 1
   *[other] Sostituisci { $count }
    }
replace-preview-more = Vengono mostrate solo le prime 200 righe modificate.
replace-preview-stale = Il documento è cambiato; non è stato sostituito nulla. Esegui di nuovo Sostituisci tutto.
encoding-detected = Aperto come { $encoding } (rilevato dal contenuto del file).
encoding-suggested = Suggerita in base al contenuto del file: { $encoding }. Controlla l’anteprima prima di aprire.
app-about = Informazioni su Text³
menu-help = Aiuto
app-help = Aiuto di Text³
app-keyboard-shortcuts = Scorciatoie da tastiera
app-report-problem = Segnala un problema
about-version = Versione { $version }
about-license = Libero e open source con licenza Mozilla Public License 2.0.
about-ai = Sviluppato con l’assistenza dell’IA (Claude di Anthropic) sotto la direzione del suo manutentore.
about-notices = I componenti di terze parti e le relative licenze sono elencati in THIRD_PARTY_NOTICES, incluso in ogni versione.
about-source = Codice sorgente e segnalazioni su GitHub
about-privacy = Informativa sulla privacy
about-sponsor = Sostieni Text³ su GitHub
about-support = Text³ è gratuito, funziona offline e non ha pubblicità né tracciamento. Lo sviluppo è finanziato dagli sponsor.
about-support-store = Text³ è gratuito e funziona offline, senza pubblicità né tracciamento.
about-star = Metti una stella a Text³ su GitHub
support-title = Sostieni Text³
support-sponsor = Sponsorizza su GitHub
support-star = Metti una stella su GitHub
support-thanks = Grazie per usare Text³.
support-done = Fine
support-dont-show = Non mostrare più
settings-support-note = Mostra la nota di supporto dopo gli aggiornamenti
support-link-hint = Apre github.com nel browser
# The optional support purchase of the store builds. "Support" means backing
# the project, not technical help; do not write "donate". $price is the
# store's own price text, such as "4.99 €".
app-support = Sostieni Text³…
support-once = Un acquisto di sostegno è un pagamento una tantum. È facoltativo e non sblocca nulla.
support-buy = Sostieni con { $price }
support-loading = Recupero dei prezzi dallo store.
support-unreachable = Impossibile raggiungere lo store.
support-retry = Riprova
support-disabled = Gli acquisti sono disattivati su questo dispositivo.
support-working = In attesa dello store.
support-pending = In attesa di approvazione.
support-failed = L’acquisto non è andato a buon fine.
support-bought = Grazie per il tuo sostegno.
tools-xml-validate = Convalida XML
tools-yaml-validate = Convalida YAML
tools-markup-valid = Il { $format } è valido
file-open-recent = Apri recenti…
file-save-all = Salva tutto
file-revert = Ripristina versione salvata
recent-hint = Digita per filtrare i file recenti
recent-none = Ancora nessun file recente.
revert-title = Scartare le modifiche a { $name }?
revert-body = Il file viene ricaricato dal disco. Annulla ripristina le tue modifiche.
revert-confirm = Scarta e ricarica
revert-done = { $name } è stato ricaricato dal disco.
status-saved-all = { $count ->
    [0] Niente da salvare.
    [one] 1 file salvato.
   *[other] { $count } file salvati.
    }
edit-toggle-comment = Attiva/disattiva commento riga
edit-complete-word = Completa parola
menu-bookmarks = Segnalibri
edit-toggle-bookmark = Attiva/disattiva segnalibro
edit-next-bookmark = Segnalibro successivo
edit-prev-bookmark = Segnalibro precedente
edit-go-to-bookmark = Vai al segnalibro…
edit-clear-bookmarks = Cancella segnalibri
bookmark-added = Segnalibro aggiunto alla riga { $line }.
bookmark-removed = Segnalibro rimosso dalla riga { $line }.
bookmark-wrapped-first = Ripreso dal primo segnalibro.
bookmark-wrapped-last = Ripreso dall’ultimo segnalibro.
bookmark-none = Questo documento non ha segnalibri.
bookmark-cleared = Segnalibri cancellati.
bookmark-hint = Digita per filtrare i segnalibri
bookmark-line = Riga { $line }
menu-markdown = Markdown
edit-md-bold = Grassetto
edit-md-italic = Corsivo
edit-md-code = Codice in linea
edit-md-link = Collegamento
edit-md-heading = Titolo
edit-md-bullet = Elenco puntato
edit-md-numbered = Elenco numerato
edit-md-task = Elenco di attività
edit-md-quote = Citazione
md-heading-level = Titolo di livello { $level }.
md-heading-removed = Titolo rimosso.
edit-indent = Aumenta rientro righe
edit-outdent = Riduci rientro righe
comment-unsupported = Questo tipo di file non ha commenti di riga.
completion-list = Suggerimenti
completion-count = { $count ->
    [one] Un suggerimento
    [many] { $count } suggerimenti
   *[other] { $count } suggerimenti
    }
completion-none = Nessun suggerimento
tab-close-others = Chiudi le altre schede
tab-close-all = Chiudi tutte le schede
file-copy-path = Copia percorso file
file-reveal-macos = Mostra nel Finder
file-reveal-windows = Mostra in Esplora file
file-reveal-other = Mostra nel file manager
status-path-copied = Percorso del file copiato.
tabs-kept-unsaved = { $count ->
    [one] 1 scheda con modifiche non salvate è stata lasciata aperta.
   *[other] { $count } schede con modifiche non salvate sono state lasciate aperte.
    }
status-indent-tabs = Tabulazioni
status-indent-spaces = Spazi: { $count }
find-searching = Ricerca in corso…
compare-ignore-whitespace = Ignora spazi
tools-compare-file = Confronta con un file…
compare-file-failed = Impossibile confrontare con { $name }: { $reason }
cli-help =
    Uso:
      text3 [FILE…]                    apri file
      text3 FILE:12:5                  apri un file a una riga e colonna
      text3 --wait FILE                attendi la chiusura dei file
      text3 -                          apri ciò che scrive un altro programma
      text3 --diff SINISTRA DESTRA     confronta due file affiancati
      text3 --version                  mostra la versione
      text3 --help                     mostra questa guida
    Usa -- prima dei nomi di file che iniziano con un trattino.
input-too-large = L’input supera { $size } MB e non è stato aperto.
input-unreadable = Impossibile leggere l’input come testo UTF-8 o UTF-16.
cli-unknown-option = Opzione sconosciuta { $option }.
cli-diff-needs-two = --diff richiede due file: text3 --diff SINISTRA DESTRA
window-move-tab-left = Sposta scheda a sinistra
window-move-tab-right = Sposta scheda a destra
edit-skip-occurrence = Salta all’occorrenza successiva
edit-select-all-occurrences = Seleziona tutte le occorrenze
too-many-cursors = Servirebbero più di 10.000 cursori. Non è stato selezionato nulla.
no-word-at-cursor = Nessuna parola in corrispondenza del cursore.
edit-insert-at-cursors = Inserisci testo o numeri…
insert-at-cursors-hint = Testo, o numeri come 1, 10+5, 001, 0x0A
insert-at-cursors-empty = Digita del testo, o un numero iniziale con un +passo o -passo facoltativo. Inizia con un apostrofo per inserire un numero come testo.
insert-at-cursors-numbers = Inserisce { $values } in { $count ->
        [one] 1 cursore
       *[other] { $count } cursori
    }
insert-at-cursors-text = Inserisce «{ $text }» in { $count ->
        [one] 1 cursore
       *[other] { $count } cursori
    }
insert-at-cursors-below-zero = La sequenza scende sotto 0 al cursore { $n }. Usa un passo più piccolo.
insert-at-cursors-too-large = La sequenza diventa troppo grande al cursore { $n }. Usa un inizio o un passo più piccolo.
insert-at-cursors-nothing = Non è stato inserito nulla.
tools-play-macro-times = Esegui macro più volte…
macro-times-hint = Numero di volte
macro-times-note = Da 1 a { $max }
macro-times-invalid = Inserisci un numero da 1 a { $max }.
view-outline = Struttura
view-distraction-free = Modalità senza distrazioni
focus-mode-on = Modalità senza distrazioni. Premi Esc per uscire.
focus-mode-off = Modalità senza distrazioni disattivata
view-log-follow = Segui log
view-compare-ignore-whitespace = Ignora spazi nel confronto
outline-empty = Nessuna intestazione in questo documento.
outline-close = Chiudi struttura
folder-replace-placeholder = Sostituisci con
folder-replace-name = Sostituisci nella cartella con
folder-replace-run = Sostituisci nei file…
replace-files-title = Sostituire { $count ->
    [one] 1 corrispondenza
   *[other] { $count } corrispondenze
    } in { $files ->
    [one] 1 file
   *[other] { $files } file
    }?
replace-files-body = I file aperti in una scheda vengono modificati lì e la modifica può essere annullata; salvali tu. Gli altri file vengono salvati subito e il loro contenuto precedente viene conservato nella cronologia locale, se è attiva. Un file modificato sul disco nel frattempo viene saltato.
replace-files-confirm = { $files ->
    [one] Sostituisci in { $files } file
   *[other] Sostituisci in { $files } file
}
replace-files-no-history = La cronologia locale è disattivata: i file salvati ora non potranno essere ripristinati.
replace-files-done = { $count ->
    [one] Sostituita 1 corrispondenza
   *[other] Sostituite { $count } corrispondenze
    } in { $files ->
    [one] 1 file
   *[other] { $files } file
    } (aperti in schede: { $open }, non salvati).
replace-files-failed = { $failed ->
    [one] 1 file non è stato modificato:
   *[other] { $failed } file non sono stati modificati; il primo:
    } { $first }
image-outside = Questa immagine si trova fuori dalla cartella del documento.
image-allow = Mostra le immagini di questa cartella
cli-help-integration =
    Integrazione con il file manager (solo per l’utente corrente):
      text3 --register            aggiunge Text³ ad «Apri con» (Linux, Windows)
      text3 --unregister          lo rimuove di nuovo
      text3 --default-apps[=plain,markdown,code,data,web]
                                  rendi Text³ l’app predefinita per questi file
cli-registered = Text³ è stato aggiunto ad «Apri con». { $place }
cli-unregistered = Text³ è stato rimosso da «Apri con».
cli-register-failed = Impossibile modificare l’integrazione con il file manager: { $reason }
cli-register-macos = Su macOS non serve registrare nulla: quando Text³.app si trova nella cartella Applicazioni, il Finder lo propone in «Apri con».
cli-register-store-windows = La versione Microsoft Store non richiede registrazione: Windows propone Text³ in "Apri con" e le app predefinite si scelgono in Impostazioni › App › App predefinite.
cli-default-apps-set = Text³ ora apre questi tipi di file: { $types }
cli-default-apps-unknown = Gruppo di tipi di file sconosciuto: { $group }. Gruppi noti: plain, markdown, code, data, web.
setup-title = Configura Text³
default-apps-title = Apri i file con Text³
default-apps-body = Text³ può essere l’app che apre questi file quando fai doppio clic. Puoi cambiarlo in seguito in Impostazioni › Generali.
default-apps-body-windows = In Windows scegli tu le app predefinite: Text³ apre Impostazioni › App predefinite, dove scegli Text³ per ogni tipo di file.
default-apps-unavailable = Questa copia di Text³ non può cambiare le app predefinite: è una copia portatile oppure, su macOS, non è stata avviata da Text³.app.
# Do not translate xdg-mime and xdg-utils (program and package names).
default-apps-unavailable-xdg = Text³ non può modificare le app predefinite: manca il programma xdg-mime. Installa il pacchetto xdg-utils, poi riapri questa finestra.
default-apps-stopped = L’attività in background si è interrotta.
default-apps-plain = Testo e log
default-apps-markdown = Markdown
default-apps-code = Codice sorgente e script
default-apps-data = Dati e configurazione
default-apps-web = Pagine web e stili
default-apps-is-default = già Text³
default-apps-apply = Rendi Text³ predefinita
default-apps-open-settings = Apri Impostazioni di Windows
default-apps-not-now = Non ora
default-apps-close = Chiudi
window-close = Chiudi
default-apps-done = Text³ ora apre i tipi di file scelti.
default-apps-settings-opened = Le Impostazioni di Windows sono aperte: scegli Text³ per i tipi di file che deve aprire.
default-apps-failed = Impossibile cambiare le app predefinite: { $reason }
settings-default-apps = App predefinite
settings-default-apps-button = Scegli i tipi di file…
settings-tab-general = Generale
settings-tab-editor = Editor
settings-tab-appearance = Aspetto
settings-shortcut-search = Cerca comandi o tasti
settings-font = Carattere
settings-font-default = Monospaziato integrato
settings-font-filter = Filtra i font
settings-font-none = Nessun font corrispondente
settings-font-count = { $count ->
    [one] 1 font
   *[other] { $count } font
    }
settings-font-loading = Ricerca dei caratteri installati…
settings-font-missing = Il carattere { $font } non è stato trovato; viene usato il carattere integrato.
language-auto = Rileva automaticamente
language-choose = Scegli il linguaggio di sintassi di questa scheda
tools-xml-format = Formatta XML
tools-save-macro = Salva macro…
tools-play-saved-macro = Esegui macro salvata…
tools-delete-saved-macro = Elimina macro salvata…
macro-save-hint = Nome della macro
macro-save-note = Una macro salvata con lo stesso nome viene sostituita.
macro-save-empty = Niente da salvare: registra prima una macro.
macro-saved = Macro salvata: { $name }
macro-deleted = Macro eliminata: { $name }
macro-name-invalid = Inserisci un nome da 1 a { $max } caratteri su una sola riga.
macro-save-too-large = Questa macro è troppo lunga per essere salvata.
macro-save-full = Si possono salvare al massimo { $max } macro. Eliminane prima una.
macro-save-failed = Impossibile salvare le macro: { $error }
macro-saved-hint = Digita per filtrare le macro salvate
macro-saved-none = Ancora nessuna macro salvata.
settings-shortcut-import-npp = Importa da Notepad++…
settings-shortcut-import-npp-hint = Scegli un file shortcuts.xml di Notepad++. Su Windows si trova in %AppData%\Notepad++\shortcuts.xml.
settings-shortcut-import-npp-done = Importate da Notepad++: { $imported }. Saltate: { $skipped }. Conflitti rimasti: { $conflicts }.
settings-shortcut-import-npp-failed = Impossibile importare { $name }: { $reason }
settings-shortcut-import-npp-too-large = Il file supera 1 MiB.
settings-shortcut-import-npp-invalid = Il file non è uno shortcuts.xml valido di Notepad++.
view-split-right = Dividi a destra
view-split-down = Dividi in basso
view-close-pane = Chiudi riquadro
view-focus-next-pane = Riquadro successivo
view-focus-prev-pane = Riquadro precedente
view-focus-next-region = Area successiva
view-focus-prev-region = Area precedente
status-pane-limit = Limite di riquadri raggiunto (al massimo { $max }).
a11y-csv-grid = Tabella CSV
a11y-log-lines = Righe del log
a11y-grid-cell = Riga { $row }, colonna { $column }: { $name }
a11y-grid-cell-plain = Riga { $row }, colonna { $column }
a11y-grid-column-header = Intestazione della colonna { $column }
a11y-grid-row-header = Riga { $row }
a11y-edit-field = Modifica: { $item }
a11y-json-tree = Albero JSON
a11y-xml-tree = Albero XML
a11y-yaml-tree = Albero YAML
a11y-tree-item = Livello { $level }
a11y-tree-item-expanded = Livello { $level }, espanso
a11y-tree-item-collapsed = Livello { $level }, compresso
a11y-tree-object = Oggetto, voci: { $count }
a11y-tree-list = Elenco, elementi: { $count }
a11y-tree-element = Elemento { $name }
a11y-tree-attribute = Attributo { $name }
a11y-tree-text = Testo
a11y-pane = Riquadro { $pane } di { $count }: { $name }
a11y-pane-active = Riquadro { $pane } di { $count }: { $name }, attivo
a11y-pane-editor = Editor di testo, riquadro { $pane } di { $count }: { $name }
a11y-mermaid-flowchart = Diagramma di flusso. Nodi: { $nodes }, collegamenti: { $links }.
a11y-mermaid-sequence = Diagramma di sequenza. Partecipanti: { $participants }, messaggi: { $messages }.
a11y-mermaid-state = Diagramma degli stati. Stati: { $states }, transizioni: { $transitions }.
a11y-mermaid-class = Diagramma delle classi. Classi: { $classes }, relazioni: { $relations }.
a11y-mermaid-er = Diagramma entità-relazione. Entità: { $entities }, relazioni: { $relations }.
a11y-mermaid-gantt = Diagramma di Gantt, { $title }. Sezioni: { $sections }, attività: { $tasks }, dal { $start } al { $end }.
a11y-mermaid-gantt-untitled = Diagramma di Gantt. Sezioni: { $sections }, attività: { $tasks }, dal { $start } al { $end }.
preview-mermaid-gantt-excludes = I giorni esclusi sono ignorati; le durate contano i giorni di calendario.
a11y-mermaid-pie = Grafico a torta, { $title }. { $list }.
a11y-mermaid-pie-untitled = Grafico a torta. { $list }.
a11y-mermaid-journey = Percorso utente, { $title }. Sezioni: { $sections }, attività: { $tasks }.
a11y-mermaid-journey-untitled = Percorso utente. Sezioni: { $sections }, attività: { $tasks }.
preview-mermaid-journey-score = { $score }/5
a11y-mermaid-timeline = Sequenza temporale, { $title }. Periodi: { $periods }, eventi: { $events }.
a11y-mermaid-timeline-untitled = Sequenza temporale. Periodi: { $periods }, eventi: { $events }.
a11y-mermaid-mindmap = Mappa mentale, { $root }. Idee: { $ideas }.
a11y-mermaid-quadrant = Grafico a quadranti, { $title }. Punti: { $list }.
a11y-mermaid-quadrant-untitled = Grafico a quadranti. Punti: { $list }.
preview-mermaid-pie-ignored = Le fette con valori zero o negativi non sono mostrate.
a11y-task-empty = Attività vuota
a11y-shortcut-change = Cambia la scorciatoia di { $command }
a11y-shortcut-change-current = Cambia la scorciatoia di { $command }, ora { $keys }
a11y-shortcut-reset = Ripristina la scorciatoia di { $command }
status-line-ending-choose = Cambia i fine riga di questo file
status-encoding-choose = Riapri o salva con una codifica diversa
status-indent-choose = Cambia il rientro di questo file
status-position-choose = Vai alla riga
a11y-settings-sections = Sezioni delle impostazioni
a11y-tab-strip = File aperti
a11y-tab-unsaved = { $name }, modifiche non salvate
a11y-tab-log = { $name }, visualizzatore log, sola lettura
a11y-tab-compare = { $left } confrontato con { $right }
migration-copied = Impostazioni e dati di una versione precedente sono stati copiati in Text³. Le vecchie cartelle non sono state modificate.

# Character and word count (status bar)
# How one thousand is written with digit grouping: the characters between
# 1 and 000 separate groups of three digits.
number-thousand = 1{ "." }000
count-status = Caratteri: { $chars } · Parole: { $words }
count-status-selection = Caratteri: { $chars } di { $total-chars } · Parole: { $words } di { $total-words }
count-choose = Conteggio di caratteri, parole, righe e byte
count-a11y-pending = Caratteri e parole: non ancora contati. Apri per contarli.
count-heading-selection = Selezione
count-heading-document = Documento
count-characters = Caratteri
count-characters-no-spaces = Caratteri (senza spazi)
count-words = Parole
count-lines = Righe
count-bytes = Byte ({ $encoding })
count-unencodable = Alcuni caratteri non possono essere salvati come { $encoding }.
count-counting = Conteggio in corso…
settings-show-counts = Mostra il conteggio di caratteri e parole nella barra di stato
view-folder-sidebar = Barra laterale della cartella
file-open-folder = Apri cartella…
view-reveal-in-sidebar = Mostra il file attivo nella barra laterale
sidebar-refresh = Aggiorna
sidebar-close = Chiudi la barra laterale della cartella
sidebar-name = Barra laterale della cartella: { $folder }
sidebar-name-empty = Barra laterale della cartella
sidebar-empty-title = Nessuna cartella aperta
sidebar-empty-body = Apri una cartella per vederne i file qui.
sidebar-loading = Caricamento…
sidebar-more = { $count ->
    [one] … e 1 altro
   *[other] … e altri { $count }
    }
sidebar-failed = Impossibile leggere questa cartella: { $reason }
sidebar-open = Apri
sidebar-open-other-pane = Apri nell’altro riquadro
sidebar-new-file = Nuovo file
sidebar-new-folder = Nuova cartella
sidebar-rename = Rinomina
sidebar-trash = Sposta nel Cestino
sidebar-name-field = Nome
sidebar-trashed = { $name } spostato nel { $bin }
sidebar-bin-macos = Cestino
sidebar-bin-windows = Cestino
sidebar-bin-other = Cestino
sidebar-trash-title = Spostare { $name } nel { $bin }?
sidebar-trash-body = Elementi all’interno: { $count }. Puoi ripristinarla dal { $bin }.
sidebar-err-exists = { $name } esiste già qui.
sidebar-err-invalid = Un nome non può essere vuoto né contenere \ : * ? { "\"" } < > |.
sidebar-err-outside = Si trova fuori dalla cartella aperta.
sidebar-err-rename = Impossibile rinominare { $name }: { $reason }. Non è stato modificato nulla.
sidebar-err-create = Impossibile creare { $name }: { $reason }. Non è stato modificato nulla.
sidebar-err-trash = Impossibile spostare { $name } nel { $bin }: { $reason }. Non è stato eliminato.
sidebar-renamed = Rinominato: { $name }
sidebar-created = Creato: { $name }
file-rename = Rinomina file
goto-anything-no-folder = Salva il file o apri una cartella per elencarne i file.

language-open-folder = Apri cartella definizioni dei linguaggi
language-folder-failed = Impossibile aprire la cartella delle definizioni dei linguaggi: { $reason }
language-loaded = Linguaggio «{ $name }» caricato.
language-error-line = { $file }, riga { $line }: { $reason }
language-error-format = previsto chiave = valore
language-error-key = chiave sconosciuta «{ $key }»
language-error-value = «{ $key }» ha un valore non consentito
language-error-limit = «{ $key }» ha più di { $max } voci
language-error-name = { $file }: il nome manca o è già usato da un altro linguaggio
language-error-size = { $file } supera { $max } KB
language-error-read = Impossibile leggere { $file }: { $reason }
language-error-encoding = { $file } non è testo UTF-8
language-error-too-many = { $file } non è stato letto: vengono letti solo i primi { $max } file di linguaggio
language-error-skipped = { $error }. Questo file non è stato caricato; gli altri linguaggi funzionano ancora. Correggilo e salva di nuovo.

language-pick-hint = Digita per filtrare i linguaggi di sintassi
theme-error-line = { $file }, riga { $line }: { $reason }
theme-error-format = previsto chiave = valore
theme-error-key = chiave sconosciuta «{ $key }»
theme-error-color = «{ $key }» non è un colore #RRGGBB
theme-error-style = «{ $key }» ammette solo bold, italic o underline dopo il colore
theme-error-name = { $file }: il nome manca
theme-error-size = { $file } supera { $max } KB
theme-error-encoding = { $file } non è testo UTF-8
theme-error-read = Impossibile leggere { $file }: { $reason }
theme-error-too-many = { $file } non è stato letto: vengono letti solo i primi { $max } file di tema
theme-error-kept = { $error }. Il tema mantiene l’aspetto attuale; correggi il file e salva di nuovo.
theme-file-missing = Il file del tema manca o è vuoto. Il tema mantiene l’aspetto attuale; ripristina il file e salvalo.
theme-contrast-low = Contrasto basso: «{ $key }» su «{ $background }» è { $ratio }:1. Si consiglia almeno { $needed }:1.

file-print = Stampa…
file-export-pdf = Esporta come PDF…
print-line-numbers = Numeri di riga
print-syntax-colors = Colori della sintassi
print-header-footer = Intestazione e piè di pagina
print-range = Testo da stampare
print-range-all = Tutto il testo
print-range-selection = Selezione
print-markdown-label = Markdown:
print-markdown = Markdown
print-markdown-source = Sorgente
print-markdown-preview = Anteprima
print-page-of = Pagina { $page } di { $pages }
print-preparing = Preparazione di { $name } per la stampa
print-failed = { $name } non è stato stampato. Il testo non è cambiato.
print-quit-waiting = Text³ si chiuderà quando { $name } sarà stato inviato alla stampante. Esci di nuovo per chiudere subito.
print-quit-waiting-export = Text³ si chiuderà quando { $pdf } sarà stato salvato. Esci di nuovo per chiudere subito senza.
pdf-export-title = Esporta come PDF
pdf-export-button = Esporta
pdf-export-selection = Solo selezione
pdf-exporting = Esportazione di { $pdf }. Premi Esc per interrompere.
pdf-exported = { $pdf } esportato
pdf-export-failed = { $pdf } non è stato salvato: { $reason }. Il testo non è cambiato. Scegli un altro percorso e riprova.
pdf-export-tab-closed = { $pdf } non è stato esportato: la sua scheda è stata chiusa.
pdf-reason-denied = non puoi salvare in quella cartella
pdf-reason-full = il disco è pieno
pdf-reason-no-printer = la stampante «Microsoft Print to PDF» è disattivata nelle Funzionalità di Windows o non è installata
pdf-reason-printer = la stampante «Microsoft Print to PDF» ha segnalato un problema con il processo
pdf-reason-other = il sistema non è riuscito a scrivere il PDF
pdf-reason-open = quel file è aperto in Text³
pdf-export-in-use = { $pdf } è in uso da un’altra app, quindi non è stato sostituito. Il nuovo PDF è { $kept }.
pdf-export-appeared = Durante l’esportazione è comparso un file chiamato { $pdf }, quindi non è stato sostituito. Il nuovo PDF è { $kept }.
goto-anything-moved = Questa scorciatoia ora stampa. Vai a qualsiasi cosa è { $shortcut }.
macos-local-network-usage = Consente alla finestra di stampa di trovare le stampanti nella rete locale. Text³ non lo usa per nient’altro.

# Toolbar (#548)
view-toolbar = Barra degli strumenti
menu-show = Mostra
settings-tab-toolbar = Barra degli strumenti
settings-toolbar-show = Mostra la barra degli strumenti
settings-toolbar-items = Elementi della barra degli strumenti
settings-toolbar-move-up = Sposta su
settings-toolbar-move-down = Sposta giù
settings-toolbar-remove = Rimuovi
settings-toolbar-add-command = Aggiungi comando…
settings-toolbar-add-separator = Aggiungi separatore
settings-toolbar-reset = Ripristina predefiniti
settings-toolbar-hint = I comandi vengono aggiunti dopo l’elemento selezionato. Trascina gli elementi per riordinarli.
settings-toolbar-separator = Separatore
settings-toolbar-empty = La barra degli strumenti non ha elementi. Aggiungi un comando o ripristina i predefiniti.
settings-toolbar-moved = { $command }, posizione { $position } di { $count }
toolbar-customize = Personalizza barra degli strumenti…
toolbar-hide = Nascondi barra degli strumenti
toolbar-remove-item = Rimuovi dalla barra degli strumenti
toolbar-more = Altri comandi della barra degli strumenti
a11y-toolbar = Barra degli strumenti
palette-add-to-toolbar = Scegli un comando da aggiungere alla barra degli strumenti
palette-on-toolbar = Nella barra degli strumenti

# Toolbar appearance (#780)
toolbar-display = Mostra
toolbar-icons-only = Solo icone
toolbar-icons-text = Icone e testo
toolbar-text-only = Solo testo
toolbar-icon-size = Dimensione icone
toolbar-icon-small = Piccole
toolbar-icon-large = Grandi
toolbar-change-icon = Cambia icona…
toolbar-reset-icon = Ripristina icona

# Change marks against the committed version (#466)
tools-compare-committed = Confronta con la versione salvata nel commit
compare-committed-label = Versione del commit
edit-next-change = Modifica successiva
edit-prev-change = Modifica precedente
edit-stage-change = Aggiungi modifica all’area di staging
edit-discard-change = Scarta modifica
change-staged = Modifica { $index } di { $total } aggiunta all’area di staging.
change-staged-unsaved = Modifica { $index } di { $total } aggiunta all’area di staging dal testo nell’editor (non ancora salvato).
change-discarded = Modifica { $index } di { $total } scartata.
change-already-staged = La modifica { $index } è già nell’area di staging.
change-none-here = Nessuna modifica in corrispondenza del cursore.
change-err-no-git = Git non è stato trovato. Non è stato modificato nulla.
change-err-locked = Git è occupato con un’altra operazione (index.lock). Riprova tra un attimo.
change-err-conflict = Questo file ha conflitti di merge. Risolvili prima.
change-err-failed = Impossibile aggiungere la modifica all’area di staging: { $reason }. Il testo è invariato.
change-err-encoding = Solo i file UTF-8 possono essere aggiunti all’area di staging. Non è stato modificato nulla.
settings-change-marks = Segna le righe modificate nel margine
change-added = Modifica { $index } di { $total }, { $count ->
    [1] riga { $first }
   *[other] righe da { $first } a { $last }
    }, aggiunta
change-changed = Modifica { $index } di { $total }, { $count ->
    [1] riga { $first }
   *[other] righe da { $first } a { $last }
    }, modificata
change-deleted = Modifica { $index } di { $total }, eliminazione prima della riga { $line }
change-deleted-end = Modifica { $index } di { $total }, eliminazione alla fine
change-none = Nessuna modifica dall’ultimo commit.
change-not-committed = Questo file non ha una versione nel commit.
change-too-large = File troppo grande per i segni di modifica.
compare-committed-unavailable = Impossibile avviare la lettura della versione di cui è stato fatto il commit.
change-tip-added = Riga aggiunta
change-tip-changed = Riga modificata
change-tip-deleted = Righe eliminate sopra
settings-keymode = Modalità tasti
settings-keymode-standard = Standard
settings-keymode-vim = Vim
view-vim-mode = Tasti Vim
vim-mode-normal = NORMALE
vim-mode-insert = INSERIMENTO
vim-mode-visual = VISUALE
vim-mode-visual-line = VISUALE RIGA
vim-announce-normal = Modalità normale
vim-announce-insert = Modalità inserimento
vim-announce-visual = Modalità visuale
vim-announce-visual-line = Modalità visuale riga
vim-too-large = Quel numero produrrebbe troppo testo. Non è stato modificato nulla.
vim-label-search = Cerca
vim-label-search-back = Cerca all'indietro
vim-label-command = Riga di comando
vim-not-found = Schema non trovato: { $pattern }
vim-no-search = Nessuna ricerca precedente
vim-not-a-command = Non è un comando di Text³: { $text }
vim-press-esc = Non è stato modificato nulla. Premere Esc per continuare.
vim-macro-not-kept = La macro { $name } non è stata registrata: mouse, menu e ricerche non si possono riprodurre.
vim-macro-none-yet = Non c’è nessuna macro da ripetere.
vim-macro-missing = Non esiste la macro { $name }.
vim-macro-ended = La macro è stata fermata: durava troppo o produceva troppo testo. Annulla la ripristina per intero.

# Extension packages, data only (#942). A package is a folder in the
# extensions folder; “package” and “extension” mean that, not a software
# update or a spelling dictionary.
extensions-open-folder = Apri cartella delle estensioni
extensions-folder-failed = Impossibile aprire la cartella delle estensioni: { $reason }
menu-extensions = Estensioni
extensions-install-folder = Installa estensione da cartella…
extensions-install-file = Installa estensione da file…
extensions-file-filter = Archivio di estensione
extensions-manage = Gestisci estensioni…
extensions-use = Usa le estensioni
extensions-none = Nessuna estensione installata.
extension-not-loaded = Non caricata: { $reason }
extension-remove = Rimuovi…
extension-remove-name = Rimuovi «{ $name }»…
extension-install-title = Installare «{ $name }»?
extension-replace-title = Sostituire «{ $name }»?
extension-install-version = Versione { $version }
extension-install-author = Autore: { $author }
extension-install-description = Descrizione: { $description }
extension-install-contents = Linguaggi: { $languages }, temi: { $themes }, ricette: { $recipes }
extension-install-data-only = Contiene solo dati. Non viene eseguito alcun codice.
extension-install-commands = Comandi: { $names }
extension-command-name = «{ $name }»
extension-code-unavailable = Questa versione di Text³ non esegue il codice delle estensioni, quindi i comandi dell’estensione non sono disponibili.
extension-install-hash = SHA-256
extension-replace-installed = Installata: versione { $version }
extension-replace-new = Nuova: versione { $version }
extension-replace-note = I file installati vengono rimossi.
extension-replace-unreadable = Impossibile leggere la versione installata.
extension-install-confirm = Installa
extension-replace-confirm = Sostituisci
extension-installed = Estensione installata: { $name }
extension-preparing = Controllo dell’estensione…
extension-same = Questa estensione è già installata.
extension-install-failed = Non installata: { $reason }. Non è stato modificato nulla.
extension-error-archive = l’archivio è danneggiato o non può essere letto
extension-error-entry = «{ $file }» ha un percorso non consentito
extension-error-duplicate = «{ $file }» compare due volte
extension-error-archive-size = l’archivio estratto contiene troppi dati
extension-error-write = impossibile scrivere i file
extension-error-changed = l’estensione installata è cambiata dopo la visualizzazione della finestra di dialogo
extension-error-read = impossibile leggere i file
extension-what-mb = MB
extension-error-package = { $package }: { $reason }
extension-error-manifest = package.toml manca o non è valido
extension-error-id = il nome della cartella può usare solo a-z, 0-9 e «-», al massimo 32 caratteri
extension-error-file-id = il nome del file può usare solo a-z, 0-9 e «-», al massimo 32 caratteri
extension-error-limit = più di { $max } { $what }
extension-what-packages = pacchetti
extension-what-files = file
extension-error-link = «{ $file }» è un collegamento; i collegamenti non vengono seguiti
extension-error-recipe = { $file } non è testo UTF-8 di al massimo { $max } KB
extension-error-module = { $file } manca o supera { $max } MB
extension-error-wasm = { $file } non è un modulo WebAssembly
extension-error-api = package.toml richiede una “api” che questa versione di Text³ non ha
extension-error-commands = i comandi richiedono “api = 1”, le chiavi da “command.1” a “command.16”, ciascuna con un nome da 1 a 40 caratteri senza virgolette, e il file { $file }
extension-error-clash = «{ $name }» è già in uso; questo non è stato caricato
extension-error-claimed = «{ $name }» usa tipi di file che un linguaggio integrato gestisce già; questo non è stato caricato
extension-error-more = e altri { $count } problemi
tools-run-extension-command = Esegui comando di estensione…
extension-command-entry = Estensione «{ $package }»: { $command }
extension-command-hint = Scegli un comando di estensione
extension-command-none = Nessun comando di estensione. Installa un’estensione che ne abbia.
extension-command-done = { $name } completato.
extension-command-failed = { $name } non è stato eseguito: { $reason }. Il tuo testo non è stato modificato.
extension-command-message = { $name } non ha modificato nulla. Messaggio dell’estensione: { $message }
extension-command-stale = La scheda o il testo sono cambiati durante l’esecuzione di { $name }. Il tuo testo non è stato modificato.
extension-command-dialog = Era aperta una finestra di dialogo quando { $name } è terminato. Il tuo testo non è stato modificato.
extension-reason-limit = richiede più tempo o memoria di quanto un’estensione possa usare
extension-reason-input = il testo supera { $max } MB
extension-reason-result = il risultato è troppo grande
extension-reason-code = non è stato possibile eseguirne il codice
extension-reason-changed = i suoi file sono cambiati; sceglilo di nuovo
extension-reason-encoding = questo file non è in UTF-8
extension-reason-cancelled = è stato annullato
extension-reason-gone = l’estensione è stata disattivata o rimossa
extension-turned-off = L’estensione «{ $name }» è stata disattivata dopo aver raggiunto tre volte un limite. Puoi riattivarla in Impostazioni › Estensioni.
extension-install-code = Contiene codice: { $count ->
        [one] 1 comando di testo
       *[other] { $count } comandi di testo
    }. Il codice riceve solo il testo su cui lo esegui e alcune informazioni su di esso (linguaggio, fine riga, larghezza delle tabulazioni). Non ha accesso ai tuoi file né alla rete.
extension-what-recipe-mb = MB di file di ricette

settings-icons = Icone
settings-icons-default = Text³ (predefinito)
icon-pack-error-size = Il pacchetto di icone «{ $name }» supera { $max } KB; vengono usate le icone integrate
icon-pack-error-encoding = Il pacchetto di icone «{ $name }» non è testo UTF-8; vengono usate le icone integrate
icon-pack-error-read = Impossibile leggere il pacchetto di icone «{ $name }»: { $reason }
icon-pack-skipped = Pacchetto di icone «{ $name }»: { $count } non usate, al loro posto sono disegnate le icone integrate. Primo problema alla riga { $line }: { $reason }
icon-pack-why-syntax = non compreso
icon-pack-why-range = un numero è fuori da -2 a 18 (raggio del cerchio da 0,1 a 10)
icon-pack-why-size = troppi segmenti o punti
icon-pack-why-duplicate = l’icona è definita due volte
icon-pack-why-many = vengono lette solo le prime 200 icone

# Recipes (#956)
menu-recipes = Ricette
tools-run-recipe = Esegui ricetta…
tools-open-recipes-folder = Apri cartella delle ricette
recipe-palette-entry = Ricetta: { $name }
recipe-pick-hint = Scegli una ricetta da eseguire
recipe-pick-none = Ancora nessuna ricetta. Metti file .t3recipe.json nella cartella delle ricette (Strumenti › Ricette › Apri cartella delle ricette).
recipe-error-step-failed = Il passo { $n } ({ $action }) non è stato eseguito: { $reason }. Il testo non è stato modificato.
recipe-error-unknown-step = Questa ricetta usa un’azione che Text³ non ha ({ $id }). Non è stata eseguita.
recipe-error-invalid = Questo file di ricetta non è valido. Il testo non è stato modificato.
recipe-cancelled = Ricetta annullata. Il testo non è stato modificato.
recipe-done = Ricetta completata. Passi: { $count }. Annulla la ripristina.
recipe-stale = Il testo è cambiato durante l’esecuzione della ricetta. Il testo non è stato modificato.
recipe-reason-too-large = il risultato supera 64 MB
recipe-running = Esecuzione di { $name }…
recipe-preview-title = Anteprima: { $name }
recipe-preview-confirm = Applica ricetta
recipe-folder-failed = Impossibile aprire la cartella delle ricette: { $reason }
recipe-loading = Ricerca delle ricette…
recipe-error-crashed = La ricetta si è interrotta in modo imprevisto. Il testo non è stato modificato.
recipe-example-tidy-lines = Ripulisci righe
recipe-example-unique-sorted = Righe uniche ordinate
recipe-example-base64-json = Decodifica Base64 in JSON leggibile
recipe-example-json-url = Minimizza JSON per un URL
recipe-example-spaces-lf = Spazi e LF
recipe-example-label = { $name } (esempio)
tools-copy-example-recipe = Copia ricetta di esempio…
recipe-copy-hint = Scegli un esempio da copiare
recipe-copied = Copiata nelle tue ricette: { $name }
recipe-copy-failed = Impossibile copiare l’esempio: { $reason }
tools-save-recipe = Salva le ultime azioni come ricetta…
recipe-save-hint = Nome della ricetta
recipe-save-note = Passaggi: { $steps }. Una tua ricetta con lo stesso nome viene sostituita.
recipe-save-empty = Niente da salvare. Usa prima un’azione di Strumenti, per esempio Ordina righe.
recipe-save-too-long = Si possono salvare al massimo { $max } azioni. Non è stato salvato nulla.
recipe-save-full = Si possono salvare al massimo { $max } ricette. Eliminane prima una.
recipe-saved = Ricetta salvata: { $name }
recipe-save-failed = Impossibile salvare la ricetta: { $reason }
tools-new-recipe = Nuova ricetta…
tools-edit-recipe = Modifica ricetta…
recipe-editor-title = Editor di ricette
recipe-edit-hint = Scegli una ricetta da modificare
recipe-steps = Passaggi
recipe-add-step = Aggiungi passaggio…
recipe-no-steps = Ancora nessun passaggio. Aggiungi un passaggio.
recipe-step-remove-empty = Rimuovi righe vuote
recipe-step-reverse = Inverti l’ordine delle righe
recipe-name-taken = Esiste già una ricetta con questo nome.
settings-editor-example-recipes = Mostra le ricette di esempio
save-cut-title = Il salvataggio di { $name } non è stato completato
save-cut-incomplete = Il file potrebbe essere incompleto.
save-cut-missing = Il file non è più sul disco.
save-cut-unchecked = Text³ non può leggere il file ora, quindi potrebbe essere incompleto.
save-cut-kept = Text³ ha conservato una copia del testo che conteneva prima di quel salvataggio, del { $date }.
save-cut-newer = Anche il tuo testo più recente non salvato è stato ripristinato, nella scheda di questo file.
save-cut-stays = La copia resta finché non la elimini.
save-cut-bad-copy = Text³ non può leggere la copia del testo precedente.
save-cut-open = Apri vecchio testo
save-cut-later = Più tardi
save-cut-delete = Elimina vecchio testo
save-cut-tab = { $name } (vecchio testo)
save-cut-conflict-body = L’ultimo salvataggio di questo file non è stato completato. Sovrascrivendolo, il contenuto attuale verrà sostituito.
save-cut-delete-failed = Impossibile eliminare il vecchio testo: { $reason }
error-file-dialog-unavailable = Nessuna finestra di dialogo per i file trovata. Installa xdg-desktop-portal-gtk o zenity; le modifiche restano aperte.
