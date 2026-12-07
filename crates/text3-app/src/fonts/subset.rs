//! A small TrueType font cut from a bigger one (#720): only the glyphs of
//! some characters, for a face that should give just those characters
//! (kana from the Japanese face in a Korean interface, whose own kana are
//! small and widely spaced). egui takes each character from the first
//! face in a family that has it; a face of only kana put before the
//! Korean face changes kana and nothing else.
//!
//! Only fonts with TrueType outlines (`glyf`) are cut; a CFF font gives
//! `None`. The glyphs keep their outlines and advances; hinting
//! instructions, layout and vertical tables are left out (egui draws
//! unhinted at its sizes; the cut glyphs need no shaping). The vertical
//! metrics (`head`, `hhea`, `OS/2`) and the names stay those of the
//! original, so it lays out and sizes as its parent does.

use std::collections::BTreeMap;

/// A table of the original face: its tag and bytes.
struct Tables<'a> {
    data: &'a [u8],
    records: Vec<([u8; 4], usize, usize)>,
}

impl<'a> Tables<'a> {
    fn of(data: &'a [u8], index: u32) -> Option<Self> {
        let face = if data.get(..4)? == b"ttcf" {
            u32_at(data, 12 + 4 * index as usize)? as usize
        } else {
            0
        };
        let n = usize::from(u16_at(data, face + 4)?);
        let mut records = Vec::with_capacity(n);
        for t in 0..n {
            let r = face + 12 + 16 * t;
            let tag: [u8; 4] = data.get(r..r + 4)?.try_into().ok()?;
            let offset = u32_at(data, r + 8)? as usize;
            let length = u32_at(data, r + 12)? as usize;
            data.get(offset..offset.checked_add(length)?)?;
            records.push((tag, offset, length));
        }
        Some(Self { data, records })
    }

    fn get(&self, tag: &[u8; 4]) -> Option<&'a [u8]> {
        self.records
            .iter()
            .find(|(t, ..)| t == tag)
            .and_then(|&(_, o, l)| self.data.get(o..o + l))
    }
}

fn u16_at(d: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_be_bytes(d.get(at..at + 2)?.try_into().ok()?))
}

fn u32_at(d: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_be_bytes(d.get(at..at + 4)?.try_into().ok()?))
}

/// Composite glyph flags.
const ARG_1_AND_2_ARE_WORDS: u16 = 0x0001;
const WE_HAVE_A_SCALE: u16 = 0x0008;
const MORE_COMPONENTS: u16 = 0x0020;
const WE_HAVE_AN_X_AND_Y_SCALE: u16 = 0x0040;
const WE_HAVE_A_TWO_BY_TWO: u16 = 0x0080;
const WE_HAVE_INSTRUCTIONS: u16 = 0x0100;

/// The components of composite glyph `g` (its bytes): where each glyph
/// index is, and the index.
fn components(g: &[u8]) -> Option<Vec<(usize, u16)>> {
    let mut out = Vec::new();
    let mut at = 10;
    loop {
        let flags = u16_at(g, at)?;
        out.push((at + 2, u16_at(g, at + 2)?));
        at += 4 + if flags & ARG_1_AND_2_ARE_WORDS != 0 {
            4
        } else {
            2
        };
        at += if flags & WE_HAVE_A_SCALE != 0 {
            2
        } else if flags & WE_HAVE_AN_X_AND_Y_SCALE != 0 {
            4
        } else if flags & WE_HAVE_A_TWO_BY_TWO != 0 {
            8
        } else {
            0
        };
        if flags & MORE_COMPONENTS == 0 {
            return Some(out);
        }
    }
}

