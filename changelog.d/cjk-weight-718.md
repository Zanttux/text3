### Fixed
- Windows: Korean and Chinese text beside a Japanese interface (and the other way round) is drawn in a weight that matches, not heavier.

## Status
- #718: where a CJK font comes in several weight files (Windows: Yu Gothic Light/Regular/Medium, Malgun Gothic Semilight/Regular, Microsoft YaHei and JhengHei Light/Regular), a face that fills in after another CJK face is the weight whose ideographs are as dark as the first face's (`fonts::darkness`: the ink area of 日 over its ink height squared, so faces drawn at one ideograph height compare stroke for stroke; `fonts::other_cjk_face` takes the first face). A lighter file without Chinese characters (Malgun Gothic Semilight; weight measured on 한) is sized by its regular face's 日 (#708). Screen and Markdown print both use it. Elsewhere there is one weight and nothing changes.
