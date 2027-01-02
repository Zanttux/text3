### Changed
- Page Up and Page Down are faster: while you page through a text, the next page is laid out ahead (all systems). On Linux without a graphics card the page is also drawn faster.

## Status
- #1284: triangles are passed over in groups, one product for a pixel's four colours, one colour a row in shades; `view::paging` lays out the page after the one shown.
