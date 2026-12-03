### Fixed
- Settings › Editor › Spelling language lists the dictionaries by language name, in that language like the interface language list ("Suomi", "Deutsch"), with the region only where two share a language ("English (United States)", "English (United Kingdom)"), instead of codes such as en_US. The combo box is announced as "Spelling language".

## Status
- Spelling language names (#451): `text3_i18n::dictionary_names` turns the system's dictionary codes (macOS "en"/"en_GB", Windows "en-US", Hunspell "de_DE_frami") into endonyms from the interface `LANGUAGES` list plus a small table of other dictionary languages and regions; unknown languages keep their code, and two dictionaries that still share a name get their code added. The stored setting stays the code. No new UI strings; names are computed only while Settings › Editor is shown. Headless test in en-US and fi-FI.
