# Machine translation by Claude (AI); review by a native speaker required before release.
app-name = Text³
menu-file = Plik
file-open = Otwórz…
file-save = Zapisz
status-tabs = { $count ->
    [one] Jedna karta
    [few] { $count } karty
    [many] { $count } kart
   *[other] { $count } karty
    }
error-open = Nie można otworzyć pliku { $name }.
menu-edit = Edycja
file-new = Nowa karta
file-save-as = Zapisz jako…
edit-undo = Cofnij
edit-redo = Ponów
edit-select-all = Zaznacz wszystko
untitled = Bez tytułu
window-title = { $dirty ->
    [yes] ● { $name } — Text³
   *[no] { $name } — Text³
    }
status-position = Wiersz { $line }, kol. { $column }
status-selections = { $count ->
    [one] 1 zaznaczenie
    [few] { $count } zaznaczenia
    [many] { $count } zaznaczeń
   *[other] { $count } zaznaczenia
    }
status-saved = Zapisano { $name }
encoding-utf8 = UTF-8
encoding-utf8-bom = UTF-8 z BOM
encoding-utf16le = UTF-16 LE
encoding-utf16be = UTF-16 BE
line-ending-lf = LF
line-ending-crlf = CRLF
line-ending-cr = CR
line-ending-mixed = Mieszane znaki końca wiersza
editor-accessible-name = Edytor tekstu
button-save = Zapisz
button-dont-save = Nie zapisuj
button-cancel = Anuluj
button-apply = Zastosuj
button-ok = OK
button-overwrite = Zastąp
button-save-as = Zapisz jako…
dialog-unsaved-title = Zapisać zmiany w pliku { $name }?
dialog-unsaved-body = Jeśli ich nie zapiszesz, zmiany zostaną utracone.
dialog-conflict-title = Plik { $name } zmienił się na dysku
dialog-conflict-body = Inny program zmodyfikował ten plik po jego otwarciu. Zastąpienie usunie te zmiany.
dialog-readonly-title = Plik { $name } jest tylko do odczytu
dialog-readonly-body = Zapisz zamiast tego kopię pod inną nazwą.
error-open-encoding = Plik { $name } nie zawiera tekstu UTF-8 ani UTF-16. Nie został otwarty, więc jego zawartość pozostała niezmieniona. Użyj polecenia Plik > Otwórz ponownie z kodowaniem, aby wybrać kodowanie.
error-save = Nie można zapisać pliku { $name }: { $reason }
menu-window = Okno
edit-cut = Wytnij
edit-copy = Kopiuj
edit-paste = Wklej
app-quit = Zakończ Text³
app-hide = Ukryj Text³
app-hide-others = Ukryj pozostałe
app-show-all = Pokaż wszystko
window-minimize = Minimalizuj
window-zoom = Powiększ
status-recovered = Przywrócono niezapisane zmiany z poprzedniej sesji
status-recovery-failed = Nie można zapisać kopii odzyskiwania: { $reason }
status-hot-exit-failed = Nie można zachować niezapisanych zmian do następnego uruchomienia ({ $reason }); zamiast tego pojawi się pytanie.
status-hot-exit-too-large = { $name } jest zbyt duży, aby zachować go do następnego uruchomienia; zamiast tego pojawi się pytanie.
end-session-saving = Zachowywanie niezapisanych zmian do następnego uruchomienia
quit-waiting-unsaved = Text³ zakończy działanie, gdy niezapisane zmiany zostaną zachowane do następnego uruchomienia.
quit-waiting-history = Text³ zakończy działanie, gdy { $name } trafi do historii lokalnej. Zakończ ponownie, aby zamknąć teraz.
quit-waiting-history-clear = Text³ zakończy działanie, gdy historia lokalna zostanie wyczyszczona. Zakończ ponownie, aby zamknąć teraz.
status-restored-changed = { $name } zmienił się na dysku po zachowaniu niezapisanych zmian. Tekst jest w karcie; plik pozostał nietknięty.
status-restored-missing = { $name } nie istnieje już na dysku. Niezapisany tekst pozostaje w karcie; zapisanie utworzy plik ponownie.
edit-duplicate-line = Duplikuj wiersz
edit-delete-line = Usuń wiersz
edit-join-lines = Połącz wiersze
edit-move-line-up = Przenieś wiersz w górę
edit-move-line-down = Przenieś wiersz w dół
file-close-tab = Zamknij kartę
file-reopen-tab = Otwórz ponownie zamkniętą kartę
window-next-tab = Następna karta
window-prev-tab = Poprzednia karta
tab-close = Zamknij kartę
tab-missing-on-disk = Nie znaleziono na dysku
tab-read-only = Tylko do odczytu
# Tooltip and accessible name of the arrow buttons at the left of the tab row.
# They scroll the row; they do not switch to another tab.
tabs-scroll-left = Przewiń karty w lewo
tabs-scroll-right = Przewiń karty w prawo
edit-find = Znajdź…
edit-find-next = Znajdź następny
edit-find-prev = Znajdź poprzedni
edit-replace = Zamień…
find-placeholder = Znajdź
replace-placeholder = Zamień na
find-match-case = Uwzględniaj wielkość liter
find-whole-word = Całe wyrazy
find-regex = Wyrażenie regularne
find-no-results = Brak wyników
find-count = { $total ->
    [one] 1 dopasowanie
    [few] { $total } dopasowania
    [many] { $total } dopasowań
   *[other] { $total } dopasowania
    }
find-count-current = { $current } z { $total }
find-prev = Poprzednie dopasowanie
find-next = Następne dopasowanie
find-close = Zamknij wyszukiwanie
folder-close = Zamknij wyszukiwanie w folderze
replace-one = Zamień
replace-all = Zamień wszystko
status-replaced = { $count ->
    [one] Zamieniono 1 dopasowanie
    [few] Zamieniono { $count } dopasowania
    [many] Zamieniono { $count } dopasowań
   *[other] Zamieniono { $count } dopasowania
    }
