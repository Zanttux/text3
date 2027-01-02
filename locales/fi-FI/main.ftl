# Draft translation; native review required before release.
app-name = Text³
menu-file = Tiedosto
file-open = Avaa…
file-save = Tallenna
status-tabs = { $count ->
    [one] Yksi välilehti
   *[other] { $count } välilehteä
    }
error-open = Tiedostoa { $name } ei voitu avata.
menu-edit = Muokkaa
file-new = Uusi välilehti
file-save-as = Tallenna nimellä…
edit-undo = Kumoa
edit-redo = Tee uudelleen
edit-select-all = Valitse kaikki
untitled = Nimetön
window-title = { $dirty ->
    [yes] ● { $name } — Text³
   *[no] { $name } — Text³
    }
status-position = Rivi { $line }, sarake { $column }
status-selections = { $count ->
    [one] 1 valinta
   *[other] { $count } valintaa
    }
status-saved = { $name } tallennettu
encoding-utf8 = UTF-8
encoding-utf8-bom = UTF-8 ja BOM
encoding-utf16le = UTF-16 LE
encoding-utf16be = UTF-16 BE
line-ending-lf = LF
line-ending-crlf = CRLF
line-ending-cr = CR
line-ending-mixed = Sekalaiset rivinvaihdot
editor-accessible-name = Tekstieditori
button-save = Tallenna
button-dont-save = Älä tallenna
button-cancel = Peruuta
button-apply = Käytä
button-ok = OK
button-overwrite = Korvaa
button-save-as = Tallenna nimellä…
dialog-unsaved-title = Tallennetaanko muutokset tiedostoon { $name }?
dialog-unsaved-body = Muutokset menetetään, jos et tallenna niitä.
dialog-conflict-title = Tiedosto { $name } on muuttunut levyllä
dialog-conflict-body = Toinen ohjelma muokkasi tiedostoa sen avaamisen jälkeen. Korvaaminen poistaa ne muutokset.
dialog-readonly-title = Tiedosto { $name } on vain luku -tilassa
dialog-readonly-body = Tallenna kopio toisella nimellä.
error-open-encoding = { $name } ei ole UTF-8- tai UTF-16-tekstiä. Sitä ei avattu, joten sen sisältö on ennallaan. Valitse merkistö kohdasta Tiedosto > Avaa uudelleen merkistöllä.
error-save = Tiedostoa { $name } ei voitu tallentaa: { $reason }
menu-window = Ikkuna
edit-cut = Leikkaa
edit-copy = Kopioi
edit-paste = Liitä
app-quit = Lopeta Text³
app-hide = Kätke Text³
app-hide-others = Kätke muut
app-show-all = Näytä kaikki
window-minimize = Pienennä
window-zoom = Zoomaa
status-recovered = Edellisen istunnon tallentamattomat muutokset palautettiin
status-recovery-failed = Palautuskopiota ei voitu tallentaa: { $reason }
status-hot-exit-failed = Tallentamattomia muutoksia ei voitu säilyttää seuraavaan käynnistykseen ({ $reason }), joten niistä kysytään.
status-hot-exit-too-large = { $name } on liian suuri säilytettäväksi seuraavaan käynnistykseen, joten siitä kysytään.
end-session-saving = Tallentamattomia muutoksia säilytetään seuraavaa käynnistystä varten
quit-waiting-unsaved = Text³ sulkeutuu, kun tallentamattomat muutoksesi on säilytetty seuraavaa käynnistystä varten.
quit-waiting-history = Text³ sulkeutuu, kun { $name } on paikallisessa historiassa. Lopeta uudelleen, niin se sulkeutuu heti.
quit-waiting-history-clear = Text³ sulkeutuu, kun paikallinen historia on tyhjennetty. Lopeta uudelleen, niin se sulkeutuu heti.
status-restored-changed = { $name } muuttui levyllä sen jälkeen, kun tallentamattomat muutoksesi säilytettiin. Tekstisi on välilehdellä, eikä tiedostoon ole koskettu.
status-restored-missing = Tiedostoa { $name } ei enää ole levyllä. Sen tallentamaton teksti on tallessa välilehdellä; tallentaminen luo tiedoston uudelleen.
edit-duplicate-line = Monista rivi
edit-delete-line = Poista rivi
edit-join-lines = Yhdistä rivit
edit-move-line-up = Siirrä riviä ylös
edit-move-line-down = Siirrä riviä alas
file-close-tab = Sulje välilehti
file-reopen-tab = Avaa suljettu välilehti uudelleen
window-next-tab = Seuraava välilehti
window-prev-tab = Edellinen välilehti
tab-close = Sulje välilehti
tab-missing-on-disk = Ei löydy levyltä
tab-read-only = Vain luku
# Tooltip and accessible name of the arrow buttons at the left of the tab row.
# They scroll the row; they do not switch to another tab.
tabs-scroll-left = Vieritä välilehtiä vasemmalle
tabs-scroll-right = Vieritä välilehtiä oikealle
edit-find = Etsi…
edit-find-next = Etsi seuraava
edit-find-prev = Etsi edellinen
edit-replace = Korvaa…
find-placeholder = Etsi
replace-placeholder = Korvaa tekstillä
find-match-case = Sama kirjainkoko
find-whole-word = Kokonainen sana
find-regex = Säännöllinen lauseke
find-no-results = Ei tuloksia
find-count = { $total ->
    [one] 1 osuma
   *[other] { $total } osumaa
    }
find-count-current = { $current }/{ $total }
find-prev = Edellinen osuma
find-next = Seuraava osuma
find-close = Sulje haku
folder-close = Sulje kansiohaku
replace-one = Korvaa
replace-all = Korvaa kaikki
status-replaced = { $count ->
    [one] 1 osuma korvattiin
   *[other] { $count } osumaa korvattiin
    }
