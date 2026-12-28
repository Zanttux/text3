# Beta checklist

What is missing before Text³ says "beta" instead of "pre-alpha" (#374). This
is the M6 exit gate of [ROADMAP.md](ROADMAP.md) and what M3 to M5 still owe,
in one list. The work is tracked in the GitHub milestone
[Beta](https://github.com/Zanttux/text3/milestone/10); an issue that does not
hold up the beta belongs to "After beta". The owner decides when the beta is
tagged.

## Must be done
| Gate | State (2026-12-28) | Issue |
|---|---|---|
| Both store versions approved and published | Microsoft Store: 0.2.4 is public, the upload of 0.2.7 failed (#1053). Mac App Store: 0.2.6 waits for review (watcher state, 2026-12-25); the 0.2.7 build is uploaded | #831 |
| Typing by hand on macOS: input methods, VoiceOver, dictation | Input methods tried (Japanese, Pinyin, Finnish); VoiceOver and dictation not | #653 |
| Local network text in the macOS print alert, installed build | Not verified | #541 |
| Known input bugs fixed | Chinese, Japanese and Korean text drawn too high; held arrow key in such text | #1041, #1042 |
| Linux: `zbus` advisory | No fixed version for AccessKit yet; exception D63 | #1037 |
| Launch plan decided by the owner | Texts drafted; launch when the stores are live | #366 |

## Should be done
| Item | Issue |
|---|---|
| A native speaker's review of the largest languages | #382 |

## Already met
- Security review of the whole application; every high and medium finding
  fixed in 0.2.7 ([SECURITY_REVIEW.md](SECURITY_REVIEW.md), #995).
- Readable text and visible matches in every bundled theme (#965, #991), and
  a warning for user themes with low contrast (#966).
- Git change marks checked in four themes (#899); input bugs #910 and #916.
- Unsaved text survives SIGTERM on Linux, tested in CI (#656).
- Windows and Linux screenshots (#375, #900); winget install and uninstall
  tested (#377).
- CI on Windows, macOS and Linux; benchmark comparison published
  ([PERFORMANCE.md](PERFORMANCE.md)).
- Recovery after a crash and with a full disk ([ACCEPTANCE.md](ACCEPTANCE.md)).
- macOS builds signed and notarized; store packages built in CI. Windows
  downloads outside the store are not signed (#174), which does not hold up
  the beta.
- Name clearance (#591).

The PM updates this page when a row changes state.