language-plain = Zwykły tekst
menu-view = Widok
app-settings = Ustawienia…
menu-zoom = Powiększenie
view-zoom-in = Powiększ
view-zoom-out = Pomniejsz
view-zoom-reset = Rzeczywisty rozmiar
settings-title = Ustawienia
settings-font-size = Rozmiar czcionki
settings-font-size-value = { $size } pkt
settings-tab-width = Szerokość tabulacji
settings-insert-spaces = Wstawiaj spacje po naciśnięciu Tab
settings-theme = Motyw
settings-theme-system = Zgodnie z systemem
settings-theme-system-detail = Zgodnie z ustawieniami systemu: jasny, ciemny i wysoki kontrast.
settings-theme-open-folder = Otwórz folder motywów
settings-theme-import = Importuj motyw…
settings-theme-import-hint = Wybierz plik TextMate .tmTheme lub motyw kolorów VS Code (.json). Zostanie jednorazowo przekonwertowany na plik .theme w folderze motywów.
settings-theme-import-done = Zaimportowano jako { $file }. Kolory: { $colours }. Nieużyte ustawienia: { $dropped }.
settings-theme-import-failed = Nie można zaimportować { $name }: { $reason }
settings-theme-import-too-large = Plik jest większy niż 1 MiB.
settings-theme-import-invalid = Plik nie jest ani TextMate .tmTheme, ani motywem kolorów VS Code.
settings-theme-import-no-colours = Motyw nie ma kolorów, których Text³ może użyć.
settings-theme-import-no-folder = Brak folderu ustawień.
# Settings › Appearance check box. The arrows scroll the row of open-file tabs sideways.
settings-tab-scroll-arrows = Pokaż strzałki do przewijania kart
settings-tab-scroll-arrows-detail = Strzałki pojawiają się po lewej stronie kart, gdy nie wszystkie karty się mieszczą.
settings-theme-folder-failed = Nie można otworzyć folderu motywów: { $reason }
settings-theme-light = Jasny
settings-theme-dark = Ciemny
settings-restore-session = Otwieraj ponownie pliki z poprzedniej sesji
settings-hot-exit = Zapamiętuj niezapisane zmiany przy zamykaniu
settings-hot-exit-detail = Zamykanie bez pytania o każdą niezapisaną kartę. Niezapisane karty i karty bez nazwy wracają z tekstem przy następnym uruchomieniu, nawet gdy ponowne otwieranie plików z poprzedniej sesji jest wyłączone. Zamknięcie pojedynczej karty nadal wymaga potwierdzenia.
settings-auto-save = Zapisuj pliki automatycznie
settings-auto-save-detail = Zapisuje plik, który ma już nazwę, gdy opuszczasz jego kartę lub okno oraz po krótkiej przerwie w pisaniu. Plik zmieniony na dysku nigdy nie jest zastępowany.
settings-language = Język
settings-language-system = Zgodnie z systemem
settings-language-note = Zmiana języka zostanie zastosowana po ponownym uruchomieniu Text³.
settings-save-failed = Nie można zapisać ustawień: { $reason }
tools-export-settings = Eksportuj ustawienia…
tools-import-settings = Importuj ustawienia…
settings-file-filter = Ustawienia Text³
settings-exported = Wyeksportowano ustawienia.
settings-exported-macros = Wyeksportowano ustawienia. Makra zawierają tekst wpisany podczas ich nagrywania.
settings-export-failed = Nie wyeksportowano ustawień: { $reason }
settings-import-failed = Nie zaimportowano ustawień: { $reason }
settings-import-other = plik jest uszkodzony lub nie jest wyeksportowanym plikiem ustawień
settings-import-newer = plik wyeksportowano z nowszej wersji Text³
settings-import-macros-full = makr byłoby za dużo
settings-import-same = Te ustawienia są już używane.
settings-import-title = Zaimportować ustawienia?
settings-import-button = Importuj
settings-import-changes = Zmieniane ustawienia: { $count }
settings-import-change = { $name }: { $old } → { $new }
settings-import-more = i jeszcze { $count }
settings-import-shortcuts = Zmieniane skróty: { $count }
settings-import-themes = Motywy: dodawane { $added }, zastępowane { $replaced }
settings-import-languages = Języki: dodawane { $added }, zastępowane { $replaced }
settings-import-recipes = Przepisy: dodawane { $added }, zastępowane { $replaced }
settings-import-macros = Makra: dodawane { $added }, zastępowane { $replaced }
settings-import-note = Nic nie zostanie usunięte. Plik zawiera tylko dane. Żaden kod nie jest uruchamiany.
settings-import-backup = Obecne ustawienia zostaną najpierw zapisane jako { $file }. Aby do nich wrócić, zaimportuj ten plik. Dodane elementy pozostaną.
settings-import-no-backup = nie udało się najpierw zapisać obecnych ustawień: { $reason }
settings-import-left = { $reason }. Już zmienione: { $items }
settings-imported = Zaimportowano ustawienia.
settings-value-on = Wł.
settings-value-off = Wył.
view-command-palette = Paleta poleceń…
palette-placeholder = Wpisz polecenie
view-markdown-source = Źródło Markdown
view-markdown-split = Źródło i podgląd Markdown
view-markdown-preview = Podgląd Markdown
preview-too-large = Ten dokument jest zbyt duży, aby wyświetlić podgląd.
preview-mermaid-unsupported-type = Ten typ diagramu nie jest obsługiwany; wyświetlane jest źródło.
preview-mermaid-unsupported-syntax = Diagram używa składni, której nie można narysować; wyświetlane jest źródło.
preview-mermaid-too-large = Diagram jest zbyt duży, aby go narysować; wyświetlane jest źródło.
menu-tools = Narzędzia
menu-encoding = Kodowanie
menu-format = Formatuj i sprawdź
menu-clean-lines = Sortuj i porządkuj wiersze
menu-case = Zmień wielkość liter
menu-convert = Konwertuj
menu-line-endings = Końce wierszy
menu-indentation = Wcięcia
menu-compare = Porównaj
menu-macros = Makra
menu-folding = Zwijanie
menu-panes = Panele
menu-lines = Wiersze
menu-cursors = Wiele kursorów
menu-record-macro = Nagraj makro
menu-stop-macro = Zatrzymaj nagrywanie makra
menu-line-ending-lf = LF (Unix/macOS)
menu-line-ending-crlf = CRLF (Windows)
tools-json-validate = Sprawdź poprawność JSON
tools-json-format = Formatuj JSON
tools-json-minify = Minimalizuj JSON
tools-sort-lines = Sortuj wiersze
tools-sort-lines-desc = Sortuj wiersze malejąco
tools-sort-lines-natural = Sortuj wiersze w porządku naturalnym
tools-sort-lines-ignoring-case = Sortuj wiersze bez rozróżniania wielkości liter
tools-unique-lines = Usuń zduplikowane wiersze
tools-trim-trailing = Usuń końcowe białe znaki
tools-upper-case = Wielkie litery
tools-lower-case = Małe litery
tools-title-case = Wielkie pierwsze litery
# The next five are written in the style they name, in every language.
tools-camel-case = camelCase
tools-pascal-case = PascalCase
tools-snake-case = snake_case
tools-kebab-case = kebab-case
tools-constant-case = CONSTANT_CASE
tools-base64-encode = Koduj Base64
tools-base64-decode = Dekoduj Base64
tools-url-encode = Koduj URL
tools-url-decode = Dekoduj URL
tools-timestamp-utc = Konwertuj znacznik czasu (UTC)
tools-timestamp-local = Konwertuj znacznik czasu (lokalny)
tools-uuid-insert = Wstaw UUID
tools-base64-error = Nieprawidłowy Base64: nieoczekiwany znak na pozycji { $position }
tools-base64-not-text = Zdekodowany Base64 nie jest prawidłowym tekstem UTF-8
tools-url-error = Nieprawidłowe kodowanie procentowe na pozycji { $position }
tools-timestamp-error = To nie jest znacznik czasu Unix ani data ISO 8601
tools-convert-partial = { $count ->
    [one] Nie można przekonwertować 1 zaznaczenia; nic nie zmieniono
   *[other] Nie można przekonwertować zaznaczeń: { $count }; nic nie zmieniono
}
tools-too-large = Zaznaczenie jest zbyt duże do konwersji (limit 10 MB)
tools-timestamp-done = Przekonwertowano w strefie: { $zone }
tools-zone-local = czas lokalny (UTC{ $offset })
tools-to-lf = Konwertuj znaki końca wiersza na LF
tools-to-crlf = Konwertuj znaki końca wiersza na CRLF
tools-indent-default = Użyj domyślnych wcięć
tools-indent-spaces = Wcięcia spacjami
tools-indent-tabs = Wcięcia tabulatorami
tools-indent-width-2 = Szerokość tabulatora: 2
tools-indent-width-4 = Szerokość tabulatora: 4
tools-indent-width-8 = Szerokość tabulatora: 8
tools-indent-to-spaces = Zamień wcięcia na spacje
tools-indent-to-tabs = Zamień wcięcia na tabulatory
tools-indent-settings = Ustawienia wcięć…
tools-choose-language = Wybierz język składni…
tools-open-link = Otwórz odnośnik…
tools-json-valid = JSON jest poprawny
tools-done = Gotowe. Cofnij odwraca zmianę.
tools-no-change = Brak zmian do wprowadzenia
tools-json-error = Niepoprawny JSON w wierszu { $line }, kolumnie { $column }: { $reason }
json-reason-unterminated-string = niezakończony ciąg znaków
json-reason-invalid-u-escape = niepoprawna sekwencja \u
json-reason-invalid-escape = niepoprawna sekwencja ucieczki
json-reason-control-character-in-string = znak sterujący w ciągu znaków
json-reason-invalid-number = niepoprawna liczba
json-reason-unexpected-character = nieoczekiwany znak
json-reason-unexpected-content-after-the-value = nieoczekiwana zawartość po wartości
json-reason-unexpected-comma = nieoczekiwany przecinek
json-reason-expected-a-string-key = oczekiwano klucza w postaci ciągu znaków
json-reason-expected = oczekiwano ':'
json-reason-expected-or-a-closing-bracket = oczekiwano ',' lub nawiasu zamykającego
json-reason-expected-a-value = oczekiwano wartości
json-reason-empty-document = pusty dokument
json-reason-unexpected-end-of-input = nieoczekiwany koniec danych
json-reason-too-deeply-nested-to-format = zbyt głębokie zagnieżdżenie, aby sformatować
tools-compare = Porównaj z…
compare-need-two = Otwórz inną kartę, aby porównać.
compare-pick-placeholder = Porównaj { $name } z
compare-count = { $count ->
    [0] Brak różnic
    [one] 1 zmiana
    [few] { $count } zmiany
    [many] { $count } zmian
   *[other] { $count } zmiany
    }
compare-to-left = Skopiuj tę zmianę na lewą stronę
compare-to-right = Skopiuj tę zmianę na prawą stronę
compare-stale = Dokument zmienił się podczas porównywania. Porównanie zostało odświeżone; spróbuj ponownie.
view-structured = Widok strukturalny (CSV, JSON, XML, YAML)
csv-delimiter = Separator
csv-delimiter-comma = Przecinek
csv-delimiter-semicolon = Średnik
csv-delimiter-tab = Tabulator
csv-delimiter-pipe = Kreska pionowa
csv-rows = { $count ->
    [one] 1 wiersz
    [few] { $count } wiersze
    [many] { $count } wierszy
   *[other] { $count } wiersza
    }
csv-unterminated = Niezamknięty cudzysłów zaczynający się w wierszu { $line }
csv-truncated = Wyświetlane jest pierwsze 200 000 wierszy
csv-edit-cell = Edytuj komórkę
csv-insert-row-below = Wstaw wiersz poniżej
csv-delete-row = Usuń wiersz
csv-read-only = Plik tylko do odczytu: siatki nie można edytować
json-more = … i { $count } więcej
json-edit-value = Edytuj wartość
json-rename-key = Zmień nazwę klucza
json-add-after = Dodaj po
json-add-inside = Dodaj wewnątrz
json-delete-node = Usuń
json-read-only = Plik tylko do odczytu: drzewa nie można edytować
json-invalid-value = To nie jest prawidłowa wartość JSON
json-duplicate-key = Obiekt ma już klucz o tej nazwie
xml-edit-value = Edytuj wartość
xml-edit-text = Edytuj tekst
xml-rename = Zmień nazwę
xml-add-attribute = Dodaj atrybut
xml-add-child = Dodaj element podrzędny
xml-add-after = Dodaj po
xml-delete = Usuń
xml-invalid-name = To nie jest prawidłowa nazwa XML
xml-duplicate-attribute = Element ma już atrybut o tej nazwie
xml-not-well-formed = Ta zmiana sprawiłaby, że XML byłby nieprawidłowy
yaml-not-preserved = Ta zmiana zmieniłaby inne części YAML
yaml-key-too-long = Klucz może mieć najwyżej 1024 znaki
yaml-read-only-flow = Stylu flow (zapisanego w nawiasach) nie można jeszcze edytować w drzewie
yaml-read-only-anchor = Wartości z kotwicą (&) nie można edytować w drzewie
yaml-read-only-tag = Wartości ze znacznikiem (!) nie można edytować w drzewie
yaml-read-only-alias = Aliasów (*) nie można edytować w drzewie
yaml-read-only-block-scalar = Bloków tekstu (| lub >) nie można jeszcze edytować w drzewie
yaml-read-only-complex-key = Złożonych kluczy nie można edytować w drzewie
yaml-read-only-document = W drzewie można edytować tylko pierwszy dokument
yaml-read-only-layout = Ten wpis dzieli wiersze z inną treścią, więc nie można go tu zmienić
yaml-read-only-only-child = Jedynego wpisu nie można usunąć
dialog-open-link-title = Otworzyć ten link w przeglądarce internetowej?
dialog-open-mail-title = Otworzyć ten adres w programie pocztowym?
dialog-open-link-host = Prowadzi do: { $host }
button-open = Otwórz
link-blocked = Ze względów bezpieczeństwa ten rodzaj linku nie jest otwierany.
open-link-none = Przy kursorze nie ma adresu internetowego ani e-mail.
link-not-found = Nie znaleziono połączonego pliku: { $target }
enc-windows-1252 = Zachodnioeuropejskie
enc-iso-8859-15 = Zachodnioeuropejskie
enc-windows-1250 = Środkowoeuropejskie
enc-iso-8859-2 = Środkowoeuropejskie
enc-windows-1251 = Cyrylica
enc-koi8-r = Cyrylica
enc-windows-1253 = Greckie
enc-windows-1254 = Tureckie
enc-windows-1255 = Hebrajskie
enc-windows-1256 = Arabskie
enc-windows-1257 = Bałtyckie
enc-windows-874 = Tajskie
enc-shift_jis = Japońskie
enc-euc-jp = Japońskie
enc-gb18030 = Chińskie uproszczone
enc-big5 = Chińskie tradycyjne
enc-euc-kr = Koreańskie
file-reopen-encoding = Otwórz ponownie z kodowaniem…
file-save-encoding = Zapisz z kodowaniem…
encoding-reopen-title = Otwórz ponownie z kodowaniem
encoding-save-title = Zapisz z kodowaniem
encoding-not-exact = To kodowanie nie może otworzyć pliku bez jego zmiany: { $reason }
encoding-unencodable = Nie można zapisać znaku „{ $character }” w kodowaniu { $encoding }. Wybierz inne kodowanie lub zmień tekst; nic nie zostało zapisane.
encoding-save-first = Zapisz lub cofnij zmiany przed ponownym otwarciem z innym kodowaniem.
image-remote = Obrazy zdalne nie są wczytywane.
image-blocked = Wyświetlane są tylko obrazy z folderu tego dokumentu.
image-unsupported = Nieobsługiwany format obrazu.
image-too-large = Obraz jest zbyt duży, aby go wyświetlić.
image-unreadable = Nie można odczytać obrazu.
settings-theme-high-contrast = Wysoki kontrast, ciemny
settings-theme-high-contrast-light = Wysoki kontrast, jasny
view-fold = Zwiń
view-unfold = Rozwiń
view-unfold-all = Rozwiń wszystko
settings-shortcuts = Skróty klawiaturowe
settings-keymap-preset = Zestaw
settings-keymap-default = Text³
settings-keymap-notepadpp = Notepad++
settings-shortcut-change = Zmień
settings-shortcut-reset = Resetuj
settings-shortcut-press = Naciśnij skrót… (Esc anuluje)
settings-shortcut-moved = Skrót przeniesiono z:
edit-find-in-folder = Znajdź w folderze…
folder-search-placeholder = Znajdź w folderze
folder-search-ignored = Szukaj w ignorowanych plikach
folder-search-ignored-detail = Przeszukuje też to, co wymienia .gitignore, i foldery kompilacji, takie jak target. Ukryte pliki są nadal pomijane.
folder-search-ignored-count = Nieprzeszukane ignorowane elementy: { $count }
folder-search-run = Szukaj
folder-search-stop = Zatrzymaj
folder-search-no-folder = Wybierz folder
folder-search-summary = { $count ->
    [one] 1 dopasowanie
    [few] { $count } dopasowania
    [many] { $count } dopasowań
   *[other] { $count } dopasowania
    } w { $files ->
    [one] 1 pliku
    [few] { $files } plikach
    [many] { $files } plikach
   *[other] { $files } pliku
    }