/// Glyph `g`'s bytes without hinting instructions, its components'
/// indices mapped by `new`.
fn rewrite(g: &[u8], new: &BTreeMap<u16, u16>) -> Option<Vec<u8>> {
    if g.is_empty() {
        return Some(Vec::new());
    }
    let contours = i16::from_be_bytes(g.get(..2)?.try_into().ok()?);
    let mut out;
    if contours >= 0 {
        let n = contours as usize;
        let lengths_at = 10 + 2 * n;
        let instructions = usize::from(u16_at(g, lengths_at)?);
        out = g.get(..lengths_at)?.to_vec();
        out.extend_from_slice(&[0, 0]);
        out.extend_from_slice(g.get(lengths_at + 2 + instructions..)?);
    } else {
        let parts = components(g)?;
        // The components end where the last one's arguments end.
        let mut end = 10;
        loop {
            let flags = u16_at(g, end)?;
            end += 4 + if flags & ARG_1_AND_2_ARE_WORDS != 0 {
                4
            } else {
                2
            };
            end += if flags & WE_HAVE_A_SCALE != 0 {
                2
            } else if flags & WE_HAVE_AN_X_AND_Y_SCALE != 0 {
                4
            } else if flags & WE_HAVE_A_TWO_BY_TWO != 0 {
                8
            } else {
                0
            };
            if flags & MORE_COMPONENTS == 0 {
                break;
            }
        }
        out = g.get(..end)?.to_vec();
        let mut at = 10;
        for (index_at, old) in parts {
            let flags = u16_at(&out, at)? & !WE_HAVE_INSTRUCTIONS;
            out[at..at + 2].copy_from_slice(&flags.to_be_bytes());
            out[index_at..index_at + 2].copy_from_slice(&new.get(&old)?.to_be_bytes());
            at = index_at + 2;
            at += if flags & ARG_1_AND_2_ARE_WORDS != 0 {
                4
            } else {
                2
            };
            at += if flags & WE_HAVE_A_SCALE != 0 {
                2
            } else if flags & WE_HAVE_AN_X_AND_Y_SCALE != 0 {
                4
            } else if flags & WE_HAVE_A_TWO_BY_TWO != 0 {
                8
            } else {
                0
            };
        }
    }
    while out.len() % 4 != 0 {
        out.push(0);
    }
    Some(out)
}

/// A `cmap` with one format 4 subtable (Windows, Unicode BMP) mapping
/// `map`'s characters (all below U+10000) to their new glyphs; `None`
/// when the subtable would not fit its 16-bit lengths.
fn cmap(map: &BTreeMap<u32, u16>) -> Option<Vec<u8>> {
    // Runs of consecutive characters, each a segment reading its glyphs
    // from the glyph array; then the closing 0xFFFF segment.
    let mut runs: Vec<(u16, u16)> = Vec::new();
    for &c in map.keys() {
        let c = c as u16;
        match runs.last_mut() {
            Some((_, end)) if *end + 1 == c => *end = c,
            _ => runs.push((c, c)),
        }
    }
    runs.push((0xffff, 0xffff));
    let segs = runs.len();
    let mut ends = Vec::new();
    let mut starts = Vec::new();
    let mut deltas = Vec::new();
    let mut offsets = Vec::new();
    let mut glyphs: Vec<u16> = Vec::new();
    for (i, &(start, end)) in runs.iter().enumerate() {
        ends.push(end);
        starts.push(start);
        if start == 0xffff {
            deltas.push(1u16);
            offsets.push(0u16);
            continue;
        }
        deltas.push(0);
        // From this segment's idRangeOffset entry to its first glyph.
        offsets.push(u16::try_from(2 * (segs - i + glyphs.len())).ok()?);
        for c in start..=end {
            glyphs.push(map[&u32::from(c)]);
        }
    }
    let mut sub = Vec::new();
    let length = u16::try_from(16 + 8 * segs + 2 * glyphs.len()).ok()?;
    let search = 2 * (1usize << (segs.ilog2()));
    for v in [
        4,
        length,
        0,
        (2 * segs) as u16,
        search as u16,
        segs.ilog2() as u16,
        (2 * segs - search) as u16,
    ] {
        sub.extend_from_slice(&v.to_be_bytes());
    }
    for v in &ends {
        sub.extend_from_slice(&v.to_be_bytes());
    }
    sub.extend_from_slice(&[0, 0]);
    for list in [&starts, &deltas, &offsets, &glyphs] {
        for v in list {
            sub.extend_from_slice(&v.to_be_bytes());
        }
    }
    let mut out = Vec::new();
    for v in [0u16, 1, 3, 1] {
        out.extend_from_slice(&v.to_be_bytes());
    }
    out.extend_from_slice(&12u32.to_be_bytes());
    out.extend_from_slice(&sub);
    Some(out)
}

