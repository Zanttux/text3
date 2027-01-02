# Machine translation by Claude (AI); review by a native speaker required before release.
app-name = Text³
menu-file = Αρχείο
file-open = Άνοιγμα…
file-save = Αποθήκευση
status-tabs = { $count ->
    [one] Μία καρτέλα
   *[other] { $count } καρτέλες
    }
error-open = Δεν ήταν δυνατό το άνοιγμα του { $name }.
menu-edit = Επεξεργασία
file-new = Νέα καρτέλα
file-save-as = Αποθήκευση ως…
edit-undo = Αναίρεση
edit-redo = Επανάληψη
edit-select-all = Επιλογή όλων
untitled = Χωρίς τίτλο
window-title = { $dirty ->
    [yes] ● { $name } — Text³
   *[no] { $name } — Text³
    }
status-position = Γρ. { $line }, Στ. { $column }
status-selections = { $count ->
    [one] 1 επιλογή
   *[other] { $count } επιλογές
    }
status-saved = Αποθηκεύτηκε: { $name }
encoding-utf8 = UTF-8
encoding-utf8-bom = UTF-8 με BOM
encoding-utf16le = UTF-16 LE
encoding-utf16be = UTF-16 BE
line-ending-lf = LF
line-ending-crlf = CRLF
line-ending-cr = CR
line-ending-mixed = Μικτές αλλαγές γραμμής
editor-accessible-name = Επεξεργαστής κειμένου
button-save = Αποθήκευση
button-dont-save = Να μην αποθηκευτεί
button-cancel = Ακύρωση
button-apply = Εφαρμογή
button-ok = OK
button-overwrite = Αντικατάσταση
button-save-as = Αποθήκευση ως…
dialog-unsaved-title = Αποθήκευση αλλαγών στο { $name };
dialog-unsaved-body = Οι αλλαγές σας θα χαθούν αν δεν τις αποθηκεύσετε.
dialog-conflict-title = Το { $name } άλλαξε στον δίσκο
dialog-conflict-body = Ένα άλλο πρόγραμμα τροποποίησε αυτό το αρχείο αφού το ανοίξατε. Η αντικατάσταση θα αφαιρέσει αυτές τις αλλαγές.
dialog-readonly-title = Το { $name } είναι μόνο για ανάγνωση
dialog-readonly-body = Αποθηκεύστε ένα αντίγραφο με διαφορετικό όνομα.
error-open-encoding = Το { $name } δεν είναι κείμενο UTF-8 ή UTF-16. Δεν άνοιξε, οπότε το περιεχόμενό του δεν άλλαξε. Χρησιμοποιήστε Αρχείο > Επαναφόρτωση με κωδικοποίηση για να επιλέξετε την κωδικοποίησή του.
error-save = Δεν ήταν δυνατή η αποθήκευση του { $name }: { $reason }
menu-window = Παράθυρο
edit-cut = Αποκοπή
edit-copy = Αντιγραφή
edit-paste = Επικόλληση
app-quit = Έξοδος από το Text³
app-hide = Απόκρυψη του Text³
app-hide-others = Απόκρυψη των υπολοίπων
app-show-all = Εμφάνιση όλων
window-minimize = Ελαχιστοποίηση
window-zoom = Ζουμ
status-recovered = Ανακτήθηκαν μη αποθηκευμένες αλλαγές από την προηγούμενη περίοδο λειτουργίας
status-recovery-failed = Δεν ήταν δυνατή η αποθήκευση αντιγράφου ανάκτησης: { $reason }
status-hot-exit-failed = Δεν ήταν δυνατή η διατήρηση των μη αποθηκευμένων αλλαγών για την επόμενη εκκίνηση ({ $reason })· θα ερωτηθείτε αντί γι’ αυτό.
status-hot-exit-too-large = Το { $name } είναι πολύ μεγάλο για να διατηρηθεί για την επόμενη εκκίνηση· θα ερωτηθείτε αντί γι’ αυτό.
end-session-saving = Διατήρηση των μη αποθηκευμένων αλλαγών για την επόμενη εκκίνηση
quit-waiting-unsaved = Το Text³ θα κλείσει μόλις διατηρηθούν οι μη αποθηκευμένες αλλαγές σας για την επόμενη εκκίνηση.
quit-waiting-history = Το Text³ θα κλείσει μόλις το { $name } μπει στο τοπικό ιστορικό. Επιλέξτε ξανά Έξοδο για άμεσο κλείσιμο.
quit-waiting-history-clear = Το Text³ θα κλείσει μόλις διαγραφεί το τοπικό ιστορικό. Επιλέξτε ξανά Έξοδο για άμεσο κλείσιμο.
status-restored-changed = Το { $name } άλλαξε στον δίσκο αφού διατηρήθηκαν οι μη αποθηκευμένες αλλαγές σας. Το κείμενό σας βρίσκεται στην καρτέλα· το αρχείο δεν άλλαξε.
status-restored-missing = Το { $name } δεν υπάρχει πλέον στον δίσκο. Το μη αποθηκευμένο κείμενο παραμένει στην καρτέλα· η αποθήκευση δημιουργεί ξανά το αρχείο.
edit-duplicate-line = Διπλασιασμός γραμμής
edit-delete-line = Διαγραφή γραμμής
edit-join-lines = Ένωση γραμμών
edit-move-line-up = Μετακίνηση γραμμής πάνω
edit-move-line-down = Μετακίνηση γραμμής κάτω
file-close-tab = Κλείσιμο καρτέλας
file-reopen-tab = Επαναφορά κλειστής καρτέλας
window-next-tab = Επόμενη καρτέλα
window-prev-tab = Προηγούμενη καρτέλα
tab-close = Κλείσιμο καρτέλας
tab-missing-on-disk = Δεν βρέθηκε στον δίσκο
tab-read-only = Μόνο για ανάγνωση
# Tooltip and accessible name of the arrow buttons at the left of the tab row.
# They scroll the row; they do not switch to another tab.
tabs-scroll-left = Κύλιση καρτελών αριστερά
tabs-scroll-right = Κύλιση καρτελών δεξιά
edit-find = Εύρεση…
edit-find-next = Εύρεση επόμενου
edit-find-prev = Εύρεση προηγούμενου
edit-replace = Αντικατάσταση…
find-placeholder = Εύρεση
replace-placeholder = Αντικατάσταση με
find-match-case = Διάκριση πεζών-κεφαλαίων
find-whole-word = Ολόκληρη λέξη
find-regex = Κανονική έκφραση
find-no-results = Κανένα αποτέλεσμα
find-count = { $total ->
    [one] 1 αντιστοιχία
   *[other] { $total } αντιστοιχίες
    }
find-count-current = { $current } από { $total }
find-prev = Προηγούμενη αντιστοιχία
find-next = Επόμενη αντιστοιχία
find-close = Κλείσιμο αναζήτησης
folder-close = Κλείσιμο αναζήτησης φακέλου
replace-one = Αντικατάσταση
replace-all = Αντικατάσταση όλων
status-replaced = { $count ->
    [one] Αντικαταστάθηκε 1 αντιστοιχία
   *[other] Αντικαταστάθηκαν { $count } αντιστοιχίες
    }
