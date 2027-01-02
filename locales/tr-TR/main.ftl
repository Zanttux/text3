# Machine translation by Claude (AI); review by a native speaker required before release.
app-name = Text³
menu-file = Dosya
file-open = Aç…
file-save = Kaydet
status-tabs = { $count ->
    [one] Bir sekme
   *[other] { $count } sekme
    }
error-open = { $name } açılamadı.
menu-edit = Düzen
file-new = Yeni Sekme
file-save-as = Farklı Kaydet…
edit-undo = Geri Al
edit-redo = Yinele
edit-select-all = Tümünü Seç
untitled = Adsız
window-title = { $dirty ->
    [yes] ● { $name } — Text³
   *[no] { $name } — Text³
    }
status-position = Sat { $line }, Süt { $column }
status-selections = { $count ->
    [one] 1 seçim
   *[other] { $count } seçim
    }
status-saved = { $name } kaydedildi
encoding-utf8 = UTF-8
encoding-utf8-bom = UTF-8 (BOM ile)
encoding-utf16le = UTF-16 LE
encoding-utf16be = UTF-16 BE
line-ending-lf = LF
line-ending-crlf = CRLF
line-ending-cr = CR
line-ending-mixed = Karışık satır sonları
editor-accessible-name = Metin düzenleyici
button-save = Kaydet
button-dont-save = Kaydetme
button-cancel = İptal
button-apply = Uygula
button-ok = Tamam
button-overwrite = Üzerine Yaz
button-save-as = Farklı Kaydet…
dialog-unsaved-title = { $name } dosyasındaki değişiklikler kaydedilsin mi?
dialog-unsaved-body = Kaydetmezseniz değişiklikleriniz kaybolacak.
dialog-conflict-title = { $name } diskte değişti
dialog-conflict-body = Siz açtıktan sonra başka bir program bu dosyayı değiştirdi. Üzerine yazmak bu değişiklikleri siler.
dialog-readonly-title = { $name } salt okunur
dialog-readonly-body = Bunun yerine farklı bir adla bir kopya kaydedin.
error-open-encoding = { $name } UTF-8 veya UTF-16 metin değil. Açılmadı, bu nedenle içeriği değişmedi. Kodlamasını seçmek için Dosya > Kodlamayla Yeniden Aç komutunu kullanın.
error-save = { $name } kaydedilemedi: { $reason }
menu-window = Pencere
edit-cut = Kes
edit-copy = Kopyala
edit-paste = Yapıştır
app-quit = Text³ Uygulamasından Çık
app-hide = Text³ Uygulamasını Gizle
app-hide-others = Diğerlerini Gizle
app-show-all = Tümünü Göster
window-minimize = Simge Durumuna Küçült
window-zoom = Yakınlaştır
status-recovered = Önceki oturumdaki kaydedilmemiş değişiklikler geri yüklendi
status-recovery-failed = Kurtarma kopyası kaydedilemedi: { $reason }
status-hot-exit-failed = Kaydedilmemiş değişiklikler bir sonraki başlatmaya kadar saklanamadı ({ $reason }); bunun yerine sorulacak.
status-hot-exit-too-large = { $name } bir sonraki başlatmaya kadar saklanamayacak kadar büyük; bunun yerine sorulacak.
end-session-saving = Kaydedilmemiş değişiklikler bir sonraki açılış için korunuyor
quit-waiting-unsaved = Text³, kaydedilmemiş değişiklikleriniz bir sonraki açılış için korunduğunda kapanacak.
quit-waiting-history = Text³, { $name } yerel geçmişe alındığında kapanacak. Hemen kapatmak için yeniden çıkın.
quit-waiting-history-clear = Text³, yerel geçmiş temizlendiğinde kapanacak. Hemen kapatmak için yeniden çıkın.
status-restored-changed = Kaydedilmemiş değişiklikleriniz saklandıktan sonra { $name } diskte değişti. Metniniz sekmede; dosyaya dokunulmadı.
status-restored-missing = { $name } artık diskte yok. Kaydedilmemiş metni sekmede duruyor; kaydetmek dosyayı yeniden oluşturur.
edit-duplicate-line = Satırı Çoğalt
edit-delete-line = Satırı Sil
edit-join-lines = Satırları Birleştir
edit-move-line-up = Satırı Yukarı Taşı
edit-move-line-down = Satırı Aşağı Taşı
file-close-tab = Sekmeyi Kapat
file-reopen-tab = Kapatılan Sekmeyi Yeniden Aç
window-next-tab = Sonraki Sekme
window-prev-tab = Önceki Sekme
tab-close = Sekmeyi kapat
tab-missing-on-disk = Diskte bulunamadı
tab-read-only = Salt okunur
# Tooltip and accessible name of the arrow buttons at the left of the tab row.
# They scroll the row; they do not switch to another tab.
tabs-scroll-left = Sekmeleri sola kaydır
tabs-scroll-right = Sekmeleri sağa kaydır
edit-find = Bul…
edit-find-next = Sonrakini Bul
edit-find-prev = Öncekini Bul
edit-replace = Değiştir…
find-placeholder = Bul
replace-placeholder = Şununla değiştir
find-match-case = Büyük/küçük harf eşleştir
find-whole-word = Tam sözcük
find-regex = Normal ifade
find-no-results = Sonuç yok
find-count = { $total ->
    [one] 1 eşleşme
   *[other] { $total } eşleşme
    }
find-count-current = { $current } / { $total }
find-prev = Önceki eşleşme
find-next = Sonraki eşleşme
find-close = Aramayı kapat
folder-close = Klasör aramasını kapat
replace-one = Değiştir
replace-all = Tümünü Değiştir
status-replaced = { $count ->
    [one] 1 eşleşme değiştirildi
   *[other] { $count } eşleşme değiştirildi
    }
