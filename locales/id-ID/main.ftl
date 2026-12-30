# Machine translation by Claude (AI); review by a native speaker required before release.
app-name = Text³
menu-file = Berkas
file-open = Buka…
file-save = Simpan
status-tabs = { $count ->
   *[other] { $count } tab
    }
error-open = Tidak dapat membuka { $name }.
menu-edit = Edit
file-new = Tab Baru
file-save-as = Simpan Sebagai…
edit-undo = Urungkan
edit-redo = Ulangi
edit-select-all = Pilih Semua
untitled = Tanpa Judul
window-title = { $dirty ->
    [yes] ● { $name } — Text³
   *[no] { $name } — Text³
    }
status-position = Brs { $line }, Kol { $column }
status-selections = { $count ->
   *[other] { $count } pilihan
    }
status-saved = { $name } disimpan
encoding-utf8 = UTF-8
encoding-utf8-bom = UTF-8 dengan BOM
encoding-utf16le = UTF-16 LE
encoding-utf16be = UTF-16 BE
line-ending-lf = LF
line-ending-crlf = CRLF
line-ending-cr = CR
line-ending-mixed = Akhir baris campuran
editor-accessible-name = Editor teks
button-save = Simpan
button-dont-save = Jangan Simpan
button-cancel = Batal
button-ok = OK
button-overwrite = Timpa
button-save-as = Simpan Sebagai…
dialog-unsaved-title = Simpan perubahan pada { $name }?
dialog-unsaved-body = Perubahan Anda akan hilang jika tidak disimpan.
dialog-conflict-title = { $name } berubah di disk
dialog-conflict-body = Program lain mengubah berkas ini setelah Anda membukanya. Menimpa akan menggantikan perubahan tersebut.
dialog-readonly-title = { $name } hanya-baca
dialog-readonly-body = Simpan salinan dengan nama lain.
error-open-encoding = { $name } bukan teks UTF-8 atau UTF-16. Berkas tidak dibuka, sehingga isinya tidak berubah. Gunakan Berkas > Buka Ulang dengan Enkode untuk memilih enkodenya.
error-save = Tidak dapat menyimpan { $name }: { $reason }
menu-window = Jendela
edit-cut = Potong
edit-copy = Salin
edit-paste = Tempel
app-quit = Keluar dari Text³
app-hide = Sembunyikan Text³
app-hide-others = Sembunyikan Lainnya
app-show-all = Tampilkan Semua
window-minimize = Minimalkan
window-zoom = Zoom
status-recovered = Perubahan yang belum disimpan dari sesi terakhir telah dipulihkan
status-recovery-failed = Tidak dapat menyimpan salinan pemulihan: { $reason }
status-hot-exit-failed = Tidak dapat menyimpan perubahan yang belum disimpan untuk mulai berikutnya ({ $reason }); Anda akan ditanya sebagai gantinya.
status-hot-exit-too-large = { $name } terlalu besar untuk disimpan hingga mulai berikutnya; Anda akan ditanya sebagai gantinya.
end-session-saving = Menyimpan perubahan yang belum disimpan untuk peluncuran berikutnya
quit-waiting-unsaved = Text³ akan keluar setelah perubahan Anda yang belum disimpan dipertahankan untuk peluncuran berikutnya.
quit-waiting-history = Text³ akan keluar setelah { $name } masuk ke riwayat lokal. Keluar lagi untuk keluar sekarang.
quit-waiting-history-clear = Text³ akan keluar setelah riwayat lokal dihapus. Keluar lagi untuk keluar sekarang.
status-restored-changed = { $name } berubah di disk setelah perubahan Anda yang belum disimpan diamankan. Teks Anda ada di tab; berkas tidak disentuh.
status-restored-missing = { $name } sudah tidak ada di disk. Teksnya yang belum disimpan tetap ada di tab; menyimpan akan membuat berkas itu lagi.
edit-duplicate-line = Duplikat Baris
edit-delete-line = Hapus Baris
edit-join-lines = Gabungkan Baris
edit-move-line-up = Pindahkan Baris ke Atas
edit-move-line-down = Pindahkan Baris ke Bawah
file-close-tab = Tutup Tab
file-reopen-tab = Buka Ulang Tab yang Ditutup
window-next-tab = Tab Berikutnya
window-prev-tab = Tab Sebelumnya
tab-close = Tutup tab
tab-missing-on-disk = Tidak ditemukan di disk
tab-read-only = Hanya baca
# Tooltip and accessible name of the arrow buttons at the left of the tab row.
# They scroll the row; they do not switch to another tab.
tabs-scroll-left = Gulir tab ke kiri
tabs-scroll-right = Gulir tab ke kanan
edit-find = Cari…
edit-find-next = Cari Berikutnya
edit-find-prev = Cari Sebelumnya
edit-replace = Ganti…
find-placeholder = Cari
replace-placeholder = Ganti dengan
find-match-case = Cocokkan huruf besar/kecil
find-whole-word = Seluruh kata
find-regex = Ekspresi reguler
find-no-results = Tidak ada hasil
find-count = { $total ->
   *[other] { $total } kecocokan
    }
find-count-current = { $current } dari { $total }
find-prev = Kecocokan sebelumnya
find-next = Kecocokan berikutnya
find-close = Tutup pencarian
folder-close = Tutup pencarian folder
replace-one = Ganti
replace-all = Ganti Semua
status-replaced = { $count ->
   *[other] { $count } kecocokan diganti
    }