language-plain = Απλό κείμενο
menu-view = Προβολή
app-settings = Ρυθμίσεις…
menu-zoom = Ζουμ
view-zoom-in = Μεγέθυνση
view-zoom-out = Σμίκρυνση
view-zoom-reset = Πραγματικό μέγεθος
settings-title = Ρυθμίσεις
settings-font-size = Μέγεθος γραμματοσειράς
settings-font-size-value = { $size } στ.
settings-tab-width = Πλάτος Tab
settings-insert-spaces = Εισαγωγή κενών με το πλήκτρο Tab
settings-theme = Θέμα
settings-theme-system = Όπως το σύστημα
settings-theme-system-detail = Ακολουθεί τις ρυθμίσεις φωτεινού, σκοτεινού και υψηλής αντίθεσης του συστήματος.
settings-theme-open-folder = Άνοιγμα φακέλου θεμάτων
settings-theme-import = Εισαγωγή θέματος…
settings-theme-import-hint = Επιλέξτε ένα TextMate .tmTheme ή ένα θέμα χρωμάτων VS Code (.json). Μετατρέπεται μία φορά σε αρχείο .theme στον φάκελο θεμάτων.
settings-theme-import-done = Εισήχθη ως { $file }. Χρώματα: { $colours }. Ρυθμίσεις που δεν χρησιμοποιήθηκαν: { $dropped }.
settings-theme-import-failed = Δεν ήταν δυνατή η εισαγωγή του { $name }: { $reason }
settings-theme-import-too-large = Το αρχείο είναι μεγαλύτερο από 1 MiB.
settings-theme-import-invalid = Το αρχείο δεν είναι TextMate .tmTheme ούτε θέμα χρωμάτων VS Code.
settings-theme-import-no-colours = Το θέμα δεν έχει χρώματα που μπορεί να χρησιμοποιήσει το Text³.
settings-theme-import-no-folder = Δεν υπάρχει φάκελος ρυθμίσεων.
# Settings › Appearance check box. The arrows scroll the row of open-file tabs sideways.
settings-tab-scroll-arrows = Εμφάνιση βελών για κύλιση των καρτελών
settings-tab-scroll-arrows-detail = Τα βέλη εμφανίζονται αριστερά από τις καρτέλες όταν δεν χωρούν όλες οι καρτέλες.
settings-theme-folder-failed = Δεν ήταν δυνατό το άνοιγμα του φακέλου θεμάτων: { $reason }
settings-theme-light = Φωτεινό
settings-theme-dark = Σκούρο
settings-restore-session = Επανάνοιγμα αρχείων από την προηγούμενη περίοδο λειτουργίας
settings-hot-exit = Διατήρηση μη αποθηκευμένων αλλαγών κατά την έξοδο
settings-hot-exit-detail = Έξοδος χωρίς ερώτηση για κάθε μη αποθηκευμένη καρτέλα. Οι μη αποθηκευμένες καρτέλες και οι καρτέλες χωρίς τίτλο επιστρέφουν με το κείμενό τους στην επόμενη εκκίνηση, ακόμη κι αν το επανάνοιγμα των αρχείων της προηγούμενης περιόδου λειτουργίας είναι απενεργοποιημένο. Το κλείσιμο μίας μόνο καρτέλας εξακολουθεί να ρωτά.
settings-auto-save = Αυτόματη αποθήκευση αρχείων
settings-auto-save-detail = Αποθηκεύει ένα αρχείο που έχει ήδη όνομα όταν φεύγετε από την καρτέλα του ή το παράθυρο και μετά από μια σύντομη παύση στην πληκτρολόγηση. Ένα αρχείο που άλλαξε στον δίσκο δεν αντικαθίσταται ποτέ.
settings-language = Γλώσσα
settings-language-system = Όπως το σύστημα
settings-language-note = Οι αλλαγές γλώσσας εφαρμόζονται μετά την επανεκκίνηση του Text³.
settings-save-failed = Δεν ήταν δυνατή η αποθήκευση των ρυθμίσεων: { $reason }
tools-export-settings = Εξαγωγή ρυθμίσεων…
tools-import-settings = Εισαγωγή ρυθμίσεων…
settings-file-filter = Ρυθμίσεις Text³
settings-exported = Οι ρυθμίσεις εξήχθησαν.
settings-exported-macros = Οι ρυθμίσεις εξήχθησαν. Οι μακροεντολές περιέχουν το κείμενο που πληκτρολογήθηκε κατά την εγγραφή τους.
settings-export-failed = Οι ρυθμίσεις δεν εξήχθησαν: { $reason }
settings-import-failed = Οι ρυθμίσεις δεν εισήχθησαν: { $reason }
settings-import-other = το αρχείο είναι κατεστραμμένο ή δεν είναι αρχείο εξαγωγής ρυθμίσεων
settings-import-newer = το αρχείο εξήχθη από νεότερη έκδοση του Text³
settings-import-macros-full = οι μακροεντολές θα ήταν πάρα πολλές
settings-import-same = Αυτές οι ρυθμίσεις χρησιμοποιούνται ήδη.
settings-import-title = Εισαγωγή ρυθμίσεων;
settings-import-button = Εισαγωγή
settings-import-changes = Ρυθμίσεις που αλλάζουν: { $count }
settings-import-change = { $name }: { $old } → { $new }
settings-import-more = και { $count } ακόμη
settings-import-shortcuts = Συντομεύσεις που αλλάζουν: { $count }
settings-import-themes = Θέματα: { $added } προστίθενται, { $replaced } αντικαθίστανται
settings-import-languages = Γλώσσες: { $added } προστίθενται, { $replaced } αντικαθίστανται
settings-import-recipes = Συνταγές: { $added } προστίθενται, { $replaced } αντικαθίστανται
settings-import-macros = Μακροεντολές: { $added } προστίθενται, { $replaced } αντικαθίστανται
settings-import-note = Τίποτα δεν διαγράφεται. Περιέχει μόνο δεδομένα. Δεν εκτελείται κώδικας.
settings-import-backup = Οι τωρινές ρυθμίσεις αποθηκεύονται πρώτα ως { $file }. Για επιστροφή, εισαγάγετε αυτό το αρχείο. Όσα προστέθηκαν παραμένουν.
settings-import-no-backup = οι τωρινές ρυθμίσεις δεν ήταν δυνατό να αποθηκευτούν πρώτα: { $reason }
settings-import-left = { $reason }. Έχουν ήδη αλλάξει: { $items }
settings-imported = Οι ρυθμίσεις εισήχθησαν.
settings-value-on = Ναι
settings-value-off = Όχι
view-command-palette = Παλέτα εντολών…
palette-placeholder = Πληκτρολογήστε μια εντολή
view-markdown-source = Πηγαίος κώδικας Markdown
view-markdown-split = Πηγαίος κώδικας και προεπισκόπηση Markdown
view-markdown-preview = Προεπισκόπηση Markdown
preview-too-large = Το έγγραφο είναι πολύ μεγάλο για προεπισκόπηση.
preview-mermaid-unsupported-type = Ο τύπος διαγράμματος δεν υποστηρίζεται· εμφανίζεται ο πηγαίος κώδικας.
preview-mermaid-unsupported-syntax = Το διάγραμμα χρησιμοποιεί σύνταξη που δεν μπορεί να σχεδιαστεί· εμφανίζεται ο πηγαίος κώδικας.
preview-mermaid-too-large = Το διάγραμμα είναι πολύ μεγάλο για σχεδίαση· εμφανίζεται ο πηγαίος κώδικας.
menu-tools = Εργαλεία
menu-encoding = Κωδικοποίηση
menu-format = Μορφοποίηση και επικύρωση
menu-clean-lines = Ταξινόμηση και καθαρισμός γραμμών
menu-case = Αλλαγή πεζών/κεφαλαίων
menu-convert = Μετατροπή
menu-line-endings = Αλλαγές γραμμής
menu-indentation = Εσοχή
menu-compare = Σύγκριση
menu-macros = Μακροεντολές
menu-folding = Σύμπτυξη
menu-panes = Τμήματα
menu-lines = Γραμμές
menu-cursors = Πολλαπλοί δρομείς
menu-record-macro = Εγγραφή μακροεντολής
menu-stop-macro = Διακοπή εγγραφής μακροεντολής
menu-line-ending-lf = LF (Unix/macOS)
menu-line-ending-crlf = CRLF (Windows)
tools-json-validate = Επικύρωση JSON
tools-json-format = Μορφοποίηση JSON
tools-json-minify = Ελαχιστοποίηση JSON
tools-sort-lines = Ταξινόμηση γραμμών
tools-sort-lines-desc = Φθίνουσα ταξινόμηση γραμμών
tools-sort-lines-natural = Ταξινόμηση γραμμών με φυσική σειρά
tools-sort-lines-ignoring-case = Ταξινόμηση γραμμών χωρίς διάκριση πεζών-κεφαλαίων
tools-unique-lines = Κατάργηση διπλότυπων γραμμών
tools-trim-trailing = Περικοπή κενών στο τέλος γραμμής
tools-upper-case = Κεφαλαία
tools-lower-case = Πεζά
tools-title-case = Κεφαλαίο αρχικό γράμμα
# The next five are written in the style they name, in every language.
tools-camel-case = camelCase
tools-pascal-case = PascalCase
tools-snake-case = snake_case
tools-kebab-case = kebab-case
tools-constant-case = CONSTANT_CASE
tools-base64-encode = Κωδικοποίηση Base64
tools-base64-decode = Αποκωδικοποίηση Base64
tools-url-encode = Κωδικοποίηση URL
tools-url-decode = Αποκωδικοποίηση URL
tools-timestamp-utc = Μετατροπή χρονοσήμανσης (UTC)
tools-timestamp-local = Μετατροπή χρονοσήμανσης (τοπική)
tools-uuid-insert = Εισαγωγή UUID
tools-base64-error = Μη έγκυρο Base64: μη αναμενόμενος χαρακτήρας στη θέση { $position }
tools-base64-not-text = Το αποκωδικοποιημένο Base64 δεν είναι έγκυρο κείμενο UTF-8
tools-url-error = Μη έγκυρη κωδικοποίηση ποσοστού στη θέση { $position }
tools-timestamp-error = Δεν είναι χρονοσήμανση Unix ούτε ημερομηνία ISO 8601
tools-convert-partial = { $count ->
    [one] 1 επιλογή δεν μπόρεσε να μετατραπεί· δεν άλλαξε τίποτα
   *[other] { $count } επιλογές δεν μπόρεσαν να μετατραπούν· δεν άλλαξε τίποτα
}
tools-too-large = Η επιλογή είναι πολύ μεγάλη για μετατροπή (όριο 10 MB)
tools-timestamp-done = Μετατράπηκε με { $zone }
tools-zone-local = τοπική ώρα (UTC{ $offset })
tools-to-lf = Μετατροπή αλλαγών γραμμής σε LF
tools-to-crlf = Μετατροπή αλλαγών γραμμής σε CRLF
tools-indent-default = Χρήση προεπιλεγμένης εσοχής
tools-indent-spaces = Εσοχή με κενά
tools-indent-tabs = Εσοχή με στηλοθέτες
tools-indent-width-2 = Πλάτος στηλοθέτη: 2
tools-indent-width-4 = Πλάτος στηλοθέτη: 4
tools-indent-width-8 = Πλάτος στηλοθέτη: 8
tools-indent-to-spaces = Μετατροπή εσοχής σε κενά
tools-indent-to-tabs = Μετατροπή εσοχής σε στηλοθέτες
tools-indent-settings = Ρυθμίσεις εσοχής…
tools-choose-language = Επιλογή γλώσσας σύνταξης…
tools-open-link = Άνοιγμα συνδέσμου…
tools-json-valid = Το JSON είναι έγκυρο
tools-done = Ολοκληρώθηκε. Μπορείτε να το αναιρέσετε με Αναίρεση.
tools-no-change = Δεν υπάρχει κάτι προς αλλαγή
tools-json-error = Μη έγκυρο JSON στη γραμμή { $line }, στήλη { $column }: { $reason }
json-reason-unterminated-string = μη τερματισμένη συμβολοσειρά
json-reason-invalid-u-escape = μη έγκυρη ακολουθία διαφυγής \u
json-reason-invalid-escape = μη έγκυρη ακολουθία διαφυγής
json-reason-control-character-in-string = χαρακτήρας ελέγχου σε συμβολοσειρά
json-reason-invalid-number = μη έγκυρος αριθμός
json-reason-unexpected-character = μη αναμενόμενος χαρακτήρας
json-reason-unexpected-content-after-the-value = μη αναμενόμενο περιεχόμενο μετά την τιμή
json-reason-unexpected-comma = μη αναμενόμενο κόμμα
json-reason-expected-a-string-key = αναμενόταν κλειδί συμβολοσειράς
json-reason-expected = αναμενόταν ':'
json-reason-expected-or-a-closing-bracket = αναμενόταν ',' ή αγκύλη κλεισίματος
json-reason-expected-a-value = αναμενόταν τιμή
json-reason-empty-document = κενό έγγραφο
json-reason-unexpected-end-of-input = μη αναμενόμενο τέλος εισόδου
json-reason-too-deeply-nested-to-format = υπερβολικά βαθιά ένθεση για μορφοποίηση
tools-compare = Σύγκριση με…
compare-need-two = Ανοίξτε άλλη μία καρτέλα για σύγκριση.
compare-pick-placeholder = Σύγκριση του { $name } με
compare-count = { $count ->
    [0] Καμία διαφορά
    [one] 1 αλλαγή
   *[other] { $count } αλλαγές
    }
compare-to-left = Αντιγραφή αυτής της αλλαγής αριστερά
compare-to-right = Αντιγραφή αυτής της αλλαγής δεξιά
compare-stale = Ένα έγγραφο άλλαξε κατά τη σύγκριση. Η σύγκριση ανανεώθηκε· δοκιμάστε ξανά.
view-structured = Δομημένη προβολή (CSV, JSON, XML, YAML)
csv-delimiter = Διαχωριστικό
csv-delimiter-comma = Κόμμα
csv-delimiter-semicolon = Ερωτηματικό
csv-delimiter-tab = Στηλοθέτης
csv-delimiter-pipe = Κάθετη γραμμή
csv-rows = { $count ->
    [one] 1 γραμμή
   *[other] { $count } γραμμές
    }
csv-unterminated = Μη τερματισμένα εισαγωγικά από τη γραμμή { $line }
csv-truncated = Εμφανίζονται οι πρώτες 200.000 γραμμές
csv-edit-cell = Επεξεργασία κελιού
csv-insert-row-below = Εισαγωγή γραμμής από κάτω
csv-delete-row = Διαγραφή γραμμής
csv-read-only = Αρχείο μόνο για ανάγνωση: το πλέγμα δεν μπορεί να επεξεργαστεί
json-more = … { $count } ακόμη
json-edit-value = Επεξεργασία τιμής
json-rename-key = Μετονομασία κλειδιού
json-add-after = Προσθήκη μετά
json-add-inside = Προσθήκη μέσα
json-delete-node = Διαγραφή
json-read-only = Αρχείο μόνο για ανάγνωση: το δέντρο δεν μπορεί να επεξεργαστεί
json-invalid-value = Μη έγκυρη τιμή JSON
json-duplicate-key = Το αντικείμενο έχει ήδη κλειδί με αυτό το όνομα
xml-edit-value = Επεξεργασία τιμής
xml-edit-text = Επεξεργασία κειμένου
xml-rename = Μετονομασία
xml-add-attribute = Προσθήκη χαρακτηριστικού
xml-add-child = Προσθήκη θυγατρικού στοιχείου
xml-add-after = Προσθήκη μετά
xml-delete = Διαγραφή
xml-invalid-name = Μη έγκυρο όνομα XML
xml-duplicate-attribute = Το στοιχείο έχει ήδη χαρακτηριστικό με αυτό το όνομα
xml-not-well-formed = Αυτή η αλλαγή θα έκανε το XML μη έγκυρο
yaml-not-preserved = Αυτή η αλλαγή θα άλλαζε και άλλα μέρη του YAML
yaml-key-too-long = Ένα κλειδί μπορεί να έχει έως 1024 χαρακτήρες
yaml-read-only-flow = Το στυλ flow (γραμμένο μέσα σε αγκύλες) δεν μπορεί ακόμη να επεξεργαστεί στο δέντρο
yaml-read-only-anchor = Οι τιμές με άγκυρα (&) δεν μπορούν να επεξεργαστούν στο δέντρο
yaml-read-only-tag = Οι τιμές με ετικέτα (!) δεν μπορούν να επεξεργαστούν στο δέντρο
yaml-read-only-alias = Τα ψευδώνυμα (*) δεν μπορούν να επεξεργαστούν στο δέντρο
yaml-read-only-block-scalar = Τα μπλοκ κειμένου (| ή >) δεν μπορούν ακόμη να επεξεργαστούν στο δέντρο
yaml-read-only-complex-key = Τα σύνθετα κλειδιά δεν μπορούν να επεξεργαστούν στο δέντρο
yaml-read-only-document = Στο δέντρο μπορεί να επεξεργαστεί μόνο το πρώτο έγγραφο
yaml-read-only-layout = Αυτή η καταχώριση μοιράζεται τις γραμμές της με άλλο περιεχόμενο και δεν μπορεί να αλλάξει εδώ
yaml-read-only-only-child = Η μοναδική καταχώριση δεν μπορεί να αφαιρεθεί
dialog-open-link-title = Άνοιγμα αυτού του συνδέσμου στο πρόγραμμα περιήγησης;
dialog-open-mail-title = Άνοιγμα αυτής της διεύθυνσης στο πρόγραμμα αλληλογραφίας;
dialog-open-link-host = Οδηγεί στο: { $host }
button-open = Άνοιγμα
link-blocked = Αυτό το είδος συνδέσμου δεν ανοίγει, για λόγους ασφαλείας.
open-link-none = Δεν υπάρχει διεύθυνση ιστού ή ταχυδρομείου στον δρομέα.
link-not-found = Το συνδεδεμένο αρχείο δεν βρέθηκε: { $target }
enc-windows-1252 = Δυτικοευρωπαϊκή
enc-iso-8859-15 = Δυτικοευρωπαϊκή
enc-windows-1250 = Κεντροευρωπαϊκή
enc-iso-8859-2 = Κεντροευρωπαϊκή
enc-windows-1251 = Κυριλλική
enc-koi8-r = Κυριλλική
enc-windows-1253 = Ελληνική
enc-windows-1254 = Τουρκική
enc-windows-1255 = Εβραϊκή
enc-windows-1256 = Αραβική
enc-windows-1257 = Βαλτική
enc-windows-874 = Ταϊλανδική
enc-shift_jis = Ιαπωνική
enc-euc-jp = Ιαπωνική
enc-gb18030 = Κινεζική, Απλοποιημένη
enc-big5 = Κινεζική, Παραδοσιακή
enc-euc-kr = Κορεατική
file-reopen-encoding = Επαναφόρτωση με κωδικοποίηση…
file-save-encoding = Αποθήκευση με κωδικοποίηση…
encoding-reopen-title = Επαναφόρτωση με κωδικοποίηση
encoding-save-title = Αποθήκευση με κωδικοποίηση
encoding-not-exact = Αυτή η κωδικοποίηση δεν μπορεί να ανοίξει το αρχείο χωρίς να το αλλάξει: { $reason }
encoding-unencodable = Ο χαρακτήρας «{ $character }» δεν μπορεί να αποθηκευτεί ως { $encoding }. Επιλέξτε άλλη κωδικοποίηση ή αλλάξτε το κείμενο· δεν γράφτηκε τίποτα.
encoding-save-first = Αποθηκεύστε ή αναιρέστε τις αλλαγές σας πριν από την επαναφόρτωση με άλλη κωδικοποίηση.
image-remote = Οι απομακρυσμένες εικόνες δεν φορτώνονται.
image-blocked = Εμφανίζονται μόνο εικόνες από τον φάκελο αυτού του εγγράφου.
image-unsupported = Μη υποστηριζόμενη μορφή εικόνας.
image-too-large = Η εικόνα είναι πολύ μεγάλη για εμφάνιση.
image-unreadable = Δεν ήταν δυνατή η ανάγνωση της εικόνας.
settings-theme-high-contrast = Υψηλή αντίθεση, σκοτεινό
settings-theme-high-contrast-light = Υψηλή αντίθεση, φωτεινό
view-fold = Σύμπτυξη
view-unfold = Ανάπτυξη
view-unfold-all = Ανάπτυξη όλων
settings-shortcuts = Συντομεύσεις πληκτρολογίου
settings-keymap-preset = Προεπιλογή
settings-keymap-default = Text³
settings-keymap-notepadpp = Notepad++
settings-shortcut-change = Αλλαγή
settings-shortcut-reset = Επαναφορά
settings-shortcut-press = Πατήστε μια συντόμευση… (Esc για ακύρωση)
settings-shortcut-moved = Η συντόμευση μετακινήθηκε από:
edit-find-in-folder = Εύρεση σε φάκελο…
folder-search-placeholder = Εύρεση σε φάκελο
folder-search-ignored = Αναζήτηση σε αρχεία που παραβλέπονται
folder-search-ignored-detail = Αναζητά και σε όσα αναφέρει το .gitignore και σε φακέλους δόμησης όπως ο target. Τα κρυφά αρχεία εξακολουθούν να παραλείπονται.
folder-search-ignored-count = Στοιχεία που παραβλέφθηκαν στην αναζήτηση: { $count }
folder-search-run = Αναζήτηση
folder-search-stop = Διακοπή
folder-search-no-folder = Επιλογή φακέλου
folder-search-summary = { $count ->
    [one] 1 αντιστοιχία
   *[other] { $count } αντιστοιχίες
    } σε { $files ->
    [one] 1 αρχείο
   *[other] { $files } αρχεία
    }