language-plain = Düz Metin
menu-view = Görünüm
app-settings = Ayarlar…
menu-zoom = Yakınlaştırma
view-zoom-in = Yakınlaştır
view-zoom-out = Uzaklaştır
view-zoom-reset = Gerçek Boyut
settings-title = Ayarlar
settings-font-size = Yazı tipi boyutu
settings-font-size-value = { $size } pt
settings-tab-width = Tab genişliği
settings-insert-spaces = Tab tuşuna basıldığında boşluk ekle
settings-theme = Tema
settings-theme-system = Sistemle aynı
settings-theme-system-detail = Sistemin açık, koyu ve yüksek karşıtlık ayarlarını izler.
settings-theme-open-folder = Tema Klasörünü Aç
settings-theme-import = Tema içe aktar…
settings-theme-import-hint = Bir TextMate .tmTheme dosyası veya VS Code renk teması (.json) seçin. Tema klasöründe bir kez .theme dosyasına dönüştürülür.
settings-theme-import-done = { $file } olarak içe aktarıldı. Renkler: { $colours }. Kullanılmayan ayarlar: { $dropped }.
settings-theme-import-failed = { $name } içe aktarılamadı: { $reason }
settings-theme-import-too-large = Dosya 1 MiB'den büyük.
settings-theme-import-invalid = Dosya ne TextMate .tmTheme ne de VS Code renk teması.
settings-theme-import-no-colours = Temada Text³'ün kullanabileceği renk yok.
settings-theme-import-no-folder = Ayarlar klasörü yok.
# Settings › Appearance check box. The arrows scroll the row of open-file tabs sideways.
settings-tab-scroll-arrows = Sekmeleri kaydırmak için okları göster
settings-tab-scroll-arrows-detail = Tüm sekmeler sığmadığında oklar sekmelerin solunda görünür.
settings-theme-folder-failed = Tema klasörü açılamadı: { $reason }
settings-theme-light = Açık
settings-theme-dark = Koyu
settings-restore-session = Önceki oturumdaki dosyaları yeniden aç
settings-hot-exit = Çıkışta kaydedilmemiş değişiklikleri hatırla
settings-hot-exit-detail = Kaydedilmemiş her sekme için sorulmadan çıkın. Kaydedilmemiş ve adsız sekmeler, önceki oturumdaki dosyaları yeniden açma kapalı olsa bile bir sonraki başlatmada metinleriyle birlikte geri gelir. Tek bir sekmeyi kapatmak yine sorar.
settings-auto-save = Dosyaları otomatik kaydet
settings-auto-save-detail = Zaten adı olan bir dosyayı, sekmesinden veya pencereden ayrıldığınızda ve yazmaya kısa bir ara verdiğinizde kaydeder. Diskte değişen bir dosyanın yerine asla yazılmaz.
settings-language = Dil
settings-language-system = Sistemle aynı
settings-language-note = Dil değişiklikleri Text³ yeniden başlatıldıktan sonra uygulanır.
settings-save-failed = Ayarlar kaydedilemedi: { $reason }
tools-export-settings = Ayarları Dışa Aktar…
tools-import-settings = Ayarları İçe Aktar…
settings-file-filter = Text³ ayarları
settings-exported = Ayarlar dışa aktarıldı.
settings-exported-macros = Ayarlar dışa aktarıldı. Makrolar, kaydedilirken yazılan metni içerir.
settings-export-failed = Ayarlar dışa aktarılmadı: { $reason }
settings-import-failed = Ayarlar içe aktarılmadı: { $reason }
settings-import-other = dosya hasarlı veya dışa aktarılmış bir ayar dosyası değil
settings-import-newer = dosya Text³’ün daha yeni bir sürümünden dışa aktarılmış
settings-import-macros-full = çok fazla makro olurdu
settings-import-same = Bu ayarlar zaten kullanılıyor.
settings-import-title = Ayarlar içe aktarılsın mı?
settings-import-button = İçe Aktar
settings-import-changes = Değişecek ayarlar: { $count }
settings-import-change = { $name }: { $old } → { $new }
settings-import-more = ve { $count } tane daha
settings-import-shortcuts = Değişecek kısayollar: { $count }
settings-import-themes = Temalar: { $added } eklenecek, { $replaced } değiştirilecek
settings-import-languages = Diller: { $added } eklenecek, { $replaced } değiştirilecek
settings-import-recipes = Tarifler: { $added } eklenecek, { $replaced } değiştirilecek
settings-import-macros = Makrolar: { $added } eklenecek, { $replaced } değiştirilecek
settings-import-note = Hiçbir şey silinmez. Yalnızca veri içerir. Kod çalıştırılmaz.
settings-import-backup = Şimdiki ayarlar önce { $file } olarak kaydedilir. Geri dönmek için o dosyayı içe aktarın. Eklenen öğeler kalır.
settings-import-no-backup = şimdiki ayarlar önce kaydedilemedi: { $reason }
settings-import-left = { $reason }. Şimdiden değişenler: { $items }
settings-imported = Ayarlar içe aktarıldı.
settings-value-on = Açık
settings-value-off = Kapalı
view-command-palette = Komut Paleti…
palette-placeholder = Bir komut yazın
view-markdown-source = Markdown Kaynağı
view-markdown-split = Markdown Kaynağı ve Önizleme
view-markdown-preview = Markdown Önizleme
preview-too-large = Bu belge önizleme için çok büyük.
preview-mermaid-unsupported-type = Diyagram türü desteklenmiyor; kaynak gösteriliyor.
preview-mermaid-unsupported-syntax = Diyagram çizilemeyen bir sözdizimi kullanıyor; kaynak gösteriliyor.
preview-mermaid-too-large = Diyagram çizilemeyecek kadar büyük; kaynak gösteriliyor.
menu-tools = Araçlar
menu-encoding = Kodlama
menu-format = Biçimlendir ve Doğrula
menu-clean-lines = Satırları Sırala ve Temizle
menu-case = Büyük/Küçük Harf Dönüştür
menu-convert = Dönüştür
menu-line-endings = Satır Sonları
menu-indentation = Girinti
menu-compare = Karşılaştır
menu-macros = Makrolar
menu-folding = Katlama
menu-panes = Bölmeler
menu-lines = Satırlar
menu-cursors = Çoklu İmleç
menu-record-macro = Makro Kaydet
menu-stop-macro = Makro Kaydını Durdur
menu-line-ending-lf = LF (Unix/macOS)
menu-line-ending-crlf = CRLF (Windows)
tools-json-validate = JSON'u Doğrula
tools-json-format = JSON'u Biçimlendir
tools-json-minify = JSON'u Küçült
tools-sort-lines = Satırları Sırala
tools-sort-lines-desc = Satırları Azalan Sırada Sırala
tools-sort-lines-natural = Satırları Doğal Düzende Sırala
tools-sort-lines-ignoring-case = Satırları Büyük/Küçük Harf Ayırmadan Sırala
tools-unique-lines = Yinelenen Satırları Kaldır
tools-trim-trailing = Sondaki Boşlukları Kırp
tools-upper-case = Büyük Harf
tools-lower-case = Küçük Harf
tools-title-case = Baş Harfler Büyük
# The next five are written in the style they name, in every language.
tools-camel-case = camelCase
tools-pascal-case = PascalCase
tools-snake-case = snake_case
tools-kebab-case = kebab-case
tools-constant-case = CONSTANT_CASE
tools-base64-encode = Base64 Kodla
tools-base64-decode = Base64 Çöz
tools-url-encode = URL Kodla
tools-url-decode = URL Çöz
tools-timestamp-utc = Zaman Damgasını Dönüştür (UTC)
tools-timestamp-local = Zaman Damgasını Dönüştür (Yerel)
tools-uuid-insert = UUID Ekle
tools-base64-error = Geçersiz Base64: { $position }. konumda beklenmeyen karakter
tools-base64-not-text = Çözülen Base64 geçerli UTF-8 metni değil
tools-url-error = { $position }. konumda geçersiz yüzde kodlaması
tools-timestamp-error = Unix zaman damgası veya ISO 8601 tarihi değil
tools-convert-partial = { $count ->
    [one] 1 seçim dönüştürülemedi; hiçbir şey değişmedi
   *[other] { $count } seçim dönüştürülemedi; hiçbir şey değişmedi
}
tools-too-large = Seçim dönüştürmek için çok büyük (sınır 10 MB)
tools-timestamp-done = { $zone } kullanılarak dönüştürüldü
tools-zone-local = yerel saat (UTC{ $offset })
tools-to-lf = Satır Sonlarını LF'ye Dönüştür
tools-to-crlf = Satır Sonlarını CRLF'ye Dönüştür
tools-indent-default = Varsayılan girintiyi kullan
tools-indent-spaces = Boşluklarla girinti
tools-indent-tabs = Sekmelerle girinti
tools-indent-width-2 = Sekme genişliği: 2
tools-indent-width-4 = Sekme genişliği: 4
tools-indent-width-8 = Sekme genişliği: 8
tools-indent-to-spaces = Girintiyi boşluklara dönüştür
tools-indent-to-tabs = Girintiyi sekmelere dönüştür
tools-indent-settings = Girinti ayarları…
tools-choose-language = Söz Dizimi Dilini Seç…
tools-open-link = Bağlantıyı Aç…
tools-json-valid = JSON geçerli
tools-done = Tamamlandı. Geri Al ile geri alınabilir.
tools-no-change = Değiştirilecek bir şey yok
tools-json-error = Satır { $line }, sütun { $column } konumunda geçersiz JSON: { $reason }
json-reason-unterminated-string = sonlandırılmamış dize
json-reason-invalid-u-escape = geçersiz \u kaçış dizisi
json-reason-invalid-escape = geçersiz kaçış dizisi
json-reason-control-character-in-string = dizede denetim karakteri
json-reason-invalid-number = geçersiz sayı
json-reason-unexpected-character = beklenmeyen karakter
json-reason-unexpected-content-after-the-value = değerden sonra beklenmeyen içerik
json-reason-unexpected-comma = beklenmeyen virgül
json-reason-expected-a-string-key = dize anahtarı bekleniyordu
json-reason-expected = ':' bekleniyordu
json-reason-expected-or-a-closing-bracket = ',' veya kapanış ayracı bekleniyordu
json-reason-expected-a-value = değer bekleniyordu
json-reason-empty-document = boş belge
json-reason-unexpected-end-of-input = beklenmeyen giriş sonu
json-reason-too-deeply-nested-to-format = biçimlendirilemeyecek kadar derin iç içe
tools-compare = Şununla Karşılaştır…
compare-need-two = Karşılaştırmak için başka bir sekme açın.
compare-pick-placeholder = { $name } şununla karşılaştır
compare-count = { $count ->
    [0] Fark yok
    [one] 1 değişiklik
   *[other] { $count } değişiklik
    }
compare-to-left = Bu değişikliği sola kopyala
compare-to-right = Bu değişikliği sağa kopyala
compare-stale = Karşılaştırma sırasında bir belge değişti. Karşılaştırma yenilendi; yeniden deneyin.
view-structured = Yapılandırılmış Görünüm (CSV, JSON, XML, YAML)
csv-delimiter = Ayırıcı
csv-delimiter-comma = Virgül
csv-delimiter-semicolon = Noktalı virgül
csv-delimiter-tab = Sekme
csv-delimiter-pipe = Dikey çizgi
csv-rows = { $count ->
    [one] 1 satır
   *[other] { $count } satır
    }
csv-unterminated = { $line }. satırda başlayan tırnak kapatılmamış
csv-truncated = İlk 200.000 satır gösteriliyor
csv-edit-cell = Hücreyi düzenle
csv-insert-row-below = Alta satır ekle
csv-delete-row = Satırı sil
csv-read-only = Salt okunur dosya: tablo düzenlenemez
json-more = … { $count } tane daha
json-edit-value = Değeri düzenle
json-rename-key = Anahtarı yeniden adlandır
json-add-after = Sonrasına ekle
json-add-inside = İçine ekle
json-delete-node = Sil
json-read-only = Salt okunur dosya: ağaç düzenlenemez
json-invalid-value = Geçerli bir JSON değeri değil
json-duplicate-key = Nesnede bu adda bir anahtar zaten var
xml-edit-value = Değeri düzenle
xml-edit-text = Metni düzenle
xml-rename = Yeniden adlandır
xml-add-attribute = Öznitelik ekle
xml-add-child = Alt öğe ekle
xml-add-after = Sonrasına ekle
xml-delete = Sil
xml-invalid-name = Geçerli bir XML adı değil
xml-duplicate-attribute = Öğede bu adda bir öznitelik zaten var
xml-not-well-formed = Bu değişiklik XML'i geçersiz kılar
yaml-not-preserved = Bu değişiklik YAML'ın başka bölümlerini de değiştirirdi
yaml-key-too-long = Bir anahtar en fazla 1024 karakter olabilir
yaml-read-only-flow = Akış stili (parantez içinde yazılan) henüz ağaçta düzenlenemez
yaml-read-only-anchor = Çapalı (&) değerler ağaçta düzenlenemez
yaml-read-only-tag = Etiketli (!) değerler ağaçta düzenlenemez
yaml-read-only-alias = Takma adlar (*) ağaçta düzenlenemez
yaml-read-only-block-scalar = Metin blokları (| veya >) henüz ağaçta düzenlenemez
yaml-read-only-complex-key = Karmaşık anahtarlar ağaçta düzenlenemez
yaml-read-only-document = Ağaçta yalnızca ilk belge düzenlenebilir
yaml-read-only-layout = Bu girdi satırlarını başka içerikle paylaşıyor, bu yüzden burada değiştirilemez
yaml-read-only-only-child = Tek girdi kaldırılamaz
dialog-open-link-title = Bu bağlantı web tarayıcınızda açılsın mı?
dialog-open-mail-title = Bu adres e-posta programınızda açılsın mı?
dialog-open-link-host = Gideceği yer: { $host }
button-open = Aç
link-blocked = Güvenlik nedeniyle bu tür bağlantılar açılmaz.
open-link-none = İmlecin olduğu yerde web veya e-posta adresi yok.
link-not-found = Bağlantılı dosya bulunamadı: { $target }
enc-windows-1252 = Batı Avrupa
enc-iso-8859-15 = Batı Avrupa
enc-windows-1250 = Orta Avrupa
enc-iso-8859-2 = Orta Avrupa
enc-windows-1251 = Kiril
enc-koi8-r = Kiril
enc-windows-1253 = Yunanca
enc-windows-1254 = Türkçe
enc-windows-1255 = İbranice
enc-windows-1256 = Arapça
enc-windows-1257 = Baltık
enc-windows-874 = Tayca
enc-shift_jis = Japonca
enc-euc-jp = Japonca
enc-gb18030 = Çince, Basitleştirilmiş
enc-big5 = Çince, Geleneksel
enc-euc-kr = Korece
file-reopen-encoding = Kodlamayla Yeniden Aç…
file-save-encoding = Kodlamayla Kaydet…
encoding-reopen-title = Kodlamayla Yeniden Aç
encoding-save-title = Kodlamayla Kaydet
encoding-not-exact = Bu kodlama dosyayı değiştirmeden açamaz: { $reason }
encoding-unencodable = “{ $character }” karakteri { $encoding } olarak kaydedilemez. Başka bir kodlama seçin veya metni değiştirin; hiçbir şey yazılmadı.
encoding-save-first = Başka bir kodlamayla yeniden açmadan önce değişikliklerinizi kaydedin veya geri alın.
image-remote = Uzak görüntüler yüklenmez.
image-blocked = Yalnızca bu belgenin klasöründeki görüntüler gösterilir.
image-unsupported = Desteklenmeyen görüntü biçimi.
image-too-large = Görüntü gösterilemeyecek kadar büyük.
image-unreadable = Görüntü okunamadı.
settings-theme-high-contrast = Yüksek karşıtlık, koyu
settings-theme-high-contrast-light = Yüksek karşıtlık, açık
view-fold = Daralt
view-unfold = Genişlet
view-unfold-all = Tümünü Genişlet
settings-shortcuts = Klavye kısayolları
settings-keymap-preset = Hazır ayar
settings-keymap-default = Text³
settings-keymap-notepadpp = Notepad++
settings-shortcut-change = Değiştir
settings-shortcut-reset = Sıfırla
settings-shortcut-press = Bir kısayola basın… (Esc iptal eder)
settings-shortcut-moved = Kısayol şuradan taşındı:
edit-find-in-folder = Klasörde Bul…
folder-search-placeholder = Klasörde bul
folder-search-ignored = Yok sayılan dosyalarda ara
folder-search-ignored-detail = .gitignore dosyasında belirtilenlerde ve target gibi derleme klasörlerinde de arar. Gizli dosyalar yine atlanır.
folder-search-ignored-count = Aranmayan yok sayılmış öğeler: { $count }
folder-search-run = Ara
folder-search-stop = Durdur
folder-search-no-folder = Klasör seç
folder-search-summary = { $count ->
    [one] 1 eşleşme
   *[other] { $count } eşleşme
    }, { $files ->
    [one] 1 dosyada
   *[other] { $files } dosyada
    }