language-plain = Pelkkä teksti
menu-view = Näytä
app-settings = Asetukset…
menu-zoom = Zoomaus
view-zoom-in = Lähennä
view-zoom-out = Loitonna
view-zoom-reset = Todellinen koko
settings-title = Asetukset
settings-font-size = Fonttikoko
settings-font-size-value = { $size } pt
settings-tab-width = Sarkaimen leveys
settings-insert-spaces = Lisää välilyöntejä sarkainnäppäimellä
settings-theme = Teema
settings-theme-system = Järjestelmän mukaan
settings-theme-system-detail = Seuraa järjestelmän vaaleaa, tummaa ja suuren kontrastin asetusta.
settings-theme-open-folder = Avaa teemakansio
settings-theme-import = Tuo teema…
settings-theme-import-hint = Valitse TextMate-.tmTheme tai VS Coden väriteema (.json). Se muunnetaan kerran .theme-tiedostoksi teemakansioon.
settings-theme-import-done = Tuotu nimellä { $file }. Värejä: { $colours }. Käyttämättömiä asetuksia: { $dropped }.
settings-theme-import-failed = Tiedostoa { $name } ei voitu tuoda: { $reason }
settings-theme-import-too-large = Tiedosto on suurempi kuin 1 MiB.
settings-theme-import-invalid = Tiedosto ei ole TextMate-.tmTheme eikä VS Coden väriteema.
settings-theme-import-no-colours = Teemassa ei ole värejä, joita Text³ voi käyttää.
settings-theme-import-no-folder = Asetuskansiota ei ole.
# Settings › Appearance check box. The arrows scroll the row of open-file tabs sideways.
settings-tab-scroll-arrows = Näytä nuolet välilehtien vierittämiseen
settings-tab-scroll-arrows-detail = Nuolet näkyvät välilehtien vasemmalla puolella, kun kaikki välilehdet eivät mahdu näkyviin.
settings-theme-folder-failed = Teemakansiota ei voitu avata: { $reason }
settings-theme-light = Vaalea
settings-theme-dark = Tumma
settings-restore-session = Avaa edellisen istunnon tiedostot
settings-hot-exit = Muista tallentamattomat muutokset suljettaessa
settings-hot-exit-detail = Sulkeminen ei kysy jokaisesta tallentamattomasta välilehdestä. Tallentamattomat ja nimettömät välilehdet palaavat tekstineen seuraavalla käynnistyskerralla, vaikka edellisen istunnon tiedostojen avaaminen olisi pois päältä. Yksittäisen välilehden sulkeminen kysyy edelleen.
settings-auto-save = Tallenna tiedostot automaattisesti
settings-auto-save-detail = Tallentaa tiedoston, jolla on jo nimi, kun poistut sen välilehdeltä tai ikkunasta, ja kirjoittamisen lyhyen tauon jälkeen. Levyllä muuttunutta tiedostoa ei koskaan korvata.
settings-language = Kieli
settings-language-system = Järjestelmän mukaan
settings-language-note = Kielen vaihto tulee voimaan, kun Text³ käynnistetään uudelleen.
settings-save-failed = Asetuksia ei voitu tallentaa: { $reason }
tools-export-settings = Vie asetukset…
tools-import-settings = Tuo asetukset…
settings-file-filter = Text³-asetukset
settings-exported = Asetukset viety.
settings-exported-macros = Asetukset viety. Makrot sisältävät tekstin, joka kirjoitettiin niitä nauhoitettaessa.
settings-export-failed = Asetuksia ei viety: { $reason }
settings-import-failed = Asetuksia ei tuotu: { $reason }
settings-import-other = tiedosto on vioittunut tai se ei ole viety asetustiedosto
settings-import-newer = tiedosto on viety Text³:n uudemmasta versiosta
settings-import-macros-full = makroja tulisi liikaa
settings-import-same = Nämä asetukset ovat jo käytössä.
settings-import-title = Tuodaanko asetukset?
settings-import-button = Tuo
settings-import-changes = Muuttuvia asetuksia: { $count }
settings-import-change = { $name }: { $old } → { $new }
settings-import-more = ja { $count } muuta
settings-import-shortcuts = Muuttuvia pikanäppäimiä: { $count }
settings-import-themes = Teemat: { $added } lisätään, { $replaced } korvataan
settings-import-languages = Kielet: { $added } lisätään, { $replaced } korvataan
settings-import-recipes = Reseptit: { $added } lisätään, { $replaced } korvataan
settings-import-macros = Makrot: { $added } lisätään, { $replaced } korvataan
settings-import-note = Mitään ei poisteta. Tiedostossa on vain dataa. Koodia ei suoriteta.
settings-import-backup = Nykyiset asetukset tallennetaan ensin tiedostoon { $file }. Voit palata niihin tuomalla sen. Lisätyt kohteet jäävät.
settings-import-no-backup = nykyisiä asetuksia ei voitu tallentaa ensin: { $reason }
settings-import-left = { $reason }. Jo muuttuneet: { $items }
settings-imported = Asetukset tuotu.
settings-value-on = Päällä
settings-value-off = Pois
view-command-palette = Komentopaletti…
palette-placeholder = Kirjoita komento
view-markdown-source = Markdown-lähde
view-markdown-split = Markdown-lähde ja esikatselu
view-markdown-preview = Markdown-esikatselu
preview-too-large = Asiakirja on liian suuri esikatseltavaksi.
preview-mermaid-unsupported-type = Kaaviotyyppiä ei tueta, joten näytetään lähdekoodi.
preview-mermaid-unsupported-syntax = Kaaviossa on merkintöjä, joita ei osata piirtää, joten näytetään lähdekoodi.
preview-mermaid-too-large = Kaavio on liian suuri piirrettäväksi, joten näytetään lähdekoodi.
menu-tools = Työkalut
menu-encoding = Merkistö
menu-format = Muotoile ja tarkista
menu-clean-lines = Lajittele ja siivoa rivit
menu-case = Muuta kirjainkoko
menu-convert = Muunna
menu-line-endings = Rivinvaihdot
menu-indentation = Sisennys
menu-compare = Vertaa
menu-macros = Makrot
menu-folding = Laskostus
menu-panes = Ruudut
menu-lines = Rivit
menu-cursors = Useita kohdistimia
menu-record-macro = Nauhoita makro
menu-stop-macro = Lopeta makron nauhoitus
menu-line-ending-lf = LF (Unix/macOS)
menu-line-ending-crlf = CRLF (Windows)
tools-json-validate = Tarkista JSON
tools-json-format = Muotoile JSON
tools-json-minify = Tiivistä JSON
tools-sort-lines = Lajittele rivit
tools-sort-lines-desc = Lajittele rivit laskevasti
tools-sort-lines-natural = Lajittele rivit luonnolliseen järjestykseen
tools-sort-lines-ignoring-case = Lajittele rivit kirjainkoosta välittämättä
tools-unique-lines = Poista toistuvat rivit
tools-trim-trailing = Poista rivien lopun välilyönnit
tools-upper-case = Isot kirjaimet
tools-lower-case = Pienet kirjaimet
tools-title-case = Isot alkukirjaimet
# The next five are written in the style they name, in every language.
tools-camel-case = camelCase
tools-pascal-case = PascalCase
tools-snake-case = snake_case
tools-kebab-case = kebab-case
tools-constant-case = CONSTANT_CASE
tools-base64-encode = Base64-koodaus
tools-base64-decode = Base64-purku
tools-url-encode = URL-koodaus
tools-url-decode = URL-purku
tools-timestamp-utc = Muunna aikaleima (UTC)
tools-timestamp-local = Muunna aikaleima (paikallinen)
tools-uuid-insert = Lisää UUID
tools-base64-error = Virheellinen Base64: odottamaton merkki kohdassa { $position }
tools-base64-not-text = Puretun Base64:n sisältö ei ole kelvollista UTF-8-tekstiä
tools-url-error = Virheellinen prosenttikoodaus kohdassa { $position }
tools-timestamp-error = Ei ole Unix-aikaleima eikä ISO 8601 -päivämäärä
tools-convert-partial = { $count ->
    [one] 1 valintaa ei voitu muuntaa; mitään ei muutettu
   *[other] { $count } valintaa ei voitu muuntaa; mitään ei muutettu
}
tools-too-large = Valinta on liian suuri muunnettavaksi (raja 10 Mt)
tools-timestamp-done = Muunnettu: { $zone }
tools-zone-local = paikallinen aika (UTC{ $offset })
tools-to-lf = Muunna rivinvaihdot LF-muotoon
tools-to-crlf = Muunna rivinvaihdot CRLF-muotoon
tools-indent-default = Käytä oletussisennystä
tools-indent-spaces = Sisennä välilyönneillä
tools-indent-tabs = Sisennä sarkaimilla
tools-indent-width-2 = Sarkaimen leveys: 2
tools-indent-width-4 = Sarkaimen leveys: 4
tools-indent-width-8 = Sarkaimen leveys: 8
tools-indent-to-spaces = Muunna sisennys välilyönneiksi
tools-indent-to-tabs = Muunna sisennys sarkaimiksi
tools-indent-settings = Sisennysasetukset…
tools-choose-language = Valitse syntaksin kieli…
tools-open-link = Avaa linkki…
tools-json-valid = JSON on kelvollinen
tools-done = Valmis. Kumoa palauttaa muutoksen.
tools-no-change = Ei muutettavaa
tools-json-error = Virheellinen JSON rivillä { $line }, sarake { $column }: { $reason }
json-reason-unterminated-string = merkkijono jää sulkematta
json-reason-invalid-u-escape = virheellinen \u-koodi
json-reason-invalid-escape = virheellinen escape-merkintä
json-reason-control-character-in-string = ohjausmerkki merkkijonossa
json-reason-invalid-number = virheellinen luku
json-reason-unexpected-character = odottamaton merkki
json-reason-unexpected-content-after-the-value = ylimääräistä sisältöä arvon jälkeen
json-reason-unexpected-comma = odottamaton pilkku
json-reason-expected-a-string-key = odotettiin avainta merkkijonona
json-reason-expected = odotettiin kaksoispistettä
json-reason-expected-or-a-closing-bracket = odotettiin pilkkua tai sulkevaa sulkua
json-reason-expected-a-value = odotettiin arvoa
json-reason-empty-document = tyhjä asiakirja
json-reason-unexpected-end-of-input = syöte loppui kesken
json-reason-too-deeply-nested-to-format = liian syvä sisäkkäisyys muotoiltavaksi
tools-compare = Vertaa…
compare-need-two = Avaa toinen välilehti vertailua varten.
compare-pick-placeholder = Vertaa tiedostoa { $name } tiedostoon
compare-count = { $count ->
    [0] Ei eroja
    [one] 1 muutos
   *[other] { $count } muutosta
    }
compare-to-left = Kopioi tämä muutos vasemmalle
compare-to-right = Kopioi tämä muutos oikealle
compare-stale = Asiakirja muuttui vertailun aikana. Vertailu päivitettiin; yritä uudelleen.
view-structured = Rakenteinen näkymä (CSV, JSON, XML, YAML)
csv-delimiter = Erotin
csv-delimiter-comma = Pilkku
csv-delimiter-semicolon = Puolipiste
csv-delimiter-tab = Sarkain
csv-delimiter-pipe = Pystyviiva
csv-rows = { $count ->
    [one] 1 rivi
   *[other] { $count } riviä
    }
csv-unterminated = Sulkematon lainausmerkki rivillä { $line }
csv-truncated = Näytetään ensimmäiset 200 000 riviä
csv-edit-cell = Muokkaa solua
csv-insert-row-below = Lisää rivi alle
csv-delete-row = Poista rivi
csv-read-only = Tiedosto on vain luettavissa, joten taulukkoa ei voi muokata
json-more = … { $count } lisää
json-edit-value = Muokkaa arvoa
json-rename-key = Nimeä avain uudelleen
json-add-after = Lisää perään
json-add-inside = Lisää sisään
json-delete-node = Poista
json-read-only = Tiedosto on vain luettavissa, joten puuta ei voi muokata
json-invalid-value = Arvo ei ole kelvollista JSONia
json-duplicate-key = Objektissa on jo samanniminen avain
xml-edit-value = Muokkaa arvoa
xml-edit-text = Muokkaa tekstiä
xml-rename = Nimeä uudelleen
xml-add-attribute = Lisää attribuutti
xml-add-child = Lisää alielementti
xml-add-after = Lisää perään
xml-delete = Poista
xml-invalid-name = Nimi ei kelpaa XML-nimeksi
xml-duplicate-attribute = Elementillä on jo samanniminen attribuutti
xml-not-well-formed = Muutoksen jälkeen XML ei olisi kelvollista
yaml-not-preserved = Muutos muuttaisi YAMLin muitakin kohtia
yaml-key-too-long = Avain voi olla enintään 1024 merkkiä pitkä
yaml-read-only-flow = Sulkeiden sisään kirjoitettua (flow-tyylistä) rakennetta ei voi vielä muokata puussa
yaml-read-only-anchor = Arvoja, joilla on ankkuri (&), ei voi muokata puussa
yaml-read-only-tag = Arvoja, joilla on tagi (!), ei voi muokata puussa
yaml-read-only-alias = Aliaksia (*) ei voi muokata puussa
yaml-read-only-block-scalar = Tekstilohkoja (| tai >) ei voi vielä muokata puussa
yaml-read-only-complex-key = Monimutkaisia avaimia ei voi muokata puussa
yaml-read-only-document = Puussa voi muokata vain ensimmäistä dokumenttia
yaml-read-only-layout = Kohta jakaa rivinsä muun sisällön kanssa, joten sitä ei voi muuttaa tässä
yaml-read-only-only-child = Ainoaa kohtaa ei voi poistaa
dialog-open-link-title = Avataanko linkki selaimessa?
dialog-open-mail-title = Avataanko tämä osoite sähköpostiohjelmassa?
dialog-open-link-host = Vie osoitteeseen: { $host }
button-open = Avaa
link-blocked = Tämäntyyppistä linkkiä ei avata turvallisuussyistä.
open-link-none = Kohdistimen kohdalla ei ole verkko- eikä sähköpostiosoitetta.
link-not-found = Linkitettyä tiedostoa ei löydy: { $target }
enc-windows-1252 = Länsieurooppalainen
enc-iso-8859-15 = Länsieurooppalainen
enc-windows-1250 = Keskieurooppalainen
enc-iso-8859-2 = Keskieurooppalainen
enc-windows-1251 = Kyrillinen
enc-koi8-r = Kyrillinen
enc-windows-1253 = Kreikkalainen
enc-windows-1254 = Turkkilainen
enc-windows-1255 = Heprealainen
enc-windows-1256 = Arabialainen
enc-windows-1257 = Balttilainen
enc-windows-874 = Thai
enc-shift_jis = Japanilainen
enc-euc-jp = Japanilainen
enc-gb18030 = Kiina, yksinkertaistettu
enc-big5 = Kiina, perinteinen
enc-euc-kr = Korealainen
file-reopen-encoding = Avaa uudelleen merkistöllä…
file-save-encoding = Tallenna merkistöllä…
encoding-reopen-title = Avaa uudelleen merkistöllä
encoding-save-title = Tallenna merkistöllä
encoding-not-exact = Tällä merkistöllä tiedostoa ei voi avata muuttamatta sitä: { $reason }
encoding-unencodable = Merkkiä ”{ $character }” ei voi tallentaa merkistöllä { $encoding }. Valitse toinen merkistö tai muuta tekstiä; mitään ei kirjoitettu.
encoding-save-first = Tallenna tai kumoa muutokset ennen kuin avaat toisella merkistöllä.
image-remote = Etäkuvia ei ladata.
image-blocked = Vain tämän asiakirjan kansiossa olevat kuvat näytetään.
image-unsupported = Kuvamuotoa ei tueta.
image-too-large = Kuva on liian suuri näytettäväksi.
image-unreadable = Kuvaa ei voitu lukea.
settings-theme-high-contrast = Suuri kontrasti, tumma
settings-theme-high-contrast-light = Suuri kontrasti, vaalea
view-fold = Laskosta
view-unfold = Avaa laskos
view-unfold-all = Avaa kaikki laskokset
settings-shortcuts = Pikanäppäimet
settings-keymap-preset = Pohja
settings-keymap-default = Text³
settings-keymap-notepadpp = Notepad++
settings-shortcut-change = Vaihda
settings-shortcut-reset = Palauta
settings-shortcut-press = Paina pikanäppäintä… (Esc peruu)
settings-shortcut-moved = Pikanäppäin siirrettiin komennolta:
edit-find-in-folder = Etsi kansiosta…
folder-search-placeholder = Etsi kansiosta
folder-search-ignored = Etsi myös ohitettavista tiedostoista
folder-search-ignored-detail = Etsii myös siitä, minkä .gitignore nimeää, ja koontikansioista, kuten target. Piilotiedostot ohitetaan edelleen.
folder-search-ignored-count = Ohitettuja kohteita, joista ei etsitty: { $count }
folder-search-run = Hae
folder-search-stop = Pysäytä
folder-search-no-folder = Valitse kansio
folder-search-summary = { $count ->
    [one] 1 osuma
   *[other] { $count } osumaa
    } { $files ->
    [one] 1 tiedostossa
   *[other] { $files } tiedostossa
    }