app-check-updates = Έλεγχος για ενημερώσεις…
update-checking = Έλεγχος για ενημερώσεις…
update-up-to-date = Το Text³ { $version } είναι η νεότερη έκδοση.
update-no-releases = Δεν έχουν δημοσιευτεί ακόμη εκδόσεις του Text³.
update-failed = Δεν ήταν δυνατός ο έλεγχος για ενημερώσεις: { $reason }
update-invalid = μη αναμενόμενη απόκριση
update-available-title = Το Text³ { $version } είναι διαθέσιμο
update-available-body = Ανοίξτε τη σελίδα λήψης για να το αποκτήσετε. Το Text³ δεν κατεβάζει ούτε εγκαθιστά τίποτα από μόνο του.
update-open-page = Άνοιγμα σελίδας λήψης
update-later = Αργότερα
settings-check-updates = Έλεγχος για ενημερώσεις
settings-check-updates-detail = Ρωτά το github.com μία φορά την ημέρα για την πιο πρόσφατη έκδοση σε αυτό το κανάλι. Δεν αποστέλλεται τίποτε άλλο.
first-run-check-updates = Έλεγχος για ενημερώσεις μία φορά την ημέρα
first-run-check-updates-detail = Ζητά από το github.com την τελευταία έκδοση. Δεν αποστέλλεται τίποτε άλλο. Μπορείτε να το αλλάξετε αργότερα στις Ρυθμίσεις › Γενικά.
first-run-check-updates-nightly-detail = Ελέγχει για νυχτερινές εκδόσεις, που δημιουργούνται από κάθε αλλαγή και δεν δοκιμάζονται όπως οι κανονικές εκδόσεις. Ρωτά το github.com μία φορά την ημέρα. Δεν αποστέλλεται τίποτε άλλο. Μπορείτε να το αλλάξετε αργότερα στις Ρυθμίσεις › Γενικά.
settings-updates-off = Ανενεργό
settings-updates-stable = Σταθερές εκδόσεις
settings-updates-nightly = Νυχτερινές εκδόσεις
settings-updates-nightly-detail = Οι νυχτερινές εκδόσεις δημιουργούνται από κάθε αλλαγή και δεν δοκιμάζονται όπως οι κανονικές εκδόσεις. Ρωτά το github.com μία φορά την ημέρα. Δεν αποστέλλεται τίποτε άλλο.
update-status-available = Το Text³ { $version } είναι διαθέσιμο
update-status-nightly = Υπάρχει νεότερη νυχτερινή έκδοση ({ $date })
update-nightly-title = Υπάρχει νεότερη νυχτερινή έκδοση
update-nightly-body = Δημιουργήθηκε στις { $date }. Ανοίξτε τη σελίδα λήψης για να το αποκτήσετε. Το Text³ δεν κατεβάζει ούτε εγκαθιστά τίποτα από μόνο του.
file-local-history = Τοπικό ιστορικό…
menu-local-history = Τοπικό ιστορικό
file-clear-history = Εκκαθάριση τοπικού ιστορικού…
history-title = Τοπικό ιστορικό του { $name }
history-open = Άνοιγμα
history-restore = Επαναφορά
history-empty = Δεν υπάρχουν ακόμη αποθηκευμένες εκδόσεις. Σε κάθε αποθήκευση διατηρείται ένα αντίγραφο.
history-unreadable = Δεν ήταν δυνατή η ανάγνωση αυτής της έκδοσης.
history-just-now = Μόλις τώρα
history-minutes-ago = { $count ->
    [one] πριν από 1 λεπτό
   *[other] πριν από { $count } λεπτά
    }
history-hours-ago = { $count ->
    [one] πριν από 1 ώρα
   *[other] πριν από { $count } ώρες
    }
history-days-ago = { $count ->
    [one] πριν από 1 ημέρα
   *[other] πριν από { $count } ημέρες
    }
history-purge-title = Διαγραφή όλου του τοπικού ιστορικού;
history-purge-body = Τα αποθηκευμένα αντίγραφα όλων των αρχείων αφαιρούνται από αυτόν τον υπολογιστή. Τα ίδια τα αρχεία σας δεν αλλάζουν.
history-purge-confirm = Διαγραφή ιστορικού
history-purged = Το τοπικό ιστορικό διαγράφηκε.
settings-local-history = Διατήρηση τοπικού ιστορικού αποθηκευμένων αρχείων
settings-local-history-detail = Διατηρεί έως 50 εκδόσεις ανά αρχείο για 30 ημέρες, μόνο σε αυτόν τον υπολογιστή.
file-open-log = Άνοιγμα στην προβολή αρχείων καταγραφής…
log-lines = { $count ->
    [one] 1 γραμμή
   *[other] { $count } γραμμές
    }
log-indexing = Ανάγνωση… { $percent }%
log-matches = { $count ->
    [one] 1 γραμμή που ταιριάζει
   *[other] { $count } γραμμές που ταιριάζουν
    }
log-filter-hint = Φιλτράρισμα γραμμών
log-bad-pattern = Μη έγκυρο μοτίβο
log-follow = Παρακολούθηση
log-opened-large = Το { $name } είναι μεγάλο, οπότε άνοιξε μόνο για ανάγνωση στην προβολή αρχείων καταγραφής.
tab-pin = Καρφίτσωμα καρτέλας
tab-unpin = Ξεκαρφίτσωμα καρτέλας
edit-add-cursor-above = Προσθήκη δρομέα επάνω
edit-add-cursor-below = Προσθήκη δρομέα κάτω
edit-add-cursors-to-line-ends = Προσθήκη δρομέων στα τέλη γραμμών
view-word-wrap = Αναδίπλωση λέξεων
view-check-spelling = Έλεγχος ορθογραφίας
menu-go-to = Μετάβαση
edit-next-spelling-error = Επόμενο ορθογραφικό λάθος
edit-prev-spelling-error = Προηγούμενο ορθογραφικό λάθος
spell-no-suggestions = Καμία πρόταση
spell-add = Προσθήκη στο λεξικό
spell-ignore = Παράβλεψη σε αυτό το έγγραφο
spell-no-errors = Κανένα ορθογραφικό λάθος.
spell-dictionary-add-failed = Δεν ήταν δυνατή η προσθήκη της λέξης: { $error }. Οι αποθηκευμένες λέξεις έμειναν αμετάβλητες. Ελέγξτε το αρχείο του προσωπικού λεξικού και δοκιμάστε ξανά.
spell-search-paused = Η αναζήτηση ορθογραφικών λαθών συνεχίζεται. Πατήστε ξανά { $shortcut } για να συνεχίσετε.
spell-search-paused-no-shortcut = Η αναζήτηση ορθογραφικών λαθών συνεχίζεται. Επιλέξτε ξανά { $command } για να συνεχίσετε.
spell-misspelled = Λάθος: { $word }. Προτάσεις: { $suggestions }.
spell-misspelled-no-suggestions = Λάθος: { $word }. Καμία πρόταση.
spell-needs-dictionary = Ο έλεγχος ορθογραφίας χρειάζεται λεξικό Hunspell. Εγκαταστήστε ένα για τη γλώσσα σας (για παράδειγμα hunspell-el).
spell-needs-windows-language = Ο ορθογραφικός έλεγχος χρειάζεται μια γλώσσα των Windows με ορθογραφία. Προσθέστε μία στις Ρυθμίσεις › Ώρα και γλώσσα › Γλώσσα και περιοχή.
spell-unavailable = Ο έλεγχος ορθογραφίας δεν είναι ακόμη διαθέσιμος σε αυτό το σύστημα.
settings-spelling-language = Γλώσσα ορθογραφίας
settings-spelling-match = Αυτόματα (οι γλώσσες σας)
view-minimap = Μικροχάρτης
view-invisible-characters = Αόρατοι χαρακτήρες
status-invisibles-on = Οι αόρατοι χαρακτήρες εμφανίζονται.
status-invisibles-off = Οι αόρατοι χαρακτήρες είναι κρυφοί.
view-indent-guides = Οδηγοί εσοχής
status-indent-guides-on = Οι οδηγοί εσοχής εμφανίζονται.
status-indent-guides-off = Οι οδηγοί εσοχής είναι κρυφοί.
view-column-guide = Οδηγός στήλης
status-wrap-on = Οι μεγάλες γραμμές αναδιπλώνονται πλέον στο πλάτος του παραθύρου.
status-wrap-off = Οι μεγάλες γραμμές δεν αναδιπλώνονται πλέον.
settings-word-wrap = Αναδίπλωση μεγάλων γραμμών
settings-minimap = Εμφάνιση μικροχάρτη
settings-invisibles = Εμφάνιση αόρατων χαρακτήρων
settings-indent-guides = Εμφάνιση οδηγών εσοχής
settings-indent-guides-detail = Σε αρχεία κώδικα, ρυθμίσεων και δεδομένων.
settings-color-swatches = Εμφάνιση δειγμάτων χρώματος
settings-column-guide = Εμφάνιση οδηγού στήλης
settings-guide-column = Στήλη οδηγού
settings-suggest-words = Πρόταση λέξεων κατά την πληκτρολόγηση κώδικα
settings-suggest-words-detail = Εμφανίζει μετά από τρία γράμματα λέξεις που ταιριάζουν από τις ανοιχτές καρτέλες και τις λέξεις-κλειδιά της γλώσσας. Σε Markdown και απλό κείμενο, χρησιμοποιήστε τη Συμπλήρωση λέξης στο μενού Επεξεργασία.
settings-close-pairs = Αυτόματο κλείσιμο αγκυλών και εισαγωγικών
settings-close-pairs-detail = Σε αρχεία κώδικα, ρυθμίσεων και δεδομένων. Κλείνει επίσης ετικέτες HTML και XML. Με επιλεγμένο κείμενο, η αγκύλη ή τα εισαγωγικά που πληκτρολογείτε μπαίνουν γύρω του.
settings-mark-word = Επισήμανση άλλων εμφανίσεων της επιλεγμένης λέξης
edit-go-to-line = Μετάβαση σε γραμμή…
edit-go-to-heading = Μετάβαση σε επικεφαλίδα…
edit-go-to-matching-bracket = Μετάβαση στην αντίστοιχη αγκύλη
edit-select-inside-brackets = Επιλογή περιεχομένου μέσα στις αγκύλες
bracket-no-match = Δεν βρέθηκε αντίστοιχη αγκύλη.
goto-line-hint = Γραμμή ή γραμμή:στήλη
goto-line-note = { $count ->
    [one] Το έγγραφο έχει 1 γραμμή.
   *[other] Το έγγραφο έχει { $count } γραμμές.
    }