app-check-updates = Sprawdź aktualizacje…
update-checking = Sprawdzanie aktualizacji…
update-up-to-date = Text³ { $version } to najnowsza wersja.
update-no-releases = Nie opublikowano jeszcze żadnych wydań Text³.
update-failed = Nie można sprawdzić aktualizacji: { $reason }
update-invalid = nieoczekiwana odpowiedź
update-available-title = Dostępna jest wersja Text³ { $version }
update-available-body = Otwórz stronę pobierania, aby ją pobrać. Text³ sam niczego nie pobiera ani nie instaluje.
update-open-page = Otwórz stronę pobierania
update-later = Później
settings-check-updates = Sprawdzaj aktualizacje
settings-check-updates-detail = Raz dziennie pyta github.com o najnowszą kompilację w tym kanale. Nic więcej nie jest wysyłane.
first-run-check-updates = Sprawdzaj aktualizacje raz dziennie
first-run-check-updates-detail = Pyta github.com o najnowsze wydanie. Nic więcej nie jest wysyłane. Możesz to później zmienić w Ustawienia › Ogólne.
first-run-check-updates-nightly-detail = Sprawdza kompilacje nocne, które powstają z każdej zmiany i nie są testowane jak wydania. Raz dziennie pyta github.com. Nic więcej nie jest wysyłane. Możesz to później zmienić w Ustawienia › Ogólne.
settings-updates-off = Wyłączone
settings-updates-stable = Wydania stabilne
settings-updates-nightly = Kompilacje nocne
settings-updates-nightly-detail = Kompilacje nocne powstają z każdej zmiany i nie są testowane jak wydania. Raz dziennie pyta github.com. Nic więcej nie jest wysyłane.
update-status-available = Dostępna jest wersja Text³ { $version }
update-status-nightly = Dostępna jest nowsza kompilacja nocna ({ $date })
update-nightly-title = Dostępna jest nowsza kompilacja nocna
update-nightly-body = Zbudowano { $date }. Otwórz stronę pobierania, aby ją pobrać. Text³ sam niczego nie pobiera ani nie instaluje.
file-local-history = Historia lokalna…
menu-local-history = Historia lokalna
file-clear-history = Wyczyść historię lokalną…
history-title = Historia lokalna pliku { $name }
history-open = Otwórz
history-restore = Przywróć
history-empty = Brak zapisanych wersji. Przy każdym zapisie zachowywana jest kopia.
history-unreadable = Nie można odczytać tej wersji.
history-just-now = Przed chwilą
history-minutes-ago = { $count ->
    [one] 1 minutę temu
    [few] { $count } minuty temu
    [many] { $count } minut temu
   *[other] { $count } minuty temu
    }
history-hours-ago = { $count ->
    [one] 1 godzinę temu
    [few] { $count } godziny temu
    [many] { $count } godzin temu
   *[other] { $count } godziny temu
    }
history-days-ago = { $count ->
    [one] 1 dzień temu
    [few] { $count } dni temu
    [many] { $count } dni temu
   *[other] { $count } dnia temu
    }
history-purge-title = Usunąć całą historię lokalną?
history-purge-body = Zapisane kopie wszystkich plików zostaną usunięte z tego komputera. Same pliki nie zostaną zmienione.
history-purge-confirm = Usuń historię
history-purged = Usunięto historię lokalną.
settings-local-history = Zachowuj lokalną historię zapisanych plików
settings-local-history-detail = Zachowuje do 50 wersji każdego pliku przez 30 dni, tylko na tym komputerze.
file-open-log = Otwórz w przeglądarce logów…
log-lines = { $count ->
    [one] 1 wiersz
    [few] { $count } wiersze
    [many] { $count } wierszy
   *[other] { $count } wiersza
    }
log-indexing = Wczytywanie… { $percent }%
log-matches = { $count ->
    [one] 1 pasujący wiersz
    [few] { $count } pasujące wiersze
    [many] { $count } pasujących wierszy
   *[other] { $count } pasującego wiersza
    }
log-filter-hint = Filtruj wiersze
log-bad-pattern = Nieprawidłowy wzorzec
log-follow = Śledź
log-opened-large = Plik { $name } jest duży, więc otwarto go tylko do odczytu w przeglądarce logów.
tab-pin = Przypnij kartę
tab-unpin = Odepnij kartę
edit-add-cursor-above = Dodaj kursor powyżej
edit-add-cursor-below = Dodaj kursor poniżej
edit-add-cursors-to-line-ends = Dodaj kursory na końcach wierszy
view-word-wrap = Zawijanie wierszy
view-check-spelling = Sprawdzaj pisownię
menu-go-to = Przejdź do
edit-next-spelling-error = Następny błąd pisowni
edit-prev-spelling-error = Poprzedni błąd pisowni
spell-no-suggestions = Brak propozycji
spell-add = Dodaj do słownika
spell-ignore = Ignoruj w tym dokumencie
spell-no-errors = Brak błędów pisowni.
spell-dictionary-add-failed = Nie udało się dodać słowa: { $error }. Zapisane słowa pozostały bez zmian. Sprawdź plik słownika osobistego i spróbuj ponownie.
spell-search-paused = Wyszukiwanie błędów pisowni jeszcze trwa. Naciśnij ponownie { $shortcut }, aby kontynuować.
spell-search-paused-no-shortcut = Wyszukiwanie błędów pisowni jeszcze trwa. Wybierz ponownie { $command }, aby kontynuować.
spell-misspelled = Błąd pisowni: { $word }. Propozycje: { $suggestions }.
spell-misspelled-no-suggestions = Błąd pisowni: { $word }. Brak propozycji.
spell-needs-dictionary = Sprawdzanie pisowni wymaga słownika Hunspell. Zainstaluj słownik dla swojego języka (na przykład hunspell-pl).
spell-needs-windows-language = Sprawdzanie pisowni wymaga języka systemu Windows z pisownią. Dodaj go w Ustawienia › Czas i język › Język i region.
spell-unavailable = Sprawdzanie pisowni nie jest jeszcze dostępne w tym systemie.
settings-spelling-language = Język pisowni
settings-spelling-match = Automatycznie (Twoje języki)
view-minimap = Minimapa
view-invisible-characters = Niewidoczne znaki
status-invisibles-on = Niewidoczne znaki są pokazywane.
status-invisibles-off = Niewidoczne znaki są ukryte.
view-indent-guides = Linie wcięć
status-indent-guides-on = Linie wcięć są pokazywane.
status-indent-guides-off = Linie wcięć są ukryte.
view-column-guide = Linia kolumny
status-wrap-on = Długie wiersze są teraz zawijane do szerokości okna.
status-wrap-off = Długie wiersze nie są już zawijane.
settings-word-wrap = Zawijaj długie wiersze
settings-minimap = Pokaż minimapę
settings-invisibles = Pokaż niewidoczne znaki
settings-indent-guides = Pokaż linie wcięć
settings-indent-guides-detail = W plikach kodu, konfiguracji i danych.
settings-color-swatches = Pokaż próbki kolorów
settings-column-guide = Pokaż linię kolumny
settings-guide-column = Kolumna linii
settings-suggest-words = Podpowiadaj słowa podczas pisania kodu
settings-suggest-words-detail = Po trzech literach pokazuje pasujące słowa z otwartych kart i słowa kluczowe języka. W Markdownie i zwykłym tekście użyj polecenia Uzupełnij słowo w menu Edycja.
settings-close-pairs = Automatycznie zamykaj nawiasy i cudzysłowy
settings-close-pairs-detail = W plikach kodu, konfiguracji i danych. Zamyka też znaczniki HTML i XML. Gdy tekst jest zaznaczony, wpisany nawias lub cudzysłów go otacza.
settings-mark-word = Oznaczaj inne wystąpienia zaznaczonego słowa
edit-go-to-line = Przejdź do wiersza…
edit-go-to-heading = Przejdź do nagłówka…
edit-go-to-matching-bracket = Przejdź do pasującego nawiasu
edit-select-inside-brackets = Zaznacz zawartość nawiasów
bracket-no-match = Nie znaleziono pasującego nawiasu.
goto-line-hint = Wiersz lub wiersz:kolumna
goto-line-note = { $count ->
    [one] Dokument ma 1 wiersz.
    [few] Dokument ma { $count } wiersze.
    [many] Dokument ma { $count } wierszy.
   *[other] Dokument ma { $count } wiersza.
    }