/// The cut's family, so that a lookup by name (fontconfig, DirectWrite,
/// GDI in print) never finds it for anything but kana (#724 review).
const PREFIX: &str = "Text3 Kana";

/// `name` with the family, unique and PostScript names (IDs 1, 3, 4, 6,
/// 16, 17) replaced by the cut's own, "Text3 Kana <family>"; the
/// copyright, subfamily, trademark and licence (0, 2, 7, 13, 14) and the
/// rest kept.
fn rename(name: &[u8]) -> Option<Vec<u8>> {
    const RENAMED: [u16; 6] = [1, 3, 4, 6, 16, 17];
    let count = usize::from(u16_at(name, 2)?);
    let storage = usize::from(u16_at(name, 4)?);
    let record = |r: usize| -> Option<[u16; 6]> {
        let at = 6 + 12 * r;
        let mut v = [0u16; 6];
        for (k, x) in v.iter_mut().enumerate() {
            *x = u16_at(name, at + 2 * k)?;
        }
        Some(v)
    };
    let string = |v: &[u16; 6]| {
        let at = storage + usize::from(v[5]);
        name.get(at..at + usize::from(v[4]))
    };
    // A name as Windows records it (UTF-16), in English where there is one.
    let windows = |id: u16| -> Option<String> {
        let all: Vec<[u16; 6]> = (0..count)
            .filter_map(record)
            .filter(|v| v[0] == 3 && v[3] == id)
            .collect();
        let v = all.iter().find(|v| v[2] == 0x409).or(all.first())?;
        let units: Vec<u16> = string(v)?
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| u16::from_be_bytes(*c))
            .collect();
        Some(String::from_utf16_lossy(&units))
    };
    let family = windows(16).or_else(|| windows(1))?;
    let style = windows(17)
        .or_else(|| windows(2))
        .unwrap_or_else(|| "Regular".into());
    let new_family = format!("{PREFIX} {family}");
    let postscript: String = format!("{new_family}-{style}")
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-')
        .collect();
    let mut records: Vec<([u16; 4], Vec<u8>)> = (0..count)
        .filter_map(record)
        .filter(|v| !RENAMED.contains(&v[3]))
        .filter_map(|v| Some(([v[0], v[1], v[2], v[3]], string(&v)?.to_vec())))
        .collect();
    let utf16 = |s: &str| -> Vec<u8> { s.encode_utf16().flat_map(u16::to_be_bytes).collect() };
    for (id, text) in [
        (1, new_family.clone()),
        (3, format!("{new_family} {style}")),
        (4, format!("{new_family} {style}")),
        (6, postscript),
        (16, new_family.clone()),
        (17, style.clone()),
    ] {
        records.push(([3, 1, 0x409, id], utf16(&text)));
    }
    records.sort_by_key(|(k, _)| *k);
    let mut out = Vec::new();
    let mut strings = Vec::new();
    let n = u16::try_from(records.len()).ok()?;
    for v in [0, n, 6 + 12 * n] {
        out.extend_from_slice(&v.to_be_bytes());
    }
    for (k, text) in &records {
        for v in k {
            out.extend_from_slice(&v.to_be_bytes());
        }
        out.extend_from_slice(&u16::try_from(text.len()).ok()?.to_be_bytes());
        out.extend_from_slice(&u16::try_from(strings.len()).ok()?.to_be_bytes());
        strings.extend_from_slice(text);
    }
    out.extend(strings);
    Some(out)
}