goto-line-invalid = Εισαγάγετε αριθμό γραμμής, προαιρετικά ακολουθούμενο από :στήλη.
goto-heading-hint = Πληκτρολογήστε για φιλτράρισμα επικεφαλίδων
goto-heading-none = Αυτό το έγγραφο δεν έχει επικεφαλίδες.
edit-goto-anything = Μετάβαση οπουδήποτε…
goto-anything-hint = Όνομα αρχείου, ή :γραμμή, @σύμβολο, #κείμενο
goto-anything-line = Μετάβαση στη γραμμή { $line }
goto-anything-open = ανοιχτό
goto-anything-scanning = Καταγραφή αρχείων στο { $folder }…
goto-anything-scanned = Αρχεία στο { $folder }: { $count }
goto-anything-ignored = Στοιχεία που παραβλέφθηκαν στη λίστα: { $count }
goto-anything-limit = Εμφανίζονται μόνο τα πρώτα { $max } αρχεία στο { $folder }.
folder-search-no-access = Δεν υπάρχει πρόσβαση στο { $folder }. Επιλέξτε τον φάκελο για να γίνει αναζήτηση σε αυτόν.
folder-access-message = Επιλέξτε το { $folder } για να δώσετε στο Text³ πρόσβαση στα αρχεία του.
goto-anything-no-access = Δεν υπάρχει πρόσβαση στο { $folder }. Επιλέξτε τον φάκελο για να εμφανιστούν τα αρχεία του.
folder-choose = Επιλογή φακέλου…
goto-anything-symbols-none = Δεν υπάρχουν σύμβολα σε αυτό το έγγραφο.
goto-anything-matches-none = Δεν βρέθηκαν αποτελέσματα σε αυτό το έγγραφο.
format-xml = XML
format-yaml = YAML
tools-tree-error = Μη έγκυρο { $format } στη γραμμή { $line }, στήλη { $column }: { $reason }
edit-select-next-occurrence = Επιλογή επόμενης εμφάνισης
tools-record-macro = Έναρξη ή διακοπή εγγραφής μακροεντολής
tools-play-macro = Αναπαραγωγή μακροεντολής
macro-recording = Εγγραφή μακροεντολής
macro-recorded = { $count ->
    [one] Η μακροεντολή καταγράφηκε: 1 βήμα.
   *[other] Η μακροεντολή καταγράφηκε: { $count } βήματα.
    }
tools-compare-saved = Σύγκριση με την αποθηκευμένη έκδοση
tools-compare-clipboard = Σύγκριση με το πρόχειρο
compare-saved-label = { $name } (στον δίσκο)
compare-clipboard-label = Πρόχειρο
compare-saved-failed = Δεν ήταν δυνατή η ανάγνωση του αποθηκευμένου αρχείου: { $reason }
compare-clipboard-empty = Το πρόχειρο δεν περιέχει κείμενο για σύγκριση.
error-save-disk-full = Το { $name } δεν αποθηκεύτηκε: ο δίσκος είναι πλήρης. Το αρχείο στον δίσκο δεν άλλαξε και το κείμενό σας είναι ακόμη εδώ. Ελευθερώστε χώρο ή χρησιμοποιήστε την εντολή Αποθήκευση ως για να το αποθηκεύσετε αλλού.
error-save-permission = Το { $name } δεν αποθηκεύτηκε: δεν έχετε δικαίωμα εγγραφής σε αυτή τη θέση. Το αρχείο στον δίσκο δεν άλλαξε. Χρησιμοποιήστε την εντολή Αποθήκευση ως για να το αποθηκεύσετε αλλού.
error-save-read-only-volume = Το { $name } δεν αποθηκεύτηκε: ο δίσκος είναι μόνο για ανάγνωση. Το αρχείο στον δίσκο δεν άλλαξε. Χρησιμοποιήστε την εντολή Αποθήκευση ως για να το αποθηκεύσετε αλλού.
auto-save-refused = Δεν αποθηκεύτηκε αυτόματα: { $reason }
auto-save-changed = άλλαξε στον δίσκο
auto-save-read-only = μόνο για ανάγνωση
auto-save-disk-full = ο δίσκος είναι πλήρης
auto-save-permission = δεν υπάρχει δικαίωμα εγγραφής
auto-save-missing = δεν υπάρχει πια στον δίσκο
auto-save-encoding = ένας χαρακτήρας δεν υπάρχει στο { $encoding }
disk-reloaded = Το { $name } άλλαξε στον δίσκο και φορτώθηκε ξανά. Η Αναίρεση το επαναφέρει.
disk-changed = Άλλαξε στον δίσκο
disk-unreadable = Δεν ήταν δυνατή η ανάγνωση από τον δίσκο
disk-gone = Δεν υπάρχει πια στον δίσκο
disk-keep = Διατήρηση της δικής μου έκδοσης
replace-preview-title = { $count ->
    [one] Αντικατάσταση 1 αντιστοιχίας;
   *[other] Αντικατάσταση { $count } αντιστοιχιών;
    }
replace-preview-confirm = { $count ->
    [one] Αντικατάσταση 1
   *[other] Αντικατάσταση { $count }
    }
replace-preview-more = Εμφανίζονται μόνο οι πρώτες 200 γραμμές που αλλάζουν.
replace-preview-stale = Το έγγραφο άλλαξε· δεν αντικαταστάθηκε τίποτα. Εκτελέστε ξανά την Αντικατάσταση όλων.
encoding-detected = Άνοιξε ως { $encoding } (εντοπίστηκε από τα περιεχόμενα του αρχείου).
encoding-suggested = Προτείνεται από τα περιεχόμενα του αρχείου: { $encoding }. Ελέγξτε την προεπισκόπηση πριν από το άνοιγμα.
app-about = Σχετικά με το Text³
menu-help = Βοήθεια
app-help = Βοήθεια Text³
app-keyboard-shortcuts = Συντομεύσεις πληκτρολογίου
app-report-problem = Αναφορά προβλήματος
about-version = Έκδοση { $version }
about-license = Ελεύθερο λογισμικό ανοιχτού κώδικα με την άδεια Mozilla Public License 2.0.
about-ai = Αναπτύσσεται με τη βοήθεια ΤΝ (Claude της Anthropic) υπό την καθοδήγηση του υπεύθυνου του έργου.
about-notices = Τα στοιχεία τρίτων και οι άδειές τους αναφέρονται στο αρχείο THIRD_PARTY_NOTICES, που περιλαμβάνεται σε κάθε έκδοση.
about-source = Πηγαίος κώδικας και αναφορές προβλημάτων στο GitHub
about-privacy = Πολιτική απορρήτου
about-sponsor = Υποστήριξη του Text³ στο GitHub
about-support = Το Text³ είναι δωρεάν, λειτουργεί χωρίς σύνδεση και δεν έχει διαφημίσεις ή παρακολούθηση. Η ανάπτυξή του χρηματοδοτείται από χορηγίες.
about-support-store = Το Text³ είναι δωρεάν και λειτουργεί χωρίς σύνδεση, χωρίς διαφημίσεις ή παρακολούθηση.
about-star = Βάλτε αστέρι στο Text³ στο GitHub
support-title = Υποστηρίξτε το Text³
support-sponsor = Χορηγία στο GitHub
support-star = Αστέρι στο GitHub
support-thanks = Ευχαριστούμε που χρησιμοποιείτε το Text³.
support-done = Τέλος
support-dont-show = Να μην εμφανιστεί ξανά
settings-support-note = Εμφάνιση της σημείωσης υποστήριξης μετά από ενημερώσεις
support-link-hint = Ανοίγει το github.com στο πρόγραμμα περιήγησης
# The optional support purchase of the store builds. "Support" means backing
# the project, not technical help; do not write "donate". $price is the
# store's own price text, such as "4.99 €".
app-support = Υποστήριξη του Text³…
support-once = Η αγορά υποστήριξης είναι μια εφάπαξ πληρωμή. Είναι προαιρετική και δεν ξεκλειδώνει τίποτα.
support-buy = Υποστήριξη με { $price }
support-loading = Λήψη τιμών από το κατάστημα.
support-unreachable = Δεν ήταν δυνατή η σύνδεση με το κατάστημα.
support-retry = Δοκιμή ξανά
support-disabled = Οι αγορές είναι απενεργοποιημένες σε αυτή τη συσκευή.
support-working = Αναμονή για το κατάστημα.
support-pending = Αναμονή για έγκριση.
support-failed = Η αγορά δεν ολοκληρώθηκε.
support-bought = Σας ευχαριστούμε για την υποστήριξη.
tools-xml-validate = Επικύρωση XML
tools-yaml-validate = Επικύρωση YAML
tools-markup-valid = Το { $format } είναι έγκυρο
file-open-recent = Άνοιγμα πρόσφατου…
file-save-all = Αποθήκευση όλων
file-revert = Επαναφορά στην αποθηκευμένη έκδοση
recent-hint = Πληκτρολογήστε για φιλτράρισμα των πρόσφατων αρχείων
recent-none = Δεν υπάρχουν ακόμη πρόσφατα αρχεία.
revert-title = Απόρριψη αλλαγών στο { $name };
revert-body = Το αρχείο φορτώνεται ξανά από τον δίσκο. Η Αναίρεση επαναφέρει τις αλλαγές σας.
revert-confirm = Απόρριψη και επαναφόρτωση
revert-done = Το { $name } φορτώθηκε ξανά από τον δίσκο.
status-saved-all = { $count ->
    [0] Δεν υπάρχει τίποτα για αποθήκευση.
    [one] Αποθηκεύτηκε 1 αρχείο.
   *[other] Αποθηκεύτηκαν { $count } αρχεία.
    }
edit-toggle-comment = Εναλλαγή σχολίου γραμμής
edit-complete-word = Συμπλήρωση λέξης
menu-bookmarks = Σελιδοδείκτες
edit-toggle-bookmark = Εναλλαγή σελιδοδείκτη
edit-next-bookmark = Επόμενος σελιδοδείκτης
edit-prev-bookmark = Προηγούμενος σελιδοδείκτης
edit-go-to-bookmark = Μετάβαση σε σελιδοδείκτη…
edit-clear-bookmarks = Διαγραφή σελιδοδεικτών
bookmark-added = Προστέθηκε σελιδοδείκτης στη γραμμή { $line }.
bookmark-removed = Αφαιρέθηκε σελιδοδείκτης από τη γραμμή { $line }.
bookmark-wrapped-first = Επιστροφή στον πρώτο σελιδοδείκτη.
bookmark-wrapped-last = Επιστροφή στον τελευταίο σελιδοδείκτη.
bookmark-none = Αυτό το έγγραφο δεν έχει σελιδοδείκτες.
bookmark-cleared = Οι σελιδοδείκτες διαγράφηκαν.
bookmark-hint = Πληκτρολογήστε για φιλτράρισμα σελιδοδεικτών
bookmark-line = Γραμμή { $line }
menu-markdown = Markdown
edit-md-bold = Έντονα
edit-md-italic = Πλάγια
edit-md-code = Κώδικας σε γραμμή
edit-md-link = Σύνδεσμος
edit-md-heading = Επικεφαλίδα
edit-md-bullet = Λίστα κουκκίδων
edit-md-numbered = Αριθμημένη λίστα
edit-md-task = Λίστα εργασιών
edit-md-quote = Παράθεση
md-heading-level = Επικεφαλίδα επιπέδου { $level }.
md-heading-removed = Η επικεφαλίδα αφαιρέθηκε.
edit-indent = Εσοχή γραμμών
edit-outdent = Αφαίρεση εσοχής γραμμών
comment-unsupported = Αυτός ο τύπος αρχείου δεν έχει σχόλια γραμμής.
completion-list = Προτάσεις
completion-count = { $count ->
    [one] Μία πρόταση
   *[other] { $count } προτάσεις
    }
completion-none = Καμία πρόταση
tab-close-others = Κλείσιμο άλλων καρτελών
tab-close-all = Κλείσιμο όλων των καρτελών
file-copy-path = Αντιγραφή διαδρομής αρχείου
file-reveal-macos = Εμφάνιση στο Finder
file-reveal-windows = Εμφάνιση στην Εξερεύνηση αρχείων
file-reveal-other = Εμφάνιση στη διαχείριση αρχείων
status-path-copied = Η διαδρομή αρχείου αντιγράφηκε.
tabs-kept-unsaved = { $count ->
    [one] 1 καρτέλα με μη αποθηκευμένες αλλαγές παρέμεινε ανοιχτή.
   *[other] { $count } καρτέλες με μη αποθηκευμένες αλλαγές παρέμειναν ανοιχτές.
    }