app-check-updates = Tarkista päivitykset…
update-checking = Tarkistetaan päivityksiä…
update-up-to-date = Text³ { $version } on uusin versio.
update-no-releases = Text³:sta ei ole vielä julkaistu versioita.
update-failed = Päivityksiä ei voitu tarkistaa: { $reason }
update-invalid = odottamaton vastaus
update-available-title = Text³ { $version } on saatavilla
update-available-body = Avaa lataussivu hakeaksesi sen. Text³ ei lataa eikä asenna mitään itse.
update-open-page = Avaa lataussivu
update-later = Myöhemmin
settings-check-updates = Tarkista päivitykset
settings-check-updates-detail = Kysyy github.comista kerran päivässä tämän kanavan uusinta versiota. Mitään muuta ei lähetetä.
first-run-check-updates = Tarkista päivitykset kerran päivässä
first-run-check-updates-detail = Kysyy github.comista uusinta julkaisua. Mitään muuta ei lähetetä. Voit muuttaa tätä myöhemmin kohdassa Asetukset › Yleiset.
first-run-check-updates-nightly-detail = Etsii yökäännöksiä, jotka tehdään jokaisesta muutoksesta eikä niitä testata kuten julkaisuja. Kysyy github.comista kerran päivässä. Mitään muuta ei lähetetä. Voit muuttaa tätä myöhemmin kohdassa Asetukset › Yleiset.
settings-updates-off = Pois
settings-updates-stable = Vakaat julkaisut
settings-updates-nightly = Yökäännökset
settings-updates-nightly-detail = Yökäännökset tehdään jokaisesta muutoksesta eikä niitä testata kuten julkaisuja. Kysyy github.comista kerran päivässä. Mitään muuta ei lähetetä.
update-status-available = Text³ { $version } on saatavilla
update-status-nightly = Uudempi yökäännös on saatavilla ({ $date })
update-nightly-title = Uudempi yökäännös on saatavilla
update-nightly-body = Käännetty { $date }. Avaa lataussivu hakeaksesi sen. Text³ ei lataa eikä asenna mitään itse.
file-local-history = Paikallinen historia…
menu-local-history = Paikallinen historia
file-clear-history = Tyhjennä paikallinen historia…
history-title = Tiedoston { $name } paikallinen historia
history-open = Avaa
history-restore = Palauta
history-empty = Tallennettuja versioita ei vielä ole. Jokaisesta tallennuksesta säilytetään kopio.
history-unreadable = Tätä versiota ei voitu lukea.
history-just-now = Juuri nyt
history-minutes-ago = { $count ->
    [one] 1 minuutti sitten
   *[other] { $count } minuuttia sitten
    }
history-hours-ago = { $count ->
    [one] 1 tunti sitten
   *[other] { $count } tuntia sitten
    }
history-days-ago = { $count ->
    [one] 1 päivä sitten
   *[other] { $count } päivää sitten
    }
history-purge-title = Poistetaanko koko paikallinen historia?
history-purge-body = Kaikkien tiedostojen tallennetut kopiot poistetaan tältä tietokoneelta. Itse tiedostoihin ei kosketa.
history-purge-confirm = Poista historia
history-purged = Paikallinen historia poistettiin.
settings-local-history = Säilytä tallennettujen tiedostojen paikallinen historia
settings-local-history-detail = Säilyttää enintään 50 versiota tiedostoa kohden 30 päivän ajan, vain tällä tietokoneella.
file-open-log = Avaa lokikatseluun…
log-lines = { $count ->
    [one] 1 rivi
   *[other] { $count } riviä
    }
log-indexing = Luetaan… { $percent } %
log-matches = { $count ->
    [one] 1 osuva rivi
   *[other] { $count } osuvaa riviä
    }
log-filter-hint = Suodata rivejä
log-bad-pattern = Virheellinen haku
log-follow = Seuraa
log-opened-large = { $name } on suuri, joten se avattiin vain luettavaksi lokikatseluun.
tab-pin = Kiinnitä välilehti
tab-unpin = Irrota välilehti
edit-add-cursor-above = Lisää kohdistin yläpuolelle
edit-add-cursor-below = Lisää kohdistin alapuolelle
edit-add-cursors-to-line-ends = Lisää kohdistimet rivien loppuihin
view-word-wrap = Rivitys
view-check-spelling = Tarkista oikeinkirjoitus
menu-go-to = Siirry
edit-next-spelling-error = Seuraava kirjoitusvirhe
edit-prev-spelling-error = Edellinen kirjoitusvirhe
spell-no-suggestions = Ei ehdotuksia
spell-add = Lisää sanastoon
spell-ignore = Ohita tässä asiakirjassa
spell-no-errors = Ei kirjoitusvirheitä.
spell-dictionary-add-failed = Sanaa ei voitu lisätä: { $error }. Tallennetut sanat säilyivät ennallaan. Tarkista henkilökohtaisen sanaston tiedosto ja yritä uudelleen.
spell-search-paused = Kirjoitusvirheiden haku on vielä kesken. Jatka painamalla uudelleen { $shortcut }.
spell-search-paused-no-shortcut = Kirjoitusvirheiden haku on vielä kesken. Jatka valitsemalla uudelleen { $command }.
spell-misspelled = Kirjoitusvirhe: { $word }. Ehdotukset: { $suggestions }.
spell-misspelled-no-suggestions = Kirjoitusvirhe: { $word }. Ei ehdotuksia.
spell-needs-dictionary = Oikeinkirjoituksen tarkistus tarvitsee Hunspell-sanaston. Asenna sanasto kielellesi (esimerkiksi hunspell-fi).
spell-needs-windows-language = Oikoluku tarvitsee Windowsin kielen, jossa on oikeinkirjoitus. Lisää se kohdassa Asetukset › Aika ja kieli › Kieli ja alue.
spell-unavailable = Oikeinkirjoituksen tarkistus ei ole vielä käytettävissä tässä järjestelmässä.
settings-spelling-language = Oikeinkirjoituksen kieli
settings-spelling-match = Automaattinen (omat kielesi)
view-minimap = Pienoiskartta
view-invisible-characters = Näkymättömät merkit
status-invisibles-on = Näkymättömät merkit näytetään.
status-invisibles-off = Näkymättömät merkit on piilotettu.
view-indent-guides = Sisennysviivat
status-indent-guides-on = Sisennysviivat näytetään.
status-indent-guides-off = Sisennysviivat on piilotettu.
view-column-guide = Sarakeviiva
status-wrap-on = Pitkät rivit rivitetään nyt ikkunan levyiseksi.
status-wrap-off = Pitkiä rivejä ei enää rivitetä.
settings-word-wrap = Rivitä pitkät rivit
settings-minimap = Näytä pienoiskartta
settings-invisibles = Näytä näkymättömät merkit
settings-indent-guides = Näytä sisennysviivat
settings-indent-guides-detail = Koodi-, asetus- ja datatiedostoissa.
settings-color-swatches = Näytä värinäytteet
settings-column-guide = Näytä sarakeviiva
settings-guide-column = Viivan sarake
settings-suggest-words = Ehdota sanoja koodia kirjoitettaessa
settings-suggest-words-detail = Näyttää kolmen kirjaimen jälkeen sopivat sanat avoimista välilehdistä ja kielen avainsanat. Markdownissa ja pelkässä tekstissä käytä Muokkaa-valikon Täydennä sana -komentoa.
settings-close-pairs = Sulje sulkeet ja lainausmerkit automaattisesti
settings-close-pairs-detail = Koodi-, asetus- ja datatiedostoissa. Sulkee myös HTML- ja XML-tagit. Kun tekstiä on valittuna, kirjoitettu sulje tai lainausmerkki tulee sen ympärille.
settings-mark-word = Merkitse valitun sanan muut esiintymät
edit-go-to-line = Siirry riville…
edit-go-to-heading = Siirry otsikkoon…
edit-go-to-matching-bracket = Siirry vastinsulkuun
edit-select-inside-brackets = Valitse sulkujen sisältö
bracket-no-match = Vastinsulkua ei löytynyt.
goto-line-hint = Rivi tai rivi:sarake
goto-line-note = { $count ->
    [one] Asiakirjassa on 1 rivi.
   *[other] Asiakirjassa on { $count } riviä.
    }