language-plain = Teks Biasa
menu-view = Tampilan
app-settings = Pengaturan…
menu-zoom = Zoom
view-zoom-in = Perbesar
view-zoom-out = Perkecil
view-zoom-reset = Ukuran Sebenarnya
settings-title = Pengaturan
settings-font-size = Ukuran font
settings-font-size-value = { $size } pt
settings-tab-width = Lebar Tab
settings-insert-spaces = Sisipkan spasi saat menekan Tab
settings-theme = Tema
settings-theme-system = Ikuti sistem
settings-theme-system-detail = Mengikuti pengaturan terang, gelap, dan kontras tinggi sistem.
settings-theme-open-folder = Buka Folder Tema
settings-theme-import = Impor tema…
settings-theme-import-hint = Pilih .tmTheme TextMate atau tema warna VS Code (.json). Tema dikonversi sekali menjadi berkas .theme di folder tema.
settings-theme-import-done = Diimpor sebagai { $file }. Warna: { $colours }. Pengaturan tidak dipakai: { $dropped }.
settings-theme-import-failed = Tidak dapat mengimpor { $name }: { $reason }
settings-theme-import-too-large = Berkas lebih besar dari 1 MiB.
settings-theme-import-invalid = Berkas ini bukan .tmTheme TextMate atau tema warna VS Code.
settings-theme-import-no-colours = Tema tidak memiliki warna yang dapat dipakai Text³.
settings-theme-import-no-folder = Folder pengaturan tidak ada.
# Settings › Appearance check box. The arrows scroll the row of open-file tabs sideways.
settings-tab-scroll-arrows = Tampilkan panah untuk menggulir tab
settings-tab-scroll-arrows-detail = Panah muncul di sebelah kiri tab jika tidak semua tab muat.
settings-theme-folder-failed = Folder tema tidak dapat dibuka: { $reason }
settings-theme-light = Terang
settings-theme-dark = Gelap
settings-restore-session = Buka ulang berkas dari sesi terakhir
settings-hot-exit = Ingat perubahan yang belum disimpan saat keluar
settings-hot-exit-detail = Keluar tanpa ditanya tentang setiap tab yang belum disimpan. Tab yang belum disimpan dan tab tanpa judul kembali beserta teksnya saat mulai berikutnya, meskipun membuka ulang berkas dari sesi terakhir dimatikan. Menutup satu tab tetap akan bertanya.
settings-auto-save = Simpan berkas secara otomatis
settings-auto-save-detail = Menyimpan berkas yang sudah bernama saat Anda meninggalkan tab atau jendelanya, dan setelah jeda singkat saat mengetik. Berkas yang berubah di disk tidak pernah diganti.
settings-language = Bahasa
settings-language-system = Ikuti sistem
settings-language-note = Perubahan bahasa berlaku setelah Text³ dimulai ulang.
settings-save-failed = Tidak dapat menyimpan pengaturan: { $reason }
tools-export-settings = Ekspor Pengaturan…
tools-import-settings = Impor Pengaturan…
settings-file-filter = Pengaturan Text³
settings-exported = Pengaturan diekspor.
settings-exported-macros = Pengaturan diekspor. Makro memuat teks yang diketik saat merekamnya.
settings-export-failed = Pengaturan tidak diekspor: { $reason }
settings-import-failed = Pengaturan tidak diimpor: { $reason }
settings-import-other = berkas rusak atau bukan berkas pengaturan yang diekspor
settings-import-newer = berkas diekspor oleh versi Text³ yang lebih baru
settings-import-macros-full = makro akan terlalu banyak
settings-import-same = Pengaturan ini sudah digunakan.
settings-import-title = Impor pengaturan?
settings-import-button = Impor
settings-import-changes = Pengaturan yang berubah: { $count }
settings-import-change = { $name }: { $old } → { $new }
settings-import-more = dan { $count } lagi
settings-import-shortcuts = Pintasan yang berubah: { $count }
settings-import-themes = Tema: { $added } ditambahkan, { $replaced } diganti
settings-import-languages = Bahasa: { $added } ditambahkan, { $replaced } diganti
settings-import-recipes = Resep: { $added } ditambahkan, { $replaced } diganti
settings-import-macros = Makro: { $added } ditambahkan, { $replaced } diganti
settings-import-note = Tidak ada yang dihapus. Isinya hanya data. Tidak ada kode yang dijalankan.
settings-import-backup = Pengaturan saat ini disimpan dahulu sebagai { $file }. Untuk kembali, impor berkas itu. Item yang ditambahkan tetap ada.
settings-import-no-backup = pengaturan saat ini tidak dapat disimpan dahulu: { $reason }
settings-import-left = { $reason }. Sudah berubah: { $items }
settings-imported = Pengaturan diimpor.
settings-value-on = Aktif
settings-value-off = Nonaktif
view-command-palette = Palet Perintah…
palette-placeholder = Ketik perintah
view-markdown-source = Sumber Markdown
view-markdown-split = Sumber dan Pratinjau Markdown
view-markdown-preview = Pratinjau Markdown
preview-too-large = Dokumen ini terlalu besar untuk dipratinjau.
preview-mermaid-unsupported-type = Jenis diagram tidak didukung; menampilkan sumbernya.
preview-mermaid-unsupported-syntax = Diagram memakai sintaks yang tidak dapat digambar; menampilkan sumbernya.
preview-mermaid-too-large = Diagram terlalu besar untuk digambar; menampilkan sumbernya.
menu-tools = Alat
menu-encoding = Penyandian
menu-format = Format & Validasi
menu-clean-lines = Urutkan & Bersihkan Baris
menu-case = Ubah Huruf Besar/Kecil
menu-convert = Konversi
menu-line-endings = Akhir Baris
menu-indentation = Indentasi
menu-compare = Bandingkan
menu-macros = Makro
menu-folding = Pelipatan
menu-panes = Panel
menu-lines = Baris
menu-cursors = Banyak Kursor
menu-record-macro = Rekam Makro
menu-stop-macro = Hentikan Perekaman Makro
menu-line-ending-lf = LF (Unix/macOS)
menu-line-ending-crlf = CRLF (Windows)
tools-json-validate = Validasi JSON
tools-json-format = Format JSON
tools-json-minify = Perkecil JSON
tools-sort-lines = Urutkan Baris
tools-sort-lines-desc = Urutkan Baris Menurun
tools-sort-lines-natural = Urutkan Baris secara Alami
tools-sort-lines-ignoring-case = Urutkan Baris Tanpa Membedakan Huruf Besar/Kecil
tools-unique-lines = Hapus Baris Duplikat
tools-trim-trailing = Pangkas Spasi di Akhir Baris
tools-upper-case = Huruf Besar
tools-lower-case = Huruf Kecil
tools-title-case = Huruf Awal Besar
# The next five are written in the style they name, in every language.
tools-camel-case = camelCase
tools-pascal-case = PascalCase
tools-snake-case = snake_case
tools-kebab-case = kebab-case
tools-constant-case = CONSTANT_CASE
tools-base64-encode = Enkode Base64
tools-base64-decode = Dekode Base64
tools-url-encode = Enkode URL
tools-url-decode = Dekode URL
tools-timestamp-utc = Konversi Stempel Waktu (UTC)
tools-timestamp-local = Konversi Stempel Waktu (Lokal)
tools-uuid-insert = Sisipkan UUID
tools-base64-error = Base64 tidak valid: karakter tak terduga pada posisi { $position }
tools-base64-not-text = Base64 yang didekode bukan teks UTF-8 yang valid
tools-url-error = Pengodean persen tidak valid pada posisi { $position }
tools-timestamp-error = Bukan stempel waktu Unix atau tanggal ISO 8601
tools-convert-partial = { $count ->
   *[other] { $count } pilihan tidak dapat dikonversi; tidak ada yang berubah
}
tools-too-large = Pilihan terlalu besar untuk dikonversi (batas 10 MB)
tools-timestamp-done = Dikonversi menggunakan { $zone }
tools-zone-local = waktu lokal (UTC{ $offset })
tools-to-lf = Ubah Akhir Baris ke LF
tools-to-crlf = Ubah Akhir Baris ke CRLF
tools-indent-default = Gunakan Indentasi Bawaan
tools-indent-spaces = Indentasi dengan Spasi
tools-indent-tabs = Indentasi dengan Tab
tools-indent-width-2 = Lebar Tab: 2
tools-indent-width-4 = Lebar Tab: 4
tools-indent-width-8 = Lebar Tab: 8
tools-indent-to-spaces = Ubah Indentasi ke Spasi
tools-indent-to-tabs = Ubah Indentasi ke Tab
tools-indent-settings = Pengaturan Indentasi…
tools-choose-language = Pilih Bahasa Sintaks…
tools-json-valid = JSON valid
tools-done = Selesai. Urungkan akan membatalkannya.
tools-no-change = Tidak ada yang perlu diubah
tools-json-error = JSON tidak valid pada baris { $line }, kolom { $column }: { $reason }
json-reason-unterminated-string = string tidak ditutup
json-reason-invalid-u-escape = escape \u tidak valid
json-reason-invalid-escape = escape tidak valid
json-reason-control-character-in-string = karakter kontrol dalam string
json-reason-invalid-number = angka tidak valid
json-reason-unexpected-character = karakter tak terduga
json-reason-unexpected-content-after-the-value = konten tak terduga setelah nilai
json-reason-unexpected-comma = koma tak terduga
json-reason-expected-a-string-key = diharapkan kunci string
json-reason-expected = diharapkan ':'
json-reason-expected-or-a-closing-bracket = diharapkan ',' atau kurung tutup
json-reason-expected-a-value = diharapkan sebuah nilai
json-reason-empty-document = dokumen kosong
json-reason-unexpected-end-of-input = akhir input tak terduga
json-reason-too-deeply-nested-to-format = terlalu bersarang dalam untuk diformat
tools-compare = Bandingkan Dengan…
compare-need-two = Buka tab lain untuk dibandingkan.
compare-pick-placeholder = Bandingkan { $name } dengan
compare-count = { $count ->
    [0] Tidak ada perbedaan
   *[other] { $count } perubahan
    }
compare-to-left = Salin perubahan ini ke kiri
compare-to-right = Salin perubahan ini ke kanan
compare-stale = Sebuah dokumen berubah selama perbandingan. Perbandingan telah diperbarui; coba lagi.
view-structured = Tampilan Terstruktur (CSV, JSON, XML, YAML)
csv-delimiter = Pemisah
csv-delimiter-comma = Koma
csv-delimiter-semicolon = Titik koma
csv-delimiter-tab = Tab
csv-delimiter-pipe = Garis tegak
csv-rows = { $count ->
   *[other] { $count } baris
    }
