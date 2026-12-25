### Fixed
- Settings › Appearance › Font size shows its unit in the interface language, for example “пт” in Russian and “磅” in Simplified Chinese, instead of always “pt”.
## Status
- #388: the Font size unit is the Fluent message `settings-font-size-value` with the number as `$size`, in all 26 locales (machine translations); a headless test checks the value a screen reader gets in every locale.