app-check-updates = Güncellemeleri Denetle…
update-checking = Güncellemeler denetleniyor…
update-up-to-date = Text³ { $version } en yeni sürümdür.
update-no-releases = Henüz yayımlanmış bir Text³ sürümü yok.
update-failed = Güncellemeler denetlenemedi: { $reason }
update-invalid = beklenmeyen yanıt
update-available-title = Text³ { $version } kullanılabilir
update-available-body = Edinmek için indirme sayfasını açın. Text³ kendiliğinden hiçbir şey indirmez veya yüklemez.
update-open-page = İndirme Sayfasını Aç
update-later = Daha Sonra
settings-check-updates = Güncellemeleri denetle
settings-check-updates-detail = Bu kanaldaki en yeni derlemeyi günde bir kez github.com'a sorar. Başka hiçbir şey gönderilmez.
first-run-check-updates = Güncellemeleri günde bir kez denetle
first-run-check-updates-detail = En son sürümü github.com'a sorar. Başka hiçbir şey gönderilmez. Bunu daha sonra Ayarlar › Genel bölümünden değiştirebilirsiniz.
first-run-check-updates-nightly-detail = Her değişiklikten oluşturulan ve sürümler gibi test edilmeyen gecelik derlemeleri denetler. Günde bir kez github.com'a sorar. Başka hiçbir şey gönderilmez. Bunu daha sonra Ayarlar › Genel bölümünden değiştirebilirsiniz.
settings-updates-off = Kapalı
settings-updates-stable = Kararlı sürümler
settings-updates-nightly = Gecelik derlemeler
settings-updates-nightly-detail = Gecelik derlemeler her değişiklikten oluşturulur ve sürümler gibi test edilmez. Günde bir kez github.com'a sorar. Başka hiçbir şey gönderilmez.
update-status-available = Text³ { $version } kullanılabilir
update-status-nightly = Daha yeni bir gecelik derleme var ({ $date })
update-nightly-title = Daha yeni bir gecelik derleme var
update-nightly-body = Derleme tarihi: { $date }. Edinmek için indirme sayfasını açın. Text³ kendiliğinden hiçbir şey indirmez veya yüklemez.
file-local-history = Yerel Geçmiş…
menu-local-history = Yerel Geçmiş
file-clear-history = Yerel Geçmişi Temizle…
history-title = { $name } dosyasının yerel geçmişi
history-open = Aç
history-restore = Geri Yükle
history-empty = Henüz kaydedilmiş sürüm yok. Her kaydedişinizde bir kopya saklanır.
history-unreadable = Bu sürüm okunamadı.
history-just-now = Az önce
history-minutes-ago = { $count ->
    [one] 1 dakika önce
   *[other] { $count } dakika önce
    }
history-hours-ago = { $count ->
    [one] 1 saat önce
   *[other] { $count } saat önce
    }
history-days-ago = { $count ->
    [one] 1 gün önce
   *[other] { $count } gün önce
    }
history-purge-title = Tüm yerel geçmiş silinsin mi?
history-purge-body = Tüm dosyaların kaydedilmiş kopyaları bu bilgisayardan kaldırılır. Dosyalarınızın kendisi değiştirilmez.
history-purge-confirm = Geçmişi Sil
history-purged = Yerel geçmiş silindi.
settings-local-history = Kaydedilen dosyaların yerel geçmişini sakla
settings-local-history-detail = Dosya başına en fazla 50 sürümü 30 gün boyunca yalnızca bu bilgisayarda saklar.
file-open-log = Günlük Görüntüleyicide Aç…
log-lines = { $count ->
    [one] 1 satır
   *[other] { $count } satır
    }
log-indexing = Okunuyor… %{ $percent }
log-matches = { $count ->
    [one] 1 eşleşen satır
   *[other] { $count } eşleşen satır
    }
log-filter-hint = Satırları filtrele
log-bad-pattern = Geçersiz desen
log-follow = Takip Et
log-opened-large = { $name } büyük olduğu için günlük görüntüleyicide salt okunur olarak açıldı.
tab-pin = Sekmeyi Sabitle
tab-unpin = Sekmenin Sabitlemesini Kaldır
edit-add-cursor-above = Yukarıya İmleç Ekle
edit-add-cursor-below = Aşağıya İmleç Ekle
edit-add-cursors-to-line-ends = Satır Sonlarına İmleç Ekle
view-word-wrap = Sözcük Kaydırma
view-check-spelling = Yazımı Denetle
menu-go-to = Git
edit-next-spelling-error = Sonraki Yazım Hatası
edit-prev-spelling-error = Önceki Yazım Hatası
spell-no-suggestions = Öneri yok
spell-add = Sözlüğe ekle
spell-ignore = Bu belgede yok say
spell-no-errors = Yazım hatası yok.
spell-dictionary-add-failed = Sözcük eklenemedi: { $error }. Kaydedilmiş sözcükler değişmedi. Kişisel sözlük dosyasını kontrol edip yeniden deneyin.
spell-search-paused = Yazım hataları hâlâ aranıyor. Devam etmek için { $shortcut } tuşuna yeniden basın.
spell-search-paused-no-shortcut = Yazım hataları hâlâ aranıyor. Devam etmek için yeniden { $command } komutunu seçin.
spell-misspelled = Yanlış yazılmış: { $word }. Öneriler: { $suggestions }.
spell-misspelled-no-suggestions = Yanlış yazılmış: { $word }. Öneri yok.
spell-needs-dictionary = Yazım denetimi için bir Hunspell sözlüğü gerekir. Diliniz için bir sözlük kurun (örneğin hunspell-tr).
spell-needs-windows-language = Yazım denetimi, yazım desteği olan bir Windows dili gerektirir. Ayarlar › Saat ve dil › Dil ve bölge altından ekleyin.
spell-unavailable = Yazım denetimi bu sistemde henüz kullanılamıyor.
settings-spelling-language = Yazım dili
settings-spelling-match = Otomatik (dilleriniz)
view-minimap = Mini Harita
view-invisible-characters = Görünmez Karakterler
status-invisibles-on = Görünmez karakterler gösteriliyor.
status-invisibles-off = Görünmez karakterler gizlendi.
view-indent-guides = Girinti Kılavuzları
status-indent-guides-on = Girinti kılavuzları gösteriliyor.
status-indent-guides-off = Girinti kılavuzları gizlendi.
view-column-guide = Sütun Kılavuzu
status-wrap-on = Uzun satırlar artık pencere genişliğinde kaydırılıyor.
status-wrap-off = Uzun satırlar artık kaydırılmıyor.
settings-word-wrap = Uzun satırları kaydır
settings-minimap = Mini haritayı göster
settings-invisibles = Görünmez karakterleri göster
settings-indent-guides = Girinti kılavuzlarını göster
settings-indent-guides-detail = Kod, yapılandırma ve veri dosyalarında.
settings-color-swatches = Renk örneklerini göster
settings-column-guide = Sütun kılavuzunu göster
settings-guide-column = Kılavuz sütunu
settings-suggest-words = Kod yazarken sözcük öner
settings-suggest-words-detail = Üç harften sonra açık sekmelerinizdeki eşleşen sözcükleri ve dilin anahtar sözcüklerini gösterir. Markdown ve düz metinde Düzen menüsündeki Sözcüğü Tamamla komutunu kullanın.
settings-close-pairs = Ayraçları ve tırnakları otomatik kapat
settings-close-pairs-detail = Kod, yapılandırma ve veri dosyalarında. HTML ve XML etiketlerini de kapatır. Metin seçiliyken yazılan ayraç veya tırnak metni çevreler.
settings-mark-word = Seçili sözcüğün diğer yerlerini işaretle
edit-go-to-line = Satıra Git…
edit-go-to-heading = Başlığa Git…
edit-go-to-matching-bracket = Eşleşen paranteze git
edit-select-inside-brackets = Parantez içini seç
bracket-no-match = Eşleşen parantez bulunamadı.
goto-line-hint = Satır veya satır:sütun
goto-line-note = { $count ->
    [one] Belgede 1 satır var.
   *[other] Belgede { $count } satır var.
    }