csv-unterminated = Tanda kutip tidak ditutup mulai baris { $line }
csv-truncated = Menampilkan 200.000 baris pertama
csv-edit-cell = Edit sel
csv-insert-row-below = Sisipkan baris di bawah
csv-delete-row = Hapus baris
csv-read-only = Berkas hanya-baca: kisi tidak dapat diedit
json-more = … { $count } lagi
json-edit-value = Edit nilai
json-rename-key = Ganti nama kunci
json-add-after = Tambah sesudahnya
json-add-inside = Tambah di dalam
json-delete-node = Hapus
json-read-only = Berkas hanya-baca: pohon tidak dapat diedit
json-invalid-value = Bukan nilai JSON yang valid
json-duplicate-key = Objek sudah memiliki kunci dengan nama ini
xml-edit-value = Edit nilai
xml-edit-text = Edit teks
xml-rename = Ganti nama
xml-add-attribute = Tambah atribut
xml-add-child = Tambah elemen anak
xml-add-after = Tambah sesudahnya
xml-delete = Hapus
xml-invalid-name = Bukan nama XML yang valid
xml-duplicate-attribute = Elemen sudah memiliki atribut dengan nama ini
xml-not-well-formed = Perubahan ini akan membuat XML tidak valid
yaml-not-preserved = Perubahan ini akan mengubah bagian lain dari YAML
yaml-key-too-long = Kunci paling banyak 1024 karakter
yaml-read-only-flow = Gaya flow (ditulis di dalam kurung) belum dapat diedit di pohon
yaml-read-only-anchor = Nilai dengan anchor (&) tidak dapat diedit di pohon
yaml-read-only-tag = Nilai dengan tag (!) tidak dapat diedit di pohon
yaml-read-only-alias = Alias (*) tidak dapat diedit di pohon
yaml-read-only-block-scalar = Blok teks (| atau >) belum dapat diedit di pohon
yaml-read-only-complex-key = Kunci kompleks tidak dapat diedit di pohon
yaml-read-only-document = Hanya dokumen pertama yang dapat diedit di pohon
yaml-read-only-layout = Entri ini berbagi baris dengan konten lain, jadi tidak dapat diubah di sini
yaml-read-only-only-child = Satu-satunya entri tidak dapat dihapus
dialog-open-link-title = Buka tautan ini di browser web Anda?
button-open = Buka
link-blocked = Jenis tautan ini tidak dibuka demi keamanan.
link-not-found = Berkas yang ditautkan tidak ditemukan: { $target }
enc-windows-1252 = Eropa Barat
enc-iso-8859-15 = Eropa Barat
enc-windows-1250 = Eropa Tengah
enc-iso-8859-2 = Eropa Tengah
enc-windows-1251 = Sirilik
enc-koi8-r = Sirilik
enc-windows-1253 = Yunani
enc-windows-1254 = Turki
enc-windows-1255 = Ibrani
enc-windows-1256 = Arab
enc-windows-1257 = Baltik
enc-windows-874 = Thai
enc-shift_jis = Jepang
enc-euc-jp = Jepang
enc-gb18030 = Tionghoa, Sederhana
enc-big5 = Tionghoa, Tradisional
enc-euc-kr = Korea
file-reopen-encoding = Buka Ulang dengan Enkode…
file-save-encoding = Simpan dengan Enkode…
encoding-reopen-title = Buka Ulang dengan Enkode
encoding-save-title = Simpan dengan Enkode
encoding-not-exact = Enkode ini tidak dapat membuka berkas tanpa mengubahnya: { $reason }
encoding-unencodable = “{ $character }” tidak dapat disimpan sebagai { $encoding }. Pilih enkode lain atau ubah teksnya; tidak ada yang ditulis.
encoding-save-first = Simpan atau urungkan perubahan Anda sebelum membuka ulang dengan enkode lain.
image-remote = Gambar jarak jauh tidak dimuat.
image-blocked = Hanya gambar di folder dokumen ini yang ditampilkan.
image-unsupported = Format gambar tidak didukung.
image-too-large = Gambar terlalu besar untuk ditampilkan.
image-unreadable = Gambar tidak dapat dibaca.
settings-theme-high-contrast = Kontras tinggi gelap
settings-theme-high-contrast-light = Kontras tinggi terang
view-fold = Lipat
view-unfold = Buka Lipatan
view-unfold-all = Buka Semua Lipatan
settings-shortcuts = Pintasan keyboard
settings-keymap-preset = Prasetel
settings-keymap-default = Text³
settings-keymap-notepadpp = Notepad++
settings-shortcut-change = Ubah
settings-shortcut-reset = Atur Ulang
settings-shortcut-press = Tekan pintasan… (Esc untuk batal)
settings-shortcut-moved = Pintasan dipindahkan dari:
edit-find-in-folder = Cari di Folder…
folder-search-placeholder = Cari di folder
folder-search-ignored = Cari di berkas yang diabaikan
folder-search-ignored-detail = Juga mencari di semua yang disebut .gitignore dan folder build seperti target. Berkas tersembunyi tetap dilewati.
folder-search-ignored-count = Item diabaikan yang tidak dicari: { $count }
folder-search-run = Cari
folder-search-stop = Hentikan
folder-search-no-folder = Pilih folder
folder-search-summary = { $count ->
   *[other] { $count } kecocokan
    } dalam { $files ->
   *[other] { $files } berkas
    }
app-check-updates = Periksa Pembaruan…
update-checking = Memeriksa pembaruan…
update-up-to-date = Text³ { $version } adalah versi terbaru.
update-no-releases = Belum ada rilis Text³ yang diterbitkan.
update-failed = Tidak dapat memeriksa pembaruan: { $reason }
update-invalid = respons tak terduga
update-available-title = Text³ { $version } tersedia
update-available-body = Buka halaman unduhan untuk mendapatkannya. Text³ tidak mengunduh atau memasang apa pun dengan sendirinya.
update-open-page = Buka Halaman Unduhan
update-later = Nanti
settings-check-updates = Periksa pembaruan
settings-check-updates-detail = Menanyakan build terbaru di kanal ini ke github.com sekali sehari. Tidak ada data lain yang dikirim.
first-run-check-updates = Periksa pembaruan sekali sehari
first-run-check-updates-detail = Menanyakan rilis terbaru ke github.com. Tidak ada data lain yang dikirim. Anda dapat mengubahnya nanti di Pengaturan › Umum.
first-run-check-updates-nightly-detail = Memeriksa build nightly, yang dibuat dari setiap perubahan dan tidak diuji seperti rilis. Bertanya ke github.com sekali sehari. Tidak ada data lain yang dikirim. Anda dapat mengubahnya nanti di Pengaturan › Umum.
settings-updates-off = Mati
settings-updates-stable = Rilis stabil
settings-updates-nightly = Build nightly
settings-updates-nightly-detail = Build nightly dibuat dari setiap perubahan dan tidak diuji seperti rilis. Bertanya ke github.com sekali sehari. Tidak ada data lain yang dikirim.
update-status-available = Text³ { $version } tersedia
update-status-nightly = Build nightly yang lebih baru tersedia ({ $date })
update-nightly-title = Build nightly yang lebih baru tersedia
update-nightly-body = Dibuat pada { $date }. Buka halaman unduhan untuk mendapatkannya. Text³ tidak mengunduh atau memasang apa pun dengan sendirinya.
file-local-history = Riwayat Lokal…
menu-local-history = Riwayat Lokal
file-clear-history = Hapus Riwayat Lokal…
history-title = Riwayat lokal { $name }
history-open = Buka
history-restore = Pulihkan
history-empty = Belum ada versi tersimpan. Salinan disimpan setiap kali Anda menyimpan.
history-unreadable = Versi ini tidak dapat dibaca.
history-just-now = Baru saja
history-minutes-ago = { $count ->
   *[other] { $count } menit yang lalu
    }
history-hours-ago = { $count ->
   *[other] { $count } jam yang lalu
    }
history-days-ago = { $count ->
   *[other] { $count } hari yang lalu
    }
history-purge-title = Hapus semua riwayat lokal?
history-purge-body = Salinan tersimpan dari semua berkas dihapus dari komputer ini. Berkas Anda sendiri tidak diubah.
history-purge-confirm = Hapus Riwayat
history-purged = Riwayat lokal dihapus.
settings-local-history = Simpan riwayat lokal berkas yang disimpan
settings-local-history-detail = Menyimpan hingga 50 versi per berkas selama 30 hari, hanya di komputer ini.
file-open-log = Buka di Penampil Log…
log-lines = { $count ->
   *[other] { $count } baris
    }
log-indexing = Membaca… { $percent }%
log-matches = { $count ->
   *[other] { $count } baris yang cocok
    }