goto-line-invalid = Wpisz numer wiersza, opcjonalnie z dopiskiem :kolumna.
goto-heading-hint = Pisz, aby filtrować nagłówki
goto-heading-none = Ten dokument nie ma nagłówków.
edit-goto-anything = Przejdź do dowolnego miejsca…
goto-anything-hint = Nazwa pliku lub :wiersz, @symbol, #tekst
goto-anything-line = Przejdź do wiersza { $line }
goto-anything-open = otwarty
goto-anything-scanning = Wyszukiwanie plików w { $folder }…
goto-anything-scanned = Pliki w { $folder }: { $count }
goto-anything-ignored = Niewyświetlone ignorowane elementy: { $count }
goto-anything-limit = Wyświetlono tylko pierwsze pliki z { $folder } (limit: { $max }).
folder-search-no-access = Brak dostępu do { $folder }. Wybierz folder, aby móc w nim wyszukiwać.
folder-access-message = Wybierz { $folder }, aby dać Text³ dostęp do jego plików.
goto-anything-no-access = Brak dostępu do { $folder }. Wybierz folder, aby wyświetlić jego pliki.
folder-choose = Wybierz folder…
goto-anything-symbols-none = Brak symboli w tym dokumencie.
goto-anything-matches-none = Brak wyników w tym dokumencie.
format-xml = XML
format-yaml = YAML
tools-tree-error = Niepoprawny { $format } w wierszu { $line }, kolumnie { $column }: { $reason }
edit-select-next-occurrence = Zaznacz następne wystąpienie
tools-record-macro = Rozpocznij lub zatrzymaj nagrywanie makra
tools-play-macro = Odtwórz makro
macro-recording = Nagrywanie makra
macro-recorded = { $count ->
    [one] Nagrano makro: 1 krok.
    [few] Nagrano makro: { $count } kroki.
    [many] Nagrano makro: { $count } kroków.
   *[other] Nagrano makro: { $count } kroku.
    }
tools-compare-saved = Porównaj z zapisaną wersją
tools-compare-clipboard = Porównaj ze schowkiem
compare-saved-label = { $name } (na dysku)
compare-clipboard-label = Schowek
compare-saved-failed = Nie można odczytać zapisanego pliku: { $reason }
compare-clipboard-empty = Schowek nie zawiera tekstu do porównania.
error-save-disk-full = Nie zapisano pliku { $name }: dysk jest pełny. Plik na dysku nie został zmieniony, a tekst nadal jest dostępny. Zwolnij miejsce lub użyj polecenia Zapisz jako, aby zapisać plik w innym miejscu.
error-save-permission = Nie zapisano pliku { $name }: brak uprawnień do zapisu w tej lokalizacji. Plik na dysku nie został zmieniony. Użyj polecenia Zapisz jako, aby zapisać plik w innym miejscu.
error-save-read-only-volume = Nie zapisano pliku { $name }: dysk jest tylko do odczytu. Plik na dysku nie został zmieniony. Użyj polecenia Zapisz jako, aby zapisać plik w innym miejscu.
auto-save-refused = Nie zapisano automatycznie: { $reason }
auto-save-changed = zmieniony na dysku
auto-save-read-only = tylko do odczytu
auto-save-disk-full = dysk pełny
auto-save-permission = brak uprawnień do zapisu
auto-save-missing = nie ma go już na dysku
auto-save-encoding = znak nie występuje w { $encoding }
disk-reloaded = Plik { $name } zmienił się na dysku i został wczytany ponownie. Cofnij odwraca zmianę.
disk-changed = Zmieniony na dysku
disk-unreadable = Nie można odczytać z dysku
disk-gone = Nie ma go już na dysku
disk-keep = Zachowaj moją wersję
replace-preview-title = { $count ->
    [one] Zamienić 1 dopasowanie?
    [few] Zamienić { $count } dopasowania?
    [many] Zamienić { $count } dopasowań?
   *[other] Zamienić { $count } dopasowania?
    }
replace-preview-confirm = { $count ->
    [one] Zamień 1
    [few] Zamień { $count }
    [many] Zamień { $count }
   *[other] Zamień { $count }
    }
replace-preview-more = Wyświetlane jest tylko pierwsze 200 zmienionych wierszy.
replace-preview-stale = Dokument się zmienił; nic nie zostało zamienione. Uruchom ponownie Zamień wszystko.
encoding-detected = Otwarto w kodowaniu { $encoding } (wykryto na podstawie zawartości pliku).
encoding-suggested = Zasugerowano na podstawie zawartości pliku: { $encoding }. Przed otwarciem sprawdź podgląd.
app-about = O programie Text³
menu-help = Pomoc
app-help = Pomoc programu Text³
app-keyboard-shortcuts = Skróty klawiaturowe
app-report-problem = Zgłoś problem
about-version = Wersja { $version }
about-license = Wolne i otwarte oprogramowanie na licencji Mozilla Public License 2.0.
about-ai = Rozwijany z pomocą AI (Claude od Anthropic) pod kierunkiem opiekuna projektu.
about-notices = Komponenty innych firm i ich licencje wymieniono w pliku THIRD_PARTY_NOTICES dołączonym do każdego wydania.
about-source = Kod źródłowy i zgłoszenia w serwisie GitHub
about-privacy = Polityka prywatności
about-sponsor = Wesprzyj Text³ na GitHubie
about-support = Text³ jest darmowy, działa offline i nie ma reklam ani śledzenia. Rozwój jest finansowany ze sponsoringu.
about-support-store = Text³ jest darmowy i działa offline, bez reklam i śledzenia.
about-star = Daj Text³ gwiazdkę na GitHubie
support-title = Wesprzyj Text³
support-sponsor = Wesprzyj na GitHubie
support-star = Daj gwiazdkę na GitHubie
support-thanks = Dziękujemy za korzystanie z Text³.
support-done = Gotowe
support-dont-show = Nie pokazuj ponownie
settings-support-note = Pokazuj prośbę o wsparcie po aktualizacjach
support-link-hint = Otwiera github.com w przeglądarce
# The optional support purchase of the store builds. "Support" means backing
# the project, not technical help; do not write "donate". $price is the
# store's own price text, such as "4.99 €".
app-support = Wesprzyj Text³…
support-once = Zakup wspierający to jednorazowa płatność. Jest dobrowolny i niczego nie odblokowuje.
support-buy = Wesprzyj kwotą { $price }
support-loading = Pobieranie cen ze sklepu.
support-unreachable = Nie można połączyć się ze sklepem.
support-retry = Spróbuj ponownie
support-disabled = Zakupy są wyłączone na tym urządzeniu.
support-working = Oczekiwanie na sklep.
support-pending = Oczekiwanie na zatwierdzenie.
support-failed = Zakup nie doszedł do skutku.
support-bought = Dziękujemy za wsparcie.
tools-xml-validate = Sprawdź poprawność XML
tools-yaml-validate = Sprawdź poprawność YAML
tools-markup-valid = { $format } jest poprawny
file-open-recent = Otwórz ostatnie…
file-save-all = Zapisz wszystko
file-revert = Przywróć zapisaną wersję
recent-hint = Pisz, aby filtrować ostatnie pliki
recent-none = Brak ostatnich plików.
revert-title = Odrzucić zmiany w pliku { $name }?
revert-body = Plik zostanie ponownie wczytany z dysku. Cofnij przywróci Twoje zmiany.
revert-confirm = Odrzuć i wczytaj ponownie
revert-done = Ponownie wczytano plik { $name } z dysku.
status-saved-all = { $count ->
    [0] Nie ma nic do zapisania.
    [one] Zapisano 1 plik.
    [few] Zapisano { $count } pliki.
    [many] Zapisano { $count } plików.
   *[other] Zapisano { $count } pliku.
    }
edit-toggle-comment = Przełącz komentarz wiersza
edit-complete-word = Uzupełnij słowo
menu-bookmarks = Zakładki
edit-toggle-bookmark = Przełącz zakładkę
edit-next-bookmark = Następna zakładka
edit-prev-bookmark = Poprzednia zakładka
edit-go-to-bookmark = Przejdź do zakładki…
edit-clear-bookmarks = Usuń zakładki
bookmark-added = Dodano zakładkę w wierszu { $line }.
bookmark-removed = Usunięto zakładkę z wiersza { $line }.
bookmark-wrapped-first = Powrót do pierwszej zakładki.
bookmark-wrapped-last = Powrót do ostatniej zakładki.
bookmark-none = Ten dokument nie ma zakładek.
bookmark-cleared = Zakładki usunięte.
bookmark-hint = Pisz, aby filtrować zakładki
bookmark-line = Wiersz { $line }
menu-markdown = Markdown
edit-md-bold = Pogrubienie
edit-md-italic = Kursywa
edit-md-code = Kod w tekście
edit-md-link = Łącze
edit-md-heading = Nagłówek
edit-md-bullet = Lista punktowana
edit-md-numbered = Lista numerowana
edit-md-task = Lista zadań
edit-md-quote = Cytat
md-heading-level = Nagłówek poziomu { $level }.
md-heading-removed = Nagłówek usunięty.
edit-indent = Zwiększ wcięcie wierszy
edit-outdent = Zmniejsz wcięcie wierszy
comment-unsupported = Ten typ pliku nie obsługuje komentarzy wierszowych.
completion-list = Podpowiedzi
completion-count = { $count ->
    [one] Jedna podpowiedź
    [few] { $count } podpowiedzi
    [many] { $count } podpowiedzi
   *[other] { $count } podpowiedzi
    }