goto-line-invalid = Anna rivinumero ja halutessasi :sarake.
goto-heading-hint = Suodata otsikoita kirjoittamalla
goto-heading-none = Tässä asiakirjassa ei ole otsikoita.
edit-goto-anything = Siirry mihin tahansa…
goto-anything-hint = Tiedoston nimi tai :rivi, @symboli, #teksti
goto-anything-line = Siirry riville { $line }
goto-anything-open = auki
goto-anything-scanning = Haetaan tiedostoja kansiosta { $folder }…
goto-anything-scanned = Tiedostoja kansiossa { $folder }: { $count }
goto-anything-ignored = Ohitettuja kohteita, joita ei näytetä: { $count }
goto-anything-limit = Kansiosta { $folder } näytetään vain ensimmäiset { $max } tiedostoa.
folder-search-no-access = Ei käyttöoikeutta kansioon { $folder }. Valitse kansio, jotta siitä voi hakea.
folder-access-message = Valitse { $folder }, jotta Text³ saa käyttää sen tiedostoja.
goto-anything-no-access = Ei käyttöoikeutta kansioon { $folder }. Valitse kansio, jotta sen tiedostot näkyvät.
folder-choose = Valitse kansio…
goto-anything-symbols-none = Tässä asiakirjassa ei ole symboleita.
goto-anything-matches-none = Tästä asiakirjasta ei löytynyt osumia.
format-xml = XML
format-yaml = YAML
tools-tree-error = Virheellinen { $format } rivillä { $line }, sarakkeessa { $column }: { $reason }
edit-select-next-occurrence = Valitse seuraava esiintymä
tools-record-macro = Aloita tai lopeta makron tallennus
tools-play-macro = Toista makro
macro-recording = Makroa tallennetaan
macro-recorded = { $count ->
    [one] Makro tallennettu: 1 vaihe.
   *[other] Makro tallennettu: { $count } vaihetta.
    }
tools-compare-saved = Vertaa tallennettuun versioon
tools-compare-clipboard = Vertaa leikepöytään
compare-saved-label = { $name } (levyllä)
compare-clipboard-label = Leikepöytä
compare-saved-failed = Tallennettua tiedostoa ei voitu lukea: { $reason }
compare-clipboard-empty = Leikepöydällä ei ole tekstiä vertailtavaksi.
error-save-disk-full = Tiedostoa { $name } ei tallennettu: levy on täynnä. Levyllä oleva tiedosto ei muuttunut, ja tekstisi on yhä tallessa. Vapauta tilaa tai tallenna muualle valitsemalla Tallenna nimellä.
error-save-permission = Tiedostoa { $name } ei tallennettu: sinulla ei ole oikeutta kirjoittaa siihen sijaintiin. Levyllä oleva tiedosto ei muuttunut. Tallenna muualle valitsemalla Tallenna nimellä.
error-save-read-only-volume = Tiedostoa { $name } ei tallennettu: levy on vain luku -tilassa. Levyllä oleva tiedosto ei muuttunut. Tallenna muualle valitsemalla Tallenna nimellä.
auto-save-refused = Ei tallennettu automaattisesti: { $reason }
auto-save-changed = muuttunut levyllä
auto-save-read-only = vain luku
auto-save-disk-full = levy on täynnä
auto-save-permission = ei kirjoitusoikeutta
auto-save-missing = ei enää levyllä
auto-save-encoding = merkki puuttuu koodauksesta { $encoding }
disk-reloaded = { $name } muuttui levyllä ja ladattiin uudelleen. Kumoa palauttaa muutoksen.
disk-changed = Muuttunut levyllä
disk-unreadable = Levyltä ei voitu lukea
disk-gone = Ei enää levyllä
disk-keep = Pidä oma versioni
replace-preview-title = { $count ->
    [one] Korvataanko 1 osuma?
   *[other] Korvataanko { $count } osumaa?
    }
replace-preview-confirm = { $count ->
    [one] Korvaa 1
   *[other] Korvaa { $count }
    }
replace-preview-more = Vain 200 ensimmäistä muuttuvaa riviä näytetään.
replace-preview-stale = Asiakirja muuttui, joten mitään ei korvattu. Valitse Korvaa kaikki uudelleen.
encoding-detected = Avattiin merkistöllä { $encoding } (tunnistettu tiedoston sisällöstä).
encoding-suggested = Tiedoston sisällön perusteella ehdotettu: { $encoding }. Tarkista esikatselu ennen avaamista.
app-about = Tietoja Text³:sta
menu-help = Ohje
app-help = Text³-ohje
app-keyboard-shortcuts = Pikanäppäimet
app-report-problem = Ilmoita ongelmasta
about-version = Versio { $version }
about-license = Vapaa ja avoin lähdekoodi Mozilla Public License 2.0 -lisenssillä.
about-ai = Kehitetty tekoälyn avulla (Anthropicin Claude) ylläpitäjän johdolla.
about-notices = Kolmansien osapuolten komponentit lisensseineen on lueteltu tiedostossa THIRD_PARTY_NOTICES, joka on mukana jokaisessa julkaisussa.
about-source = Lähdekoodi ja palautteet GitHubissa
about-privacy = Tietosuojakäytäntö
about-sponsor = Tue Text³:a GitHubissa
about-support = Text³ on ilmainen, toimii ilman verkkoyhteyttä eikä sisällä mainoksia tai seurantaa. Sponsorointi rahoittaa sen kehitystä.
about-support-store = Text³ on ilmainen ja toimii ilman verkkoyhteyttä, ilman mainoksia ja seurantaa.
about-star = Anna Text³:lle tähti GitHubissa
support-title = Tue Text³:a
support-sponsor = Tue GitHubissa
support-star = Anna tähti GitHubissa
support-thanks = Kiitos, että käytät Text³:a.
support-done = Valmis
support-dont-show = Älä näytä tätä uudelleen
settings-support-note = Näytä tukimuistutus päivitysten jälkeen
support-link-hint = Avaa github.comin selaimessa
# The optional support purchase of the store builds. "Support" means backing
# the project, not technical help; do not write "donate". $price is the
# store's own price text, such as "4.99 €".
app-support = Tue Text³:a…
support-once = Tukiosto on kertamaksu. Se on vapaaehtoinen eikä avaa mitään lisää.
support-buy = Tue summalla { $price }
support-loading = Haetaan hintoja kaupasta.
support-unreachable = Kauppaan ei saatu yhteyttä.
support-retry = Yritä uudelleen
support-disabled = Ostot on poistettu käytöstä tällä laitteella.
support-working = Odotetaan kauppaa.
support-pending = Odotetaan hyväksyntää.
support-failed = Osto ei mennyt läpi.
support-bought = Kiitos tuestasi.
tools-xml-validate = Tarkista XML
tools-yaml-validate = Tarkista YAML
tools-markup-valid = Kelvollinen { $format }.
file-open-recent = Avaa viimeaikainen…
file-save-all = Tallenna kaikki
file-revert = Palauta tallennettu versio
recent-hint = Suodata viimeaikaisia tiedostoja kirjoittamalla
recent-none = Viimeaikaisia tiedostoja ei vielä ole.
revert-title = Hylätäänkö tiedoston { $name } muutokset?
revert-body = Tiedosto ladataan uudelleen levyltä. Kumoa palauttaa muutoksesi.
revert-confirm = Hylkää ja lataa uudelleen
revert-done = { $name } ladattiin uudelleen levyltä.
status-saved-all = { $count ->
    [0] Ei tallennettavaa.
    [one] 1 tiedosto tallennettiin.
   *[other] { $count } tiedostoa tallennettiin.
    }
edit-toggle-comment = Kommentoi rivit / poista kommentointi
edit-complete-word = Täydennä sana
menu-bookmarks = Kirjanmerkit
edit-toggle-bookmark = Vaihda kirjanmerkki
edit-next-bookmark = Seuraava kirjanmerkki
edit-prev-bookmark = Edellinen kirjanmerkki
edit-go-to-bookmark = Siirry kirjanmerkkiin…
edit-clear-bookmarks = Poista kirjanmerkit
bookmark-added = Kirjanmerkki lisätty riville { $line }.
bookmark-removed = Kirjanmerkki poistettu riviltä { $line }.
bookmark-wrapped-first = Jatkettiin ensimmäiseen kirjanmerkkiin.
bookmark-wrapped-last = Jatkettiin viimeiseen kirjanmerkkiin.
bookmark-none = Tässä asiakirjassa ei ole kirjanmerkkejä.
bookmark-cleared = Kirjanmerkit poistettu.
bookmark-hint = Suodata kirjanmerkkejä kirjoittamalla
bookmark-line = Rivi { $line }
menu-markdown = Markdown
edit-md-bold = Lihavointi
edit-md-italic = Kursivointi
edit-md-code = Koodi tekstissä
edit-md-link = Linkki
edit-md-heading = Otsikko
edit-md-bullet = Luettelo
edit-md-numbered = Numeroitu luettelo
edit-md-task = Tehtävälista
edit-md-quote = Lainaus
md-heading-level = Otsikkotaso { $level }.
md-heading-removed = Otsikko poistettu.
edit-indent = Sisennä rivit
edit-outdent = Poista rivien sisennys
comment-unsupported = Tällä tiedostotyypillä ei ole rivikommentteja.
completion-list = Ehdotukset
completion-count = { $count ->
    [one] Yksi ehdotus
   *[other] { $count } ehdotusta
    }
completion-none = Ei ehdotuksia
tab-close-others = Sulje muut välilehdet
tab-close-all = Sulje kaikki välilehdet
file-copy-path = Kopioi tiedostopolku
file-reveal-macos = Näytä Finderissa
file-reveal-windows = Näytä Resurssienhallinnassa
file-reveal-other = Näytä tiedostonhallinnassa
status-path-copied = Tiedostopolku kopioitiin.
tabs-kept-unsaved = { $count ->
    [one] 1 välilehti, jossa on tallentamattomia muutoksia, jätettiin auki.
   *[other] { $count } välilehteä, joissa on tallentamattomia muutoksia, jätettiin auki.
    }