log-filter-hint = Saring baris
log-bad-pattern = Pola tidak valid
log-follow = Ikuti
log-opened-large = { $name } berukuran besar, jadi dibuka hanya-baca di penampil log.
tab-pin = Sematkan Tab
tab-unpin = Lepas Sematan Tab
edit-add-cursor-above = Tambah Kursor di Atas
edit-add-cursor-below = Tambah Kursor di Bawah
view-word-wrap = Bungkus Kata
view-check-spelling = Periksa Ejaan
menu-go-to = Pergi Ke
edit-next-spelling-error = Kesalahan Ejaan Berikutnya
edit-prev-spelling-error = Kesalahan Ejaan Sebelumnya
spell-no-suggestions = Tidak ada saran
spell-add = Tambahkan ke kamus
spell-ignore = Abaikan di dokumen ini
spell-no-errors = Tidak ada kesalahan ejaan.
spell-dictionary-add-failed = Kata tidak dapat ditambahkan: { $error }. Kata yang tersimpan tidak berubah. Periksa berkas kamus pribadi lalu coba lagi.
spell-search-paused = Masih mencari kesalahan ejaan. Tekan { $shortcut } lagi untuk melanjutkan.
spell-search-paused-no-shortcut = Masih mencari kesalahan ejaan. Pilih { $command } lagi untuk melanjutkan.
spell-misspelled = Salah eja: { $word }. Saran: { $suggestions }.
spell-misspelled-no-suggestions = Salah eja: { $word }. Tidak ada saran.
spell-needs-dictionary = Pemeriksa ejaan memerlukan kamus Hunspell. Pasang satu untuk bahasa Anda (misalnya hunspell-id).
spell-needs-windows-language = Pemeriksaan ejaan memerlukan bahasa Windows dengan ejaan. Tambahkan di Pengaturan › Waktu & bahasa › Bahasa & wilayah.
spell-unavailable = Pemeriksa ejaan belum tersedia di sistem ini.
settings-spelling-language = Bahasa ejaan
settings-spelling-match = Otomatis (bahasa Anda)
view-minimap = Peta Mini
view-invisible-characters = Karakter Tak Terlihat
status-invisibles-on = Karakter tak terlihat ditampilkan.
status-invisibles-off = Karakter tak terlihat disembunyikan.
view-indent-guides = Garis Indentasi
status-indent-guides-on = Garis indentasi ditampilkan.
status-indent-guides-off = Garis indentasi disembunyikan.
view-column-guide = Garis Kolom
status-wrap-on = Baris panjang kini dibungkus sesuai lebar jendela.
status-wrap-off = Baris panjang tidak lagi dibungkus.
settings-word-wrap = Bungkus baris panjang
settings-minimap = Tampilkan peta mini
settings-invisibles = Tampilkan karakter tak terlihat
settings-indent-guides = Tampilkan garis indentasi
settings-indent-guides-detail = Di file kode, konfigurasi, dan data.
settings-color-swatches = Tampilkan contoh warna
settings-column-guide = Tampilkan garis kolom
settings-guide-column = Kolom garis
settings-suggest-words = Sarankan kata saat mengetik kode
settings-suggest-words-detail = Menampilkan kata yang cocok dari tab yang terbuka dan kata kunci bahasa setelah tiga huruf. Di Markdown dan teks biasa, gunakan Lengkapi Kata di menu Edit.
settings-close-pairs = Tutup tanda kurung dan kutip otomatis
settings-close-pairs-detail = Di file kode, konfigurasi, dan data. Juga menutup tag HTML dan XML. Saat teks dipilih, tanda kurung atau kutip yang diketik akan mengapitnya.
settings-mark-word = Tandai kemunculan lain dari kata yang dipilih
edit-go-to-line = Ke Baris…
edit-go-to-heading = Ke Judul…
goto-line-hint = Baris atau baris:kolom
goto-line-note = { $count ->
   *[other] Dokumen ini memiliki { $count } baris.
    }
goto-line-invalid = Masukkan nomor baris, opsional diikuti :kolom.
goto-heading-hint = Ketik untuk menyaring judul
goto-heading-none = Dokumen ini tidak memiliki judul.
edit-goto-anything = Ke Mana Saja…
goto-anything-hint = Nama berkas, atau :baris, @simbol, #teks
goto-anything-line = Ke baris { $line }
goto-anything-open = terbuka
goto-anything-scanning = Mendaftar berkas di { $folder }…
goto-anything-scanned = Berkas di { $folder }: { $count }
goto-anything-ignored = Item diabaikan yang tidak ditampilkan: { $count }
goto-anything-limit = Hanya { $max } berkas pertama di { $folder } yang ditampilkan.
folder-search-no-access = Tidak ada akses ke { $folder }. Pilih folder agar dapat dicari.
folder-access-message = Pilih { $folder } untuk memberi Text³ akses ke berkasnya.
goto-anything-no-access = Tidak ada akses ke { $folder }. Pilih folder untuk menampilkan berkasnya.
folder-choose = Pilih Folder…
goto-anything-symbols-none = Tidak ada simbol di dokumen ini.
goto-anything-matches-none = Tidak ada kecocokan di dokumen ini.
format-xml = XML
format-yaml = YAML
tools-tree-error = { $format } tidak valid pada baris { $line }, kolom { $column }: { $reason }
edit-select-next-occurrence = Pilih Kemunculan Berikutnya
tools-record-macro = Mulai atau Hentikan Perekaman Makro
tools-play-macro = Putar Makro
macro-recording = Merekam makro
macro-recorded = { $count ->
   *[other] Makro direkam: { $count } langkah.
    }
tools-compare-saved = Bandingkan dengan Versi Tersimpan
tools-compare-clipboard = Bandingkan dengan Papan Klip
compare-saved-label = { $name } (di disk)
compare-clipboard-label = Papan Klip
compare-saved-failed = Tidak dapat membaca berkas tersimpan: { $reason }
compare-clipboard-empty = Papan klip tidak berisi teks untuk dibandingkan.
error-save-disk-full = { $name } tidak disimpan: disk penuh. Berkas di disk tidak berubah dan teks Anda masih ada di sini. Kosongkan sebagian ruang, atau gunakan Simpan Sebagai untuk menyimpannya di tempat lain.
error-save-permission = { $name } tidak disimpan: Anda tidak memiliki izin untuk menulis di lokasi tersebut. Berkas di disk tidak berubah. Gunakan Simpan Sebagai untuk menyimpannya di tempat lain.
error-save-read-only-volume = { $name } tidak disimpan: disk hanya-baca. Berkas di disk tidak berubah. Gunakan Simpan Sebagai untuk menyimpannya di tempat lain.
auto-save-refused = Tidak disimpan otomatis: { $reason }
auto-save-changed = berubah di disk
auto-save-read-only = hanya-baca
auto-save-disk-full = disk penuh
auto-save-permission = tidak ada izin menulis
auto-save-missing = tidak ada lagi di disk
auto-save-encoding = ada karakter yang tidak tersedia di { $encoding }
replace-preview-title = { $count ->
   *[other] Ganti { $count } kecocokan?
    }
replace-preview-confirm = { $count ->
   *[other] Ganti { $count }
    }
replace-preview-more = Hanya 200 baris pertama yang berubah yang ditampilkan.
replace-preview-stale = Dokumen telah berubah; tidak ada yang diganti. Jalankan Ganti Semua lagi.
encoding-detected = Dibuka sebagai { $encoding } (terdeteksi dari isi berkas).
encoding-suggested = Disarankan dari isi berkas: { $encoding }. Periksa pratinjau sebelum membuka.
app-about = Tentang Text³
menu-help = Bantuan
app-help = Bantuan Text³
app-keyboard-shortcuts = Pintasan Keyboard
app-report-problem = Laporkan Masalah
about-version = Versi { $version }
about-license = Bebas dan sumber terbuka di bawah Mozilla Public License 2.0.
about-ai = Dikembangkan dengan bantuan AI (Claude dari Anthropic) di bawah arahan pengelolanya.
about-notices = Komponen pihak ketiga beserta lisensinya tercantum dalam THIRD_PARTY_NOTICES, yang disertakan di setiap rilis.
about-source = Kode sumber dan laporan masalah di GitHub
about-privacy = Kebijakan privasi
about-sponsor = Sponsori Text³ di GitHub
about-support = Text³ gratis, berfungsi offline, dan tanpa iklan atau pelacakan. Pengembangannya didanai lewat sponsor.
about-support-store = Text³ gratis dan berfungsi offline, tanpa iklan atau pelacakan.
about-star = Beri bintang Text³ di GitHub
support-title = Dukung Text³
support-sponsor = Sponsori di GitHub
support-star = Beri bintang di GitHub
support-thanks = Terima kasih telah menggunakan Text³.
support-done = Selesai
support-dont-show = Jangan tampilkan lagi
settings-support-note = Tampilkan catatan dukungan setelah pembaruan
support-link-hint = Membuka github.com di browser
tools-xml-validate = Validasi XML
tools-yaml-validate = Validasi YAML
tools-markup-valid = { $format } valid
file-open-recent = Buka Terbaru…
file-save-all = Simpan Semua
file-revert = Kembalikan ke Versi Tersimpan
recent-hint = Ketik untuk memfilter berkas terbaru
recent-none = Belum ada berkas terbaru.
revert-title = Buang perubahan pada { $name }?
revert-body = Berkas dimuat ulang dari disk. Perubahan yang belum disimpan akan hilang dan tidak dapat diurungkan.
revert-confirm = Buang dan Muat Ulang
revert-done = { $name } dimuat ulang dari disk.
status-saved-all = { $count ->
    [0] Tidak ada yang perlu disimpan.
   *[other] { $count } berkas disimpan.
    }
edit-toggle-comment = Alihkan Komentar Baris
edit-complete-word = Lengkapi Kata
menu-bookmarks = Penanda
edit-toggle-bookmark = Alihkan Penanda
edit-next-bookmark = Penanda Berikutnya
edit-prev-bookmark = Penanda Sebelumnya
edit-go-to-bookmark = Ke Penanda…
edit-clear-bookmarks = Hapus Penanda
bookmark-added = Penanda ditambahkan di baris { $line }.
bookmark-removed = Penanda dihapus dari baris { $line }.
bookmark-wrapped-first = Kembali ke penanda pertama.
bookmark-wrapped-last = Kembali ke penanda terakhir.
bookmark-none = Dokumen ini tidak memiliki penanda.
bookmark-cleared = Penanda dihapus.
bookmark-hint = Ketik untuk menyaring penanda
bookmark-line = Baris { $line }
menu-markdown = Markdown
edit-md-bold = Tebal
edit-md-italic = Miring
edit-md-code = Kode Sebaris
edit-md-link = Tautan
edit-md-heading = Judul
edit-md-bullet = Daftar Berpoin
edit-md-numbered = Daftar Bernomor
edit-md-task = Daftar Tugas
edit-md-quote = Kutipan
md-heading-level = Judul tingkat { $level }.
md-heading-removed = Judul dihapus.
edit-indent = Indentasi Baris
edit-outdent = Kurangi Indentasi Baris
comment-unsupported = Jenis file ini tidak memiliki komentar baris.
completion-list = Saran
completion-count = { $count ->
   *[other] { $count } saran
    }