completion-none = Brak podpowiedzi
tab-close-others = Zamknij pozostałe karty
tab-close-all = Zamknij wszystkie karty
file-copy-path = Kopiuj ścieżkę pliku
file-reveal-macos = Pokaż w Finderze
file-reveal-windows = Pokaż w Eksploratorze plików
file-reveal-other = Pokaż w menedżerze plików
status-path-copied = Skopiowano ścieżkę pliku.
tabs-kept-unsaved = { $count ->
    [one] 1 karta z niezapisanymi zmianami pozostała otwarta.
    [few] { $count } karty z niezapisanymi zmianami pozostały otwarte.
    [many] { $count } kart z niezapisanymi zmianami pozostało otwartych.
   *[other] { $count } karty z niezapisanymi zmianami pozostało otwartych.
    }
status-indent-tabs = Tabulatory
status-indent-spaces = Spacje: { $count }
find-searching = Wyszukiwanie…
compare-ignore-whitespace = Ignoruj białe znaki
tools-compare-file = Porównaj z plikiem…
compare-file-failed = Nie można porównać z { $name }: { $reason }
cli-help =
    Użycie:
      text3 [PLIK…]               otwórz pliki
      text3 PLIK:12:5             otwórz plik w podanym wierszu i kolumnie
      text3 --wait PLIK           czekaj, aż pliki zostaną zamknięte
      text3 -                     otwórz dane wyjściowe innego programu
      text3 --diff LEWY PRAWY     porównaj dwa pliki obok siebie
      text3 --version             pokaż wersję
      text3 --help                pokaż tę pomoc
    Użyj -- przed nazwami plików zaczynającymi się od myślnika.
input-too-large = Dane wejściowe przekraczają { $size } MB i nie zostały otwarte.
input-unreadable = Nie można odczytać danych wejściowych jako tekstu UTF-8 lub UTF-16.
cli-unknown-option = Nieznana opcja { $option }.
cli-diff-needs-two = --diff wymaga dwóch plików: text3 --diff LEWY PRAWY
window-move-tab-left = Przenieś kartę w lewo
window-move-tab-right = Przenieś kartę w prawo
edit-skip-occurrence = Przeskocz do następnego wystąpienia
edit-select-all-occurrences = Zaznacz wszystkie wystąpienia
too-many-cursors = Potrzeba by ponad 10 000 kursorów. Nic nie zaznaczono.
no-word-at-cursor = Przy kursorze nie ma słowa.
edit-insert-at-cursors = Wstaw tekst lub liczby…
insert-at-cursors-hint = Tekst lub liczby, np. 1, 10+5, 001, 0x0A
insert-at-cursors-empty = Wpisz tekst lub liczbę początkową z opcjonalnym +krokiem lub -krokiem. Zacznij od apostrofu, aby wstawić liczbę jako tekst.
insert-at-cursors-numbers = Wstawia { $values } w { $count ->
        [one] 1 kursorze
       *[other] { $count } kursorach
    }
insert-at-cursors-text = Wstawia „{ $text }” w { $count ->
        [one] 1 kursorze
       *[other] { $count } kursorach
    }
insert-at-cursors-below-zero = Ciąg spada poniżej 0 przy kursorze { $n }. Użyj mniejszego kroku.
insert-at-cursors-too-large = Ciąg jest za duży przy kursorze { $n }. Użyj mniejszego początku lub kroku.
insert-at-cursors-nothing = Nic nie wstawiono.
tools-play-macro-times = Odtwórz makro wielokrotnie…
macro-times-hint = Liczba powtórzeń
macro-times-note = Od 1 do { $max }
macro-times-invalid = Wpisz liczbę od 1 do { $max }.
view-outline = Konspekt
view-distraction-free = Tryb bez rozpraszaczy
focus-mode-on = Tryb bez rozpraszaczy. Naciśnij Esc, aby wyjść.
focus-mode-off = Tryb bez rozpraszaczy wyłączony
view-log-follow = Śledź dziennik
view-compare-ignore-whitespace = Ignoruj białe znaki w porównaniu
outline-empty = Brak nagłówków w tym dokumencie.
outline-close = Zamknij konspekt
folder-replace-placeholder = Zamień na
folder-replace-name = Zamień w folderze na
folder-replace-run = Zamień w plikach…
replace-files-title = Zamienić { $count ->
    [one] 1 dopasowanie
    [few] { $count } dopasowania
    [many] { $count } dopasowań
   *[other] { $count } dopasowania
    } w { $files ->
    [one] 1 pliku
    [few] { $files } plikach
    [many] { $files } plikach
   *[other] { $files } pliku
    }?
replace-files-body = Pliki otwarte na karcie zostaną zmienione w niej i można to cofnąć; zapisz je samodzielnie. Pozostałe pliki zostaną zapisane od razu, a ich poprzednia zawartość zostanie zachowana w historii lokalnej, jeśli jest włączona. Plik, który w międzyczasie zmienił się na dysku, zostanie pominięty.
replace-files-confirm = { $files ->
    [one] Zamień w { $files } pliku
    [few] Zamień w { $files } plikach
    [many] Zamień w { $files } plikach
   *[other] Zamień w { $files } pliku
}
replace-files-no-history = Historia lokalna jest wyłączona, więc zapisanych teraz plików nie można przywrócić.
replace-files-done = { $count ->
    [one] Zamieniono 1 dopasowanie
    [few] Zamieniono { $count } dopasowania
    [many] Zamieniono { $count } dopasowań
   *[other] Zamieniono { $count } dopasowania
    } w { $files ->
    [one] 1 pliku
    [few] { $files } plikach
    [many] { $files } plikach
   *[other] { $files } pliku
    } (otwarte na kartach: { $open }, niezapisane).
replace-files-failed = { $failed ->
    [one] 1 plik nie został zmieniony:
    [few] { $failed } pliki nie zostały zmienione; pierwszy:
    [many] { $failed } plików nie zostało zmienionych; pierwszy:
   *[other] { $failed } pliku nie zostało zmienione; pierwszy:
    } { $first }
image-outside = Ten obraz znajduje się poza folderem dokumentu.
image-allow = Pokaż obrazy z tego folderu
cli-help-integration =
    Integracja z menedżerem plików (tylko bieżący użytkownik):
      text3 --register            dodaj Text³ do menu „Otwórz za pomocą” (Linux, Windows)
      text3 --unregister          usuń go ponownie
      text3 --default-apps[=plain,markdown,code,data,web]
                                  ustaw Text³ jako domyślną aplikację dla tych plików
cli-registered = Dodano Text³ do menu „Otwórz za pomocą”. { $place }
cli-unregistered = Usunięto Text³ z menu „Otwórz za pomocą”.
cli-register-failed = Nie można zmienić integracji z menedżerem plików: { $reason }
cli-register-macos = W systemie macOS nie trzeba niczego rejestrować: gdy Text³.app znajdzie się w folderze Aplikacje, Finder zaproponuje go w menu „Otwórz za pomocą”.
cli-register-store-windows = Wersja ze sklepu Microsoft Store nie wymaga rejestracji: Windows proponuje Text³ w menu „Otwórz za pomocą”, a aplikacje domyślne wybiera się w Ustawienia › Aplikacje › Aplikacje domyślne.
cli-default-apps-set = Text³ otwiera teraz te typy plików: { $types }
cli-default-apps-unknown = Nieznana grupa typów plików: { $group }. Znane grupy: plain, markdown, code, data, web.
setup-title = Konfiguracja Text³
default-apps-title = Otwieraj pliki w Text³
default-apps-body = Text³ może być aplikacją, która otwiera te pliki po dwukrotnym kliknięciu. Możesz to później zmienić w Ustawienia › Ogólne.
default-apps-body-windows = W systemie Windows aplikacje domyślne wybierasz sam: Text³ otwiera Ustawienia › Aplikacje domyślne, gdzie wybierasz Text³ dla każdego typu pliku.
default-apps-unavailable = Ta kopia Text³ nie może zmienić aplikacji domyślnych: jest to kopia przenośna lub w systemie macOS nie została uruchomiona z Text³.app.
# Do not translate xdg-mime and xdg-utils (program and package names).
default-apps-unavailable-xdg = Text³ nie może zmienić aplikacji domyślnych: brakuje programu xdg-mime. Zainstaluj pakiet xdg-utils, a następnie otwórz to okno ponownie.
default-apps-stopped = Zadanie w tle zostało zatrzymane.
default-apps-plain = Tekst i dzienniki
default-apps-markdown = Markdown
default-apps-code = Kod źródłowy i skrypty
default-apps-data = Dane i konfiguracja
default-apps-web = Strony internetowe i style
default-apps-is-default = już Text³
default-apps-apply = Ustaw Text³ jako domyślną
default-apps-open-settings = Otwórz Ustawienia systemu Windows
default-apps-not-now = Nie teraz
default-apps-close = Zamknij
window-close = Zamknij
default-apps-done = Text³ otwiera teraz wybrane typy plików.
default-apps-settings-opened = Ustawienia systemu Windows są otwarte: wybierz Text³ dla typów plików, które ma otwierać.
default-apps-failed = Nie udało się zmienić aplikacji domyślnych: { $reason }
settings-default-apps = Aplikacje domyślne
settings-default-apps-button = Wybierz typy plików…
settings-tab-general = Ogólne
settings-tab-editor = Edytor
settings-tab-appearance = Wygląd
settings-shortcut-search = Szukaj poleceń lub klawiszy
settings-font = Czcionka
settings-font-default = Wbudowana o stałej szerokości
settings-font-filter = Filtruj czcionki
settings-font-none = Brak pasujących czcionek
settings-font-count = { $count ->
    [one] { $count } czcionka
    [few] { $count } czcionki
    [many] { $count } czcionek
   *[other] { $count } czcionki
    }