status-indent-tabs = Στηλοθέτες
status-indent-spaces = Κενά: { $count }
find-searching = Αναζήτηση…
compare-ignore-whitespace = Παράβλεψη κενών
tools-compare-file = Σύγκριση με αρχείο…
compare-file-failed = Δεν ήταν δυνατή η σύγκριση με το { $name }: { $reason }
cli-help =
    Χρήση:
      text3 [ΑΡΧΕΙΟ…]                 άνοιγμα αρχείων
      text3 ΑΡΧΕΙΟ:12:5               άνοιγμα αρχείου σε γραμμή και στήλη
      text3 --wait ΑΡΧΕΙΟ             αναμονή μέχρι να κλείσουν τα αρχεία
      text3 -                         άνοιγμα της εξόδου άλλου προγράμματος
      text3 --diff ΑΡΙΣΤΕΡΑ ΔΕΞΙΑ     σύγκριση δύο αρχείων δίπλα-δίπλα
      text3 --version                 εμφάνιση της έκδοσης
      text3 --help                    εμφάνιση αυτής της βοήθειας
    Χρησιμοποιήστε -- πριν από ονόματα αρχείων που αρχίζουν με παύλα.
input-too-large = Η είσοδος είναι μεγαλύτερη από { $size } MB και δεν άνοιξε.
input-unreadable = Δεν ήταν δυνατή η ανάγνωση της εισόδου ως κειμένου UTF-8 ή UTF-16.
cli-unknown-option = Άγνωστη επιλογή { $option }.
cli-diff-needs-two = Το --diff χρειάζεται δύο αρχεία: text3 --diff ΑΡΙΣΤΕΡΑ ΔΕΞΙΑ
window-move-tab-left = Μετακίνηση καρτέλας αριστερά
window-move-tab-right = Μετακίνηση καρτέλας δεξιά
edit-skip-occurrence = Μετάβαση στην επόμενη εμφάνιση
edit-select-all-occurrences = Επιλογή όλων των εμφανίσεων
too-many-cursors = Θα χρειάζονταν πάνω από 10.000 δρομείς. Δεν επιλέχθηκε τίποτα.
no-word-at-cursor = Δεν υπάρχει λέξη στον δρομέα.
edit-insert-at-cursors = Εισαγωγή κειμένου ή αριθμών…
insert-at-cursors-hint = Κείμενο, ή αριθμοί όπως 1, 10+5, 001, 0x0A
insert-at-cursors-empty = Πληκτρολογήστε κείμενο, ή έναν αρχικό αριθμό με προαιρετικό +βήμα ή -βήμα. Ξεκινήστε με απόστροφο για να εισαγάγετε αριθμό ως κείμενο.
insert-at-cursors-numbers = Εισάγει { $values } σε { $count ->
        [one] 1 δρομέα
       *[other] { $count } δρομείς
    }
insert-at-cursors-text = Εισάγει «{ $text }» σε { $count ->
        [one] 1 δρομέα
       *[other] { $count } δρομείς
    }
insert-at-cursors-below-zero = Η ακολουθία πέφτει κάτω από 0 στον δρομέα { $n }. Χρησιμοποιήστε μικρότερο βήμα.
insert-at-cursors-too-large = Η ακολουθία γίνεται πολύ μεγάλη στον δρομέα { $n }. Χρησιμοποιήστε μικρότερη αρχή ή βήμα.
insert-at-cursors-nothing = Δεν εισήχθη τίποτα.
tools-play-macro-times = Αναπαραγωγή μακροεντολής πολλές φορές…
macro-times-hint = Αριθμός επαναλήψεων
macro-times-note = Από 1 έως { $max }
macro-times-invalid = Εισαγάγετε έναν αριθμό από 1 έως { $max }.
view-outline = Διάρθρωση
view-distraction-free = Λειτουργία χωρίς περισπασμούς
focus-mode-on = Λειτουργία χωρίς περισπασμούς. Πατήστε Esc για έξοδο.
focus-mode-off = Λειτουργία χωρίς περισπασμούς ανενεργή
view-log-follow = Παρακολούθηση αρχείου καταγραφής
view-compare-ignore-whitespace = Παράβλεψη κενών στη σύγκριση
outline-empty = Δεν υπάρχουν επικεφαλίδες σε αυτό το έγγραφο.
outline-close = Κλείσιμο διάρθρωσης
folder-replace-placeholder = Αντικατάσταση με
folder-replace-name = Αντικατάσταση στον φάκελο με
folder-replace-run = Αντικατάσταση σε αρχεία…
replace-files-title = Αντικατάσταση { $count ->
    [one] 1 αντιστοιχίας
   *[other] { $count } αντιστοιχιών
    } σε { $files ->
    [one] 1 αρχείο
   *[other] { $files } αρχεία
    };
replace-files-body = Τα αρχεία που είναι ανοιχτά σε καρτέλα αλλάζουν εκεί και η αλλαγή μπορεί να αναιρεθεί· αποθηκεύστε τα μόνοι σας. Τα υπόλοιπα αρχεία αποθηκεύονται τώρα και το προηγούμενο περιεχόμενό τους διατηρείται στο τοπικό ιστορικό, αν είναι ενεργοποιημένο. Ένα αρχείο που άλλαξε στον δίσκο στο μεταξύ παραλείπεται.
replace-files-confirm = { $files ->
    [one] Αντικατάσταση σε { $files } αρχείο
   *[other] Αντικατάσταση σε { $files } αρχεία
}
replace-files-no-history = Το τοπικό ιστορικό είναι ανενεργό, οπότε τα αρχεία που αποθηκεύονται τώρα δεν μπορούν να επαναφερθούν.
replace-files-done = { $count ->
    [one] Αντικαταστάθηκε 1 αντιστοιχία
   *[other] Αντικαταστάθηκαν { $count } αντιστοιχίες
    } σε { $files ->
    [one] 1 αρχείο
   *[other] { $files } αρχεία
    } (ανοιχτά σε καρτέλες: { $open }, δεν αποθηκεύτηκαν).
replace-files-failed = { $failed ->
    [one] 1 αρχείο δεν άλλαξε:
   *[other] { $failed } αρχεία δεν άλλαξαν· πρώτο:
    } { $first }
image-outside = Αυτή η εικόνα βρίσκεται εκτός του φακέλου του εγγράφου.
image-allow = Εμφάνιση εικόνων από αυτόν τον φάκελο
cli-help-integration =
    Ενσωμάτωση στη διαχείριση αρχείων (μόνο για τον τρέχοντα χρήστη):
      text3 --register            προσθήκη του Text³ στο «Άνοιγμα με» (Linux, Windows)
      text3 --unregister          αφαίρεσή του ξανά
      text3 --default-apps[=plain,markdown,code,data,web]
                                  ορισμός του Text³ ως προεπιλεγμένης εφαρμογής για αυτά τα αρχεία
cli-registered = Το Text³ προστέθηκε στο «Άνοιγμα με». { $place }
cli-unregistered = Το Text³ αφαιρέθηκε από το «Άνοιγμα με».
cli-register-failed = Δεν ήταν δυνατή η αλλαγή της ενσωμάτωσης στη διαχείριση αρχείων: { $reason }
cli-register-macos = Στο macOS δεν χρειάζεται καμία καταχώριση: μόλις το Text³.app βρίσκεται στον φάκελο «Εφαρμογές», το Finder το προσφέρει στο «Άνοιγμα με».
cli-register-store-windows = Η έκδοση του Microsoft Store δεν χρειάζεται καταχώριση: τα Windows προσφέρουν το Text³ στο «Άνοιγμα με» και επιλέγετε τις προεπιλεγμένες εφαρμογές στις Ρυθμίσεις › Εφαρμογές › Προεπιλεγμένες εφαρμογές.
cli-default-apps-set = Το Text³ ανοίγει πλέον αυτούς τους τύπους αρχείων: { $types }
cli-default-apps-unknown = Άγνωστη ομάδα τύπων αρχείων: { $group }. Γνωστές ομάδες: plain, markdown, code, data, web.
setup-title = Ρύθμιση του Text³
default-apps-title = Άνοιγμα αρχείων με το Text³
default-apps-body = Το Text³ μπορεί να είναι η εφαρμογή που ανοίγει αυτά τα αρχεία όταν κάνετε διπλό κλικ. Μπορείτε να το αλλάξετε αργότερα στις Ρυθμίσεις › Γενικά.
default-apps-body-windows = Στα Windows επιλέγετε εσείς τις προεπιλεγμένες εφαρμογές: το Text³ ανοίγει τις Ρυθμίσεις › Προεπιλεγμένες εφαρμογές, όπου επιλέγετε το Text³ για κάθε τύπο αρχείου.
default-apps-unavailable = Αυτό το αντίγραφο του Text³ δεν μπορεί να αλλάξει τις προεπιλεγμένες εφαρμογές: είναι φορητό αντίγραφο ή, στο macOS, δεν ξεκίνησε από το Text³.app.
# Do not translate xdg-mime and xdg-utils (program and package names).
default-apps-unavailable-xdg = Το Text³ δεν μπορεί να αλλάξει τις προεπιλεγμένες εφαρμογές: λείπει το πρόγραμμα xdg-mime. Εγκαταστήστε το πακέτο xdg-utils και ανοίξτε ξανά αυτό το παράθυρο.
default-apps-stopped = Η εργασία στο παρασκήνιο σταμάτησε.
default-apps-plain = Κείμενο και αρχεία καταγραφής
default-apps-markdown = Markdown
default-apps-code = Πηγαίος κώδικας και σενάρια
default-apps-data = Δεδομένα και ρυθμίσεις
default-apps-web = Ιστοσελίδες και στυλ
default-apps-is-default = ήδη Text³
default-apps-apply = Ορισμός του Text³ ως προεπιλογής
default-apps-open-settings = Άνοιγμα Ρυθμίσεων των Windows
default-apps-not-now = Όχι τώρα
default-apps-close = Κλείσιμο
window-close = Κλείσιμο
default-apps-done = Το Text³ ανοίγει πλέον τους επιλεγμένους τύπους αρχείων.
default-apps-settings-opened = Οι Ρυθμίσεις των Windows είναι ανοιχτές: επιλέξτε το Text³ για τους τύπους αρχείων που πρέπει να ανοίγει.
default-apps-failed = Δεν ήταν δυνατή η αλλαγή των προεπιλεγμένων εφαρμογών: { $reason }
settings-default-apps = Προεπιλεγμένες εφαρμογές
settings-default-apps-button = Επιλογή τύπων αρχείων…
settings-tab-general = Γενικά
settings-tab-editor = Επεξεργαστής
settings-tab-appearance = Εμφάνιση
settings-shortcut-search = Αναζήτηση εντολών ή πλήκτρων
settings-font = Γραμματοσειρά
settings-font-default = Ενσωματωμένη σταθερού πλάτους
settings-font-filter = Φιλτράρισμα γραμματοσειρών
settings-font-none = Καμία γραμματοσειρά δεν ταιριάζει
settings-font-count = { $count ->
    [one] 1 γραμματοσειρά
   *[other] { $count } γραμματοσειρές
    }