completion-none = Tidak ada saran
tab-close-others = Tutup Tab Lain
tab-close-all = Tutup Semua Tab
file-copy-path = Salin Jalur File
file-reveal-macos = Tampilkan di Finder
file-reveal-windows = Tampilkan di File Explorer
file-reveal-other = Tampilkan di Pengelola File
status-path-copied = Jalur file disalin.
tabs-kept-unsaved = { $count ->
   *[other] { $count } tab dengan perubahan yang belum disimpan tetap dibuka.
    }
status-indent-tabs = Tab
status-indent-spaces = Spasi: { $count }
find-searching = Mencari…
compare-ignore-whitespace = Abaikan spasi
tools-compare-file = Bandingkan dengan Berkas…
compare-file-failed = Tidak dapat membandingkan dengan { $name }: { $reason }
cli-help =
    Penggunaan:
      text3 [BERKAS…]             buka berkas
      text3 BERKAS:12:5           buka berkas pada baris dan kolom
      text3 --wait BERKAS         tunggu hingga berkas ditutup
      text3 -                     buka keluaran program lain
      text3 --diff KIRI KANAN     bandingkan dua berkas berdampingan
      text3 --version             tampilkan versi
      text3 --help                tampilkan bantuan ini
    Gunakan -- sebelum nama berkas yang diawali tanda hubung.
input-too-large = Masukan lebih besar dari { $size } MB dan tidak dibuka.
input-unreadable = Masukan tidak dapat dibaca sebagai teks UTF-8 atau UTF-16.
cli-unknown-option = Opsi tidak dikenal { $option }.
cli-diff-needs-two = --diff memerlukan dua berkas: text3 --diff KIRI KANAN
window-move-tab-left = Pindahkan Tab ke Kiri
window-move-tab-right = Pindahkan Tab ke Kanan
edit-skip-occurrence = Lewati ke Kemunculan Berikutnya
edit-insert-at-cursors = Sisipkan Teks atau Angka…
insert-at-cursors-hint = Teks, atau angka seperti 1, 10+5, 001, 0x0A
insert-at-cursors-empty = Ketik teks, atau angka awal dengan +langkah atau -langkah opsional. Mulai dengan apostrof untuk menyisipkan angka sebagai teks.
insert-at-cursors-numbers = Menyisipkan { $values } di { $count ->
        [one] 1 kursor
       *[other] { $count } kursor
    }
insert-at-cursors-text = Menyisipkan “{ $text }” di { $count ->
        [one] 1 kursor
       *[other] { $count } kursor
    }
insert-at-cursors-below-zero = Urutan turun di bawah 0 pada kursor { $n }. Gunakan langkah lebih kecil.
insert-at-cursors-too-large = Urutan terlalu besar pada kursor { $n }. Gunakan awal atau langkah lebih kecil.
insert-at-cursors-nothing = Tidak ada yang disisipkan.
tools-play-macro-times = Putar Makro Beberapa Kali…
macro-times-hint = Jumlah kali
macro-times-note = Dari 1 hingga { $max }
macro-times-invalid = Masukkan angka dari 1 hingga { $max }.
view-outline = Kerangka
view-distraction-free = Mode Bebas Gangguan
focus-mode-on = Mode bebas gangguan. Tekan Esc untuk keluar.
focus-mode-off = Mode bebas gangguan nonaktif
view-log-follow = Ikuti Log
view-compare-ignore-whitespace = Abaikan Spasi dalam Perbandingan
outline-empty = Tidak ada judul dalam dokumen ini.
outline-close = Tutup kerangka
folder-replace-placeholder = Ganti dengan
folder-replace-name = Ganti di folder dengan
folder-replace-run = Ganti di Berkas…
replace-files-title = Ganti { $count ->
   *[other] { $count } kecocokan
    } dalam { $files ->
   *[other] { $files } berkas
    }?
replace-files-body = Berkas yang terbuka di tab diubah di sana dan perubahannya dapat dibatalkan; simpan sendiri berkas tersebut. Berkas lain disimpan sekarang, dan isi sebelumnya disimpan di riwayat lokal jika fitur itu aktif. Berkas yang berubah di disk sementara itu akan dilewati.
replace-files-confirm = { $files ->
    [one] Ganti di { $files } berkas
   *[other] Ganti di { $files } berkas
}
replace-files-no-history = Riwayat lokal nonaktif, jadi berkas yang disimpan sekarang tidak dapat dipulihkan.
replace-files-done = { $count ->
   *[other] { $count } kecocokan diganti
    } dalam { $files ->
   *[other] { $files } berkas
    } ({ $open } terbuka di tab, belum disimpan).
replace-files-failed = { $failed ->
   *[other] { $failed } berkas tidak diubah; yang pertama:
    } { $first }
image-outside = Gambar ini berada di luar folder dokumen.
image-allow = Tampilkan gambar dari folder ini
cli-help-integration =
    Integrasi dengan pengelola berkas (hanya pengguna saat ini):
      text3 --register            tambahkan Text³ ke "Buka Dengan" (Linux, Windows)
      text3 --unregister          hapus lagi dari sana
      text3 --default-apps[=plain,markdown,code,data,web]
                                  jadikan Text³ aplikasi default untuk file ini
