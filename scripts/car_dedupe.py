#!/usr/bin/env python3
"""Drop duplicate bitmap renditions from a compiled Assets.car (#731).

actool writes the flattened icon twice: Text3512x512@2x and Text31024x1024
are the same 1024 px image, 715 KB each. The two differ only in the name and
the scale in their ISTC header, so the lower-scale twin is redundant. This
rewrites the BOM container without it: the RENDITIONS leaf loses one entry,
the two blocks it pointed to are not written, and the icon's size list (the
'SISM' record in the MultiSized Image rendition, which names every size by
index) loses the matching 1024 pt record. Nothing else changes.

    car_dedupe.py IN.car [OUT.car]     (default: rewrite IN.car in place)

Layout used (BOMStore, big endian): 32 byte header (magic, version, block
count, index offset/length, vars offset/length), block data, vars table,
index (count, then offset/length per block, then a free list). The tree
node format is its own: 'tree' header, then nodes of (leaf, count, next,
previous, [value block, key block] pairs).
"""
import struct
import sys

ALIGN = 16


def parse(d):
    magic, ver, nblocks, ioff, ilen, voff, vlen = struct.unpack(">8sIIIIII", d[:32])
    if magic != b"BOMStore":
        raise ValueError("not a BOMStore file")
    count = struct.unpack(">I", d[ioff:ioff + 4])[0]
    blocks = [struct.unpack(">II", d[ioff + 4 + 8 * i:ioff + 12 + 8 * i]) for i in range(count)]
    pos = voff + 4
    vars_ = {}
    for _ in range(struct.unpack(">I", d[voff:voff + 4])[0]):
        idx = struct.unpack(">I", d[pos:pos + 4])[0]
        n = d[pos + 4]
        vars_[d[pos + 5:pos + 5 + n].decode()] = idx
        pos += 5 + n
    return ver, nblocks, ioff, ilen, voff, vlen, blocks, vars_