settings-font-loading = Wyszukiwanie zainstalowanych czcionek…
settings-font-missing = Nie znaleziono czcionki { $font }; używana jest czcionka wbudowana.
language-auto = Wykryj automatycznie
language-choose = Wybierz język składni tej karty
tools-xml-format = Formatuj XML
tools-save-macro = Zapisz makro…
tools-play-saved-macro = Odtwórz zapisane makro…
tools-delete-saved-macro = Usuń zapisane makro…
macro-save-hint = Nazwa makra
macro-save-note = Zapisane makro o tej samej nazwie zostanie zastąpione.
macro-save-empty = Nie ma czego zapisać: najpierw nagraj makro.
macro-saved = Zapisano makro: { $name }
macro-deleted = Usunięto makro: { $name }
macro-name-invalid = Wpisz nazwę o długości od 1 do { $max } znaków w jednym wierszu.
macro-save-too-large = To makro jest za długie, aby je zapisać.
macro-save-full = Można zapisać najwyżej { $max } makr. Najpierw usuń jedno.
macro-save-failed = Nie udało się zapisać makr: { $error }
macro-saved-hint = Pisz, aby filtrować zapisane makra
macro-saved-none = Brak zapisanych makr.
settings-shortcut-import-npp = Importuj z Notepad++…
settings-shortcut-import-npp-hint = Wybierz plik shortcuts.xml z Notepad++. W systemie Windows znajduje się w %AppData%\Notepad++\shortcuts.xml.
settings-shortcut-import-npp-done = Zaimportowano z Notepad++: { $imported }. Pominięto: { $skipped }. Pozostałe konflikty: { $conflicts }.
settings-shortcut-import-npp-failed = Nie można zaimportować { $name }: { $reason }
settings-shortcut-import-npp-too-large = Plik jest większy niż 1 MiB.
settings-shortcut-import-npp-invalid = Plik nie jest prawidłowym plikiem shortcuts.xml z Notepad++.
view-split-right = Podziel w prawo
view-split-down = Podziel w dół
view-close-pane = Zamknij panel
view-focus-next-pane = Przejdź do następnego panelu
view-focus-prev-pane = Przejdź do poprzedniego panelu
view-focus-next-region = Przejdź do następnego obszaru
view-focus-prev-region = Przejdź do poprzedniego obszaru
status-pane-limit = Osiągnięto limit paneli (najwyżej { $max }).
a11y-csv-grid = Tabela CSV
a11y-log-lines = Wiersze dziennika
a11y-grid-cell = Wiersz { $row }, kolumna { $column }: { $name }
a11y-grid-cell-plain = Wiersz { $row }, kolumna { $column }
a11y-grid-column-header = Nagłówek kolumny { $column }
a11y-grid-row-header = Wiersz { $row }
a11y-edit-field = Edycja: { $item }
a11y-json-tree = Drzewo JSON
a11y-xml-tree = Drzewo XML
a11y-yaml-tree = Drzewo YAML
a11y-tree-item = Poziom { $level }
a11y-tree-item-expanded = Poziom { $level }, rozwinięty
a11y-tree-item-collapsed = Poziom { $level }, zwinięty
a11y-tree-object = Obiekt, liczba wpisów: { $count }
a11y-tree-list = Lista, liczba elementów: { $count }
a11y-tree-element = Element { $name }
a11y-tree-attribute = Atrybut { $name }
a11y-tree-text = Tekst
a11y-pane = Panel { $pane } z { $count }: { $name }
a11y-pane-active = Panel { $pane } z { $count }: { $name }, aktywny
a11y-pane-editor = Edytor tekstu, panel { $pane } z { $count }: { $name }
a11y-mermaid-flowchart = Schemat blokowy. Węzły: { $nodes }, połączenia: { $links }.
a11y-mermaid-sequence = Diagram sekwencji. Uczestnicy: { $participants }, komunikaty: { $messages }.
a11y-mermaid-state = Diagram stanów. Stany: { $states }, przejścia: { $transitions }.
a11y-mermaid-class = Diagram klas. Klasy: { $classes }, relacje: { $relations }.
a11y-mermaid-er = Diagram związków encji. Encje: { $entities }, związki: { $relations }.
a11y-mermaid-gantt = Wykres Gantta, { $title }. Sekcje: { $sections }, zadania: { $tasks }, od { $start } do { $end }.
a11y-mermaid-gantt-untitled = Wykres Gantta. Sekcje: { $sections }, zadania: { $tasks }, od { $start } do { $end }.
preview-mermaid-gantt-excludes = Wykluczone dni są pomijane; czas trwania liczy dni kalendarzowe.
a11y-mermaid-pie = Wykres kołowy, { $title }. { $list }.
a11y-mermaid-pie-untitled = Wykres kołowy. { $list }.
a11y-mermaid-journey = Ścieżka użytkownika, { $title }. Sekcje: { $sections }, zadania: { $tasks }.
a11y-mermaid-journey-untitled = Ścieżka użytkownika. Sekcje: { $sections }, zadania: { $tasks }.
preview-mermaid-journey-score = { $score }/5
a11y-mermaid-timeline = Oś czasu, { $title }. Okresy: { $periods }, wydarzenia: { $events }.
a11y-mermaid-timeline-untitled = Oś czasu. Okresy: { $periods }, wydarzenia: { $events }.
a11y-mermaid-mindmap = Mapa myśli, { $root }. Pomysły: { $ideas }.
a11y-mermaid-quadrant = Wykres ćwiartkowy, { $title }. Punkty: { $list }.
a11y-mermaid-quadrant-untitled = Wykres ćwiartkowy. Punkty: { $list }.
preview-mermaid-pie-ignored = Wycinki o wartości zero lub ujemnej nie są pokazywane.
a11y-task-empty = Puste zadanie
a11y-shortcut-change = Zmień skrót dla { $command }
a11y-shortcut-change-current = Zmień skrót dla { $command }, obecnie { $keys }
a11y-shortcut-reset = Przywróć skrót dla { $command }
status-line-ending-choose = Zmień znaki końca wiersza w tym pliku
status-encoding-choose = Otwórz ponownie lub zapisz z innym kodowaniem
status-indent-choose = Zmień wcięcia tego pliku
status-position-choose = Przejdź do wiersza
a11y-settings-sections = Sekcje ustawień
a11y-tab-strip = Otwarte pliki
a11y-tab-unsaved = { $name }, niezapisane zmiany
a11y-tab-log = { $name }, przeglądarka dziennika, tylko do odczytu
a11y-tab-compare = { $left } w porównaniu z { $right }
migration-copied = Ustawienia i dane z wcześniejszej wersji zostały skopiowane do Text³. Stare foldery pozostały bez zmian.

# Character and word count (status bar)
# How one thousand is written with digit grouping: the characters between
# 1 and 000 separate groups of three digits.
number-thousand = 1{ "\u00A0" }000
count-status = Znaki: { $chars } · Słowa: { $words }
count-status-selection = Znaki: { $chars } z { $total-chars } · Słowa: { $words } z { $total-words }
count-choose = Liczba znaków, słów, wierszy i bajtów
count-a11y-pending = Znaki i słowa: jeszcze nie policzone. Otwórz, aby policzyć.
count-heading-selection = Zaznaczenie
count-heading-document = Dokument
count-characters = Znaki
count-characters-no-spaces = Znaki (bez spacji)
count-words = Słowa
count-lines = Wiersze
count-bytes = Bajty ({ $encoding })
count-unencodable = Niektórych znaków nie można zapisać w kodowaniu { $encoding }.
count-counting = Liczenie…
settings-show-counts = Pokazuj liczbę znaków i słów na pasku stanu
view-folder-sidebar = Pasek boczny folderu
file-open-folder = Otwórz folder…
view-reveal-in-sidebar = Pokaż aktywny plik na pasku bocznym
sidebar-refresh = Odśwież
sidebar-close = Zamknij pasek boczny folderu
sidebar-name = Pasek boczny folderu: { $folder }
sidebar-name-empty = Pasek boczny folderu
sidebar-empty-title = Nie otwarto folderu
sidebar-empty-body = Otwórz folder, aby zobaczyć tu jego pliki.
sidebar-loading = Wczytywanie…
sidebar-more = { $count ->
    [one] … i 1 więcej
   *[other] … i { $count } więcej
    }
sidebar-failed = Nie można odczytać folderu: { $reason }
sidebar-open = Otwórz
sidebar-open-other-pane = Otwórz w drugim panelu
sidebar-new-file = Nowy plik
sidebar-new-folder = Nowy folder
sidebar-rename = Zmień nazwę
sidebar-trash = Przenieś do Kosza
sidebar-name-field = Nazwa
sidebar-trashed = Przeniesiono { $name } do { $bin }
sidebar-bin-macos = Kosza
sidebar-bin-windows = Kosza
sidebar-bin-other = Kosza
sidebar-trash-title = Przenieść { $name } do { $bin }?
sidebar-trash-body = Elementów w środku: { $count }. Możesz go przywrócić z { $bin }.
sidebar-err-exists = { $name } już tu istnieje.
sidebar-err-invalid = Nazwa nie może być pusta ani zawierać znaków \ : * ? { "\"" } < > |.
sidebar-err-outside = To jest poza otwartym folderem.
sidebar-err-rename = Nie można zmienić nazwy { $name }: { $reason }. Nic nie zmieniono.
sidebar-err-create = Nie można utworzyć { $name }: { $reason }. Nic nie zmieniono.
sidebar-err-trash = Nie można przenieść { $name } do { $bin }: { $reason }. Nie został usunięty.
sidebar-renamed = Zmieniono nazwę: { $name }
sidebar-created = Utworzono: { $name }
file-rename = Zmień nazwę pliku
goto-anything-no-folder = Zapisz plik lub otwórz folder, aby wyświetlić jego pliki.

language-open-folder = Otwórz folder definicji języków
language-folder-failed = Nie można otworzyć folderu definicji języków: { $reason }
language-loaded = Wczytano język „{ $name }”.
language-error-line = { $file }, wiersz { $line }: { $reason }
language-error-format = oczekiwano klucz = wartość
language-error-key = nieznany klucz „{ $key }”
language-error-value = „{ $key }” ma niedozwoloną wartość
language-error-limit = „{ $key }” ma więcej niż { $max } pozycji
language-error-name = { $file }: brak nazwy lub używa jej już inny język
language-error-size = { $file } jest większy niż { $max } KB
language-error-read = Nie można odczytać { $file }: { $reason }
language-error-encoding = { $file } nie jest tekstem UTF-8
language-error-too-many = Nie odczytano { $file }: odczytywanych jest tylko pierwszych { $max } plików języków
language-error-skipped = { $error }. Ten plik nie został wczytany; pozostałe języki nadal działają. Popraw go i zapisz ponownie.