settings-font-loading = Αναζήτηση εγκατεστημένων γραμματοσειρών…
settings-font-missing = Η γραμματοσειρά { $font } δεν βρέθηκε· χρησιμοποιείται η ενσωματωμένη γραμματοσειρά.
language-auto = Αυτόματη ανίχνευση
language-choose = Επιλέξτε τη γλώσσα σύνταξης αυτής της καρτέλας
tools-xml-format = Μορφοποίηση XML
tools-save-macro = Αποθήκευση μακροεντολής…
tools-play-saved-macro = Αναπαραγωγή αποθηκευμένης μακροεντολής…
tools-delete-saved-macro = Διαγραφή αποθηκευμένης μακροεντολής…
macro-save-hint = Όνομα μακροεντολής
macro-save-note = Μια αποθηκευμένη μακροεντολή με το ίδιο όνομα αντικαθίσταται.
macro-save-empty = Δεν υπάρχει κάτι για αποθήκευση: καταγράψτε πρώτα μια μακροεντολή.
macro-saved = Η μακροεντολή αποθηκεύτηκε: { $name }
macro-deleted = Η μακροεντολή διαγράφηκε: { $name }
macro-name-invalid = Εισαγάγετε όνομα από 1 έως { $max } χαρακτήρες σε μία γραμμή.
macro-save-too-large = Η μακροεντολή είναι πολύ μεγάλη για αποθήκευση.
macro-save-full = Μπορούν να αποθηκευτούν έως { $max } μακροεντολές. Διαγράψτε πρώτα μία.
macro-save-failed = Δεν ήταν δυνατή η αποθήκευση των μακροεντολών: { $error }
macro-saved-hint = Πληκτρολογήστε για φιλτράρισμα των αποθηκευμένων μακροεντολών
macro-saved-none = Δεν υπάρχουν ακόμη αποθηκευμένες μακροεντολές.
settings-shortcut-import-npp = Εισαγωγή από το Notepad++…
settings-shortcut-import-npp-hint = Επιλέξτε ένα αρχείο shortcuts.xml του Notepad++. Στα Windows βρίσκεται στο %AppData%\Notepad++\shortcuts.xml.
settings-shortcut-import-npp-done = Εισήχθησαν από το Notepad++: { $imported }. Παραλείφθηκαν: { $skipped }. Συγκρούσεις που απομένουν: { $conflicts }.
settings-shortcut-import-npp-failed = Δεν ήταν δυνατή η εισαγωγή του { $name }: { $reason }
settings-shortcut-import-npp-too-large = Το αρχείο είναι μεγαλύτερο από 1 MiB.
settings-shortcut-import-npp-invalid = Το αρχείο δεν είναι έγκυρο shortcuts.xml του Notepad++.
view-split-right = Διαίρεση δεξιά
view-split-down = Διαίρεση κάτω
view-close-pane = Κλείσιμο τμήματος
view-focus-next-pane = Επόμενο τμήμα
view-focus-prev-pane = Προηγούμενο τμήμα
view-focus-next-region = Επόμενη περιοχή
view-focus-prev-region = Προηγούμενη περιοχή
status-pane-limit = Έχει επιτευχθεί το όριο τμημάτων (έως { $max }).
a11y-csv-grid = Πίνακας CSV
a11y-log-lines = Γραμμές αρχείου καταγραφής
a11y-grid-cell = Γραμμή { $row }, στήλη { $column }: { $name }
a11y-grid-cell-plain = Γραμμή { $row }, στήλη { $column }
a11y-grid-column-header = Κεφαλίδα στήλης { $column }
a11y-grid-row-header = Γραμμή { $row }
a11y-edit-field = Επεξεργασία: { $item }
a11y-json-tree = Δέντρο JSON
a11y-xml-tree = Δέντρο XML
a11y-yaml-tree = Δέντρο YAML
a11y-tree-item = Επίπεδο { $level }
a11y-tree-item-expanded = Επίπεδο { $level }, αναπτυγμένο
a11y-tree-item-collapsed = Επίπεδο { $level }, συμπτυγμένο
a11y-tree-object = Αντικείμενο, καταχωρίσεις: { $count }
a11y-tree-list = Λίστα, στοιχεία: { $count }
a11y-tree-element = Στοιχείο { $name }
a11y-tree-attribute = Χαρακτηριστικό { $name }
a11y-tree-text = Κείμενο
a11y-pane = Τμήμα { $pane } από { $count }: { $name }
a11y-pane-active = Τμήμα { $pane } από { $count }: { $name }, ενεργό
a11y-pane-editor = Επεξεργαστής κειμένου, τμήμα { $pane } από { $count }: { $name }
a11y-mermaid-flowchart = Διάγραμμα ροής. Κόμβοι: { $nodes }, συνδέσεις: { $links }.
a11y-mermaid-sequence = Διάγραμμα ακολουθίας. Συμμετέχοντες: { $participants }, μηνύματα: { $messages }.
a11y-mermaid-state = Διάγραμμα καταστάσεων. Καταστάσεις: { $states }, μεταβάσεις: { $transitions }.
a11y-mermaid-class = Διάγραμμα κλάσεων. Κλάσεις: { $classes }, σχέσεις: { $relations }.
a11y-mermaid-er = Διάγραμμα οντοτήτων-συσχετίσεων. Οντότητες: { $entities }, συσχετίσεις: { $relations }.
a11y-mermaid-gantt = Διάγραμμα Gantt, { $title }. Ενότητες: { $sections }, εργασίες: { $tasks }, από { $start } έως { $end }.
a11y-mermaid-gantt-untitled = Διάγραμμα Gantt. Ενότητες: { $sections }, εργασίες: { $tasks }, από { $start } έως { $end }.
preview-mermaid-gantt-excludes = Οι εξαιρούμενες ημέρες αγνοούνται· οι διάρκειες μετρούν ημερολογιακές ημέρες.
a11y-mermaid-pie = Γράφημα πίτας, { $title }. { $list }.
a11y-mermaid-pie-untitled = Γράφημα πίτας. { $list }.
a11y-mermaid-journey = Διαδρομή χρήστη, { $title }. Ενότητες: { $sections }, εργασίες: { $tasks }.
a11y-mermaid-journey-untitled = Διαδρομή χρήστη. Ενότητες: { $sections }, εργασίες: { $tasks }.
preview-mermaid-journey-score = { $score }/5
a11y-mermaid-timeline = Χρονολόγιο, { $title }. Περίοδοι: { $periods }, γεγονότα: { $events }.
a11y-mermaid-timeline-untitled = Χρονολόγιο. Περίοδοι: { $periods }, γεγονότα: { $events }.
a11y-mermaid-mindmap = Νοητικός χάρτης, { $root }. Ιδέες: { $ideas }.
a11y-mermaid-quadrant = Διάγραμμα τεταρτημορίων, { $title }. Σημεία: { $list }.
a11y-mermaid-quadrant-untitled = Διάγραμμα τεταρτημορίων. Σημεία: { $list }.
preview-mermaid-pie-ignored = Τα τμήματα με μηδενική ή αρνητική τιμή δεν εμφανίζονται.
a11y-task-empty = Κενή εργασία
a11y-shortcut-change = Αλλαγή συντόμευσης για { $command }
a11y-shortcut-change-current = Αλλαγή συντόμευσης για { $command }, τώρα { $keys }
a11y-shortcut-reset = Επαναφορά συντόμευσης για { $command }
status-line-ending-choose = Αλλαγή τέλους γραμμής του αρχείου
status-encoding-choose = Επαναφόρτωση ή αποθήκευση με άλλη κωδικοποίηση
status-indent-choose = Αλλαγή της εσοχής αυτού του αρχείου
status-position-choose = Μετάβαση σε γραμμή
a11y-settings-sections = Ενότητες ρυθμίσεων
a11y-tab-strip = Ανοιχτά αρχεία
a11y-tab-unsaved = { $name }, μη αποθηκευμένες αλλαγές
a11y-tab-log = { $name }, προβολή αρχείου καταγραφής, μόνο για ανάγνωση
a11y-tab-compare = { $left } σε σύγκριση με { $right }
migration-copied = Οι ρυθμίσεις και τα δεδομένα από προηγούμενη έκδοση αντιγράφηκαν στο Text³. Οι παλιοί φάκελοι έμειναν αμετάβλητοι.

# Character and word count (status bar)
# How one thousand is written with digit grouping: the characters between
# 1 and 000 separate groups of three digits.
number-thousand = 1{ "." }000
count-status = Χαρακτήρες: { $chars } · Λέξεις: { $words }
count-status-selection = Χαρακτήρες: { $chars } από { $total-chars } · Λέξεις: { $words } από { $total-words }
count-choose = Πλήθος χαρακτήρων, λέξεων, γραμμών και byte
count-a11y-pending = Χαρακτήρες και λέξεις: δεν έχουν μετρηθεί ακόμη. Ανοίξτε για μέτρηση.
count-heading-selection = Επιλογή
count-heading-document = Έγγραφο
count-characters = Χαρακτήρες
count-characters-no-spaces = Χαρακτήρες (χωρίς κενά)
count-words = Λέξεις
count-lines = Γραμμές
count-bytes = Byte ({ $encoding })
count-unencodable = Ορισμένοι χαρακτήρες δεν μπορούν να αποθηκευτούν ως { $encoding }.
count-counting = Μέτρηση…
settings-show-counts = Εμφάνιση πλήθους χαρακτήρων και λέξεων στη γραμμή κατάστασης
view-folder-sidebar = Πλευρική στήλη φακέλου
file-open-folder = Άνοιγμα φακέλου…
view-reveal-in-sidebar = Εμφάνιση ενεργού αρχείου στην πλευρική στήλη
sidebar-refresh = Ανανέωση
sidebar-close = Κλείσιμο πλευρικής στήλης φακέλου
sidebar-name = Πλευρική στήλη φακέλου: { $folder }
sidebar-name-empty = Πλευρική στήλη φακέλου
sidebar-empty-title = Δεν υπάρχει ανοιχτός φάκελος
sidebar-empty-body = Ανοίξτε έναν φάκελο για να δείτε εδώ τα αρχεία του.
sidebar-loading = Φόρτωση…
sidebar-more = { $count ->
    [one] … και 1 ακόμη
   *[other] … και { $count } ακόμη
    }
sidebar-failed = Δεν ήταν δυνατή η ανάγνωση του φακέλου: { $reason }
sidebar-open = Άνοιγμα
sidebar-open-other-pane = Άνοιγμα στο άλλο τμήμα
sidebar-new-file = Νέο αρχείο
sidebar-new-folder = Νέος φάκελος
sidebar-rename = Μετονομασία
sidebar-trash = Μετακίνηση στον Κάδο
sidebar-name-field = Όνομα
sidebar-trashed = Το { $name } μετακινήθηκε στον { $bin }
sidebar-bin-macos = Κάδο απορριμμάτων
sidebar-bin-windows = Κάδο ανακύκλωσης
sidebar-bin-other = Κάδο απορριμμάτων
sidebar-trash-title = Μετακίνηση του { $name } στον { $bin };
sidebar-trash-body = Στοιχεία μέσα: { $count }. Μπορείτε να το επαναφέρετε από τον { $bin }.
sidebar-err-exists = Το { $name } υπάρχει ήδη εδώ.
sidebar-err-invalid = Ένα όνομα δεν μπορεί να είναι κενό ή να περιέχει \ : * ? { "\"" } < > |.
sidebar-err-outside = Αυτό βρίσκεται εκτός του ανοιχτού φακέλου.
sidebar-err-rename = Αδυναμία μετονομασίας του { $name }: { $reason }. Δεν άλλαξε τίποτα.
sidebar-err-create = Αδυναμία δημιουργίας του { $name }: { $reason }. Δεν άλλαξε τίποτα.
sidebar-err-trash = Το { $name } δεν μπορούσε να μετακινηθεί στον { $bin }: { $reason }. Δεν διαγράφηκε.
sidebar-renamed = Μετονομάστηκε: { $name }
sidebar-created = Δημιουργήθηκε: { $name }
file-rename = Μετονομασία αρχείου
goto-anything-no-folder = Αποθηκεύστε το αρχείο ή ανοίξτε έναν φάκελο για να εμφανιστούν τα αρχεία του.

language-open-folder = Άνοιγμα φακέλου ορισμών γλωσσών
language-folder-failed = Δεν ήταν δυνατό το άνοιγμα του φακέλου ορισμών γλωσσών: { $reason }
language-loaded = Η γλώσσα «{ $name }» φορτώθηκε.
language-error-line = { $file }, γραμμή { $line }: { $reason }
language-error-format = αναμενόταν κλειδί = τιμή
language-error-key = άγνωστο κλειδί «{ $key }»
language-error-value = το «{ $key }» έχει μη επιτρεπτή τιμή
language-error-limit = το «{ $key }» έχει περισσότερες από { $max } καταχωρίσεις
language-error-name = { $file }: το όνομα λείπει ή χρησιμοποιείται ήδη από άλλη γλώσσα
language-error-size = το { $file } είναι μεγαλύτερο από { $max } KB
language-error-read = Δεν ήταν δυνατή η ανάγνωση του { $file }: { $reason }
language-error-encoding = Το { $file } δεν είναι κείμενο UTF-8
language-error-too-many = Το { $file } δεν διαβάστηκε: διαβάζονται μόνο τα πρώτα { $max } αρχεία γλωσσών
language-error-skipped = { $error }. Αυτό το αρχείο δεν φορτώθηκε· οι άλλες γλώσσες λειτουργούν κανονικά. Διορθώστε το και αποθηκεύστε ξανά.

language-pick-hint = Πληκτρολογήστε για φιλτράρισμα των γλωσσών σύνταξης
theme-error-line = { $file }, γραμμή { $line }: { $reason }
theme-error-format = αναμενόταν κλειδί = τιμή
theme-error-key = άγνωστο κλειδί «{ $key }»
theme-error-color = το «{ $key }» δεν είναι χρώμα #RRGGBB
theme-error-style = το «{ $key }» δέχεται μετά το χρώμα μόνο bold, italic ή underline
theme-error-name = { $file }: το όνομα λείπει
theme-error-size = το { $file } είναι μεγαλύτερο από { $max } KB
theme-error-encoding = Το { $file } δεν είναι κείμενο UTF-8
theme-error-read = Δεν ήταν δυνατή η ανάγνωση του { $file }: { $reason }
theme-error-too-many = Το { $file } δεν διαβάστηκε: διαβάζονται μόνο τα πρώτα { $max } αρχεία θεμάτων
theme-error-kept = { $error }. Το θέμα διατηρεί την τρέχουσα εμφάνισή του· διορθώστε το αρχείο και αποθηκεύστε ξανά.
theme-file-missing = Το αρχείο θέματος λείπει ή είναι κενό. Το θέμα διατηρεί την τρέχουσα εμφάνισή του· επαναφέρετε το αρχείο και αποθηκεύστε το.
theme-contrast-low = Χαμηλή αντίθεση: το «{ $key }» πάνω στο «{ $background }» έχει { $ratio }:1. Συνιστάται τουλάχιστον { $needed }:1.

