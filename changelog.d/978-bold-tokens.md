### Fixed
- Themes: tokens a theme styles `bold` are now drawn bold, in any editor font and without moving a column (#978).

## Status
- #978: theme bold is synthetic (bold glyphs drawn a second time, 1 to 2 physical pixels right); no bold font files. Headless bench, quiet Mac (load 1.1-1.4), main to branch: no-bold theme unchanged (scroll 0.960 to 0.950 ms, typing 0.102 to 0.103 ms); bold theme scroll 0.946 to 1.063 ms, typing 0.101 to 0.113 ms, accepted for themes that ask for bold (none bundled).