goto-line-invalid = Bir satır numarası girin; isteğe bağlı olarak ardından :sütun ekleyin.
goto-heading-hint = Başlıkları filtrelemek için yazın
goto-heading-none = Bu belgede başlık yok.
edit-goto-anything = Herhangi Bir Yere Git…
goto-anything-hint = Dosya adı veya :satır, @sembol, #metin
goto-anything-line = { $line }. satıra git
goto-anything-open = açık
goto-anything-scanning = { $folder } içindeki dosyalar listeleniyor…
goto-anything-scanned = { $folder } içindeki dosyalar: { $count }
goto-anything-ignored = Listelenmeyen yok sayılmış öğeler: { $count }
goto-anything-limit = { $folder } içindeki yalnızca ilk { $max } dosya listelenir.
folder-search-no-access = { $folder } klasörüne erişim yok. Arama yapmak için klasörü seçin.
folder-access-message = Text³’ün dosyalarına erişebilmesi için { $folder } klasörünü seçin.
goto-anything-no-access = { $folder } klasörüne erişim yok. Dosyalarını listelemek için klasörü seçin.
folder-choose = Klasör Seç…
goto-anything-symbols-none = Bu belgede sembol yok.
goto-anything-matches-none = Bu belgede eşleşme yok.
format-xml = XML
format-yaml = YAML
tools-tree-error = Satır { $line }, sütun { $column } konumunda geçersiz { $format }: { $reason }
edit-select-next-occurrence = Sonraki Eşleşmeyi Seç
tools-record-macro = Makro Kaydını Başlat veya Durdur
tools-play-macro = Makroyu Oynat
macro-recording = Makro kaydediliyor
macro-recorded = { $count ->
    [one] Makro kaydedildi: 1 adım.
   *[other] Makro kaydedildi: { $count } adım.
    }
tools-compare-saved = Kaydedilmiş Sürümle Karşılaştır
tools-compare-clipboard = Panoyla Karşılaştır
compare-saved-label = { $name } (diskte)
compare-clipboard-label = Pano
compare-saved-failed = Kaydedilmiş dosya okunamadı: { $reason }
compare-clipboard-empty = Panoda karşılaştırılacak metin yok.
error-save-disk-full = { $name } kaydedilmedi: disk dolu. Diskteki dosya değişmedi ve metniniz hâlâ burada. Biraz yer açın veya başka bir yere kaydetmek için Farklı Kaydet'i kullanın.
error-save-permission = { $name } kaydedilmedi: oraya yazma izniniz yok. Diskteki dosya değişmedi. Başka bir yere kaydetmek için Farklı Kaydet'i kullanın.
error-save-read-only-volume = { $name } kaydedilmedi: disk salt okunur. Diskteki dosya değişmedi. Başka bir yere kaydetmek için Farklı Kaydet'i kullanın.
auto-save-refused = Otomatik kaydedilmedi: { $reason }
auto-save-changed = diskte değişti
auto-save-read-only = salt okunur
auto-save-disk-full = disk dolu
auto-save-permission = yazma izni yok
auto-save-missing = artık diskte değil
auto-save-encoding = bir karakter { $encoding } içinde yok
disk-reloaded = { $name } diskte değişti ve yeniden yüklendi. Geri Al ile geri alınabilir.
disk-changed = Diskte değişti
disk-unreadable = Diskten okunamadı
disk-gone = Artık diskte değil
disk-keep = Benim Sürümümü Koru
replace-preview-title = { $count ->
    [one] 1 eşleşme değiştirilsin mi?
   *[other] { $count } eşleşme değiştirilsin mi?
    }
replace-preview-confirm = { $count ->
    [one] 1 tanesini değiştir
   *[other] { $count } tanesini değiştir
    }
replace-preview-more = Yalnızca değişen ilk 200 satır gösteriliyor.
replace-preview-stale = Belge değişti; hiçbir şey değiştirilmedi. Tümünü Değiştir'i yeniden çalıştırın.
encoding-detected = { $encoding } olarak açıldı (dosya içeriğinden algılandı).
encoding-suggested = Dosya içeriğine göre önerilen: { $encoding }. Açmadan önce önizlemeyi kontrol edin.
app-about = Text³ Hakkında
menu-help = Yardım
app-help = Text³ Yardımı
app-keyboard-shortcuts = Klavye Kısayolları
app-report-problem = Sorun Bildir
about-version = Sürüm { $version }
about-license = Mozilla Public License 2.0 kapsamında özgür ve açık kaynaklıdır.
about-ai = Bakımcısının yönetiminde yapay zekâ desteğiyle (Anthropic’in Claude’u) geliştirilmektedir.
about-notices = Üçüncü taraf bileşenler ve lisansları, her sürüme dahil olan THIRD_PARTY_NOTICES dosyasında listelenmiştir.
about-source = GitHub’da kaynak kodu ve sorunlar
about-privacy = Gizlilik politikası
about-sponsor = Text³'e GitHub'da sponsor ol
about-support = Text³ ücretsizdir, çevrimdışı çalışır; reklam veya izleme içermez. Geliştirilmesi sponsorluklarla finanse edilir.
about-support-store = Text³ ücretsizdir ve çevrimdışı çalışır; reklam veya izleme içermez.
about-star = GitHub'da Text³'e yıldız verin
support-title = Text³'ü destekleyin
support-sponsor = GitHub'da sponsor ol
support-star = GitHub'da yıldız ver
support-thanks = Text³'ü kullandığınız için teşekkürler.
support-done = Bitti
support-dont-show = Bunu bir daha gösterme
settings-support-note = Güncellemelerden sonra destek notunu göster
support-link-hint = github.com'u tarayıcıda açar
# The optional support purchase of the store builds. "Support" means backing
# the project, not technical help; do not write "donate". $price is the
# store's own price text, such as "4.99 €".
app-support = Text³’ü Destekle…
support-once = Destek satın alımı tek seferlik bir ödemedir. İsteğe bağlıdır ve hiçbir şeyin kilidini açmaz.
support-buy = { $price } ile destekle
support-loading = Fiyatlar mağazadan alınıyor.
support-unreachable = Mağazaya ulaşılamadı.
support-retry = Yeniden dene
support-disabled = Bu aygıtta satın alımlar kapalı.
support-working = Mağaza bekleniyor.
support-pending = Onay bekleniyor.
support-failed = Satın alma gerçekleşmedi.
support-bought = Desteğiniz için teşekkürler.
tools-xml-validate = XML'i Doğrula
tools-yaml-validate = YAML'ı Doğrula
tools-markup-valid = { $format } geçerli
file-open-recent = Son Kullanılanı Aç…
file-save-all = Tümünü Kaydet
file-revert = Kaydedilmiş Sürüme Döndür
recent-hint = Son kullanılan dosyaları süzmek için yazın
recent-none = Henüz son kullanılan dosya yok.
revert-title = { $name } dosyasındaki değişiklikler atılsın mı?
revert-body = Dosya diskten yeniden yüklenir. Geri Al değişikliklerinizi geri getirir.
revert-confirm = At ve Yeniden Yükle
revert-done = { $name } diskten yeniden yüklendi.
status-saved-all = { $count ->
    [0] Kaydedilecek bir şey yok.
    [one] 1 dosya kaydedildi.
   *[other] { $count } dosya kaydedildi.
    }
edit-toggle-comment = Satır Yorumunu Aç/Kapat
edit-complete-word = Sözcüğü Tamamla
menu-bookmarks = Yer İmleri
edit-toggle-bookmark = Yer İmini Aç/Kapat
edit-next-bookmark = Sonraki Yer İmi
edit-prev-bookmark = Önceki Yer İmi
edit-go-to-bookmark = Yer İmine Git…
edit-clear-bookmarks = Yer İmlerini Temizle
bookmark-added = { $line }. satıra yer imi eklendi.
bookmark-removed = { $line }. satırdaki yer imi kaldırıldı.
bookmark-wrapped-first = İlk yer imine dönüldü.
bookmark-wrapped-last = Son yer imine dönüldü.
bookmark-none = Bu belgede yer imi yok.
bookmark-cleared = Yer imleri temizlendi.
bookmark-hint = Yer imlerini süzmek için yazın
bookmark-line = Satır { $line }
menu-markdown = Markdown
edit-md-bold = Kalın
edit-md-italic = İtalik
edit-md-code = Satır İçi Kod
edit-md-link = Bağlantı
edit-md-heading = Başlık
edit-md-bullet = Madde İşaretli Liste
edit-md-numbered = Numaralı Liste
edit-md-task = Görev Listesi
edit-md-quote = Alıntı
md-heading-level = { $level }. düzey başlık.
md-heading-removed = Başlık kaldırıldı.
edit-indent = Satırları Girintile
edit-outdent = Satır Girintisini Azalt
comment-unsupported = Bu dosya türünde satır yorumu yok.
completion-list = Öneriler
completion-count = { $count ->
    [one] Bir öneri
   *[other] { $count } öneri
    }
completion-none = Öneri yok
tab-close-others = Diğer Sekmeleri Kapat
tab-close-all = Tüm Sekmeleri Kapat
file-copy-path = Dosya Yolunu Kopyala
file-reveal-macos = Finder’da Göster
file-reveal-windows = Dosya Gezgini’nde Göster
file-reveal-other = Dosya Yöneticisinde Göster
status-path-copied = Dosya yolu kopyalandı.
tabs-kept-unsaved = { $count ->
    [one] Kaydedilmemiş değişiklikleri olan 1 sekme açık bırakıldı.
   *[other] Kaydedilmemiş değişiklikleri olan { $count } sekme açık bırakıldı.
    }
