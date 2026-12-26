# Beta checklist

What is missing before Text³ says "beta" instead of "pre-alpha" (#374). This
is the M6 exit gate of [ROADMAP.md](ROADMAP.md) and what M3 to M5 still owe,
in one list. The work is tracked in the GitHub milestone
[Beta](https://github.com/Zanttux/text3/milestone/10); an issue that does not
hold up the beta belongs to "After beta". The owner decides when the beta is
tagged.

## Must be done
| Gate | State (2026-12-26) | Issue |
|---|---|---|
| Both store versions approved and published | Mac App Store 0.2.6 waits for review; Microsoft Store 0.2.4 submitted for publishing, newer version to upload | #831 |
| Security review of the whole application | Not done | #995 |
| Typing by hand on macOS: input methods, VoiceOver, dictation | Not done | #653 |
| Linux on a real desktop, automated Wayland close test | Not done | #656 |
| Local network text in the macOS print alert, installed build | Not verified | #541 |
| Git change marks: screenshots in four themes, start-up check | Not done | #899 |
| Readable text and visible matches in every bundled theme | In progress | #965, #991 |
| Known input bugs fixed | In review | #910, #916 |
| Launch plan decided by the owner | Texts drafted; launch when the stores are live | #366 |

## Should be done
| Item | Issue |
|---|---|
| Low-contrast warning for user themes | #966 |
| Windows and Linux screenshots | #375, #900 |
| winget: silent install and uninstall tested | #377 |
| A native speaker's review of the largest languages | #382 |

## Already met
- CI on Windows, macOS and Linux; benchmark comparison published
  ([PERFORMANCE.md](PERFORMANCE.md)).
- Recovery after a crash and with a full disk ([ACCEPTANCE.md](ACCEPTANCE.md)).
- macOS builds signed and notarized; store packages built in CI. Windows
  downloads outside the store are not signed (#174), which does not hold up
  the beta.
- Name clearance (#591).

The PM updates this page when a row changes state.