status-indent-tabs = Sarkaimet
status-indent-spaces = Välilyönnit: { $count }
find-searching = Haetaan…
compare-ignore-whitespace = Ohita tyhjätila
tools-compare-file = Vertaa tiedostoon…
compare-file-failed = Vertailu tiedostoon { $name } ei onnistunut: { $reason }
cli-help =
    Käyttö:
      text3 [TIEDOSTO…]            avaa tiedostot
      text3 TIEDOSTO:12:5          avaa tiedosto riviltä ja sarakkeesta
      text3 --wait TIEDOSTO        odota, kunnes tiedostot on suljettu
      text3 -                      avaa toisen ohjelman tuloste
      text3 --diff VASEN OIKEA     vertaa kahta tiedostoa rinnakkain
      text3 --version              näytä versio
      text3 --help                 näytä tämä ohje
    Kirjoita -- ennen tiedostonimiä, jotka alkavat viivalla.
input-too-large = Syöte on yli { $size } Mt, eikä sitä avattu.
input-unreadable = Syötettä ei voitu lukea UTF-8- tai UTF-16-tekstinä.
cli-unknown-option = Tuntematon valitsin { $option }.
cli-diff-needs-two = --diff tarvitsee kaksi tiedostoa: text3 --diff VASEN OIKEA
window-move-tab-left = Siirrä välilehti vasemmalle
window-move-tab-right = Siirrä välilehti oikealle
edit-skip-occurrence = Ohita ja valitse seuraava esiintymä
edit-select-all-occurrences = Valitse kaikki esiintymät
too-many-cursors = Tarvittaisiin yli 10 000 kohdistinta. Mitään ei valittu.
no-word-at-cursor = Kohdistimen kohdalla ei ole sanaa.
edit-insert-at-cursors = Lisää tekstiä tai numeroita…
insert-at-cursors-hint = Tekstiä tai numeroita, kuten 1, 10+5, 001, 0x0A
insert-at-cursors-empty = Kirjoita tekstiä tai aloitusnumero ja halutessasi +askel tai -askel. Aloita heittomerkillä, jos haluat lisätä numeron tekstinä.
insert-at-cursors-numbers = Lisää { $values } kohtaan { $count ->
        [one] 1 kohdistin
       *[other] { $count } kohdistinta
    }
insert-at-cursors-text = Lisää ”{ $text }” kohtaan { $count ->
        [one] 1 kohdistin
       *[other] { $count } kohdistinta
    }
insert-at-cursors-below-zero = Sarja menee alle nollan kohdistimessa { $n }. Käytä pienempää askelta.
insert-at-cursors-too-large = Sarja on liian suuri kohdistimessa { $n }. Käytä pienempää alkua tai askelta.
insert-at-cursors-nothing = Mitään ei lisätty.
tools-play-macro-times = Toista makro useita kertoja…
macro-times-hint = Toistokerrat
macro-times-note = 1–{ $max }
macro-times-invalid = Anna luku väliltä 1–{ $max }.
view-outline = Jäsennys
view-distraction-free = Keskittymistila
focus-mode-on = Keskittymistila. Poistu painamalla Esc.
focus-mode-off = Keskittymistila pois
view-log-follow = Seuraa lokia
view-compare-ignore-whitespace = Ohita välilyönnit vertailussa
outline-empty = Dokumentissa ei ole otsikoita.
outline-close = Sulje jäsennys
folder-replace-placeholder = Korvaa tekstillä
folder-replace-name = Korvaa kansiossa tekstillä
folder-replace-run = Korvaa tiedostoissa…
replace-files-title = { $count ->
    [one] Korvataanko 1 osuma { $files ->
        [one] 1 tiedostossa
       *[other] { $files } tiedostossa
    }?
   *[other] Korvataanko { $count } osumaa { $files ->
        [one] 1 tiedostossa
       *[other] { $files } tiedostossa
    }?
}
replace-files-body = Välilehdellä auki olevat tiedostot muutetaan siellä, ja muutoksen voi kumota; tallenna ne itse. Muut tiedostot tallennetaan heti, ja niiden aiempi sisältö säilyy paikallisessa historiassa, jos se on käytössä. Jos tiedosto on sillä välin muuttunut levyllä, se ohitetaan.
replace-files-confirm = { $files ->
    [one] Korvaa { $files } tiedostossa
   *[other] Korvaa { $files } tiedostossa
}
replace-files-no-history = Paikallinen historia on pois päältä, joten nyt tallennettavia tiedostoja ei voi palauttaa.
replace-files-done = { $count ->
    [one] Korvattiin 1 osuma
   *[other] Korvattiin { $count } osumaa
} { $files ->
    [one] 1 tiedostossa
   *[other] { $files } tiedostossa
} ({ $open } auki välilehdillä, ei tallennettu).
replace-files-failed = { $failed ->
    [one] 1 tiedostoa ei muutettu:
   *[other] { $failed } tiedostoa jäi muuttamatta; ensimmäinen:
} { $first }
image-outside = Kuva on dokumentin kansion ulkopuolella.
image-allow = Näytä tämän kansion kuvat
cli-help-integration =
    Liittäminen tiedostonhallintaan (vain nykyiselle käyttäjälle):
      text3 --register            lisää Text³ "Avaa sovelluksella" -valikkoon (Linux, Windows)
      text3 --unregister          poista se sieltä
      text3 --default-apps[=plain,markdown,code,data,web]
                                  tee Text³:sta näiden tiedostojen oletussovellus
cli-registered = Text³ lisättiin "Avaa sovelluksella" -valikkoon. { $place }
cli-unregistered = Text³ poistettiin "Avaa sovelluksella" -valikosta.
cli-register-failed = Tiedostonhallinnan liitosta ei voitu muuttaa: { $reason }
cli-register-macos = macOS:ssä mitään ei tarvitse rekisteröidä: kun Text³.app on Ohjelmat-kansiossa, Finder tarjoaa sitä Avaa sovelluksella -valikossa.
cli-register-store-windows = Microsoft Storen versio ei tarvitse rekisteröintiä: Windows tarjoaa Text³:a Avaa sovelluksessa -valikossa, ja oletussovellukset valitaan kohdassa Asetukset › Sovellukset › Oletussovellukset.
cli-default-apps-set = Text³ avaa nyt nämä tiedostotyypit: { $types }
cli-default-apps-unknown = Tuntematon tiedostotyyppiryhmä: { $group }. Ryhmät: plain, markdown, code, data, web.
setup-title = Text³:n käyttöönotto
default-apps-title = Avaa tiedostot Text³:lla
default-apps-body = Text³ voi olla sovellus, joka avaa nämä tiedostot, kun kaksoisnapsautat niitä. Voit muuttaa tätä myöhemmin kohdassa Asetukset › Yleiset.
default-apps-body-windows = Windowsissa valitset oletussovellukset itse: Text³ avaa Asetukset › Oletussovellukset, jossa valitset Text³:n kullekin tiedostotyypille.
default-apps-unavailable = Tämä Text³-kopio ei voi muuttaa oletussovelluksia: se on siirrettävä kopio, tai macOS:ssä sitä ei käynnistetty Text³.app-sovelluksesta.
# Do not translate xdg-mime and xdg-utils (program and package names).
default-apps-unavailable-xdg = Text³ ei voi muuttaa oletussovelluksia: xdg-mime-ohjelma puuttuu. Asenna xdg-utils-paketti ja avaa tämä ikkuna sitten uudelleen.
default-apps-stopped = Taustatehtävä pysähtyi.
default-apps-plain = Tekstitiedostot ja lokit
default-apps-markdown = Markdown
default-apps-code = Lähdekoodi ja skriptit
default-apps-data = Data ja asetustiedostot
default-apps-web = Verkkosivut ja tyylit
default-apps-is-default = jo Text³
default-apps-apply = Tee Text³:sta oletus
default-apps-open-settings = Avaa Windowsin asetukset
default-apps-not-now = Ei nyt
default-apps-close = Sulje
window-close = Sulje
default-apps-done = Text³ avaa nyt valitut tiedostotyypit.
default-apps-settings-opened = Windowsin asetukset on auki: valitse Text³ tiedostotyypeille, jotka se avaa.
default-apps-failed = Oletussovelluksia ei voitu muuttaa: { $reason }
settings-default-apps = Oletussovellukset
settings-default-apps-button = Valitse tiedostotyypit…
settings-tab-general = Yleiset
settings-tab-editor = Editori
settings-tab-appearance = Ulkoasu
settings-shortcut-search = Hae komentoa tai näppäintä
settings-font = Fontti
settings-font-default = Sisäänrakennettu tasaväli
settings-font-filter = Suodata fontteja
settings-font-none = Ei sopivia fontteja
settings-font-count = { $count ->
    [one] 1 fontti
   *[other] { $count } fonttia
    }