def dedupe(d):
    """Return (new bytes, number of renditions removed)."""
    ver, nblocks, ioff, ilen, voff, vlen, blocks, vars_ = parse(d)
    blk = lambda i: d[blocks[i][0]:blocks[i][0] + blocks[i][1]]
    tree = blk(vars_["RENDITIONS"])
    magic, _, root, _, _, _ = struct.unpack(">4sIIIII", tree[:24])
    if magic != b"tree":
        raise ValueError("RENDITIONS is not a tree")
    node = bytearray(blk(root))
    leaf, n, _, _ = struct.unpack(">HHII", node[:12])
    if not leaf:
        raise ValueError("RENDITIONS has inner nodes; not handled")
    pairs = [struct.unpack(">II", node[12 + 8 * i:20 + 8 * i]) for i in range(n)]

    # Keep the highest scale of each set of bitmaps whose pixels match.
    seen = {}
    drop = set()
    dropped_pt = set()  # point sizes of dropped bitmaps (the header scale is in percent)
    for i, (val, _key) in enumerate(pairs):
        c = blk(val)
        if c[:4] != b"ISTC":
            continue
        width, height, scale = struct.unpack("<III", c[12:24])
        if len(c) < 4096:
            continue  # only bulky bitmaps are worth the check
        sig = (width, height, c[168:])
        if sig in seen:
            j = seen[sig]
            s_j = struct.unpack("<I", blk(pairs[j][0])[20:24])[0]
            if scale > s_j:
                drop.add(j)
                dropped_pt.add(width * 100 // s_j)
                seen[sig] = i
            else:
                drop.add(i)
                dropped_pt.add(width * 100 // scale)
        else:
            seen[sig] = i
    if not drop:
        return d, 0

    gone = set()
    for i in drop:
        gone.update(pairs[i])
    keep = [p for i, p in enumerate(pairs) if i not in drop]
    # CoreUI also reads a copy of every key (18 bytes each, same order) that
    # follows the pairs after a 4 byte gap, so it moves up with the pairs.
    kstart = 12 + 8 * n + 4
    for i, (_, k) in enumerate(pairs):
        if node[kstart + 18 * i:kstart + 18 * i + 18] != blk(k)[:18]:
            raise ValueError("unexpected key layout in the RENDITIONS node")
    keys = [node[kstart + 18 * i:kstart + 18 * i + 18] for i in range(n) if i not in drop]
    new_node = bytearray(node)
    new_kstart = 12 + 8 * len(keep) + 4
    new_node[new_kstart - 4:kstart + 18 * n] = b"\0" * (kstart + 18 * n - new_kstart + 4)
    new_node[new_kstart:new_kstart + 18 * len(keys)] = b"".join(keys)
    new_node[2:4] = struct.pack(">H", len(keep))
    for i, (v, k) in enumerate(keep):
        new_node[12 + 8 * i:20 + 8 * i] = struct.pack(">II", v, k)
    new_tree = bytearray(tree)
    new_tree[16:20] = struct.pack(">I", len(keep))  # path count

    replaced = {}
    hdr = bytearray(blk(vars_["CARHEADER"]))  # 'RATC': rendition count at 16
    if hdr[:4] != b"RATC" or struct.unpack("<I", hdr[16:20])[0] != n:
        raise ValueError("CARHEADER rendition count does not match the RENDITIONS tree")
    hdr[16:20] = struct.pack("<I", len(keep))
    replaced[vars_["CARHEADER"]] = bytes(hdr)
    sizes_fixed = False
    for val, _key in keep:
        c = blk(val)
        at = c.find(b"SISM")
        if c[:4] == b"ISTC" and at > 0:
            ver_, cnt = struct.unpack("<II", c[at + 4:at + 12])
            recs = [c[at + 12 + 12 * r:at + 24 + 12 * r] for r in range(cnt)]
            left = [r for r in recs if struct.unpack("<I", r[:4])[0] not in dropped_pt]
            if len(left) == cnt:
                continue
            if len(c) != at + 12 + 12 * cnt:
                raise ValueError("data after the SISM size list; layout not understood")
            new = bytearray(c[:at + 4]) + struct.pack("<II", ver_, len(left)) + b"".join(left)
            plen = struct.unpack("<I", c[180:184])[0]  # renditionLength
            new[180:184] = struct.pack("<I", plen - 12 * (cnt - len(left)))
            replaced[val] = bytes(new)
            sizes_fixed = True
    if not sizes_fixed:
        raise ValueError("no SISM size list referred to the dropped rendition")
    if min(off for off, ln in blocks if ln) < 512:
        raise ValueError("a block starts inside the 512-byte header")

    out = bytearray(d[:512])  # header and zero padding
    new_blocks = []
    for i, (off, ln) in enumerate(blocks):
        if i in gone or ln == 0:
            new_blocks.append((0, 0))
            continue
        data = (bytes(new_node) if i == root else bytes(new_tree) if i == vars_["RENDITIONS"]
                else replaced.get(i) or d[off:off + ln])
        out += b"\0" * (-len(out) % ALIGN)
        new_blocks.append((len(out), len(data)))
        out += data
    out += b"\0" * (-len(out) % ALIGN)
    new_voff = len(out)
    out += d[voff:voff + vlen]
    out += b"\0" * (-len(out) % ALIGN)
    new_ioff = len(out)
    index = bytearray(struct.pack(">I", len(new_blocks)))
    for off, ln in new_blocks:
        index += struct.pack(">II", off, ln)
    index += d[ioff + 4 + 8 * len(blocks):ioff + ilen]  # free list as it was
    out += index
    out[:32] = struct.pack(">8sIIIIII", b"BOMStore", ver, sum(1 for _, ln in new_blocks if ln), new_ioff, len(index), new_voff, vlen)
    return bytes(out), len(drop)


def main():
    src = sys.argv[1]
    dst = sys.argv[2] if len(sys.argv) > 2 else src
    data = open(src, "rb").read()
    new, n = dedupe(data)
    dedupe(new)  # must parse again
    open(dst, "wb").write(new)
    print(f"{src}: removed {n} duplicate rendition(s), {len(data)} -> {len(new)} bytes")


if __name__ == "__main__":
    main()