status-indent-tabs = Sekmeler
status-indent-spaces = Boşluklar: { $count }
find-searching = Aranıyor…
compare-ignore-whitespace = Boşlukları yok say
tools-compare-file = Dosyayla Karşılaştır…
compare-file-failed = { $name } ile karşılaştırılamadı: { $reason }
cli-help =
    Kullanım:
      text3 [DOSYA…]           dosyaları aç
      text3 DOSYA:12:5         dosyayı belirli bir satır ve sütunda aç
      text3 --wait DOSYA       dosyalar kapatılana kadar bekle
      text3 -                  başka bir programın çıktısını aç
      text3 --diff SOL SAĞ     iki dosyayı yan yana karşılaştır
      text3 --version          sürümü göster
      text3 --help             bu yardımı göster
    Tire ile başlayan dosya adlarından önce -- kullanın.
input-too-large = Girdi { $size } MB’tan büyük olduğu için açılmadı.
input-unreadable = Girdi UTF-8 veya UTF-16 metni olarak okunamadı.
cli-unknown-option = Bilinmeyen seçenek { $option }.
cli-diff-needs-two = --diff iki dosya gerektirir: text3 --diff SOL SAĞ
window-move-tab-left = Sekmeyi Sola Taşı
window-move-tab-right = Sekmeyi Sağa Taşı
edit-skip-occurrence = Sonraki Eşleşmeye Atla
edit-select-all-occurrences = Tüm Eşleşmeleri Seç
too-many-cursors = 10.000’den fazla imleç gerekirdi. Hiçbir şey seçilmedi.
no-word-at-cursor = İmlecin bulunduğu yerde sözcük yok.
edit-insert-at-cursors = Metin veya Sayı Ekle…
insert-at-cursors-hint = Metin ya da 1, 10+5, 001, 0x0A gibi sayılar
insert-at-cursors-empty = Metin yazın ya da isteğe bağlı +adım veya -adım ile bir başlangıç sayısı. Bir sayıyı metin olarak eklemek için kesme işaretiyle başlayın.
insert-at-cursors-numbers = { $count ->
        [one] 1 imleç
       *[other] { $count } imleç
    } konumuna { $values } ekler
insert-at-cursors-text = { $count ->
        [one] 1 imleç
       *[other] { $count } imleç
    } konumuna “{ $text }” ekler
insert-at-cursors-below-zero = Dizi { $n }. imleçte 0’ın altına iniyor. Daha küçük bir adım kullanın.
insert-at-cursors-too-large = Dizi { $n }. imleçte çok büyüyor. Daha küçük bir başlangıç veya adım kullanın.
insert-at-cursors-nothing = Hiçbir şey eklenmedi.
tools-play-macro-times = Makroyu Birden Çok Kez Oynat…
macro-times-hint = Tekrar sayısı
macro-times-note = 1 ile { $max } arası
macro-times-invalid = 1 ile { $max } arasında bir sayı girin.
view-outline = Ana Hat
view-distraction-free = Dikkat Dağıtmayan Mod
focus-mode-on = Dikkat dağıtmayan mod. Çıkmak için Esc’ye basın.
focus-mode-off = Dikkat dağıtmayan mod kapalı
view-log-follow = Günlüğü İzle
view-compare-ignore-whitespace = Karşılaştırmada Boşlukları Yoksay
outline-empty = Bu belgede başlık yok.
outline-close = Ana hattı kapat
folder-replace-placeholder = Şununla değiştir
folder-replace-name = Klasörde şununla değiştir
folder-replace-run = Dosyalarda Değiştir…
replace-files-title = { $files ->
    [one] 1 dosyadaki
   *[other] { $files } dosyadaki
    } { $count ->
    [one] 1 eşleşme
   *[other] { $count } eşleşme
    } değiştirilsin mi?
replace-files-body = Bir sekmede açık olan dosyalar orada değiştirilir ve değişiklik geri alınabilir; bunları kendiniz kaydedin. Diğer dosyalar şimdi kaydedilir ve önceki içerikleri, etkinse yerel geçmişte saklanır. Bu sırada diskte değişen bir dosya atlanır.
replace-files-confirm = { $files ->
    [one] { $files } dosyada değiştir
   *[other] { $files } dosyada değiştir
}
replace-files-no-history = Yerel geçmiş kapalı; şimdi kaydedilen dosyalar geri yüklenemez.
replace-files-done = { $files ->
    [one] 1 dosyada
   *[other] { $files } dosyada
    } { $count ->
    [one] 1 eşleşme
   *[other] { $count } eşleşme
    } değiştirildi (sekmelerde açık: { $open }, kaydedilmedi).
replace-files-failed = { $failed ->
    [one] 1 dosya değiştirilmedi:
   *[other] { $failed } dosya değiştirilmedi; ilki:
    } { $first }
image-outside = Bu görüntü belgenin klasörünün dışında.
image-allow = Bu klasördeki görüntüleri göster
cli-help-integration =
    Dosya yöneticisi tümleştirmesi (yalnızca geçerli kullanıcı):
      text3 --register            Text³ uygulamasını "Birlikte Aç" menüsüne ekle (Linux, Windows)
      text3 --unregister          yeniden kaldır
      text3 --default-apps[=plain,markdown,code,data,web]
                                  Text³ uygulamasını bu dosyalar için varsayılan yap
cli-registered = Text³ "Birlikte Aç" menüsüne eklendi. { $place }
cli-unregistered = Text³ "Birlikte Aç" menüsünden kaldırıldı.
cli-register-failed = Dosya yöneticisi tümleştirmesi değiştirilemedi: { $reason }
cli-register-macos = macOS'ta hiçbir şeyin kaydedilmesi gerekmez: Text³.app Uygulamalar klasörüne konduğunda Finder onu "Birlikte Aç" menüsünde sunar.
cli-register-store-windows = Microsoft Store sürümü kayıt gerektirmez: Windows, Text³'ü Birlikte aç menüsünde sunar; varsayılan uygulamaları Ayarlar › Uygulamalar › Varsayılan uygulamalar bölümünden seçersiniz.
cli-default-apps-set = Text³ artık bu dosya türlerini açıyor: { $types }
cli-default-apps-unknown = Bilinmeyen dosya türü grubu: { $group }. Bilinen gruplar: plain, markdown, code, data, web.
setup-title = Text³ Kurulumu
default-apps-title = Dosyaları Text³ ile aç
default-apps-body = Text³, bu dosyalara çift tıkladığınızda onları açan uygulama olabilir. Bunu daha sonra Ayarlar › Genel bölümünden değiştirebilirsiniz.
default-apps-body-windows = Windows'ta varsayılan uygulamaları kendiniz seçersiniz: Text³, Ayarlar › Varsayılan uygulamalar sayfasını açar; orada her dosya türü için Text³ uygulamasını seçersiniz.
default-apps-unavailable = Text³ uygulamasının bu kopyası varsayılan uygulamaları değiştiremez: taşınabilir bir kopyadır veya macOS'ta Text³.app üzerinden başlatılmamıştır.
# Do not translate xdg-mime and xdg-utils (program and package names).
default-apps-unavailable-xdg = Text³ varsayılan uygulamaları değiştiremiyor: xdg-mime programı eksik. xdg-utils paketini yükleyin, ardından bu pencereyi yeniden açın.
default-apps-stopped = Arka plan görevi durdu.
default-apps-plain = Metin ve günlükler
default-apps-markdown = Markdown
default-apps-code = Kaynak kod ve betikler
default-apps-data = Veri ve yapılandırma
default-apps-web = Web sayfaları ve stiller
default-apps-is-default = zaten Text³
default-apps-apply = Text³ uygulamasını varsayılan yap
default-apps-open-settings = Windows Ayarlarını aç
default-apps-not-now = Şimdi değil
default-apps-close = Kapat
window-close = Kapat
default-apps-done = Text³ artık seçilen dosya türlerini açıyor.
default-apps-settings-opened = Windows Ayarları açık: Text³ uygulamasının açması gereken dosya türleri için onu seçin.
default-apps-failed = Varsayılan uygulamalar değiştirilemedi: { $reason }
settings-default-apps = Varsayılan uygulamalar
settings-default-apps-button = Dosya türlerini seç…
settings-tab-general = Genel
settings-tab-editor = Düzenleyici
settings-tab-appearance = Görünüm
settings-shortcut-search = Komut veya tuş ara
settings-font = Yazı tipi
settings-font-default = Yerleşik eş aralıklı
settings-font-filter = Yazı tiplerini süz
settings-font-none = Eşleşen yazı tipi yok
settings-font-count = { $count ->
    [one] 1 yazı tipi
   *[other] { $count } yazı tipi
    }