settings-font-loading = Haetaan asennettuja fontteja…
settings-font-missing = Fonttia { $font } ei löytynyt; käytetään sisäänrakennettua fonttia.
language-auto = Tunnista automaattisesti
language-choose = Valitse tämän välilehden syntaksin kieli
tools-xml-format = Muotoile XML
tools-save-macro = Tallenna makro nimellä…
tools-play-saved-macro = Toista tallennettu makro…
tools-delete-saved-macro = Poista tallennettu makro…
macro-save-hint = Makron nimi
macro-save-note = Samanniminen tallennettu makro korvataan.
macro-save-empty = Ei tallennettavaa: tallenna ensin makro.
macro-saved = Makro tallennettu: { $name }
macro-deleted = Makro poistettu: { $name }
macro-name-invalid = Anna nimi, jossa on 1–{ $max } merkkiä yhdellä rivillä.
macro-save-too-large = Makro on liian pitkä tallennettavaksi.
macro-save-full = Tallennettuja makroja voi olla enintään { $max }. Poista ensin jokin.
macro-save-failed = Makrojen tallentaminen epäonnistui: { $error }
macro-saved-hint = Suodata tallennettuja makroja kirjoittamalla
macro-saved-none = Tallennettuja makroja ei vielä ole.
settings-shortcut-import-npp = Tuo Notepad++:sta…
settings-shortcut-import-npp-hint = Valitse Notepad++:n shortcuts.xml. Windowsissa se on kansiossa %AppData%\Notepad++\shortcuts.xml.
settings-shortcut-import-npp-done = Tuotiin Notepad++:sta: { $imported }. Ohitettiin: { $skipped }. Ristiriitoja jäljellä: { $conflicts }.
settings-shortcut-import-npp-failed = Tiedoston { $name } tuominen epäonnistui: { $reason }
settings-shortcut-import-npp-too-large = Tiedosto on yli 1 Mt.
settings-shortcut-import-npp-invalid = Tiedosto ei ole kelvollinen Notepad++:n shortcuts.xml.
view-split-right = Jaa oikealle
view-split-down = Jaa alas
view-close-pane = Sulje ruutu
view-focus-next-pane = Siirry seuraavaan ruutuun
view-focus-prev-pane = Siirry edelliseen ruutuun
view-focus-next-region = Siirry seuraavaan alueeseen
view-focus-prev-region = Siirry edelliseen alueeseen
status-pane-limit = Ruutuja on jo enimmäismäärä ({ $max }).
a11y-csv-grid = CSV-taulukko
a11y-log-lines = Lokin rivit
a11y-grid-cell = Rivi { $row }, sarake { $column }: { $name }
a11y-grid-cell-plain = Rivi { $row }, sarake { $column }
a11y-grid-column-header = Sarakkeen { $column } otsikko
a11y-grid-row-header = Rivi { $row }
a11y-edit-field = Muokataan: { $item }
a11y-json-tree = JSON-puu
a11y-xml-tree = XML-puu
a11y-yaml-tree = YAML-puu
a11y-tree-item = Taso { $level }
a11y-tree-item-expanded = Taso { $level }, laajennettu
a11y-tree-item-collapsed = Taso { $level }, supistettu
a11y-tree-object = Objekti, jäseniä: { $count }
a11y-tree-list = Lista, alkioita: { $count }
a11y-tree-element = Elementti { $name }
a11y-tree-attribute = Attribuutti { $name }
a11y-tree-text = Teksti
a11y-pane = Ruutu { $pane }, ruutuja yhteensä { $count }: { $name }
a11y-pane-active = Ruutu { $pane }, ruutuja yhteensä { $count }: { $name }, aktiivinen
a11y-pane-editor = Tekstieditori, ruutu { $pane }, ruutuja yhteensä { $count }: { $name }
a11y-mermaid-flowchart = Vuokaavio. Solmuja: { $nodes }, yhteyksiä: { $links }.
a11y-mermaid-sequence = Sekvenssikaavio. Osallistujia: { $participants }, viestejä: { $messages }.
a11y-mermaid-state = Tilakaavio. Tiloja: { $states }, siirtymiä: { $transitions }.
a11y-mermaid-class = Luokkakaavio. Luokkia: { $classes }, suhteita: { $relations }.
a11y-mermaid-er = ER-kaavio. Entiteettejä: { $entities }, suhteita: { $relations }.
a11y-mermaid-gantt = Gantt-kaavio, { $title }. Osioita: { $sections }, tehtäviä: { $tasks }, { $start }–{ $end }.
a11y-mermaid-gantt-untitled = Gantt-kaavio. Osioita: { $sections }, tehtäviä: { $tasks }, { $start }–{ $end }.
preview-mermaid-gantt-excludes = Pois jätettyjä päiviä ei huomioida; kestot lasketaan kalenteripäivinä.
a11y-mermaid-pie = Ympyräkaavio, { $title }. { $list }.
a11y-mermaid-pie-untitled = Ympyräkaavio. { $list }.
a11y-mermaid-journey = Käyttäjäpolku, { $title }. Osioita: { $sections }, tehtäviä: { $tasks }.
a11y-mermaid-journey-untitled = Käyttäjäpolku. Osioita: { $sections }, tehtäviä: { $tasks }.
preview-mermaid-journey-score = { $score }/5
a11y-mermaid-timeline = Aikajana, { $title }. Jaksoja: { $periods }, tapahtumia: { $events }.
a11y-mermaid-timeline-untitled = Aikajana. Jaksoja: { $periods }, tapahtumia: { $events }.
a11y-mermaid-mindmap = Miellekartta, { $root }. Ajatuksia: { $ideas }.
a11y-mermaid-quadrant = Nelikenttä, { $title }. Pisteet: { $list }.
a11y-mermaid-quadrant-untitled = Nelikenttä. Pisteet: { $list }.
preview-mermaid-pie-ignored = Nolla- tai negatiivisia arvoja ei näytetä.
a11y-task-empty = Tyhjä tehtävä
a11y-shortcut-change = Vaihda komennon { $command } pikanäppäin
a11y-shortcut-change-current = Vaihda komennon { $command } pikanäppäin, nyt { $keys }
a11y-shortcut-reset = Palauta komennon { $command } pikanäppäin
status-line-ending-choose = Vaihda tiedoston rivinvaihdot
status-encoding-choose = Avaa uudelleen tai tallenna toisella merkistökoodauksella
status-indent-choose = Muuta tämän tiedoston sisennystä
status-position-choose = Siirry riville
a11y-settings-sections = Asetusten osiot
a11y-tab-strip = Avoimet tiedostot
a11y-tab-unsaved = { $name }, tallentamattomia muutoksia
a11y-tab-log = { $name }, lokinäkymä, vain luku
a11y-tab-compare = { $left } verrattuna tiedostoon { $right }
migration-copied = Aiemman version asetukset ja tiedot kopioitiin Text³:een. Vanhat kansiot jätettiin ennalleen.

# Character and word count (status bar)
# How one thousand is written with digit grouping: the characters between
# 1 and 000 separate groups of three digits.
number-thousand = 1{ "\u00A0" }000
count-status = Merkit: { $chars } · Sanat: { $words }
count-status-selection = Merkit: { $chars } / { $total-chars } · Sanat: { $words } / { $total-words }
count-choose = Merkki-, sana-, rivi- ja tavumäärät
count-a11y-pending = Merkkejä ja sanoja ei ole vielä laskettu. Avaa, niin ne lasketaan.
count-heading-selection = Valinta
count-heading-document = Asiakirja
count-characters = Merkit
count-characters-no-spaces = Merkit (ilman välilyöntejä)
count-words = Sanat
count-lines = Rivit
count-bytes = Tavut ({ $encoding })
count-unencodable = Kaikkia merkkejä ei voi tallentaa koodauksella { $encoding }.
count-counting = Lasketaan…
settings-show-counts = Näytä merkki- ja sanamäärä tilarivillä
view-folder-sidebar = Kansiosivupalkki
file-open-folder = Avaa kansio…
view-reveal-in-sidebar = Näytä aktiivinen tiedosto sivupalkissa
sidebar-refresh = Päivitä
sidebar-close = Sulje kansiosivupalkki
sidebar-name = Kansiosivupalkki: { $folder }
sidebar-name-empty = Kansiosivupalkki
sidebar-empty-title = Kansiota ei ole avattu
sidebar-empty-body = Avaa kansio nähdäksesi sen tiedostot tässä.
sidebar-loading = Ladataan…
sidebar-more = { $count ->
    [one] … ja 1 muu
   *[other] … ja { $count } muuta
    }
sidebar-failed = Kansiota ei voitu lukea: { $reason }
sidebar-open = Avaa
sidebar-open-other-pane = Avaa toisessa ruudussa
sidebar-new-file = Uusi tiedosto
sidebar-new-folder = Uusi kansio
sidebar-rename = Nimeä uudelleen
sidebar-trash = Siirrä roskakoriin
sidebar-name-field = Nimi
sidebar-trashed = Siirretty { $bin ->
   *[other] roskakoriin
    }: { $name }
sidebar-bin-macos = roskakori
sidebar-bin-windows = roskakori
sidebar-bin-other = roskakori
sidebar-trash-title = Siirretäänkö { $name } { $bin ->
   *[other] roskakoriin
    }?
sidebar-trash-body = Kohteita sisällä: { $count }. Voit palauttaa sen { $bin ->
   *[other] roskakorista
    }.
sidebar-err-exists = { $name } on jo olemassa täällä.
sidebar-err-invalid = Nimi ei voi olla tyhjä eikä sisältää merkkejä \ : * ? { "\"" } < > |.
sidebar-err-outside = Tämä on avoimen kansion ulkopuolella.
sidebar-err-rename = Kohteen { $name } nimeäminen epäonnistui: { $reason }. Mitään ei muutettu.
sidebar-err-create = Kohteen { $name } luonti epäonnistui: { $reason }. Mitään ei muutettu.
sidebar-err-trash = Kohdetta { $name } ei voitu siirtää { $bin ->
   *[other] roskakoriin
    }: { $reason }. Sitä ei poistettu.
sidebar-renamed = Nimetty uudelleen: { $name }
sidebar-created = Luotu: { $name }
file-rename = Nimeä tiedosto uudelleen
goto-anything-no-folder = Tallenna tiedosto tai avaa kansio, niin sen tiedostot listataan.

language-open-folder = Avaa kielimääritysten kansio
language-folder-failed = Kielimääritysten kansiota ei voitu avata: { $reason }
language-loaded = Kieli ”{ $name }” ladattu.
language-error-line = { $file }, rivi { $line }: { $reason }
language-error-format = odotettiin muotoa avain = arvo
language-error-key = tuntematon avain ”{ $key }”
language-error-value = avaimella ”{ $key }” on arvo, joka ei ole sallittu
language-error-limit = avaimella ”{ $key }” on yli { $max } kohdetta
language-error-name = { $file }: nimi puuttuu tai toinen kieli käyttää jo sitä
language-error-size = { $file } on suurempi kuin { $max } kt
language-error-read = Tiedostoa { $file } ei voitu lukea: { $reason }
language-error-encoding = { $file } ei ole UTF-8-tekstiä
language-error-too-many = Tiedostoa { $file } ei luettu: vain { $max } ensimmäistä kielitiedostoa luetaan
language-error-skipped = { $error }. Tätä tiedostoa ei ladattu; muut kielet toimivat edelleen. Korjaa se ja tallenna uudelleen.