language-pick-hint = Pisz, aby filtrować języki składni
theme-error-line = { $file }, wiersz { $line }: { $reason }
theme-error-format = oczekiwano klucz = wartość
theme-error-key = nieznany klucz „{ $key }”
theme-error-color = „{ $key }” nie jest kolorem #RRGGBB
theme-error-style = „{ $key }” może po kolorze mieć tylko bold, italic lub underline
theme-error-name = { $file }: brak nazwy
theme-error-size = { $file } jest większy niż { $max } KB
theme-error-encoding = { $file } nie jest tekstem UTF-8
theme-error-read = Nie można odczytać { $file }: { $reason }
theme-error-too-many = Nie odczytano { $file }: odczytywanych jest tylko pierwszych { $max } plików motywów
theme-error-kept = { $error }. Motyw zachowuje obecny wygląd; popraw plik i zapisz ponownie.
theme-file-missing = Brakuje pliku motywu lub jest pusty. Motyw zachowuje obecny wygląd; przywróć plik i zapisz go.
theme-contrast-low = Niski kontrast: „{ $key }” na tle „{ $background }” ma { $ratio }:1. Zalecane jest co najmniej { $needed }:1.

file-print = Drukuj…
file-export-pdf = Eksportuj jako PDF…
print-line-numbers = Numery wierszy
print-syntax-colors = Kolory składni
print-header-footer = Nagłówek i stopka
print-range = Tekst do wydruku
print-range-all = Cały tekst
print-range-selection = Zaznaczenie
print-markdown-label = Markdown:
print-markdown = Markdown
print-markdown-source = Źródło
print-markdown-preview = Podgląd
print-page-of = Strona { $page } z { $pages }
print-preparing = Przygotowywanie { $name } do druku
print-failed = Nie wydrukowano { $name }. Twój tekst się nie zmienił.
print-quit-waiting = Text³ zakończy działanie, gdy { $name } zostanie wysłany do drukarki. Zakończ ponownie, aby zamknąć teraz.
print-quit-waiting-export = Text³ zakończy działanie, gdy { $pdf } zostanie zapisany. Zakończ ponownie, aby zamknąć teraz bez niego.
pdf-export-title = Eksportuj jako PDF
pdf-export-button = Eksportuj
pdf-export-selection = Tylko zaznaczenie
pdf-exporting = Eksportowanie { $pdf }. Naciśnij Esc, aby zatrzymać.
pdf-exported = Wyeksportowano { $pdf }
pdf-export-failed = Nie zapisano { $pdf }: { $reason }. Tekst się nie zmienił. Wybierz inne miejsce i spróbuj ponownie.
pdf-export-tab-closed = { $pdf } nie został wyeksportowany: jego karta została zamknięta.
pdf-reason-denied = nie możesz zapisywać w tym folderze
pdf-reason-full = dysk jest pełny
pdf-reason-no-printer = drukarka „Microsoft Print to PDF” jest wyłączona w Funkcjach systemu Windows lub nie jest zainstalowana
pdf-reason-printer = drukarka „Microsoft Print to PDF” zgłosiła problem z zadaniem
pdf-reason-other = system nie mógł zapisać pliku PDF
pdf-reason-open = ten plik jest otwarty w Text³
pdf-export-in-use = { $pdf } jest używany przez inną aplikację, więc nie został zastąpiony. Nowy PDF to { $kept }.
pdf-export-appeared = Podczas eksportu pojawił się plik o nazwie { $pdf }, więc nie został zastąpiony. Nowy PDF to { $kept }.
goto-anything-moved = Ten skrót teraz drukuje. Przejdź do dowolnego miejsca to { $shortcut }.
macos-local-network-usage = Pozwala oknu drukowania znaleźć drukarki w sieci lokalnej. Text³ nie używa tego do niczego innego.

# Toolbar (#548)
view-toolbar = Pasek narzędzi
menu-show = Pokaż
settings-tab-toolbar = Pasek narzędzi
settings-toolbar-show = Pokaż pasek narzędzi
settings-toolbar-items = Elementy paska narzędzi
settings-toolbar-move-up = Przenieś w górę
settings-toolbar-move-down = Przenieś w dół
settings-toolbar-remove = Usuń
settings-toolbar-add-command = Dodaj polecenie…
settings-toolbar-add-separator = Dodaj separator
settings-toolbar-reset = Przywróć domyślne
settings-toolbar-hint = Polecenia są dodawane po zaznaczonym elemencie. Przeciągnij elementy, aby zmienić ich kolejność.
settings-toolbar-separator = Separator
settings-toolbar-empty = Pasek narzędzi nie ma elementów. Dodaj polecenie lub przywróć domyślne.
settings-toolbar-moved = { $command }, pozycja { $position } z { $count }
toolbar-customize = Dostosuj pasek narzędzi…
toolbar-hide = Ukryj pasek narzędzi
toolbar-remove-item = Usuń z paska narzędzi
toolbar-more = Więcej poleceń paska narzędzi
a11y-toolbar = Pasek narzędzi
palette-add-to-toolbar = Wybierz polecenie do dodania do paska narzędzi
palette-on-toolbar = Na pasku narzędzi

# Toolbar appearance (#780)
toolbar-display = Pokaż
toolbar-icons-only = Tylko ikony
toolbar-icons-text = Ikony i tekst
toolbar-text-only = Tylko tekst
toolbar-icon-size = Rozmiar ikon
toolbar-icon-small = Mały
toolbar-icon-large = Duży
toolbar-change-icon = Zmień ikonę…
toolbar-reset-icon = Przywróć ikonę

# Change marks against the committed version (#466)
tools-compare-committed = Porównaj z wersją z commita
compare-committed-label = Wersja z commita
edit-next-change = Następna zmiana
edit-prev-change = Poprzednia zmiana
edit-stage-change = Dodaj zmianę do poczekalni
edit-discard-change = Odrzuć zmianę
change-staged = Zmiana { $index } z { $total } dodana do poczekalni.
change-staged-unsaved = Zmiana { $index } z { $total } dodana do poczekalni z tekstu w edytorze (jeszcze niezapisanego).
change-discarded = Zmiana { $index } z { $total } odrzucona.
change-already-staged = Zmiana { $index } jest już w poczekalni.
change-none-here = Przy karetce nie ma zmiany.
change-err-no-git = Nie znaleziono Gita. Nic nie zostało zmienione.
change-err-locked = Git jest zajęty inną operacją (index.lock). Spróbuj ponownie za chwilę.
change-err-conflict = Ten plik ma konflikty scalania. Najpierw je rozwiąż.
change-err-failed = Nie udało się dodać zmiany do poczekalni: { $reason }. Tekst pozostał bez zmian.
change-err-encoding = Do poczekalni można dodawać tylko pliki UTF-8. Nic nie zostało zmienione.
settings-change-marks = Oznaczaj zmienione wiersze na marginesie
change-added = Zmiana { $index } z { $total }, { $count ->
    [1] wiersz { $first }
   *[other] wiersze { $first }–{ $last }
    }, dodano
change-changed = Zmiana { $index } z { $total }, { $count ->
    [1] wiersz { $first }
   *[other] wiersze { $first }–{ $last }
    }, zmieniono
change-deleted = Zmiana { $index } z { $total }, usunięto przed wierszem { $line }
change-deleted-end = Zmiana { $index } z { $total }, usunięto na końcu
change-none = Brak zmian od ostatniego commita.
change-not-committed = Ten plik nie ma wersji w commicie.
change-too-large = Plik jest za duży na znaczniki zmian.
compare-committed-unavailable = Nie udało się rozpocząć odczytu zatwierdzonej wersji.
change-tip-added = Dodany wiersz
change-tip-changed = Zmieniony wiersz
change-tip-deleted = Usunięte wiersze powyżej
settings-keymode = Tryb klawiszy
settings-keymode-standard = Standardowy
settings-keymode-vim = Vim
view-vim-mode = Klawisze Vim
vim-mode-normal = NORMALNY
vim-mode-insert = WSTAWIANIE
vim-mode-visual = WIZUALNY
vim-mode-visual-line = WIZUALNY WIERSZ
vim-announce-normal = Tryb normalny
vim-announce-insert = Tryb wstawiania
vim-announce-visual = Tryb wizualny
vim-announce-visual-line = Tryb wizualny wierszy
vim-too-large = Ta liczba wygenerowałaby zbyt dużo tekstu. Nic nie zmieniono.
vim-label-search = Szukaj
vim-label-search-back = Szukaj wstecz
vim-label-command = Wiersz poleceń
vim-not-found = Nie znaleziono wzorca: { $pattern }
vim-no-search = Brak poprzedniego wyszukiwania
vim-not-a-command = To nie jest polecenie Text³: { $text }
vim-press-esc = Nic nie zmieniono. Naciśnij Esc, aby kontynuować.
vim-macro-not-kept = Makro { $name } nie zostało nagrane: myszy, menu i wyszukiwania nie można odtworzyć.
vim-macro-none-yet = Nie ma makra do powtórzenia.
vim-macro-missing = Nie ma makra { $name }.
vim-macro-ended = Makro zatrzymano: działało zbyt długo lub utworzyło zbyt dużo tekstu. Cofnij wycofuje całość.