settings-font-loading = Yüklü yazı tipleri aranıyor…
settings-font-missing = { $font } yazı tipi bulunamadı; yerleşik yazı tipi kullanılıyor.
language-auto = Otomatik Algıla
language-choose = Bu sekmenin söz dizimi dilini seçin
tools-xml-format = XML'i Biçimlendir
tools-save-macro = Makroyu Kaydet…
tools-play-saved-macro = Kayıtlı Makroyu Oynat…
tools-delete-saved-macro = Kayıtlı Makroyu Sil…
macro-save-hint = Makro adı
macro-save-note = Aynı adlı kayıtlı makro değiştirilir.
macro-save-empty = Kaydedilecek bir şey yok: önce bir makro kaydedin.
macro-saved = Makro kaydedildi: { $name }
macro-deleted = Makro silindi: { $name }
macro-name-invalid = Tek satırda 1 ile { $max } karakter arasında bir ad girin.
macro-save-too-large = Bu makro kaydedilemeyecek kadar uzun.
macro-save-full = En fazla { $max } makro kaydedilebilir. Önce birini silin.
macro-save-failed = Makrolar kaydedilemedi: { $error }
macro-saved-hint = Kayıtlı makroları süzmek için yazın
macro-saved-none = Henüz kayıtlı makro yok.
settings-shortcut-import-npp = Notepad++'tan içe aktar…
settings-shortcut-import-npp-hint = Notepad++ shortcuts.xml dosyasını seçin. Windows'ta %AppData%\Notepad++\shortcuts.xml konumundadır.
settings-shortcut-import-npp-done = Notepad++'tan içe aktarılan: { $imported }. Atlanan: { $skipped }. Kalan çakışma: { $conflicts }.
settings-shortcut-import-npp-failed = { $name } içe aktarılamadı: { $reason }
settings-shortcut-import-npp-too-large = Dosya 1 MiB'den büyük.
settings-shortcut-import-npp-invalid = Dosya geçerli bir Notepad++ shortcuts.xml dosyası değil.
view-split-right = Sağa Böl
view-split-down = Aşağı Böl
view-close-pane = Bölmeyi Kapat
view-focus-next-pane = Sonraki Bölmeye Odaklan
view-focus-prev-pane = Önceki Bölmeye Odaklan
view-focus-next-region = Sonraki Bölgeye Odaklan
view-focus-prev-region = Önceki Bölgeye Odaklan
status-pane-limit = Bölme sınırına ulaşıldı (en fazla { $max }).
a11y-csv-grid = CSV tablosu
a11y-log-lines = Günlük satırları
a11y-grid-cell = Satır { $row }, sütun { $column }: { $name }
a11y-grid-cell-plain = Satır { $row }, sütun { $column }
a11y-grid-column-header = Sütun { $column } başlığı
a11y-grid-row-header = Satır { $row }
a11y-edit-field = Düzenleniyor: { $item }
a11y-json-tree = JSON ağacı
a11y-xml-tree = XML ağacı
a11y-yaml-tree = YAML ağacı
a11y-tree-item = Düzey { $level }
a11y-tree-item-expanded = Düzey { $level }, genişletilmiş
a11y-tree-item-collapsed = Düzey { $level }, daraltılmış
a11y-tree-object = Nesne, girdi sayısı: { $count }
a11y-tree-list = Liste, öğe sayısı: { $count }
a11y-tree-element = Öğe { $name }
a11y-tree-attribute = Öznitelik { $name }
a11y-tree-text = Metin
a11y-pane = Bölme { $pane } / { $count }: { $name }
a11y-pane-active = Bölme { $pane } / { $count }: { $name }, etkin
a11y-pane-editor = Metin düzenleyici, bölme { $pane } / { $count }: { $name }
a11y-mermaid-flowchart = Akış şeması. Düğümler: { $nodes }, bağlantılar: { $links }.
a11y-mermaid-sequence = Sıralama diyagramı. Katılımcılar: { $participants }, iletiler: { $messages }.
a11y-mermaid-state = Durum diyagramı. Durumlar: { $states }, geçişler: { $transitions }.
a11y-mermaid-class = Sınıf diyagramı. Sınıflar: { $classes }, ilişkiler: { $relations }.
a11y-mermaid-er = Varlık ilişki diyagramı. Varlıklar: { $entities }, ilişkiler: { $relations }.
a11y-mermaid-gantt = Gantt şeması, { $title }. Bölümler: { $sections }, görevler: { $tasks }, { $start } – { $end }.
a11y-mermaid-gantt-untitled = Gantt şeması. Bölümler: { $sections }, görevler: { $tasks }, { $start } – { $end }.
preview-mermaid-gantt-excludes = Hariç tutulan günler yok sayılır; süreler takvim günü olarak sayılır.
a11y-mermaid-pie = Pasta grafik, { $title }. { $list }.
a11y-mermaid-pie-untitled = Pasta grafik. { $list }.
a11y-mermaid-journey = Kullanıcı yolculuğu, { $title }. Bölümler: { $sections }, görevler: { $tasks }.
a11y-mermaid-journey-untitled = Kullanıcı yolculuğu. Bölümler: { $sections }, görevler: { $tasks }.
preview-mermaid-journey-score = { $score }/5
a11y-mermaid-timeline = Zaman çizelgesi, { $title }. Dönemler: { $periods }, olaylar: { $events }.
a11y-mermaid-timeline-untitled = Zaman çizelgesi. Dönemler: { $periods }, olaylar: { $events }.
a11y-mermaid-mindmap = Zihin haritası, { $root }. Fikirler: { $ideas }.
a11y-mermaid-quadrant = Dörtlü grafik, { $title }. Noktalar: { $list }.
a11y-mermaid-quadrant-untitled = Dörtlü grafik. Noktalar: { $list }.
preview-mermaid-pie-ignored = Sıfır veya negatif değerli dilimler gösterilmez.
a11y-task-empty = Boş görev
a11y-shortcut-change = { $command } kısayolunu değiştir
a11y-shortcut-change-current = { $command } kısayolunu değiştir, şu an { $keys }
a11y-shortcut-reset = { $command } kısayolunu sıfırla
status-line-ending-choose = Bu dosyanın satır sonlarını değiştir
status-encoding-choose = Başka bir kodlamayla yeniden aç veya kaydet
status-indent-choose = Bu dosyanın girintisini değiştir
status-position-choose = Satıra git
a11y-settings-sections = Ayar bölümleri
a11y-tab-strip = Açık dosyalar
a11y-tab-unsaved = { $name }, kaydedilmemiş değişiklikler
a11y-tab-log = { $name }, günlük görüntüleyici, salt okunur
a11y-tab-compare = { $left } ile { $right } karşılaştırması
migration-copied = Önceki bir sürümün ayarları ve verileri Text³ uygulamasına kopyalandı. Eski klasörler değiştirilmedi.

# Character and word count (status bar)
# How one thousand is written with digit grouping: the characters between
# 1 and 000 separate groups of three digits.
number-thousand = 1{ "." }000
count-status = Karakter: { $chars } · Sözcük: { $words }
count-status-selection = Karakter: { $chars } / { $total-chars } · Sözcük: { $words } / { $total-words }
count-choose = Karakter, sözcük, satır ve bayt sayıları
count-a11y-pending = Karakterler ve sözcükler: henüz sayılmadı. Saymak için açın.
count-heading-selection = Seçim
count-heading-document = Belge
count-characters = Karakter
count-characters-no-spaces = Karakter (boşluksuz)
count-words = Sözcük
count-lines = Satır
count-bytes = Bayt ({ $encoding })
count-unencodable = Bazı karakterler { $encoding } olarak kaydedilemez.
count-counting = Sayılıyor…
settings-show-counts = Durum çubuğunda karakter ve sözcük sayısını göster
view-folder-sidebar = Klasör Kenar Çubuğu
file-open-folder = Klasör Aç…
view-reveal-in-sidebar = Etkin Dosyayı Kenar Çubuğunda Göster
sidebar-refresh = Yenile
sidebar-close = Klasör kenar çubuğunu kapat
sidebar-name = Klasör kenar çubuğu: { $folder }
sidebar-name-empty = Klasör kenar çubuğu
sidebar-empty-title = Açık klasör yok
sidebar-empty-body = Dosyalarını burada görmek için bir klasör açın.
sidebar-loading = Yükleniyor…
sidebar-more = { $count ->
    [one] … ve 1 tane daha
   *[other] … ve { $count } tane daha
    }
sidebar-failed = Bu klasör okunamadı: { $reason }
sidebar-open = Aç
sidebar-open-other-pane = Diğer Bölmede Aç
sidebar-new-file = Yeni Dosya
sidebar-new-folder = Yeni Klasör
sidebar-rename = Yeniden Adlandır
sidebar-trash = Çöp Kutusuna Taşı
sidebar-name-field = Ad
sidebar-trashed = { $name } { $bin ->
   *[other] Çöp Kutusuna
    } taşındı
sidebar-bin-macos = Çöp Kutusu
sidebar-bin-windows = Geri Dönüşüm Kutusu
sidebar-bin-other = Çöp Kutusu
sidebar-trash-title = { $name } { $bin ->
   *[other] Çöp Kutusuna
    } taşınsın mı?
sidebar-trash-body = İçindeki öğe sayısı: { $count }. { $bin ->
   *[other] Çöp Kutusundan
    } geri yükleyebilirsiniz.
sidebar-err-exists = { $name } burada zaten var.
sidebar-err-invalid = Ad boş olamaz ve \ : * ? { "\"" } < > | içeremez.
sidebar-err-outside = Burası açık klasörün dışında.
sidebar-err-rename = { $name } yeniden adlandırılamadı: { $reason }. Hiçbir şey değişmedi.
sidebar-err-create = { $name } oluşturulamadı: { $reason }. Hiçbir şey değişmedi.
sidebar-err-trash = { $name } { $bin ->
   *[other] Çöp Kutusuna
    } taşınamadı: { $reason }. Silinmedi.
sidebar-renamed = Yeniden adlandırıldı: { $name }
sidebar-created = Oluşturuldu: { $name }
file-rename = Dosyayı Yeniden Adlandır
goto-anything-no-folder = Dosyalarını listelemek için dosyayı kaydedin veya bir klasör açın.

language-open-folder = Dil Tanımları Klasörünü Aç
language-folder-failed = Dil tanımları klasörü açılamadı: { $reason }
language-loaded = “{ $name }” dili yüklendi.
language-error-line = { $file }, satır { $line }: { $reason }
language-error-format = anahtar = değer bekleniyordu
language-error-key = bilinmeyen anahtar “{ $key }”
language-error-value = “{ $key }” izin verilmeyen bir değere sahip
language-error-limit = “{ $key }” { $max } öğeden fazlasını içeriyor
language-error-name = { $file }: ad eksik veya başka bir dil tarafından kullanılıyor
language-error-size = { $file } { $max } KB sınırını aşıyor
language-error-read = { $file } okunamadı: { $reason }
language-error-encoding = { $file } UTF-8 metni değil
language-error-too-many = { $file } okunmadı: yalnızca ilk { $max } dil dosyası okunur
language-error-skipped = { $error }. Bu dosya yüklenmedi; diğer diller çalışmaya devam ediyor. Düzeltip yeniden kaydedin.