/// Face `index` of font file `data` cut down to the characters `keep`
/// accepts (all below U+10000), as a font file of its own; `None` for a
/// font without TrueType outlines, without such characters, or one this
/// cannot read.
pub fn subset(data: &[u8], index: u32, keep: impl Fn(u32) -> bool) -> Option<Vec<u8>> {
    use skrifa::MetadataProvider;
    let t = Tables::of(data, index)?;
    let (head, hhea, maxp, hmtx, loca, glyf) = (
        t.get(b"head")?,
        t.get(b"hhea")?,
        t.get(b"maxp")?,
        t.get(b"hmtx")?,
        t.get(b"loca")?,
        t.get(b"glyf")?,
    );
    let long = i16::from_be_bytes(head.get(50..52)?.try_into().ok()?) == 1;
    let glyphs = usize::from(u16_at(maxp, 4)?);
    let metrics = usize::from(u16_at(hhea, 34)?).max(1);
    let offset = |g: usize| -> Option<usize> {
        if long {
            u32_at(loca, 4 * g).map(|v| v as usize)
        } else {
            u16_at(loca, 2 * g).map(|v| 2 * usize::from(v))
        }
    };
    let glyph = |g: u16| -> Option<&[u8]> {
        let g = usize::from(g);
        (g < glyphs).then_some(())?;
        glyf.get(offset(g)?..offset(g + 1)?)
    };
    let font = skrifa::FontRef::from_index(data, index).ok()?;
    let mut chars: BTreeMap<u32, u16> = font
        .charmap()
        .mappings()
        .filter(|&(c, _)| c < 0x1_0000 && keep(c))
        .filter_map(|(c, g)| u16::try_from(g.to_u32()).ok().map(|g| (c, g)))
        .collect();
    if chars.is_empty() {
        return None;
    }
    // .notdef, the characters' glyphs and the glyphs they are made of.
    let mut order: Vec<u16> = vec![0];
    let mut todo: Vec<u16> = chars.values().copied().collect();
    while let Some(g) = todo.pop() {
        if order.contains(&g) {
            continue;
        }
        order.push(g);
        let bytes = glyph(g)?;
        if bytes.len() >= 2 && i16::from_be_bytes([bytes[0], bytes[1]]) < 0 {
            todo.extend(components(bytes)?.into_iter().map(|(_, c)| c));
        }
    }
    let new: BTreeMap<u16, u16> = order
        .iter()
        .enumerate()
        .map(|(i, &g)| (g, i as u16))
        .collect();
    for g in chars.values_mut() {
        *g = new[g];
    }
    let mut new_glyf = Vec::new();
    let mut new_loca = Vec::new();
    let mut new_hmtx = Vec::new();
    for &g in &order {
        new_loca.extend_from_slice(&(new_glyf.len() as u32).to_be_bytes());
        new_glyf.extend(rewrite(glyph(g)?, &new)?);
        let m = usize::from(g).min(metrics - 1);
        let advance = hmtx.get(4 * m..4 * m + 2)?;
        let lsb = if usize::from(g) < metrics {
            hmtx.get(4 * m + 2..4 * m + 4)?
        } else {
            let at = 4 * metrics + 2 * (usize::from(g) - metrics);
            hmtx.get(at..at + 2)?
        };
        new_hmtx.extend_from_slice(advance);
        new_hmtx.extend_from_slice(lsb);
    }
    new_loca.extend_from_slice(&(new_glyf.len() as u32).to_be_bytes());
    let count = order.len() as u16;
    let mut new_head = head.to_vec();
    new_head[8..12].copy_from_slice(&[0; 4]);
    new_head[50..52].copy_from_slice(&1i16.to_be_bytes());
    let mut new_hhea = hhea.to_vec();
    new_hhea[34..36].copy_from_slice(&count.to_be_bytes());
    let mut new_maxp = maxp.to_vec();
    new_maxp[4..6].copy_from_slice(&count.to_be_bytes());
    // post version 3: no glyph names.
    let mut post = t.get(b"post").map_or_else(|| vec![0; 32], |p| p.to_vec());
    post.resize(32, 0);
    post[..4].copy_from_slice(&0x0003_0000u32.to_be_bytes());
    let mut tables: Vec<([u8; 4], Vec<u8>)> = vec![
        (*b"cmap", cmap(&chars)?),
        (*b"glyf", new_glyf),
        (*b"head", new_head),
        (*b"hhea", new_hhea),
        (*b"hmtx", new_hmtx),
        (*b"loca", new_loca),
        (*b"maxp", new_maxp),
        (*b"post", post),
    ];
    if let Some(d) = t.get(b"OS/2") {
        tables.push((*b"OS/2", d.to_vec()));
    }
    tables.push((*b"name", rename(t.get(b"name")?)?));
    tables.sort_by_key(|(tag, _)| *tag);
    Some(file(&tables))
}