cli-registered = Text³ telah ditambahkan ke "Buka Dengan". { $place }
cli-unregistered = Text³ telah dihapus dari "Buka Dengan".
cli-register-failed = Integrasi pengelola berkas tidak dapat diubah: { $reason }
cli-register-macos = Di macOS tidak ada yang perlu didaftarkan: setelah Text³.app berada di folder Aplikasi, Finder akan menawarkannya di "Buka Dengan".
cli-register-store-windows = Versi Microsoft Store tidak perlu didaftarkan: Windows menawarkan Text³ di Buka dengan, dan aplikasi default dipilih di Pengaturan › Aplikasi › Aplikasi default.
cli-default-apps-set = Text³ kini membuka jenis file ini: { $types }
cli-default-apps-unknown = Grup jenis file tidak dikenal: { $group }. Grup yang dikenal: plain, markdown, code, data, web.
setup-title = Siapkan Text³
default-apps-title = Buka file dengan Text³
default-apps-body = Text³ dapat menjadi aplikasi yang membuka file ini saat Anda mengklik dua kali. Anda dapat mengubahnya nanti di Pengaturan › Umum.
default-apps-body-windows = Di Windows Anda memilih aplikasi default sendiri: Text³ membuka Pengaturan › Aplikasi default, tempat Anda memilih Text³ untuk setiap jenis file.
default-apps-unavailable = Salinan Text³ ini tidak dapat mengubah aplikasi default: ini adalah salinan portabel, atau di macOS tidak dijalankan dari Text³.app.
# Do not translate xdg-mime and xdg-utils (program and package names).
default-apps-unavailable-xdg = Text³ tidak dapat mengubah aplikasi default: program xdg-mime tidak ada. Pasang paket xdg-utils, lalu buka jendela ini lagi.
default-apps-stopped = Tugas latar belakang berhenti.
default-apps-plain = Teks dan log
default-apps-markdown = Markdown
default-apps-code = Kode sumber dan skrip
default-apps-data = Data dan konfigurasi
default-apps-web = Halaman web dan gaya
default-apps-is-default = sudah Text³
default-apps-apply = Jadikan Text³ default
default-apps-open-settings = Buka Pengaturan Windows
default-apps-not-now = Nanti saja
default-apps-close = Tutup
window-close = Tutup
default-apps-done = Text³ kini membuka jenis file yang dipilih.
default-apps-settings-opened = Pengaturan Windows terbuka: pilih Text³ untuk jenis file yang harus dibukanya.
default-apps-failed = Aplikasi default tidak dapat diubah: { $reason }
settings-default-apps = Aplikasi default
settings-default-apps-button = Pilih jenis file…
settings-tab-general = Umum
settings-tab-editor = Editor
settings-tab-appearance = Tampilan
settings-shortcut-search = Cari perintah atau tombol
settings-font = Font
settings-font-default = Monospace bawaan
settings-font-filter = Saring font
settings-font-none = Tidak ada font yang cocok
settings-font-count = { $count } font
settings-font-loading = Mencari font yang terpasang…
settings-font-missing = Font { $font } tidak ditemukan; menggunakan font bawaan.
language-auto = Deteksi Otomatis
language-choose = Pilih bahasa sintaks untuk tab ini
tools-xml-format = Format XML
tools-save-macro = Simpan Makro…
tools-play-saved-macro = Putar Makro Tersimpan…
tools-delete-saved-macro = Hapus Makro Tersimpan…
macro-save-hint = Nama makro
macro-save-note = Makro tersimpan dengan nama yang sama akan diganti.
macro-save-empty = Tidak ada yang disimpan: rekam makro terlebih dahulu.
macro-saved = Makro disimpan: { $name }
macro-deleted = Makro dihapus: { $name }
macro-name-invalid = Masukkan nama 1 hingga { $max } karakter dalam satu baris.
macro-save-too-large = Makro ini terlalu panjang untuk disimpan.
macro-save-full = Paling banyak { $max } makro dapat disimpan. Hapus salah satu terlebih dahulu.
macro-save-failed = Tidak dapat menyimpan makro: { $error }
macro-saved-hint = Ketik untuk memfilter makro tersimpan
macro-saved-none = Belum ada makro tersimpan.
settings-shortcut-import-npp = Impor dari Notepad++…
settings-shortcut-import-npp-hint = Pilih shortcuts.xml dari Notepad++. Di Windows, berkas ini ada di %AppData%\Notepad++\shortcuts.xml.
settings-shortcut-import-npp-done = Diimpor dari Notepad++: { $imported }. Dilewati: { $skipped }. Konflik tersisa: { $conflicts }.
settings-shortcut-import-npp-failed = Tidak dapat mengimpor { $name }: { $reason }
settings-shortcut-import-npp-too-large = Berkas lebih besar dari 1 MiB.
settings-shortcut-import-npp-invalid = Berkas bukan shortcuts.xml Notepad++ yang valid.
view-split-right = Pisahkan ke Kanan
view-split-down = Pisahkan ke Bawah
view-close-pane = Tutup Panel
view-focus-next-pane = Fokus ke Panel Berikutnya
view-focus-prev-pane = Fokus ke Panel Sebelumnya
view-focus-next-region = Fokus ke Wilayah Berikutnya
view-focus-prev-region = Fokus ke Wilayah Sebelumnya
status-pane-limit = Batas panel tercapai (maksimal { $max }).
a11y-csv-grid = Tabel CSV
a11y-log-lines = Baris log
a11y-grid-cell = Baris { $row }, kolom { $column }: { $name }
a11y-grid-cell-plain = Baris { $row }, kolom { $column }
a11y-grid-column-header = Judul kolom { $column }
a11y-grid-row-header = Baris { $row }
a11y-edit-field = Mengedit: { $item }
a11y-json-tree = Pohon JSON
a11y-xml-tree = Pohon XML
a11y-yaml-tree = Pohon YAML
a11y-tree-item = Tingkat { $level }
a11y-tree-item-expanded = Tingkat { $level }, diperluas
a11y-tree-item-collapsed = Tingkat { $level }, diciutkan
a11y-tree-object = Objek, entri: { $count }
a11y-tree-list = Daftar, item: { $count }
a11y-tree-element = Elemen { $name }
a11y-tree-attribute = Atribut { $name }
a11y-tree-text = Teks
a11y-pane = Panel { $pane } dari { $count }: { $name }
a11y-pane-active = Panel { $pane } dari { $count }: { $name }, aktif
a11y-pane-editor = Editor teks, panel { $pane } dari { $count }: { $name }
a11y-mermaid-flowchart = Diagram alir. Simpul: { $nodes }, tautan: { $links }.
a11y-mermaid-sequence = Diagram urutan. Peserta: { $participants }, pesan: { $messages }.
a11y-mermaid-state = Diagram status. Status: { $states }, transisi: { $transitions }.
a11y-mermaid-class = Diagram kelas. Kelas: { $classes }, relasi: { $relations }.
a11y-mermaid-er = Diagram relasi entitas. Entitas: { $entities }, relasi: { $relations }.
a11y-mermaid-gantt = Diagram Gantt, { $title }. Bagian: { $sections }, tugas: { $tasks }, dari { $start } sampai { $end }.
a11y-mermaid-gantt-untitled = Diagram Gantt. Bagian: { $sections }, tugas: { $tasks }, dari { $start } sampai { $end }.
preview-mermaid-gantt-excludes = Hari yang dikecualikan diabaikan; durasi dihitung dalam hari kalender.
a11y-mermaid-pie = Diagram lingkaran, { $title }. { $list }.
a11y-mermaid-pie-untitled = Diagram lingkaran. { $list }.
a11y-mermaid-journey = Perjalanan pengguna, { $title }. Bagian: { $sections }, tugas: { $tasks }.
a11y-mermaid-journey-untitled = Perjalanan pengguna. Bagian: { $sections }, tugas: { $tasks }.
preview-mermaid-journey-score = { $score }/5
a11y-mermaid-timeline = Linimasa, { $title }. Periode: { $periods }, peristiwa: { $events }.
a11y-mermaid-timeline-untitled = Linimasa. Periode: { $periods }, peristiwa: { $events }.
a11y-mermaid-mindmap = Peta pikiran, { $root }. Gagasan: { $ideas }.
a11y-mermaid-quadrant = Diagram kuadran, { $title }. Titik: { $list }.
a11y-mermaid-quadrant-untitled = Diagram kuadran. Titik: { $list }.
preview-mermaid-pie-ignored = Irisan dengan nilai nol atau negatif tidak ditampilkan.
a11y-task-empty = Tugas kosong
a11y-shortcut-change = Ubah pintasan untuk { $command }
a11y-shortcut-change-current = Ubah pintasan untuk { $command }, saat ini { $keys }
a11y-shortcut-reset = Atur ulang pintasan untuk { $command }
status-line-ending-choose = Ubah akhir baris berkas ini
status-encoding-choose = Buka ulang atau simpan dengan pengodean lain
status-indent-choose = Ubah indentasi file ini
status-position-choose = Ke baris
a11y-settings-sections = Bagian pengaturan
a11y-tab-strip = Berkas terbuka
a11y-tab-unsaved = { $name }, ada perubahan yang belum disimpan
a11y-tab-log = { $name }, penampil log, hanya baca
a11y-tab-compare = { $left } dibandingkan dengan { $right }
migration-copied = Pengaturan dan data dari versi sebelumnya telah disalin ke Text³. Folder lama tidak diubah.

# Character and word count (status bar)
# How one thousand is written with digit grouping: the characters between
# 1 and 000 separate groups of three digits.
number-thousand = 1{ "." }000
count-status = Karakter: { $chars } · Kata: { $words }
count-status-selection = Karakter: { $chars } dari { $total-chars } · Kata: { $words } dari { $total-words }
count-choose = Jumlah karakter, kata, baris, dan byte
count-a11y-pending = Karakter dan kata: belum dihitung. Buka untuk menghitung.
count-heading-selection = Pilihan
count-heading-document = Dokumen
count-characters = Karakter
count-characters-no-spaces = Karakter (tanpa spasi)
count-words = Kata
count-lines = Baris
count-bytes = Byte ({ $encoding })
count-unencodable = Beberapa karakter tidak dapat disimpan sebagai { $encoding }.
count-counting = Menghitung…
settings-show-counts = Tampilkan jumlah karakter dan kata di bilah status
view-folder-sidebar = Bilah Sisi Folder
file-open-folder = Buka Folder…
view-reveal-in-sidebar = Tampilkan File Aktif di Bilah Sisi
sidebar-refresh = Segarkan
sidebar-close = Tutup bilah sisi folder
sidebar-name = Bilah sisi folder: { $folder }
sidebar-name-empty = Bilah sisi folder
sidebar-empty-title = Tidak ada folder yang dibuka
sidebar-empty-body = Buka folder untuk melihat filenya di sini.
sidebar-loading = Memuat…
sidebar-more = { $count ->
    [one] … dan 1 lagi
   *[other] … dan { $count } lagi
    }