language-pick-hint = Söz dizimi dillerini süzmek için yazın
theme-error-line = { $file }, satır { $line }: { $reason }
theme-error-format = anahtar = değer bekleniyordu
theme-error-key = bilinmeyen anahtar “{ $key }”
theme-error-color = “{ $key }” bir #RRGGBB rengi değil
theme-error-style = “{ $key }” renkten sonra yalnızca bold, italic veya underline alabilir
theme-error-name = { $file }: ad eksik
theme-error-size = { $file } { $max } KB sınırını aşıyor
theme-error-encoding = { $file } UTF-8 metni değil
theme-error-read = { $file } okunamadı: { $reason }
theme-error-too-many = { $file } okunmadı: yalnızca ilk { $max } tema dosyası okunur
theme-error-kept = { $error }. Tema mevcut görünümünü korur; dosyayı düzeltip yeniden kaydedin.
theme-file-missing = Tema dosyası yok ya da boş. Tema mevcut görünümünü korur; dosyayı geri yükleyip kaydedin.
theme-contrast-low = Düşük karşıtlık: “{ $background }” üzerinde “{ $key }” { $ratio }:1. En az { $needed }:1 önerilir.

file-print = Yazdır…
file-export-pdf = PDF olarak dışa aktar…
print-line-numbers = Satır numaraları
print-syntax-colors = Sözdizimi renkleri
print-header-footer = Üst bilgi ve alt bilgi
print-range = Yazdırılacak metin
print-range-all = Tüm metin
print-range-selection = Seçim
print-markdown-label = Markdown:
print-markdown = Markdown
print-markdown-source = Kaynak
print-markdown-preview = Önizleme
print-page-of = Sayfa { $page }/{ $pages }
print-preparing = { $name } yazdırmaya hazırlanıyor
print-failed = { $name } yazdırılmadı. Metniniz değişmedi.
print-quit-waiting = Text³, { $name } yazıcıya gönderildiğinde kapanacak. Hemen kapatmak için yeniden çıkın.
print-quit-waiting-export = Text³, { $pdf } kaydedildiğinde kapanacak. Onsuz hemen kapatmak için yeniden çıkın.
pdf-export-title = PDF olarak dışa aktar
pdf-export-button = Dışa aktar
pdf-export-selection = Yalnızca seçim
pdf-exporting = { $pdf } dışa aktarılıyor. Durdurmak için Esc tuşuna basın.
pdf-exported = { $pdf } dışa aktarıldı
pdf-export-failed = { $pdf } kaydedilmedi: { $reason }. Metniniz değişmedi. Başka bir yer seçip yeniden deneyin.
pdf-export-tab-closed = { $pdf } dışa aktarılmadı: sekmesi kapatıldı.
pdf-reason-denied = bu klasöre kaydedemezsiniz
pdf-reason-full = disk dolu
pdf-reason-no-printer = “Microsoft Print to PDF” yazıcısı Windows Özellikleri’nde kapalı ya da yüklü değil
pdf-reason-printer = “Microsoft Print to PDF” yazıcısı işte bir sorun bildirdi
pdf-reason-other = sistem PDF dosyasını yazamadı
pdf-reason-open = bu dosya Text³’te açık
pdf-export-in-use = { $pdf } başka bir uygulama tarafından kullanıldığı için değiştirilmedi. Yeni PDF { $kept }.
pdf-export-appeared = Dışa aktarma sırasında { $pdf } adlı bir dosya belirdiği için değiştirilmedi. Yeni PDF { $kept }.
goto-anything-moved = Bu kısayol artık yazdırıyor. Herhangi Bir Yere Git: { $shortcut }.
macos-local-network-usage = Yazdırma penceresinin yerel ağınızdaki yazıcıları bulmasını sağlar. Text³ bunu başka hiçbir şey için kullanmaz.

# Toolbar (#548)
view-toolbar = Araç Çubuğu
menu-show = Göster
settings-tab-toolbar = Araç çubuğu
settings-toolbar-show = Araç çubuğunu göster
settings-toolbar-items = Araç çubuğu öğeleri
settings-toolbar-move-up = Yukarı Taşı
settings-toolbar-move-down = Aşağı Taşı
settings-toolbar-remove = Kaldır
settings-toolbar-add-command = Komut Ekle…
settings-toolbar-add-separator = Ayırıcı Ekle
settings-toolbar-reset = Varsayılana Sıfırla
settings-toolbar-hint = Komutlar seçili öğeden sonra eklenir. Sıralamak için öğeleri sürükleyin.
settings-toolbar-separator = Ayırıcı
settings-toolbar-empty = Araç çubuğunda öğe yok. Bir komut ekleyin veya varsayılana sıfırlayın.
settings-toolbar-moved = { $command }, konum { $position } / { $count }
toolbar-customize = Araç Çubuğunu Özelleştir…
toolbar-hide = Araç Çubuğunu Gizle
toolbar-remove-item = Araç Çubuğundan Kaldır
toolbar-more = Diğer araç çubuğu komutları
a11y-toolbar = Araç çubuğu
palette-add-to-toolbar = Araç çubuğuna eklenecek bir komut seçin
palette-on-toolbar = Araç çubuğunda

# Toolbar appearance (#780)
toolbar-display = Göster
toolbar-icons-only = Yalnızca simgeler
toolbar-icons-text = Simgeler ve metin
toolbar-text-only = Yalnızca metin
toolbar-icon-size = Simge boyutu
toolbar-icon-small = Küçük
toolbar-icon-large = Büyük
toolbar-change-icon = Simgeyi değiştir…
toolbar-reset-icon = Simgeyi sıfırla

# Change marks against the committed version (#466)
tools-compare-committed = İşlenmiş sürümle karşılaştır
compare-committed-label = İşlenmiş sürüm
edit-next-change = Sonraki değişiklik
edit-prev-change = Önceki değişiklik
edit-stage-change = Değişikliği hazırla
edit-discard-change = Değişikliği at
change-staged = { $total } değişiklikten { $index }. hazırlandı.
change-staged-unsaved = { $total } değişiklikten { $index }. düzenleyicideki metinden hazırlandı (henüz kaydedilmedi).
change-discarded = { $total } değişiklikten { $index }. atıldı.
change-already-staged = { $index }. değişiklik zaten hazırlanmış.
change-none-here = İmleçte değişiklik yok.
change-err-no-git = Git bulunamadı. Hiçbir şey değiştirilmedi.
change-err-locked = Git başka bir işlemle meşgul (index.lock). Biraz sonra yeniden deneyin.
change-err-conflict = Bu dosyada birleştirme çakışmaları var. Önce bunları çözün.
change-err-failed = Değişiklik hazırlanamadı: { $reason }. Metniniz değişmedi.
change-err-encoding = Yalnızca UTF-8 dosyaları hazırlanabilir. Hiçbir şey değiştirilmedi.
settings-change-marks = Değişen satırları kenar boşluğunda işaretle
change-added = Değişiklik { $index }/{ $total }, { $count ->
    [1] satır { $first }
   *[other] satır { $first }–{ $last }
    }, eklendi
change-changed = Değişiklik { $index }/{ $total }, { $count ->
    [1] satır { $first }
   *[other] satır { $first }–{ $last }
    }, değiştirildi
change-deleted = Değişiklik { $index }/{ $total }, { $line }. satırdan önce silindi
change-deleted-end = Değişiklik { $index }/{ $total }, sonda silindi
change-none = Son işlemeden bu yana değişiklik yok.
change-not-committed = Bu dosyanın işlenmiş bir sürümü yok.
change-too-large = Dosya değişiklik işaretleri için çok büyük.
compare-committed-unavailable = Commit edilmiş sürümün okunması başlatılamadı.
change-tip-added = Eklenen satır
change-tip-changed = Değiştirilen satır
change-tip-deleted = Yukarıda silinen satırlar
settings-keymode = Tuş modu
settings-keymode-standard = Standart
settings-keymode-vim = Vim
view-vim-mode = Vim tuşları
vim-mode-normal = NORMAL
vim-mode-insert = EKLEME
vim-mode-visual = GÖRSEL
vim-mode-visual-line = GÖRSEL SATIR
vim-announce-normal = Normal mod
vim-announce-insert = Ekleme modu
vim-announce-visual = Görsel mod
vim-announce-visual-line = Görsel satır modu
vim-too-large = Bu sayı çok fazla metin üretirdi. Hiçbir şey değiştirilmedi.
vim-label-search = Ara
vim-label-search-back = Geriye doğru ara
vim-label-command = Komut satırı
vim-not-found = Desen bulunamadı: { $pattern }
vim-no-search = Önceki arama yok
vim-not-a-command = Text³ komutu değil: { $text }
vim-press-esc = Hiçbir şey değiştirilmedi. Devam etmek için Esc tuşuna basın.
vim-macro-not-kept = { $name } makrosu kaydedilmedi: fare, menüler ve aramalar yeniden oynatılamaz.
vim-macro-none-yet = Yinelenecek makro yok.
vim-macro-missing = { $name } makrosu yok.
vim-macro-ended = Makro durduruldu: çok uzun sürdü veya çok fazla metin üretti. Geri Al hepsini geri alır.