/// A font file of `tables` (sorted by tag).
fn file(tables: &[([u8; 4], Vec<u8>)]) -> Vec<u8> {
    let n = tables.len();
    let search = 16 * (1usize << n.ilog2());
    let mut out = Vec::new();
    out.extend_from_slice(&0x0001_0000u32.to_be_bytes());
    for v in [
        n as u16,
        search as u16,
        n.ilog2() as u16,
        (16 * n - search) as u16,
    ] {
        out.extend_from_slice(&v.to_be_bytes());
    }
    let mut at = 12 + 16 * n;
    let mut body = Vec::new();
    for (tag, data) in tables {
        let sum = checksum(data);
        out.extend_from_slice(tag);
        out.extend_from_slice(&sum.to_be_bytes());
        out.extend_from_slice(&(at as u32).to_be_bytes());
        out.extend_from_slice(&(data.len() as u32).to_be_bytes());
        body.extend_from_slice(data);
        while body.len() % 4 != 0 {
            body.push(0);
        }
        at = 12 + 16 * n + body.len();
    }
    out.extend(body);
    // head's checkSumAdjustment: the whole file sums to 0xB1B0AFBA.
    if let Some(at) = tables
        .iter()
        .position(|(tag, _)| tag == b"head")
        .and_then(|i| u32_at(&out, 12 + 16 * i + 8))
    {
        let sum = checksum(&out);
        let at = at as usize + 8;
        out[at..at + 4].copy_from_slice(&0xB1B0_AFBAu32.wrapping_sub(sum).to_be_bytes());
    }
    out
}

/// The sum of `data` as big-endian 32-bit words, the last one padded.
fn checksum(data: &[u8]) -> u32 {
    data.chunks(4)
        .map(|c| {
            let mut w = [0u8; 4];
            w[..c.len()].copy_from_slice(c);
            u32::from_be_bytes(w)
        })
        .fold(0u32, u32::wrapping_add)
}

#[cfg(test)]
mod tests {
    use skrifa::MetadataProvider;
    use skrifa::instance::{LocationRef, Size};