language-pick-hint = Suodata syntaksin kieliä kirjoittamalla
theme-error-line = { $file }, rivi { $line }: { $reason }
theme-error-format = odotettiin muotoa avain = arvo
theme-error-key = tuntematon avain ”{ $key }”
theme-error-color = ”{ $key }” ei ole #RRGGBB-väri
theme-error-style = ”{ $key }” voi värin jälkeen saada vain määreet bold, italic tai underline
theme-error-name = { $file }: nimi puuttuu
theme-error-size = { $file } on suurempi kuin { $max } kt
theme-error-encoding = { $file } ei ole UTF-8-tekstiä
theme-error-read = Tiedostoa { $file } ei voitu lukea: { $reason }
theme-error-too-many = Tiedostoa { $file } ei luettu: vain { $max } ensimmäistä teematiedostoa luetaan
theme-error-kept = { $error }. Teema säilyttää nykyisen ulkoasunsa; korjaa tiedosto ja tallenna uudelleen.
theme-file-missing = Teematiedosto puuttuu tai on tyhjä. Teema säilyttää nykyisen ulkoasunsa; palauta tiedosto ja tallenna se.
theme-contrast-low = Heikko kontrasti: ”{ $key }” taustalla ”{ $background }” on { $ratio }:1. Suositus on vähintään { $needed }:1.

file-print = Tulosta…
file-export-pdf = Vie PDF-tiedostoksi…
print-line-numbers = Rivinumerot
print-syntax-colors = Syntaksivärit
print-header-footer = Ylä- ja alatunniste
print-range = Tulostettava teksti
print-range-all = Koko teksti
print-range-selection = Valinta
print-markdown-label = Markdown:
print-markdown = Markdown
print-markdown-source = Lähde
print-markdown-preview = Esikatselu
print-page-of = Sivu { $page }/{ $pages }
print-preparing = Valmistellaan tiedostoa { $name } tulostusta varten
print-failed = Tiedostoa { $name } ei tulostettu. Tekstisi on ennallaan.
print-quit-waiting = Text³ sulkeutuu, kun { $name } on lähetetty tulostimeen. Lopeta uudelleen, niin se sulkeutuu heti.
print-quit-waiting-export = Text³ sulkeutuu, kun { $pdf } on tallennettu. Lopeta uudelleen, niin se sulkeutuu heti ilman sitä.
pdf-export-title = Vie PDF-tiedostoksi
pdf-export-button = Vie
pdf-export-selection = Vain valinta
pdf-exporting = Viedään { $pdf }. Pysäytä painamalla Esc.
pdf-exported = { $pdf } vietiin
pdf-export-failed = Tiedostoa { $pdf } ei tallennettu: { $reason }. Tekstisi on ennallaan. Valitse toinen paikka ja yritä uudelleen.
pdf-export-tab-closed = { $pdf } jäi viemättä: sen välilehti suljettiin.
pdf-reason-denied = kansioon ei saa tallentaa
pdf-reason-full = levy on täynnä
pdf-reason-no-printer = tulostin ”Microsoft Print to PDF” on poistettu käytöstä Windowsin ominaisuuksista tai sitä ei ole asennettu
pdf-reason-printer = tulostin ”Microsoft Print to PDF” ilmoitti ongelmasta tulostustyössä
pdf-reason-other = järjestelmä ei voinut kirjoittaa PDF-tiedostoa
pdf-reason-open = tiedosto on auki Text³:ssa
pdf-export-in-use = { $pdf } on toisen sovelluksen käytössä, joten sitä ei korvattu. Uusi PDF on { $kept }.
pdf-export-appeared = Tiedosto { $pdf } ilmestyi viennin aikana, joten sitä ei korvattu. Uusi PDF on { $kept }.
goto-anything-moved = Tämä pikanäppäin tulostaa nyt. Siirry mihin tahansa on { $shortcut }.
macos-local-network-usage = Antaa tulostusikkunan löytää tulostimet lähiverkostasi. Text³ ei käytä tätä mihinkään muuhun.

# Toolbar (#548)
view-toolbar = Työkalurivi
menu-show = Näytä tai piilota
settings-tab-toolbar = Työkalurivi
settings-toolbar-show = Näytä työkalurivi
settings-toolbar-items = Työkalurivin kohteet
settings-toolbar-move-up = Siirrä ylös
settings-toolbar-move-down = Siirrä alas
settings-toolbar-remove = Poista
settings-toolbar-add-command = Lisää komento…
settings-toolbar-add-separator = Lisää erotin
settings-toolbar-reset = Palauta oletus
settings-toolbar-hint = Komennot lisätään valitun kohteen jälkeen. Järjestä kohteita vetämällä.
settings-toolbar-separator = Erotin
settings-toolbar-empty = Työkalurivillä ei ole kohteita. Lisää komento tai palauta oletus.
settings-toolbar-moved = { $command }, sijainti { $position }/{ $count }
toolbar-customize = Mukauta työkaluriviä…
toolbar-hide = Piilota työkalurivi
toolbar-remove-item = Poista työkaluriviltä
toolbar-more = Lisää työkalurivin komentoja
a11y-toolbar = Työkalurivi
palette-add-to-toolbar = Valitse työkaluriville lisättävä komento
palette-on-toolbar = Työkalurivillä

# Toolbar appearance (#780)
toolbar-display = Näytä
toolbar-icons-only = Vain kuvakkeet
toolbar-icons-text = Kuvakkeet ja teksti
toolbar-text-only = Vain teksti
toolbar-icon-size = Kuvakekoko
toolbar-icon-small = Pieni
toolbar-icon-large = Suuri
toolbar-change-icon = Vaihda kuvake…
toolbar-reset-icon = Palauta kuvake

# Change marks against the committed version (#466)
tools-compare-committed = Vertaa kommitoituun versioon
compare-committed-label = Kommitoitu versio
edit-next-change = Seuraava muutos
edit-prev-change = Edellinen muutos
edit-stage-change = Vie muutos valmisteluun
edit-discard-change = Hylkää muutos
change-staged = Muutos { $index } / { $total } viety valmisteluun.
change-staged-unsaved = Muutos { $index } / { $total } viety valmisteluun editorin tekstistä (ei vielä tallennettu).
change-discarded = Muutos { $index } / { $total } hylätty.
change-already-staged = Muutos { $index } on jo valmisteltu.
change-none-here = Kohdistimen kohdalla ei ole muutosta.
change-err-no-git = Gitiä ei löytynyt. Mitään ei muutettu.
change-err-locked = Git on kiireinen toisen toiminnon takia (index.lock). Yritä hetken kuluttua uudelleen.
change-err-conflict = Tiedostossa on yhdistämisristiriitoja. Ratkaise ne ensin.
change-err-failed = Muutosta ei voitu viedä valmisteluun: { $reason }. Tekstisi on ennallaan.
change-err-encoding = Vain UTF-8-tiedostoja voi viedä valmisteluun. Mitään ei muutettu.
settings-change-marks = Merkitse muuttuneet rivit reunukseen
change-added = Muutos { $index }/{ $total }, { $count ->
    [1] rivi { $first }
   *[other] rivit { $first }–{ $last }
    }, lisätty
change-changed = Muutos { $index }/{ $total }, { $count ->
    [1] rivi { $first }
   *[other] rivit { $first }–{ $last }
    }, muutettu
change-deleted = Muutos { $index }/{ $total }, poistettu ennen riviä { $line }
change-deleted-end = Muutos { $index }/{ $total }, poistettu lopusta
change-none = Ei muutoksia viimeisimmän kommitin jälkeen.
change-not-committed = Tällä tiedostolla ei ole kommitoitua versiota.
change-too-large = Tiedosto on liian suuri muutosmerkinnöille.
compare-committed-unavailable = Kommitoidun version lukemista ei voitu aloittaa.
change-tip-added = Lisätty rivi
change-tip-changed = Muutettu rivi
change-tip-deleted = Rivejä poistettu yläpuolelta
settings-keymode = Näppäintila
settings-keymode-standard = Tavallinen
settings-keymode-vim = Vim
view-vim-mode = Vim-näppäimet
vim-mode-normal = NORMAALI
vim-mode-insert = LISÄYS
vim-mode-visual = VISUAALINEN
vim-mode-visual-line = VISUAALINEN RIVI
vim-announce-normal = Normaalitila
vim-announce-insert = Lisäystila
vim-announce-visual = Visuaalitila
vim-announce-visual-line = Visuaalinen rivitila
vim-too-large = Tuo määrä tuottaisi liikaa tekstiä. Mitään ei muutettu.
vim-label-search = Haku
vim-label-search-back = Haku taaksepäin
vim-label-command = Komentorivi
vim-not-found = Hakua ei löytynyt: { $pattern }
vim-no-search = Ei edellistä hakua
vim-not-a-command = Ei ole Text³-komento: { $text }
vim-press-esc = Mitään ei muutettu. Jatka painamalla Esc.
vim-macro-not-kept = Makroa { $name } ei nauhoitettu: hiirtä, valikoita ja hakuja ei voi toistaa.
vim-macro-none-yet = Toistettavaa makroa ei ole.
vim-macro-missing = Makroa { $name } ei ole.
vim-macro-ended = Makro pysäytettiin: se kesti liian kauan tai tuotti liikaa tekstiä. Kumoa peruu sen kokonaan.