sidebar-failed = Folder ini tidak dapat dibaca: { $reason }
sidebar-open = Buka
sidebar-open-other-pane = Buka di Panel Lain
sidebar-new-file = File Baru
sidebar-new-folder = Folder Baru
sidebar-rename = Ganti Nama
sidebar-trash = Pindahkan ke Tempat Sampah
sidebar-name-field = Nama
sidebar-trashed = { $name } dipindahkan ke { $bin }
sidebar-bin-macos = Tempat Sampah
sidebar-bin-windows = Recycle Bin
sidebar-bin-other = Tempat Sampah
sidebar-trash-title = Pindahkan { $name } ke { $bin }?
sidebar-trash-body = Item di dalamnya: { $count }. Anda dapat memulihkannya dari { $bin }.
sidebar-err-exists = { $name } sudah ada di sini.
sidebar-err-invalid = Nama tidak boleh kosong atau berisi \ : * ? { "\"" } < > |.
sidebar-err-outside = Itu berada di luar folder yang terbuka.
sidebar-err-rename = Tidak dapat mengganti nama { $name }: { $reason }. Tidak ada yang diubah.
sidebar-err-create = Tidak dapat membuat { $name }: { $reason }. Tidak ada yang diubah.
sidebar-err-trash = { $name } tidak dapat dipindahkan ke { $bin }: { $reason }. Tidak dihapus.
sidebar-renamed = Diganti nama: { $name }
sidebar-created = Dibuat: { $name }
file-rename = Ganti Nama File
goto-anything-no-folder = Simpan file atau buka folder untuk menampilkan filenya.

language-open-folder = Buka Folder Definisi Bahasa
language-folder-failed = Folder definisi bahasa tidak dapat dibuka: { $reason }
language-loaded = Bahasa “{ $name }” dimuat.
language-error-line = { $file }, baris { $line }: { $reason }
language-error-format = diharapkan kunci = nilai
language-error-key = kunci tidak dikenal “{ $key }”
language-error-value = “{ $key }” memiliki nilai yang tidak diizinkan
language-error-limit = “{ $key }” memiliki lebih dari { $max } entri
language-error-name = { $file }: nama tidak ada atau sudah dipakai bahasa lain
language-error-size = { $file } lebih besar dari { $max } KB
language-error-read = { $file } tidak dapat dibaca: { $reason }
language-error-encoding = { $file } bukan teks UTF-8
language-error-too-many = { $file } tidak dibaca: hanya { $max } file bahasa pertama yang dibaca
language-error-skipped = { $error }. File ini tidak dimuat; bahasa lain tetap berfungsi. Perbaiki lalu simpan lagi.

language-pick-hint = Ketik untuk memfilter bahasa sintaks
theme-error-line = { $file }, baris { $line }: { $reason }
theme-error-format = diharapkan kunci = nilai
theme-error-key = kunci tidak dikenal “{ $key }”
theme-error-color = “{ $key }” bukan warna #RRGGBB
theme-error-style = “{ $key }” setelah warna hanya boleh bold, italic atau underline
theme-error-name = { $file }: nama tidak ada
theme-error-size = { $file } lebih besar dari { $max } KB
theme-error-encoding = { $file } bukan teks UTF-8
theme-error-read = { $file } tidak dapat dibaca: { $reason }
theme-error-too-many = { $file } tidak dibaca: hanya { $max } file tema pertama yang dibaca
theme-error-kept = { $error }. Tema mempertahankan tampilan saat ini; perbaiki file lalu simpan lagi.
theme-file-missing = File tema hilang atau kosong. Tema mempertahankan tampilan saat ini; pulihkan file lalu simpan.
theme-contrast-low = Kontras rendah: “{ $key }” pada “{ $background }” adalah { $ratio }:1. Disarankan minimal { $needed }:1.

file-print = Cetak…
file-export-pdf = Ekspor sebagai PDF…
print-line-numbers = Nomor baris
print-syntax-colors = Warna sintaksis
print-header-footer = Header dan footer
print-range = Teks yang dicetak
print-range-all = Semua teks
print-range-selection = Pilihan
print-markdown-label = Markdown:
print-markdown = Markdown
print-markdown-source = Sumber
print-markdown-preview = Pratinjau
print-page-of = Halaman { $page } dari { $pages }
print-preparing = Menyiapkan { $name } untuk dicetak
print-failed = { $name } tidak dicetak. Teks Anda tidak berubah.
print-quit-waiting = Text³ akan keluar setelah { $name } dikirim ke printer. Keluar lagi untuk keluar sekarang.
print-quit-waiting-export = Text³ akan keluar setelah { $pdf } disimpan. Keluar lagi untuk keluar sekarang tanpanya.
pdf-export-title = Ekspor sebagai PDF
pdf-export-button = Ekspor
pdf-export-selection = Hanya pilihan
pdf-exporting = Mengekspor { $pdf }. Tekan Esc untuk berhenti.
pdf-exported = { $pdf } diekspor
pdf-export-failed = { $pdf } tidak disimpan: { $reason }. Teks Anda tidak berubah. Pilih tempat lain lalu coba lagi.
pdf-export-tab-closed = { $pdf } tidak diekspor: tabnya telah ditutup.
pdf-reason-denied = Anda tidak boleh menyimpan di folder itu
pdf-reason-full = disk penuh
pdf-reason-no-printer = printer “Microsoft Print to PDF” dinonaktifkan di Fitur Windows atau tidak terpasang
pdf-reason-printer = printer “Microsoft Print to PDF” melaporkan masalah pada tugas
pdf-reason-other = sistem tidak dapat menulis PDF
pdf-reason-open = file itu terbuka di Text³
pdf-export-in-use = { $pdf } sedang dipakai aplikasi lain, jadi tidak diganti. PDF baru adalah { $kept }.
pdf-export-appeared = File bernama { $pdf } muncul selama ekspor, jadi tidak diganti. PDF baru adalah { $kept }.
goto-anything-moved = Pintasan ini sekarang mencetak. Ke Mana Saja ada di { $shortcut }.
macos-local-network-usage = Memungkinkan dialog cetak menemukan printer di jaringan lokal Anda. Text³ tidak menggunakannya untuk hal lain.

# Toolbar (#548)
view-toolbar = Bilah Alat
menu-show = Tampilkan
settings-tab-toolbar = Bilah alat
settings-toolbar-show = Tampilkan bilah alat
settings-toolbar-items = Item bilah alat
settings-toolbar-move-up = Pindah ke Atas
settings-toolbar-move-down = Pindah ke Bawah
settings-toolbar-remove = Hapus
settings-toolbar-add-command = Tambah Perintah…
settings-toolbar-add-separator = Tambah Pemisah
settings-toolbar-reset = Atur Ulang ke Bawaan
settings-toolbar-hint = Perintah ditambahkan setelah item yang dipilih. Seret item untuk mengubah urutan.
settings-toolbar-separator = Pemisah
settings-toolbar-empty = Bilah alat tidak memiliki item. Tambahkan perintah, atau atur ulang ke bawaan.
settings-toolbar-moved = { $command }, posisi { $position } dari { $count }
toolbar-customize = Sesuaikan Bilah Alat…
toolbar-hide = Sembunyikan Bilah Alat
toolbar-remove-item = Hapus dari Bilah Alat
toolbar-more = Perintah bilah alat lainnya
a11y-toolbar = Bilah alat
palette-add-to-toolbar = Pilih perintah untuk ditambahkan ke bilah alat
palette-on-toolbar = Di bilah alat

# Toolbar appearance (#780)
toolbar-display = Tampilkan
toolbar-icons-only = Ikon saja
toolbar-icons-text = Ikon dan teks
toolbar-text-only = Teks saja
toolbar-icon-size = Ukuran ikon
toolbar-icon-small = Kecil
toolbar-icon-large = Besar
toolbar-change-icon = Ubah ikon…
toolbar-reset-icon = Atur ulang ikon

# Change marks against the committed version (#466)
tools-compare-committed = Bandingkan dengan Versi Commit
compare-committed-label = Versi commit
edit-next-change = Perubahan Berikutnya
edit-prev-change = Perubahan Sebelumnya
edit-stage-change = Stage Perubahan
edit-discard-change = Buang Perubahan
change-staged = Perubahan { $index } dari { $total } di-stage.
change-staged-unsaved = Perubahan { $index } dari { $total } di-stage dari teks di editor (belum disimpan).
change-discarded = Perubahan { $index } dari { $total } dibuang.
change-already-staged = Perubahan { $index } sudah di-stage.
change-none-here = Tidak ada perubahan di posisi kursor.
change-err-no-git = Git tidak ditemukan. Tidak ada yang diubah.
change-err-locked = Git sedang sibuk dengan operasi lain (index.lock). Coba lagi sebentar lagi.
change-err-conflict = File ini memiliki konflik merge. Selesaikan dulu.
change-err-failed = Perubahan tidak dapat di-stage: { $reason }. Teks Anda tidak berubah.
change-err-encoding = Hanya file UTF-8 yang dapat di-stage. Tidak ada yang diubah.
settings-change-marks = Tandai baris yang berubah di margin
change-added = Perubahan { $index } dari { $total }, { $count ->
    [1] baris { $first }
   *[other] baris { $first } sampai { $last }
    }, ditambahkan
change-changed = Perubahan { $index } dari { $total }, { $count ->
    [1] baris { $first }
   *[other] baris { $first } sampai { $last }
    }, diubah
