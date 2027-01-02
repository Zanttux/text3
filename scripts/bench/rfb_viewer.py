"""A viewer for an X server of TigerVNC on a local socket: asks for every
change, as a person's viewer does, and throws the pixels away. Without a
viewer the server hardly updates its picture, and editors that draw on the
graphics chip wait for it (docs/BENCHMARKS.md, "Linux display on the
graphics chip"). Usage: rfb_viewer.py <socket>"""
import socket, struct, sys
s = socket.socket(socket.AF_UNIX); s.connect(sys.argv[1]); f = s.makefile("rb", 1 << 20)
def rd(n):
    b = f.read(n)
    if len(b) != n: sys.exit(0)
    return b
rd(12); s.sendall(b"RFB 003.008\n")
assert 1 in rd(rd(1)[0]), "no open security type"
s.sendall(b"\1"); assert rd(4) == b"\0\0\0\0"
s.sendall(b"\1"); w, h = struct.unpack(">HH", rd(4)); bpp = rd(16)[0] // 8; rd(struct.unpack(">I", rd(4))[0])
s.sendall(struct.pack(">BxHi", 2, 1, 0))
ask = lambda inc: s.sendall(struct.pack(">BBHHHH", 3, inc, 0, 0, w, h))
print("viewer", w, h, bpp, flush=True); ask(0); n = 0
while True:
    t = rd(1)[0]
    if t == 0:
        for _ in range(struct.unpack(">xH", rd(3))[0]):
            _x, _y, rw, rh, enc = struct.unpack(">HHHHi", rd(12)); assert enc == 0; rd(rw * rh * bpp)
        ask(1); n += 1
    elif t == 3: rd(3); rd(struct.unpack(">I", rd(4))[0])
    elif t != 2: sys.exit(f"message {t}")