    /// The outline points and advance of `c` in `f`.
    fn outline(f: &skrifa::FontRef, c: char) -> (Vec<(f32, f32)>, f32) {
        struct Pen<'a>(&'a mut Vec<(f32, f32)>);
        impl skrifa::outline::OutlinePen for Pen<'_> {
            fn move_to(&mut self, x: f32, y: f32) {
                self.0.push((x, y));
            }
            fn line_to(&mut self, x: f32, y: f32) {
                self.0.push((x, y));
            }
            fn quad_to(&mut self, cx: f32, cy: f32, x: f32, y: f32) {
                self.0.extend([(cx, cy), (x, y)]);
            }
            fn curve_to(&mut self, a: f32, b: f32, c: f32, d: f32, x: f32, y: f32) {
                self.0.extend([(a, b), (c, d), (x, y)]);
            }
            fn close(&mut self) {}
        }
        let g = f.charmap().map(c).expect("mapped");
        let mut points = Vec::new();
        f.outline_glyphs()
            .get(g)
            .expect("a glyph")
            .draw(
                skrifa::outline::DrawSettings::unhinted(Size::unscaled(), LocationRef::default()),
                &mut Pen(&mut points),
            )
            .expect("drawn");
        let advance = f
            .glyph_metrics(Size::unscaled(), LocationRef::default())
            .advance_width(g)
            .unwrap_or(0.0);
        (points, advance)
    }

    fn bundled(name: &str) -> Vec<u8> {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../assets/fonts")
            .join(name);
        std::fs::read(path).expect("a bundled font")
    }

    /// The capitals of a bundled TrueType font, cut out: they map to
    /// glyphs whose outlines and advances are the original's; other
    /// characters are gone; the cut has a family of its own (#724 review)
    /// and a whole-file checksum.
    #[test]
    fn a_cut_font_keeps_its_glyphs() {
        let data = bundled("JetBrainsMono-Regular.ttf");
        let cut = super::subset(&data, 0, |c| {
            char::from_u32(c).is_some_and(|c| c.is_ascii_uppercase())
        })
        .expect("cut");
        assert!(
            cut.len() < data.len() / 4,
            "{} of {}",
            cut.len(),
            data.len()
        );
        let (a, b) = (
            skrifa::FontRef::new(&data).expect("original"),
            skrifa::FontRef::new(&cut).expect("cut parses"),
        );
        assert!(b.charmap().map('a').is_none(), "only the capitals");
        for c in ['A', 'M', 'Q', 'Z'] {
            assert_eq!(outline(&a, c), outline(&b, c), "{c}");
        }
        let m = |f: &skrifa::FontRef| f.metrics(Size::unscaled(), LocationRef::default());
        assert_eq!(m(&a).ascent, m(&b).ascent);
        assert_eq!(m(&a).descent, m(&b).descent);
        assert!(
            super::subset(&data, 0, |c| c == 0x3042).is_none(),
            "no kana in it"
        );
        let names = |f: &skrifa::FontRef, id| -> Vec<String> {
            f.localized_strings(id).map(|s| s.to_string()).collect()
        };
        use skrifa::raw::types::NameId;
        let families = names(&b, NameId::FAMILY_NAME);
        assert!(!families.is_empty());
        assert!(
            families.iter().all(|n| n.starts_with("Text3 Kana ")),
            "{families:?}"
        );
        assert!(
            names(&b, NameId::POSTSCRIPT_NAME)
                .iter()
                .all(|n| n.starts_with("Text3Kana"))
        );
        assert_eq!(
            names(&a, NameId::COPYRIGHT_NOTICE),
            names(&b, NameId::COPYRIGHT_NOTICE)
        );
        assert_eq!(super::checksum(&cut), 0xB1B0_AFBA);
    }

    /// A glyph made of others (an accented capital) keeps its outline: its
    /// components come along, renumbered.
    #[test]
    fn composite_glyphs_keep_their_parts() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/fonts");
        let mut tested = 0;
        for entry in std::fs::read_dir(dir).expect("the bundled fonts") {
            let path = entry.expect("an entry").path();
            if path.extension().is_none_or(|e| e != "ttf") {
                continue;
            }
            let data = std::fs::read(&path).expect("a font");
            let font = skrifa::FontRef::new(&data).expect("a font");
            let (Some(t), Some(g)) = (super::Tables::of(&data, 0), font.charmap().map('À')) else {
                continue;
            };
            let (Some(head), Some(loca), Some(glyf)) =
                (t.get(b"head"), t.get(b"loca"), t.get(b"glyf"))
            else {
                continue;
            };
            let long = super::u16_at(head, 50) == Some(1);
            let at = |i: usize| {
                if long {
                    super::u32_at(loca, 4 * i).map(|v| v as usize)
                } else {
                    super::u16_at(loca, 2 * i).map(|v| 2 * usize::from(v))
                }
            };
            let i = g.to_u32() as usize;
            let (Some(from), Some(to)) = (at(i), at(i + 1)) else {
                continue;
            };
            let glyph = &glyf[from..to];
            if glyph.len() < 2 || i16::from_be_bytes([glyph[0], glyph[1]]) >= 0 {
                continue;
            }
            let cut = super::subset(&data, 0, |c| c == 0xC0).expect("cut");
            let b = skrifa::FontRef::new(&cut).expect("the cut parses");
            assert_eq!(outline(&font, 'À'), outline(&b, 'À'), "{}", path.display());
            tested += 1;
        }
        assert!(tested > 0, "a bundled font with a composite À");
    }
}