# Extension packages, data only (#942). A package is a folder in the
# extensions folder; “package” and “extension” mean that, not a software
# update or a spelling dictionary.
extensions-open-folder = Uzantılar klasörünü aç
extensions-folder-failed = Uzantılar klasörü açılamadı: { $reason }
menu-extensions = Uzantılar
extensions-install-folder = Klasörden uzantı yükle…
extensions-install-file = Dosyadan uzantı yükle…
extensions-file-filter = Uzantı arşivi
extensions-manage = Uzantıları yönet…
extensions-use = Uzantıları kullan
extensions-none = Yüklü uzantı yok.
extension-not-loaded = Yüklenmedi: { $reason }
extension-remove = Kaldır…
extension-remove-name = “{ $name }” uzantısını kaldır…
extension-install-title = “{ $name }” yüklensin mi?
extension-replace-title = “{ $name }” değiştirilsin mi?
extension-install-version = Sürüm { $version }
extension-install-author = Yazar: { $author }
extension-install-description = Açıklama: { $description }
extension-install-contents = Diller: { $languages }, temalar: { $themes }, tarifler: { $recipes }
extension-install-data-only = Yalnızca veri içerir. Hiçbir kod çalıştırılmaz.
extension-install-commands = Komutlar: { $names }
extension-command-name = “{ $name }”
extension-code-unavailable = Text³’ün bu sürümü uzantı kodu çalıştırmadığından uzantının komutları kullanılamıyor.
extension-install-hash = SHA-256
extension-replace-installed = Yüklü: sürüm { $version }
extension-replace-new = Yeni: sürüm { $version }
extension-replace-note = Yüklü dosyalar kaldırılır.
extension-replace-unreadable = Yüklü sürüm okunamıyor.
extension-install-confirm = Yükle
extension-replace-confirm = Değiştir
extension-installed = Uzantı yüklendi: { $name }
extension-preparing = Uzantı denetleniyor…
extension-same = Bu uzantı zaten yüklü.
extension-install-failed = Yüklenmedi: { $reason }. Hiçbir şey değiştirilmedi.
extension-error-archive = arşiv bozuk veya okunamıyor
extension-error-entry = “{ $file }” izin verilmeyen bir yola sahip
extension-error-duplicate = “{ $file }” iki kez geçiyor
extension-error-archive-size = arşiv açıldığında çok fazla veri içeriyor
extension-error-write = dosyalar yazılamadı
extension-error-changed = yüklü uzantı, iletişim kutusu gösterildikten sonra değişti
extension-error-read = dosyalar okunamadı
extension-what-mb = MB
extension-error-package = { $package }: { $reason }
extension-error-manifest = package.toml eksik veya geçersiz
extension-error-id = klasör adı yalnızca a-z, 0-9 ve “-” içerebilir, en çok 32 karakter
extension-error-file-id = dosya adı yalnızca a-z, 0-9 ve “-” içerebilir, en çok 32 karakter
extension-error-limit = { $max } üzerinde { $what }
extension-what-packages = paket
extension-what-files = dosya
extension-error-link = “{ $file }” bir bağlantıdır; bağlantılar izlenmez
extension-error-recipe = { $file }, en çok { $max } KB boyutunda UTF-8 metni değil
extension-error-module = { $file } eksik veya { $max } MB’den büyük
extension-error-wasm = { $file } bir WebAssembly modülü değil
extension-error-api = package.toml, Text³’ün bu sürümünde bulunmayan bir “api” istiyor
extension-error-commands = komutlar için “api = 1”, her biri 1 ile 40 karakter arasında tırnak işareti içermeyen ada sahip “command.1” ile “command.16” arası anahtarlar ve { $file } dosyası gerekir
extension-error-clash = “{ $name }” zaten kullanılıyor; bu yüklenmedi
extension-error-claimed = “{ $name }”, yerleşik bir dilin zaten işlediği dosya türlerini kullanıyor; bu yüklenmedi
extension-error-more = ve { $count } sorun daha
tools-run-extension-command = Uzantı komutu çalıştır…
extension-command-entry = “{ $package }” uzantısı: { $command }
extension-command-hint = Bir uzantı komutu seçin
extension-command-none = Uzantı komutu yok. Komutu olan bir uzantı yükleyin.
extension-command-done = { $name } tamamlandı.
extension-command-failed = { $name } çalışmadı: { $reason }. Metniniz değiştirilmedi.
extension-command-message = { $name } hiçbir şeyi değiştirmedi. Uzantının iletisi: { $message }
extension-command-stale = { $name } çalışırken sekme veya metin değişti. Metniniz değiştirilmedi.
extension-command-dialog = { $name } bittiğinde bir iletişim kutusu açıktı. Metniniz değiştirilmedi.
extension-reason-limit = bir uzantının kullanabileceğinden fazla zaman veya bellek gerekiyor
extension-reason-input = metin { $max } MB’tan büyük
extension-reason-result = sonucu çok büyük
extension-reason-code = kodu çalıştırılamadı
extension-reason-changed = dosyaları değişti; yeniden seçin
extension-reason-encoding = bu dosya UTF-8 değil
extension-reason-cancelled = iptal edildi
extension-reason-gone = uzantı kapatıldı veya kaldırıldı
extension-turned-off = “{ $name }” uzantısı bir sınıra üç kez ulaştığı için kapatıldı. Ayarlar › Uzantılar bölümünden açabilirsiniz.
extension-install-code = Kod içeriyor: { $count } metin komutu. Kod yalnızca üzerinde çalıştırdığınız metni ve onunla ilgili birkaç bilgiyi (dil, satır sonu, sekme genişliği) alır. Dosyalarınıza veya ağa erişemez.
extension-what-recipe-mb = MB tarif dosyası

settings-icons = Simgeler
settings-icons-default = Text³ (varsayılan)
icon-pack-error-size = “{ $name }” simge paketi { $max } KB’tan büyük; yerleşik simgeler kullanılıyor
icon-pack-error-encoding = “{ $name }” simge paketi UTF-8 metin değil; yerleşik simgeler kullanılıyor
icon-pack-error-read = “{ $name }” simge paketi okunamadı: { $reason }
icon-pack-skipped = “{ $name }” simge paketi: { $count } kullanılmıyor, yerine yerleşik simgeler çiziliyor. İlk sorun { $line }. satırda: { $reason }
icon-pack-why-syntax = anlaşılamadı
icon-pack-why-range = bir sayı -2 ile 18 aralığının dışında (daire yarıçapı 0,1 ile 10)
icon-pack-why-size = çok fazla parça veya nokta
icon-pack-why-duplicate = simge iki kez tanımlanmış
icon-pack-why-many = yalnızca ilk 200 simge okunur

# Recipes (#956)
menu-recipes = Tarifler
tools-run-recipe = Tarifi Çalıştır…
tools-open-recipes-folder = Tarifler Klasörünü Aç
recipe-palette-entry = Tarif: { $name }
recipe-pick-hint = Çalıştırılacak bir tarif seçin
recipe-pick-none = Henüz tarif yok. .t3recipe.json dosyalarını tarifler klasörüne koyun (Araçlar › Tarifler › Tarifler Klasörünü Aç).
recipe-error-step-failed = { $n }. adım ({ $action }) çalıştırılamadı: { $reason }. Metniniz değiştirilmedi.
recipe-error-unknown-step = Bu tarif Text³’ün bilmediği bir eylem kullanıyor ({ $id }). Çalıştırılmadı.
recipe-error-invalid = Bu tarif dosyası geçerli değil. Metniniz değiştirilmedi.
recipe-cancelled = Tarif iptal edildi. Metniniz değiştirilmedi.
recipe-done = Tarif tamamlandı. Adım sayısı: { $count }. Geri al onu eski haline getirir.
recipe-stale = Tarif çalışırken metin değişti. Metniniz değiştirilmedi.
recipe-reason-too-large = sonuç 64 MB’tan büyük
recipe-running = { $name } çalıştırılıyor…
recipe-preview-title = Önizleme: { $name }
recipe-preview-confirm = Tarifi Uygula
recipe-folder-failed = Tarifler klasörü açılamadı: { $reason }
recipe-loading = Tarifler aranıyor…
recipe-error-crashed = Tarif beklenmedik şekilde durdu. Metniniz değiştirilmedi.
recipe-example-tidy-lines = Satırları düzenle
recipe-example-unique-sorted = Benzersiz sıralı satırlar
recipe-example-base64-json = Base64’ü okunabilir JSON’a çöz
recipe-example-json-url = JSON’u URL için küçült
recipe-example-spaces-lf = Boşluklar ve LF
recipe-example-label = { $name } (örnek)
tools-copy-example-recipe = Örnek Tarifi Kopyala…
recipe-copy-hint = Kopyalanacak bir örnek seçin
recipe-copied = Tariflerinize kopyalandı: { $name }
recipe-copy-failed = Örnek kopyalanamadı: { $reason }
tools-save-recipe = Son İşlemleri Tarif Olarak Kaydet…
recipe-save-hint = Tarif adı
recipe-save-note = Adımlar: { $steps }. Aynı addaki tarifinizin yerine geçer.
recipe-save-empty = Kaydedilecek bir şey yok. Önce Satırları Sırala gibi bir Araçlar işlemi kullanın.
recipe-save-too-long = En fazla { $max } işlem kaydedilebilir. Hiçbir şey kaydedilmedi.
recipe-save-full = En fazla { $max } tarif kaydedilebilir. Önce birini silin.
recipe-saved = Tarif kaydedildi: { $name }
recipe-save-failed = Tarif kaydedilemedi: { $reason }
tools-new-recipe = Yeni Tarif…
tools-edit-recipe = Tarifi Düzenle…
recipe-editor-title = Tarif Düzenleyici
recipe-edit-hint = Düzenlenecek bir tarif seçin
recipe-steps = Adımlar
recipe-add-step = Adım Ekle…
recipe-no-steps = Henüz adım yok. Bir adım ekleyin.
recipe-step-remove-empty = Boş Satırları Kaldır
recipe-step-reverse = Satır Sırasını Ters Çevir
recipe-name-taken = Bu adda bir tarif zaten var.
settings-editor-example-recipes = Örnek tarifleri göster
save-cut-title = { $name } kaydedilirken işlem tamamlanmadı
save-cut-incomplete = Dosya eksik olabilir.
save-cut-missing = Dosya artık diskte yok.
save-cut-unchecked = Text³ dosyayı şu anda okuyamıyor, bu yüzden eksik olabilir.
save-cut-kept = Text³, { $date } tarihli o kayıttan önceki metnin bir kopyasını sakladı.
save-cut-newer = Daha yeni kaydedilmemiş metniniz de bu dosyanın sekmesinde geri yüklendi.
save-cut-stays = Siz silene kadar kopya kalır.
save-cut-bad-copy = Text³ önceki metnin kopyasını okuyamıyor.
save-cut-open = Eski Metni Aç
save-cut-later = Daha Sonra
save-cut-delete = Eski Metni Sil
save-cut-tab = { $name } (eski metin)
save-cut-conflict-body = Bu dosyanın son kaydı tamamlanmadı. Üzerine yazmak şu anki içeriğini değiştirir.
save-cut-delete-failed = Eski metin silinemedi: { $reason }
error-file-dialog-unavailable = Dosya iletişim kutusu bulunamadı. xdg-desktop-portal-gtk veya zenity yükleyin; düzenlemeleriniz açık kalır.