change-deleted = Perubahan { $index } dari { $total }, dihapus sebelum baris { $line }
change-deleted-end = Perubahan { $index } dari { $total }, dihapus di akhir
change-none = Tidak ada perubahan sejak commit terakhir.
change-not-committed = Berkas ini tidak memiliki versi commit.
change-too-large = Berkas terlalu besar untuk tanda perubahan.
compare-committed-unavailable = Tidak dapat memulai pembacaan versi yang di-commit.
change-tip-added = Baris ditambahkan
change-tip-changed = Baris diubah
change-tip-deleted = Baris dihapus di atas
settings-keymode = Mode tombol
settings-keymode-standard = Standar
settings-keymode-vim = Vim
view-vim-mode = Tombol Vim
vim-mode-normal = NORMAL
vim-mode-insert = SISIP
vim-mode-visual = VISUAL
vim-mode-visual-line = BARIS VISUAL
vim-announce-normal = Mode normal
vim-announce-insert = Mode sisip
vim-announce-visual = Mode visual
vim-announce-visual-line = Mode baris visual
vim-too-large = Jumlah itu akan menghasilkan terlalu banyak teks. Tidak ada yang diubah.
vim-label-search = Cari
vim-label-search-back = Cari mundur
vim-label-command = Baris perintah
vim-not-found = Pola tidak ditemukan: { $pattern }
vim-no-search = Tidak ada pencarian sebelumnya
vim-not-a-command = Bukan perintah Text³: { $text }

# Extension packages, data only (#942). A package is a folder in the
# extensions folder; “package” and “extension” mean that, not a software
# update or a spelling dictionary.
extensions-open-folder = Buka folder ekstensi
extensions-folder-failed = Folder ekstensi tidak dapat dibuka: { $reason }
menu-extensions = Ekstensi
extensions-install-folder = Pasang Ekstensi dari Folder…
extensions-install-file = Pasang Ekstensi dari Berkas…
extensions-file-filter = Arsip ekstensi
extensions-manage = Kelola Ekstensi…
extensions-use = Gunakan ekstensi
extensions-none = Tidak ada ekstensi yang terpasang.
extension-not-loaded = Tidak dimuat: { $reason }
extension-remove = Hapus…
extension-remove-name = Hapus “{ $name }”…
extension-install-title = Pasang “{ $name }”?
extension-replace-title = Ganti “{ $name }”?
extension-install-version = Versi { $version }
extension-install-author = Pembuat: { $author }
extension-install-description = Deskripsi: { $description }
extension-install-contents = Bahasa: { $languages }, tema: { $themes }, resep: { $recipes }
extension-install-data-only = Isinya hanya data. Tidak ada kode yang dijalankan.
extension-install-hash = SHA-256
extension-replace-installed = Terpasang: versi { $version }
extension-replace-new = Baru: versi { $version }
extension-replace-note = Berkas yang terpasang akan dihapus.
extension-replace-unreadable = Versi yang terpasang tidak dapat dibaca.
extension-install-confirm = Pasang
extension-replace-confirm = Ganti
extension-installed = Ekstensi terpasang: { $name }
extension-preparing = Memeriksa ekstensi…
extension-same = Ekstensi ini sudah terpasang.
extension-install-failed = Tidak dipasang: { $reason }. Tidak ada yang diubah.
extension-error-archive = arsip rusak atau tidak dapat dibaca
extension-error-entry = “{ $file }” memiliki jalur yang tidak diizinkan
extension-error-duplicate = “{ $file }” muncul dua kali
extension-error-archive-size = isi arsip terlalu besar setelah diekstrak
extension-error-write = berkas tidak dapat ditulis
extension-error-changed = ekstensi yang terpasang berubah setelah dialog ditampilkan
extension-error-read = berkas tidak dapat dibaca
extension-what-mb = MB
extension-error-package = { $package }: { $reason }
extension-error-manifest = package.toml tidak ada atau tidak valid
extension-error-id = nama folder hanya boleh memakai a-z, 0-9, dan “-”, paling banyak 32 karakter
extension-error-file-id = nama berkas hanya boleh memakai a-z, 0-9, dan “-”, paling banyak 32 karakter
extension-error-limit = lebih dari { $max } { $what }
extension-what-packages = paket
extension-what-files = berkas
extension-error-link = “{ $file }” adalah tautan; tautan tidak diikuti
extension-error-recipe = { $file } bukan teks UTF-8 berukuran paling besar { $max } KB
extension-error-clash = “{ $name }” sudah dipakai; yang ini tidak dimuat
extension-error-claimed = “{ $name }” memakai jenis berkas yang sudah ditangani bahasa bawaan; yang ini tidak dimuat
extension-error-more = dan { $count } masalah lagi
extension-what-recipe-mb = MB berkas resep

settings-icons = Ikon
settings-icons-default = Text³ (bawaan)
icon-pack-error-size = Paket ikon “{ $name }” lebih besar dari { $max } KB; ikon bawaan digunakan
icon-pack-error-encoding = Paket ikon “{ $name }” bukan teks UTF-8; ikon bawaan digunakan
icon-pack-error-read = Paket ikon “{ $name }” tidak dapat dibaca: { $reason }
icon-pack-skipped = Paket ikon “{ $name }”: { $count } tidak dipakai, ikon bawaan digambar sebagai gantinya. Masalah pertama di baris { $line }: { $reason }
icon-pack-why-syntax = tidak dipahami
icon-pack-why-range = angka di luar -2 sampai 18 (jari-jari lingkaran 0,1 sampai 10)
icon-pack-why-size = terlalu banyak segmen atau titik
icon-pack-why-duplicate = ikon didefinisikan dua kali
icon-pack-why-many = hanya 200 ikon pertama yang dibaca

# Recipes (#956)
menu-recipes = Resep
tools-run-recipe = Jalankan Resep…
tools-open-recipes-folder = Buka Folder Resep
recipe-palette-entry = Resep: { $name }
recipe-pick-hint = Pilih resep untuk dijalankan
recipe-pick-none = Belum ada resep. Taruh berkas .t3recipe.json di folder resep (Alat › Resep › Buka Folder Resep).
recipe-error-step-failed = Langkah { $n } ({ $action }) tidak dapat dijalankan: { $reason }. Teks Anda tidak diubah.
recipe-error-unknown-step = Resep ini memakai tindakan yang tidak dimiliki Text³ ({ $id }). Resep tidak dijalankan.
recipe-error-invalid = Berkas resep ini tidak valid. Teks Anda tidak diubah.
recipe-cancelled = Resep dibatalkan. Teks Anda tidak diubah.
recipe-done = Resep selesai. Langkah: { $count }. Urungkan mengembalikannya.
recipe-stale = Teks berubah saat resep berjalan. Teks Anda tidak diubah.
recipe-reason-too-large = hasilnya lebih besar dari 64 MB
recipe-running = Menjalankan { $name }…
recipe-preview-title = Pratinjau: { $name }
recipe-preview-confirm = Terapkan Resep
recipe-folder-failed = Folder resep tidak dapat dibuka: { $reason }
recipe-loading = Mencari resep…
recipe-error-crashed = Resep berhenti tiba-tiba. Teks Anda tidak diubah.
recipe-example-tidy-lines = Rapikan baris
recipe-example-unique-sorted = Baris unik terurut
recipe-example-base64-json = Dekode Base64 menjadi JSON terbaca
recipe-example-json-url = Perkecil JSON untuk URL
recipe-example-spaces-lf = Spasi dan LF
recipe-example-label = { $name } (contoh)
tools-copy-example-recipe = Salin Resep Contoh…
recipe-copy-hint = Pilih contoh untuk disalin
recipe-copied = Disalin ke resep Anda: { $name }
recipe-copy-failed = Contoh tidak dapat disalin: { $reason }
tools-save-recipe = Simpan Tindakan Terakhir sebagai Resep…
recipe-save-hint = Nama resep
recipe-save-note = Langkah: { $steps }. Resep Anda dengan nama yang sama akan diganti.
recipe-save-empty = Tidak ada yang disimpan. Gunakan dulu tindakan dari Alat, misalnya Urutkan Baris.
recipe-save-too-long = Paling banyak { $max } tindakan dapat disimpan. Tidak ada yang disimpan.
recipe-save-full = Paling banyak { $max } resep dapat disimpan. Hapus salah satu terlebih dahulu.
recipe-saved = Resep disimpan: { $name }
recipe-save-failed = Resep tidak dapat disimpan: { $reason }
tools-new-recipe = Resep Baru…
tools-edit-recipe = Edit Resep…
recipe-editor-title = Editor Resep
recipe-edit-hint = Pilih resep untuk diedit
recipe-steps = Langkah
recipe-add-step = Tambah Langkah…
recipe-no-steps = Belum ada langkah. Tambahkan langkah.
recipe-step-remove-empty = Hapus Baris Kosong
recipe-step-reverse = Balik Urutan Baris
recipe-name-taken = Resep dengan nama ini sudah ada.
settings-editor-example-recipes = Tampilkan resep contoh