# Extension packages, data only (#942). A package is a folder in the
# extensions folder; “package” and “extension” mean that, not a software
# update or a spelling dictionary.
extensions-open-folder = Otwórz folder rozszerzeń
extensions-folder-failed = Nie udało się otworzyć folderu rozszerzeń: { $reason }
menu-extensions = Rozszerzenia
extensions-install-folder = Zainstaluj rozszerzenie z folderu…
extensions-install-file = Zainstaluj rozszerzenie z pliku…
extensions-file-filter = Archiwum rozszerzenia
extensions-manage = Zarządzaj rozszerzeniami…
extensions-use = Używaj rozszerzeń
extensions-none = Brak zainstalowanych rozszerzeń.
extension-not-loaded = Nie wczytano: { $reason }
extension-remove = Usuń…
extension-remove-name = Usuń „{ $name }”…
extension-install-title = Zainstalować „{ $name }”?
extension-replace-title = Zastąpić „{ $name }”?
extension-install-version = Wersja { $version }
extension-install-author = Autor: { $author }
extension-install-description = Opis: { $description }
extension-install-contents = Języki: { $languages }, motywy: { $themes }, przepisy: { $recipes }
extension-install-data-only = Zawiera tylko dane. Żaden kod nie jest uruchamiany.
extension-install-commands = Polecenia: { $names }
extension-command-name = „{ $name }”
extension-code-unavailable = Ta wersja Text³ nie uruchamia kodu rozszerzeń, więc polecenia rozszerzenia są niedostępne.
extension-install-hash = SHA-256
extension-replace-installed = Zainstalowana: wersja { $version }
extension-replace-new = Nowa: wersja { $version }
extension-replace-note = Zainstalowane pliki zostaną usunięte.
extension-replace-unreadable = Nie można odczytać zainstalowanej wersji.
extension-install-confirm = Zainstaluj
extension-replace-confirm = Zastąp
extension-installed = Zainstalowano rozszerzenie: { $name }
extension-preparing = Sprawdzanie rozszerzenia…
extension-same = To rozszerzenie jest już zainstalowane.
extension-install-failed = Nie zainstalowano: { $reason }. Nic nie zmieniono.
extension-error-archive = archiwum jest uszkodzone lub nie można go odczytać
extension-error-entry = „{ $file }” ma niedozwoloną ścieżkę
extension-error-duplicate = „{ $file }” występuje dwukrotnie
extension-error-archive-size = po rozpakowaniu archiwum danych jest zbyt dużo
extension-error-write = nie można zapisać plików
extension-error-changed = zainstalowane rozszerzenie zmieniło się po wyświetleniu okna dialogowego
extension-error-read = nie można odczytać plików
extension-what-mb = MB
extension-error-package = { $package }: { $reason }
extension-error-manifest = brak pliku package.toml lub jest nieprawidłowy
extension-error-id = nazwa folderu może zawierać tylko a-z, 0-9 i „-”, najwyżej 32 znaki
extension-error-file-id = nazwa pliku może zawierać tylko a-z, 0-9 i „-”, najwyżej 32 znaki
extension-error-limit = więcej niż { $max } { $what }
extension-what-packages = pakietów
extension-what-files = plików
extension-error-link = „{ $file }” jest dowiązaniem; dowiązania nie są śledzone
extension-error-recipe = { $file } nie jest tekstem UTF-8 o rozmiarze do { $max } KB
extension-error-module = brak pliku { $file } lub jest on większy niż { $max } MB
extension-error-wasm = { $file } nie jest modułem WebAssembly
extension-error-api = package.toml wymaga „api”, którego ta wersja Text³ nie ma
extension-error-commands = polecenia wymagają „api = 1”, kluczy od „command.1” do „command.16”, każdy z nazwą o długości od 1 do 40 znaków bez cudzysłowów, oraz pliku { $file }
extension-error-clash = „{ $name }” jest już używana; ta nie została wczytana
extension-error-claimed = „{ $name }” używa typów plików, które obsługuje już język wbudowany; ten nie został wczytany
extension-error-more = i jeszcze { $count } problemów
tools-run-extension-command = Uruchom polecenie rozszerzenia…
extension-command-entry = Rozszerzenie „{ $package }”: { $command }
extension-command-hint = Wybierz polecenie rozszerzenia
extension-command-none = Brak poleceń rozszerzeń. Zainstaluj rozszerzenie, które je ma.
extension-command-done = { $name } – zakończono.
extension-command-failed = { $name } – nie uruchomiono: { $reason }. Twój tekst nie został zmieniony.
extension-command-message = { $name } – bez zmian. Komunikat rozszerzenia: { $message }
extension-command-stale = Karta lub tekst zmieniły się podczas działania polecenia { $name }. Twój tekst nie został zmieniony.
extension-command-dialog = Gdy polecenie { $name } się zakończyło, otwarte było okno dialogowe. Twój tekst nie został zmieniony.
extension-reason-limit = potrzebuje więcej czasu lub pamięci, niż może użyć rozszerzenie
extension-reason-input = tekst jest większy niż { $max } MB
extension-reason-result = wynik jest zbyt duży
extension-reason-code = nie udało się uruchomić kodu
extension-reason-changed = pliki się zmieniły; wybierz polecenie ponownie
extension-reason-encoding = ten plik nie jest w UTF-8
extension-reason-cancelled = zostało anulowane
extension-reason-gone = rozszerzenie zostało wyłączone lub usunięte
extension-turned-off = Rozszerzenie „{ $name }” wyłączono po trzykrotnym osiągnięciu limitu. Możesz je włączyć w Ustawienia › Rozszerzenia.
extension-install-code = Zawiera kod: { $count ->
        [one] 1 polecenie tekstowe
        [few] { $count } polecenia tekstowe
        [many] { $count } poleceń tekstowych
       *[other] { $count } polecenia tekstowego
    }. Kod dostaje tylko tekst, na którym go uruchamiasz, i kilka informacji o nim (język, zakończenie wierszy, szerokość tabulatora). Nie ma dostępu do Twoich plików ani do sieci.
extension-what-recipe-mb = MB plików przepisów

settings-icons = Ikony
settings-icons-default = Text³ (domyślne)
icon-pack-error-size = Pakiet ikon „{ $name }” jest większy niż { $max } KB; używane są ikony wbudowane
icon-pack-error-encoding = Pakiet ikon „{ $name }” nie jest tekstem UTF-8; używane są ikony wbudowane
icon-pack-error-read = Nie można odczytać pakietu ikon „{ $name }”: { $reason }
icon-pack-skipped = Pakiet ikon „{ $name }”: { $count } nieużytych, zamiast nich rysowane są ikony wbudowane. Pierwszy problem w wierszu { $line }: { $reason }
icon-pack-why-syntax = niezrozumiałe
icon-pack-why-range = liczba spoza zakresu od -2 do 18 (promień koła od 0,1 do 10)
icon-pack-why-size = zbyt wiele segmentów lub punktów
icon-pack-why-duplicate = ikona jest zdefiniowana dwa razy
icon-pack-why-many = odczytywane jest tylko pierwszych 200 ikon

# Recipes (#956)
menu-recipes = Przepisy
tools-run-recipe = Uruchom przepis…
tools-open-recipes-folder = Otwórz folder przepisów
recipe-palette-entry = Przepis: { $name }
recipe-pick-hint = Wybierz przepis do uruchomienia
recipe-pick-none = Brak przepisów. Umieść pliki .t3recipe.json w folderze przepisów (Narzędzia › Przepisy › Otwórz folder przepisów).
recipe-error-step-failed = Krok { $n } ({ $action }) nie mógł zostać wykonany: { $reason }. Tekst nie został zmieniony.
recipe-error-unknown-step = Ten przepis używa akcji, której Text³ nie ma ({ $id }). Nie został uruchomiony.
recipe-error-invalid = Ten plik przepisu jest nieprawidłowy. Tekst nie został zmieniony.
recipe-cancelled = Przepis anulowany. Tekst nie został zmieniony.
recipe-done = Przepis zakończony. Kroki: { $count }. Cofnij przywraca tekst.
recipe-stale = Tekst zmienił się podczas działania przepisu. Tekst nie został zmieniony.
recipe-reason-too-large = wynik jest większy niż 64 MB
recipe-running = Uruchamianie: { $name }…
recipe-preview-title = Podgląd: { $name }
recipe-preview-confirm = Zastosuj przepis
recipe-folder-failed = Nie udało się otworzyć folderu przepisów: { $reason }
recipe-loading = Szukanie przepisów…
recipe-error-crashed = Przepis nieoczekiwanie się zatrzymał. Tekst nie został zmieniony.
recipe-example-tidy-lines = Uporządkuj wiersze
recipe-example-unique-sorted = Unikatowe posortowane wiersze
recipe-example-base64-json = Dekoduj Base64 do czytelnego JSON
recipe-example-json-url = Zminimalizuj JSON do adresu URL
recipe-example-spaces-lf = Spacje i LF
recipe-example-label = { $name } (przykład)
tools-copy-example-recipe = Kopiuj przykładowy przepis…
recipe-copy-hint = Wybierz przykład do skopiowania
recipe-copied = Skopiowano do twoich przepisów: { $name }
recipe-copy-failed = Nie udało się skopiować przykładu: { $reason }
tools-save-recipe = Zapisz ostatnie działania jako przepis…
recipe-save-hint = Nazwa przepisu
recipe-save-note = Kroki: { $steps }. Twój przepis o tej samej nazwie zostanie zastąpiony.
recipe-save-empty = Nie ma czego zapisać. Najpierw użyj działania z menu Narzędzia, na przykład sortowania wierszy.
recipe-save-too-long = Można zapisać najwyżej { $max } działań. Nic nie zapisano.
recipe-save-full = Można zapisać najwyżej { $max } przepisów. Najpierw usuń jeden.
recipe-saved = Zapisano przepis: { $name }
recipe-save-failed = Nie udało się zapisać przepisu: { $reason }
tools-new-recipe = Nowy przepis…
tools-edit-recipe = Edytuj przepis…
recipe-editor-title = Edytor przepisów
recipe-edit-hint = Wybierz przepis do edycji
recipe-steps = Kroki
recipe-add-step = Dodaj krok…
recipe-no-steps = Nie ma jeszcze kroków. Dodaj krok.
recipe-step-remove-empty = Usuń puste wiersze
recipe-step-reverse = Odwróć kolejność wierszy
recipe-name-taken = Przepis o tej nazwie już istnieje.
settings-editor-example-recipes = Pokazuj przykładowe przepisy
save-cut-title = Zapisywanie pliku { $name } nie zostało dokończone
save-cut-incomplete = Plik może być niekompletny.
save-cut-missing = Pliku nie ma już na dysku.
save-cut-unchecked = Text³ nie może teraz odczytać pliku, więc może być niekompletny.
save-cut-kept = Text³ zachował kopię tekstu, który plik zawierał przed tym zapisem ({ $date }).
save-cut-newer = Nowszy niezapisany tekst również został przywrócony, w karcie tego pliku.
save-cut-stays = Kopia pozostanie, dopóki jej nie usuniesz.
save-cut-bad-copy = Text³ nie może odczytać kopii wcześniejszego tekstu.
save-cut-open = Otwórz stary tekst
save-cut-later = Później
save-cut-delete = Usuń stary tekst
save-cut-tab = { $name } (stary tekst)
save-cut-conflict-body = Ostatnie zapisywanie tego pliku nie zostało dokończone. Zastąpienie usunie jego obecną zawartość.
save-cut-delete-failed = Nie można usunąć starego tekstu: { $reason }
error-file-dialog-unavailable = Nie znaleziono okna wyboru pliku. Zainstaluj xdg-desktop-portal-gtk lub zenity; zmiany pozostają otwarte.