# Extension packages, data only (#942). A package is a folder in the
# extensions folder; “package” and “extension” mean that, not a software
# update or a spelling dictionary.
extensions-open-folder = Avaa laajennuskansio
extensions-folder-failed = Laajennuskansiota ei voitu avata: { $reason }
menu-extensions = Laajennukset
extensions-install-folder = Asenna laajennus kansiosta…
extensions-install-file = Asenna laajennus tiedostosta…
extensions-file-filter = Laajennuspaketti
extensions-manage = Hallitse laajennuksia…
extensions-use = Käytä laajennuksia
extensions-none = Laajennuksia ei ole asennettu.
extension-not-loaded = Ei ladattu: { $reason }
extension-remove = Poista…
extension-remove-name = Poista ”{ $name }”…
extension-install-title = Asennetaanko ”{ $name }”?
extension-replace-title = Korvataanko ”{ $name }”?
extension-install-version = Versio { $version }
extension-install-author = Tekijä: { $author }
extension-install-description = Kuvaus: { $description }
extension-install-contents = Kielet: { $languages }, teemat: { $themes }, reseptit: { $recipes }
extension-install-data-only = Sisältää vain dataa. Koodia ei suoriteta.
extension-install-commands = Komennot: { $names }
extension-command-name = ”{ $name }”
extension-code-unavailable = Tämä Text³:n versio ei suorita laajennusten koodia, joten laajennuksen komennot eivät ole käytettävissä.
extension-install-hash = SHA-256
extension-replace-installed = Asennettu: versio { $version }
extension-replace-new = Uusi: versio { $version }
extension-replace-note = Asennetut tiedostot poistetaan.
extension-replace-unreadable = Asennettua versiota ei voi lukea.
extension-install-confirm = Asenna
extension-replace-confirm = Korvaa
extension-installed = Laajennus asennettu: { $name }
extension-preparing = Tarkistetaan laajennusta…
extension-same = Tämä laajennus on jo asennettu.
extension-install-failed = Ei asennettu: { $reason }. Mitään ei muutettu.
extension-error-archive = paketti on vioittunut tai sitä ei voi lukea
extension-error-entry = ”{ $file }”: polku ei ole sallittu
extension-error-duplicate = ”{ $file }” esiintyy kahdesti
extension-error-archive-size = paketti purkautuu liian suureksi
extension-error-write = tiedostoja ei voitu kirjoittaa
extension-error-changed = asennettu laajennus muuttui valintaikkunan näyttämisen jälkeen
extension-error-read = tiedostoja ei voitu lukea
extension-what-mb = Mt
extension-error-package = { $package }: { $reason }
extension-error-manifest = package.toml puuttuu tai on virheellinen
extension-error-id = kansion nimessä saa olla vain a-z, 0-9 ja ”-”, enintään 32 merkkiä
extension-error-file-id = tiedoston nimessä saa olla vain a-z, 0-9 ja ”-”, enintään 32 merkkiä
extension-error-limit = yli { $max } { $what }
extension-what-packages = pakettia
extension-what-files = tiedostoa
extension-error-link = ”{ $file }” on linkki; linkkejä ei seurata
extension-error-recipe = { $file } ei ole UTF-8-tekstiä, jonka koko on enintään { $max } kt
extension-error-module = { $file } puuttuu tai on suurempi kuin { $max } Mt
extension-error-wasm = { $file } ei ole WebAssembly-moduuli
extension-error-api = package.toml pyytää sellaista ”api”-versiota, jota tässä Text³:n versiossa ei ole
extension-error-commands = komennot vaativat rivin ”api = 1”, avaimet ”command.1”–”command.16”, kullakin 1–40 merkin nimi ilman lainausmerkkejä, ja tiedoston { $file }
extension-error-clash = ”{ $name }” on jo käytössä; tätä ei ladattu
extension-error-claimed = ”{ $name }” käyttää tiedostotyyppejä, jotka sisäänrakennettu kieli jo hoitaa; tätä ei ladattu
extension-error-more = ja { $count } muuta ongelmaa
tools-run-extension-command = Suorita laajennuksen komento…
extension-command-entry = Laajennus ”{ $package }”: { $command }
extension-command-hint = Valitse laajennuksen komento
extension-command-none = Ei laajennuskomentoja. Asenna laajennus, jossa niitä on.
extension-command-done = { $name } valmistui.
extension-command-failed = { $name } ei suorittunut: { $reason }. Tekstiäsi ei muutettu.
extension-command-message = { $name } ei muuttanut mitään. Laajennuksen viesti: { $message }
extension-command-stale = Välilehti tai teksti muuttui, kun { $name } oli käynnissä. Tekstiäsi ei muutettu.
extension-command-dialog = Valintaikkuna oli auki, kun { $name } valmistui. Tekstiäsi ei muutettu.
extension-reason-limit = se tarvitsee enemmän aikaa tai muistia kuin laajennus saa käyttää
extension-reason-input = teksti on suurempi kuin { $max } Mt
extension-reason-result = tulos on liian suuri
extension-reason-code = sen koodia ei voitu suorittaa
extension-reason-changed = sen tiedostot muuttuivat; valitse se uudelleen
extension-reason-encoding = tämä tiedosto ei ole UTF-8-muodossa
extension-reason-cancelled = se peruutettiin
extension-reason-gone = laajennus on poistettu käytöstä tai koneelta
extension-turned-off = Laajennus ”{ $name }” poistettiin käytöstä, kun raja ylittyi kolme kertaa. Voit ottaa sen käyttöön kohdassa Asetukset › Laajennukset.
extension-install-code = Sisältää koodia: { $count ->
        [one] 1 tekstikomento
       *[other] { $count } tekstikomentoa
    }. Koodi saa vain tekstin, jolle suoritat sen, ja muutaman tiedon siitä (kieli, rivinvaihto, sarkaimen leveys). Sillä ei ole pääsyä tiedostoihisi eikä verkkoon.
extension-what-recipe-mb = Mt reseptitiedostoja

settings-icons = Kuvakkeet
settings-icons-default = Text³ (oletus)
icon-pack-error-size = Kuvakepaketti ”{ $name }” on suurempi kuin { $max } kt; käytetään sisäänrakennettuja kuvakkeita
icon-pack-error-encoding = Kuvakepaketti ”{ $name }” ei ole UTF-8-tekstiä; käytetään sisäänrakennettuja kuvakkeita
icon-pack-error-read = Kuvakepakettia ”{ $name }” ei voitu lukea: { $reason }
icon-pack-skipped = Kuvakepaketti ”{ $name }”: { $count } ei käytössä, tilalla ovat sisäänrakennetut kuvakkeet. Ensimmäinen ongelma rivillä { $line }: { $reason }
icon-pack-why-syntax = ei ymmärretty
icon-pack-why-range = luku on välin -2…18 ulkopuolella (ympyrän säde 0,1…10)
icon-pack-why-size = liian monta osaa tai pistettä
icon-pack-why-duplicate = kuvake on määritelty kahdesti
icon-pack-why-many = vain 200 ensimmäistä kuvaketta luetaan

# Recipes (#956)
menu-recipes = Reseptit
tools-run-recipe = Suorita resepti…
tools-open-recipes-folder = Avaa reseptikansio
recipe-palette-entry = Resepti: { $name }
recipe-pick-hint = Valitse suoritettava resepti
recipe-pick-none = Ei vielä reseptejä. Lisää .t3recipe.json-tiedostot reseptikansioon (Työkalut › Reseptit › Avaa reseptikansio).
recipe-error-step-failed = Vaihe { $n } ({ $action }) ei onnistunut: { $reason }. Tekstiäsi ei muutettu.
recipe-error-unknown-step = Tämä resepti käyttää toimintoa, jota Text³ ei tunne ({ $id }). Sitä ei suoritettu.
recipe-error-invalid = Tämä reseptitiedosto ei kelpaa. Tekstiäsi ei muutettu.
recipe-cancelled = Resepti peruttu. Tekstiäsi ei muutettu.
recipe-done = Resepti valmis. Vaiheita: { $count }. Kumoa palauttaa muutoksen.
recipe-stale = Teksti muuttui reseptin aikana. Tekstiäsi ei muutettu.
recipe-reason-too-large = tulos on suurempi kuin 64 Mt
recipe-running = Suoritetaan { $name }…
recipe-preview-title = Esikatselu: { $name }
recipe-preview-confirm = Käytä reseptiä
recipe-folder-failed = Reseptikansiota ei voitu avata: { $reason }
recipe-loading = Etsitään reseptejä…
recipe-error-crashed = Resepti pysähtyi odottamatta. Tekstiäsi ei muutettu.
recipe-example-tidy-lines = Siisti rivit
recipe-example-unique-sorted = Yksilölliset lajitellut rivit
recipe-example-base64-json = Pura Base64 luettavaksi JSONiksi
recipe-example-json-url = Tiivistä JSON URL-osoitteeseen
recipe-example-spaces-lf = Välilyönnit ja LF
recipe-example-label = { $name } (esimerkki)
tools-copy-example-recipe = Kopioi esimerkkiresepti…
recipe-copy-hint = Valitse kopioitava esimerkki
recipe-copied = Kopioitu resepteihisi: { $name }
recipe-copy-failed = Esimerkkiä ei voitu kopioida: { $reason }
tools-save-recipe = Tallenna viime toiminnot reseptiksi…
recipe-save-hint = Reseptin nimi
recipe-save-note = Vaiheet: { $steps }. Samanniminen oma reseptisi korvataan.
recipe-save-empty = Ei tallennettavaa. Käytä ensin jotakin Työkalut-valikon toimintoa, esimerkiksi rivien lajittelua.
recipe-save-too-long = Enintään { $max } toimintoa voidaan tallentaa. Mitään ei tallennettu.
recipe-save-full = Tallennettuja reseptejä voi olla enintään { $max }. Poista ensin jokin.
recipe-saved = Resepti tallennettu: { $name }
recipe-save-failed = Reseptiä ei voitu tallentaa: { $reason }
tools-new-recipe = Uusi resepti…
tools-edit-recipe = Muokkaa reseptiä…
recipe-editor-title = Reseptieditori
recipe-edit-hint = Valitse muokattava resepti
recipe-steps = Vaiheet
recipe-add-step = Lisää vaihe…
recipe-no-steps = Ei vielä vaiheita. Lisää vaihe.
recipe-step-remove-empty = Poista tyhjät rivit
recipe-step-reverse = Käännä rivien järjestys
recipe-name-taken = Tämänniminen resepti on jo olemassa.
settings-editor-example-recipes = Näytä esimerkkireseptit
save-cut-title = Tiedoston { $name } tallennus jäi kesken
save-cut-incomplete = Tiedosto voi olla vajaa.
save-cut-missing = Tiedostoa ei enää ole levyllä.
save-cut-unchecked = Text³ ei voi nyt lukea tiedostoa, joten se voi olla vajaa.
save-cut-kept = Text³ säilytti kopion tekstistä, joka tiedostossa oli ennen tätä tallennusta ({ $date }).
save-cut-newer = Myös uudempi tallentamaton tekstisi on palautettu tämän tiedoston välilehdelle.
save-cut-stays = Kopio säilyy, kunnes poistat sen.
save-cut-bad-copy = Text³ ei voi lukea aiemman tekstin kopiota.
save-cut-open = Avaa vanha teksti
save-cut-later = Myöhemmin
save-cut-delete = Poista vanha teksti
save-cut-tab = { $name } (vanha teksti)
save-cut-conflict-body = Tämän tiedoston viimeisin tallennus jäi kesken. Jos korvaat tiedoston, sen nykyinen sisältö häviää.
save-cut-delete-failed = Vanhaa tekstiä ei voitu poistaa: { $reason }
error-file-dialog-unavailable = Tiedostovalintaikkunaa ei löytynyt. Asenna xdg-desktop-portal-gtk tai zenity; muokkauksesi ovat yhä avoinna.