file-print = Εκτύπωση…
file-export-pdf = Εξαγωγή ως PDF…
print-line-numbers = Αριθμοί γραμμών
print-syntax-colors = Χρώματα σύνταξης
print-header-footer = Κεφαλίδα και υποσέλιδο
print-range = Κείμενο για εκτύπωση
print-range-all = Όλο το κείμενο
print-range-selection = Επιλογή
print-markdown-label = Markdown:
print-markdown = Markdown
print-markdown-source = Πηγαίος κώδικας
print-markdown-preview = Προεπισκόπηση
print-page-of = Σελίδα { $page } από { $pages }
print-preparing = Προετοιμασία του { $name } για εκτύπωση
print-failed = Το { $name } δεν εκτυπώθηκε. Το κείμενό σας δεν άλλαξε.
print-quit-waiting = Το Text³ θα κλείσει μόλις το { $name } σταλεί στον εκτυπωτή. Επιλέξτε ξανά Έξοδο για άμεσο κλείσιμο.
print-quit-waiting-export = Το Text³ θα κλείσει μόλις αποθηκευτεί το { $pdf }. Επιλέξτε ξανά Έξοδο για άμεσο κλείσιμο χωρίς αυτό.
pdf-export-title = Εξαγωγή ως PDF
pdf-export-button = Εξαγωγή
pdf-export-selection = Μόνο η επιλογή
pdf-exporting = Εξαγωγή του { $pdf }. Πατήστε Esc για διακοπή.
pdf-exported = Έγινε εξαγωγή του { $pdf }
pdf-export-failed = Το { $pdf } δεν αποθηκεύτηκε: { $reason }. Το κείμενό σας δεν άλλαξε. Επιλέξτε άλλη θέση και δοκιμάστε ξανά.
pdf-export-tab-closed = Το { $pdf } δεν εξήχθη: η καρτέλα του έκλεισε.
pdf-reason-denied = δεν επιτρέπεται η αποθήκευση σε αυτόν τον φάκελο
pdf-reason-full = ο δίσκος είναι πλήρης
pdf-reason-no-printer = ο εκτυπωτής «Microsoft Print to PDF» είναι απενεργοποιημένος στις Δυνατότητες των Windows ή δεν είναι εγκατεστημένος
pdf-reason-printer = ο εκτυπωτής «Microsoft Print to PDF» ανέφερε πρόβλημα με την εργασία
pdf-reason-other = το σύστημα δεν μπόρεσε να γράψει το PDF
pdf-reason-open = αυτό το αρχείο είναι ανοιχτό στο Text³
pdf-export-in-use = Το { $pdf } χρησιμοποιείται από άλλη εφαρμογή, οπότε δεν αντικαταστάθηκε. Το νέο PDF είναι το { $kept }.
pdf-export-appeared = Ένα αρχείο με όνομα { $pdf } εμφανίστηκε κατά την εξαγωγή, οπότε δεν αντικαταστάθηκε. Το νέο PDF είναι το { $kept }.
goto-anything-moved = Αυτή η συντόμευση πλέον εκτυπώνει. Η Μετάβαση οπουδήποτε είναι { $shortcut }.
macos-local-network-usage = Επιτρέπει στο παράθυρο εκτύπωσης να βρίσκει εκτυπωτές στο τοπικό σας δίκτυο. Το Text³ δεν το χρησιμοποιεί για τίποτε άλλο.

# Toolbar (#548)
view-toolbar = Γραμμή εργαλείων
menu-show = Εμφάνιση
settings-tab-toolbar = Γραμμή εργαλείων
settings-toolbar-show = Εμφάνιση της γραμμής εργαλείων
settings-toolbar-items = Στοιχεία γραμμής εργαλείων
settings-toolbar-move-up = Μετακίνηση πάνω
settings-toolbar-move-down = Μετακίνηση κάτω
settings-toolbar-remove = Αφαίρεση
settings-toolbar-add-command = Προσθήκη εντολής…
settings-toolbar-add-separator = Προσθήκη διαχωριστικού
settings-toolbar-reset = Επαναφορά προεπιλογής
settings-toolbar-hint = Οι εντολές προστίθενται μετά το επιλεγμένο στοιχείο. Σύρετε στοιχεία για αλλαγή σειράς.
settings-toolbar-separator = Διαχωριστικό
settings-toolbar-empty = Η γραμμή εργαλείων δεν έχει στοιχεία. Προσθέστε μια εντολή ή επαναφέρετε την προεπιλογή.
settings-toolbar-moved = { $command }, θέση { $position } από { $count }
toolbar-customize = Προσαρμογή γραμμής εργαλείων…
toolbar-hide = Απόκρυψη γραμμής εργαλείων
toolbar-remove-item = Αφαίρεση από τη γραμμή εργαλείων
toolbar-more = Περισσότερες εντολές γραμμής εργαλείων
a11y-toolbar = Γραμμή εργαλείων
palette-add-to-toolbar = Επιλέξτε μια εντολή για προσθήκη στη γραμμή εργαλείων
palette-on-toolbar = Στη γραμμή εργαλείων

# Toolbar appearance (#780)
toolbar-display = Εμφάνιση
toolbar-icons-only = Μόνο εικονίδια
toolbar-icons-text = Εικονίδια και κείμενο
toolbar-text-only = Μόνο κείμενο
toolbar-icon-size = Μέγεθος εικονιδίων
toolbar-icon-small = Μικρό
toolbar-icon-large = Μεγάλο
toolbar-change-icon = Αλλαγή εικονιδίου…
toolbar-reset-icon = Επαναφορά εικονιδίου

# Change marks against the committed version (#466)
tools-compare-committed = Σύγκριση με την έκδοση του commit
compare-committed-label = Έκδοση του commit
edit-next-change = Επόμενη αλλαγή
edit-prev-change = Προηγούμενη αλλαγή
edit-stage-change = Προσθήκη αλλαγής στο στάδιο
edit-discard-change = Απόρριψη αλλαγής
change-staged = Η αλλαγή { $index } από { $total } προστέθηκε στο στάδιο.
change-staged-unsaved = Η αλλαγή { $index } από { $total } προστέθηκε στο στάδιο από το κείμενο του επεξεργαστή (δεν έχει αποθηκευτεί).
change-discarded = Η αλλαγή { $index } από { $total } απορρίφθηκε.
change-already-staged = Η αλλαγή { $index } είναι ήδη στο στάδιο.
change-none-here = Δεν υπάρχει αλλαγή στη θέση του δρομέα.
change-err-no-git = Το Git δεν βρέθηκε. Δεν άλλαξε τίποτα.
change-err-locked = Το Git είναι απασχολημένο με άλλη λειτουργία (index.lock). Δοκιμάστε ξανά σε λίγο.
change-err-conflict = Αυτό το αρχείο έχει συγκρούσεις συγχώνευσης. Επιλύστε τις πρώτα.
change-err-failed = Δεν ήταν δυνατή η προσθήκη της αλλαγής στο στάδιο: { $reason }. Το κείμενό σας δεν άλλαξε.
change-err-encoding = Μόνο αρχεία UTF-8 μπορούν να προστεθούν στο στάδιο. Δεν άλλαξε τίποτα.
settings-change-marks = Σήμανση αλλαγμένων γραμμών στο περιθώριο
change-added = Αλλαγή { $index } από { $total }, { $count ->
    [1] γραμμή { $first }
   *[other] γραμμές { $first } έως { $last }
    }, προστέθηκε
change-changed = Αλλαγή { $index } από { $total }, { $count ->
    [1] γραμμή { $first }
   *[other] γραμμές { $first } έως { $last }
    }, άλλαξε
change-deleted = Αλλαγή { $index } από { $total }, διαγραφή πριν από τη γραμμή { $line }
change-deleted-end = Αλλαγή { $index } από { $total }, διαγραφή στο τέλος
change-none = Καμία αλλαγή από το τελευταίο commit.
change-not-committed = Αυτό το αρχείο δεν έχει έκδοση σε commit.
change-too-large = Το αρχείο είναι πολύ μεγάλο για σημάνσεις αλλαγών.
compare-committed-unavailable = Δεν ήταν δυνατή η έναρξη ανάγνωσης της committed έκδοσης.
change-tip-added = Γραμμή που προστέθηκε
change-tip-changed = Γραμμή που άλλαξε
change-tip-deleted = Διαγραμμένες γραμμές από πάνω
settings-keymode = Λειτουργία πλήκτρων
settings-keymode-standard = Τυπική
settings-keymode-vim = Vim
view-vim-mode = Πλήκτρα Vim
vim-mode-normal = ΚΑΝΟΝΙΚΗ
vim-mode-insert = ΕΙΣΑΓΩΓΗ
vim-mode-visual = ΟΠΤΙΚΗ
vim-mode-visual-line = ΟΠΤΙΚΗ ΓΡΑΜΜΗ
vim-announce-normal = Κανονική λειτουργία
vim-announce-insert = Λειτουργία εισαγωγής
vim-announce-visual = Οπτική λειτουργία
vim-announce-visual-line = Οπτική λειτουργία γραμμής
vim-too-large = Αυτός ο αριθμός θα παρήγαγε υπερβολικά πολύ κείμενο. Δεν άλλαξε τίποτα.
vim-label-search = Αναζήτηση
vim-label-search-back = Αναζήτηση προς τα πίσω
vim-label-command = Γραμμή εντολών
vim-not-found = Το μοτίβο δεν βρέθηκε: { $pattern }
vim-no-search = Καμία προηγούμενη αναζήτηση
vim-not-a-command = Δεν είναι εντολή του Text³: { $text }
vim-press-esc = Δεν άλλαξε τίποτα. Πατήστε Esc για να συνεχίσετε.
vim-macro-not-kept = Η μακροεντολή { $name } δεν καταγράφηκε: το ποντίκι, τα μενού και οι αναζητήσεις δεν μπορούν να αναπαραχθούν.
vim-macro-none-yet = Δεν υπάρχει μακροεντολή για επανάληψη.
vim-macro-missing = Δεν υπάρχει μακροεντολή { $name }.
vim-macro-ended = Η μακροεντολή σταμάτησε: διήρκεσε πολύ ή δημιούργησε πολύ κείμενο. Η Αναίρεση τα αναιρεί όλα.

# Extension packages, data only (#942). A package is a folder in the
# extensions folder; “package” and “extension” mean that, not a software
# update or a spelling dictionary.
extensions-open-folder = Άνοιγμα φακέλου επεκτάσεων
extensions-folder-failed = Δεν ήταν δυνατό το άνοιγμα του φακέλου επεκτάσεων: { $reason }
menu-extensions = Επεκτάσεις
extensions-install-folder = Εγκατάσταση επέκτασης από φάκελο…
extensions-install-file = Εγκατάσταση επέκτασης από αρχείο…
extensions-file-filter = Αρχειοθήκη επέκτασης
extensions-manage = Διαχείριση επεκτάσεων…
extensions-use = Χρήση επεκτάσεων
extensions-none = Δεν υπάρχουν εγκατεστημένες επεκτάσεις.
extension-not-loaded = Δεν φορτώθηκε: { $reason }
extension-remove = Αφαίρεση…
extension-remove-name = Αφαίρεση «{ $name }»…
extension-install-title = Εγκατάσταση του «{ $name }»;
extension-replace-title = Αντικατάσταση του «{ $name }»;
extension-install-version = Έκδοση { $version }
extension-install-author = Δημιουργός: { $author }
extension-install-description = Περιγραφή: { $description }
extension-install-contents = Γλώσσες: { $languages }, θέματα: { $themes }, συνταγές: { $recipes }
extension-install-data-only = Περιέχει μόνο δεδομένα. Δεν εκτελείται κώδικας.
extension-install-commands = Εντολές: { $names }
extension-command-name = «{ $name }»
extension-code-unavailable = Αυτή η έκδοση του Text³ δεν εκτελεί κώδικα επεκτάσεων, επομένως οι εντολές της επέκτασης δεν είναι διαθέσιμες.
extension-install-hash = SHA-256
extension-replace-installed = Εγκατεστημένη: έκδοση { $version }
extension-replace-new = Νέα: έκδοση { $version }
extension-replace-note = Τα εγκατεστημένα αρχεία αφαιρούνται.
extension-replace-unreadable = Η εγκατεστημένη έκδοση δεν μπορεί να διαβαστεί.
extension-install-confirm = Εγκατάσταση
extension-replace-confirm = Αντικατάσταση
extension-installed = Η επέκταση εγκαταστάθηκε: { $name }
extension-preparing = Έλεγχος της επέκτασης…
extension-same = Αυτή η επέκταση είναι ήδη εγκατεστημένη.
extension-install-failed = Δεν εγκαταστάθηκε: { $reason }. Δεν άλλαξε τίποτα.
extension-error-archive = η αρχειοθήκη είναι κατεστραμμένη ή δεν μπορεί να διαβαστεί
extension-error-entry = το «{ $file }» έχει διαδρομή που δεν επιτρέπεται
extension-error-duplicate = το «{ $file }» εμφανίζεται δύο φορές
extension-error-archive-size = η αρχειοθήκη αποσυμπιέζεται σε υπερβολικά πολλά δεδομένα
extension-error-write = τα αρχεία δεν ήταν δυνατό να εγγραφούν
extension-error-changed = η εγκατεστημένη επέκταση άλλαξε μετά την εμφάνιση του διαλόγου
extension-error-read = τα αρχεία δεν ήταν δυνατό να διαβαστούν
extension-what-mb = MB
extension-error-package = { $package }: { $reason }
extension-error-manifest = το package.toml λείπει ή δεν είναι έγκυρο
extension-error-id = το όνομα του φακέλου επιτρέπεται να έχει μόνο a-z, 0-9 και «-», έως 32 χαρακτήρες
extension-error-file-id = το όνομα του αρχείου επιτρέπεται να έχει μόνο a-z, 0-9 και «-», έως 32 χαρακτήρες
extension-error-limit = περισσότερα από { $max } { $what }
extension-what-packages = πακέτα
extension-what-files = αρχεία
extension-error-link = το «{ $file }» είναι σύνδεσμος· οι σύνδεσμοι δεν ακολουθούνται
extension-error-recipe = το { $file } δεν είναι κείμενο UTF-8 έως { $max } KB
extension-error-module = το { $file } λείπει ή είναι μεγαλύτερο από { $max } MB
extension-error-wasm = το { $file } δεν είναι άρθρωμα WebAssembly
extension-error-api = το package.toml ζητά ένα «api» που αυτή η έκδοση του Text³ δεν διαθέτει
extension-error-commands = οι εντολές χρειάζονται «api = 1», κλειδιά «command.1» έως «command.16» με όνομα από 1 έως 40 χαρακτήρες το καθένα, χωρίς εισαγωγικά, και το αρχείο { $file }
extension-error-clash = το «{ $name }» χρησιμοποιείται ήδη· αυτό δεν φορτώθηκε
extension-error-claimed = το «{ $name }» χρησιμοποιεί τύπους αρχείων που τους χειρίζεται ήδη ενσωματωμένη γλώσσα· δεν φορτώθηκε
extension-error-more = και { $count } ακόμη προβλήματα
tools-run-extension-command = Εκτέλεση εντολής επέκτασης…
extension-command-entry = Επέκταση «{ $package }»: { $command }
extension-command-hint = Επιλέξτε εντολή επέκτασης
extension-command-none = Δεν υπάρχουν εντολές επεκτάσεων. Εγκαταστήστε μια επέκταση που έχει.
extension-command-done = { $name }: ολοκληρώθηκε.
extension-command-failed = { $name }: δεν εκτελέστηκε, επειδή { $reason }. Το κείμενό σας δεν άλλαξε.
extension-command-message = { $name }: δεν έγινε καμία αλλαγή. Μήνυμα της επέκτασης: { $message }
extension-command-stale = Η καρτέλα ή το κείμενο άλλαξε ενώ εκτελούνταν: { $name }. Το κείμενό σας δεν άλλαξε.
extension-command-dialog = Ένα παράθυρο διαλόγου ήταν ανοιχτό όταν ολοκληρώθηκε η εκτέλεση: { $name }. Το κείμενό σας δεν άλλαξε.
extension-reason-limit = χρειάζεται περισσότερο χρόνο ή μνήμη από όσα επιτρέπονται σε επέκταση
extension-reason-input = το κείμενο είναι μεγαλύτερο από { $max } MB
extension-reason-result = το αποτέλεσμά της είναι πολύ μεγάλο
extension-reason-code = ο κώδικάς της δεν μπόρεσε να εκτελεστεί
extension-reason-changed = τα αρχεία της άλλαξαν· επιλέξτε την ξανά
extension-reason-encoding = αυτό το αρχείο δεν είναι UTF-8
extension-reason-cancelled = ακυρώθηκε
extension-reason-gone = η επέκταση απενεργοποιήθηκε ή αφαιρέθηκε
extension-turned-off = Η επέκταση «{ $name }» απενεργοποιήθηκε αφού έφτασε τρεις φορές σε όριο. Μπορείτε να την ενεργοποιήσετε στις Ρυθμίσεις › Επεκτάσεις.
extension-install-code = Περιέχει κώδικα: { $count ->
        [one] 1 εντολή κειμένου
       *[other] { $count } εντολές κειμένου
    }. Ο κώδικας λαμβάνει μόνο το κείμενο στο οποίο τον εκτελείτε και λίγα στοιχεία γι’ αυτό (γλώσσα, τέλος γραμμής, πλάτος στηλοθέτη). Δεν έχει πρόσβαση στα αρχεία σας ή στο δίκτυο.
extension-what-recipe-mb = MB αρχείων συνταγών

settings-icons = Εικονίδια
settings-icons-default = Text³ (προεπιλογή)
icon-pack-error-size = Το πακέτο εικονιδίων «{ $name }» είναι μεγαλύτερο από { $max } KB· χρησιμοποιούνται τα ενσωματωμένα εικονίδια
icon-pack-error-encoding = Το πακέτο εικονιδίων «{ $name }» δεν είναι κείμενο UTF-8· χρησιμοποιούνται τα ενσωματωμένα εικονίδια
icon-pack-error-read = Δεν ήταν δυνατή η ανάγνωση του πακέτου εικονιδίων «{ $name }»: { $reason }
icon-pack-skipped = Πακέτο εικονιδίων «{ $name }»: { $count } δεν χρησιμοποιούνται, σχεδιάζονται τα ενσωματωμένα εικονίδια. Πρώτο πρόβλημα στη γραμμή { $line }: { $reason }
icon-pack-why-syntax = δεν κατανοήθηκε
icon-pack-why-range = ένας αριθμός είναι εκτός του -2 έως 18 (ακτίνα κύκλου 0,1 έως 10)
icon-pack-why-size = πάρα πολλά τμήματα ή σημεία
icon-pack-why-duplicate = το εικονίδιο ορίζεται δύο φορές
icon-pack-why-many = διαβάζονται μόνο τα πρώτα 200 εικονίδια

# Recipes (#956)
menu-recipes = Συνταγές
tools-run-recipe = Εκτέλεση συνταγής…
tools-open-recipes-folder = Άνοιγμα φακέλου συνταγών
recipe-palette-entry = Συνταγή: { $name }
recipe-pick-hint = Επιλέξτε συνταγή για εκτέλεση
recipe-pick-none = Δεν υπάρχουν ακόμη συνταγές. Βάλτε αρχεία .t3recipe.json στον φάκελο συνταγών (Εργαλεία › Συνταγές › Άνοιγμα φακέλου συνταγών).
recipe-error-step-failed = Το βήμα { $n } ({ $action }) δεν εκτελέστηκε: { $reason }. Το κείμενό σας δεν άλλαξε.
recipe-error-unknown-step = Αυτή η συνταγή χρησιμοποιεί ενέργεια που το Text³ δεν έχει ({ $id }). Δεν εκτελέστηκε.
recipe-error-invalid = Αυτό το αρχείο συνταγής δεν είναι έγκυρο. Το κείμενό σας δεν άλλαξε.
recipe-cancelled = Η συνταγή ακυρώθηκε. Το κείμενό σας δεν άλλαξε.
recipe-done = Η συνταγή ολοκληρώθηκε. Βήματα: { $count }. Η αναίρεση την επαναφέρει.
recipe-stale = Το κείμενο άλλαξε κατά την εκτέλεση της συνταγής. Το κείμενό σας δεν άλλαξε.
recipe-reason-too-large = το αποτέλεσμα είναι μεγαλύτερο από 64 MB
recipe-running = Εκτέλεση { $name }…
recipe-preview-title = Προεπισκόπηση: { $name }
recipe-preview-confirm = Εφαρμογή συνταγής
recipe-folder-failed = Δεν ήταν δυνατό το άνοιγμα του φακέλου συνταγών: { $reason }
recipe-loading = Αναζήτηση συνταγών…
recipe-error-crashed = Η συνταγή σταμάτησε απροσδόκητα. Το κείμενό σας δεν άλλαξε.
recipe-example-tidy-lines = Τακτοποίηση γραμμών
recipe-example-unique-sorted = Μοναδικές ταξινομημένες γραμμές
recipe-example-base64-json = Αποκωδικοποίηση Base64 σε JSON
recipe-example-json-url = Ελαχιστοποίηση JSON για URL
recipe-example-spaces-lf = Κενά και LF
recipe-example-label = { $name } (παράδειγμα)
tools-copy-example-recipe = Αντιγραφή συνταγής-παραδείγματος…
recipe-copy-hint = Επιλέξτε παράδειγμα για αντιγραφή
recipe-copied = Αντιγράφηκε στις συνταγές σας: { $name }
recipe-copy-failed = Δεν ήταν δυνατή η αντιγραφή του παραδείγματος: { $reason }
tools-save-recipe = Αποθήκευση τελευταίων ενεργειών ως συνταγή…
recipe-save-hint = Όνομα συνταγής
recipe-save-note = Βήματα: { $steps }. Μια δική σας συνταγή με το ίδιο όνομα αντικαθίσταται.
recipe-save-empty = Δεν υπάρχει κάτι για αποθήκευση. Χρησιμοποιήστε πρώτα μια ενέργεια των Εργαλείων, όπως την ταξινόμηση γραμμών.
recipe-save-too-long = Μπορούν να αποθηκευτούν έως { $max } ενέργειες. Δεν αποθηκεύτηκε τίποτα.
recipe-save-full = Μπορούν να αποθηκευτούν έως { $max } συνταγές. Διαγράψτε πρώτα μία.
recipe-saved = Η συνταγή αποθηκεύτηκε: { $name }
recipe-save-failed = Δεν ήταν δυνατή η αποθήκευση της συνταγής: { $reason }
tools-new-recipe = Νέα συνταγή…
tools-edit-recipe = Επεξεργασία συνταγής…
recipe-editor-title = Επεξεργαστής συνταγών
recipe-edit-hint = Επιλέξτε συνταγή για επεξεργασία
recipe-steps = Βήματα
recipe-add-step = Προσθήκη βήματος…
recipe-no-steps = Δεν υπάρχουν ακόμη βήματα. Προσθέστε ένα βήμα.
recipe-step-remove-empty = Κατάργηση κενών γραμμών
recipe-step-reverse = Αντιστροφή σειράς γραμμών
recipe-name-taken = Υπάρχει ήδη συνταγή με αυτό το όνομα.
settings-editor-example-recipes = Εμφάνιση συνταγών-παραδειγμάτων
save-cut-title = Η αποθήκευση του { $name } δεν ολοκληρώθηκε
save-cut-incomplete = Το αρχείο ίσως είναι ατελές.
save-cut-missing = Το αρχείο δεν βρίσκεται πια στον δίσκο.
save-cut-unchecked = Το Text³ δεν μπορεί να διαβάσει το αρχείο τώρα, επομένως ίσως είναι ατελές.
save-cut-kept = Το Text³ κράτησε αντίγραφο του κειμένου που είχε το αρχείο πριν από εκείνη την αποθήκευση ({ $date }).
save-cut-newer = Το νεότερο μη αποθηκευμένο κείμενό σας ανακτήθηκε επίσης, στην καρτέλα αυτού του αρχείου.
save-cut-stays = Το αντίγραφο παραμένει μέχρι να το διαγράψετε.
save-cut-bad-copy = Το Text³ δεν μπορεί να διαβάσει το αντίγραφο του προηγούμενου κειμένου.
save-cut-open = Άνοιγμα παλιού κειμένου
save-cut-later = Αργότερα
save-cut-delete = Διαγραφή παλιού κειμένου
save-cut-tab = { $name } (παλιό κείμενο)
save-cut-conflict-body = Η τελευταία αποθήκευση αυτού του αρχείου δεν ολοκληρώθηκε. Η αντικατάσταση θα αλλάξει ό,τι περιέχει τώρα.
save-cut-delete-failed = Δεν ήταν δυνατή η διαγραφή του παλιού κειμένου: { $reason }
error-file-dialog-unavailable = Δεν βρέθηκε παράθυρο επιλογής αρχείου. Εγκαταστήστε το xdg-desktop-portal-gtk ή το zenity· οι αλλαγές σας παραμένουν ανοιχτές.
