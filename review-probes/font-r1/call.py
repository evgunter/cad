#!/usr/bin/env python3
"""Reviewer probe: a host written from font-readers/CALL.md alone, over wasmtime.
call.py READER.wasm DUMP_BIN FONT...  -> compares with the kernel's host (the dump example)."""
import struct, sys, subprocess
import wasmtime

def request(font, text, extra=()):
    fields = [(1, font), (2, text.encode())] + list(extra)
    return b"".join(struct.pack("<II", t, len(b)) + b for t, b in sorted(fields))

class Reader:
    def __init__(self, path):
        self.engine = wasmtime.Engine()
        self.module = wasmtime.Module.from_file(self.engine, path)
        assert not self.module.imports, "imports"
    def raw(self, req):
        store = wasmtime.Store(self.engine)
        inst = wasmtime.Instance(store, self.module, [])
        ex = inst.exports(store)
        at = ex["space"](store, len(req)) & 0xffffffff
        ex["memory"].write(store, req, at)
        r = ex["outlines_1"](store, at, len(req)) & 0xffffffffffffffff
        a, n = r >> 32, r & 0xffffffff
        return bytes(ex["memory"].read(store, a, a + n))

def record(b):
    out, last, i = {}, 0, 0
    while i < len(b):
        tag, n = struct.unpack_from("<II", b, i); i += 8
        assert tag > last and i + n <= len(b); last = tag
        out[tag] = b[i:i+n]; i += n
    return out

def decode(ans, text):
    tb = text.encode()
    f = record(ans)
    if 1 in f:
        assert list(f) == [1]
        w = struct.unpack("<%dI" % (len(f[1]) // 4), f[1])
        return {"refusal": w}
    assert set(f) in ({2, 4, 5}, {2, 3, 4, 5}), set(f)
    upem, = struct.unpack("<I", f[2]); k, = struct.unpack("<I", f[4]); assert upem and k <= 16
    u = 2.0 ** -k
    cap = None
    if 3 in f: c, = struct.unpack("<q", f[3]); assert c > 0; cap = c * u
    g = f[5]; pos = 0
    def W():
        nonlocal pos; v, = struct.unpack_from("<I", g, pos); pos += 4; return v
    def N():
        nonlocal pos; v, = struct.unpack_from("<q", g, pos); pos += 8; assert abs(v) < 2**53; return v * u
    glyphs = []
    for _ in range(W()):
        gid, s, e = W(), W(), W(); assert s < e <= len(tb); tb[s:e].decode()
        place = (N(), N()); adv = (N(), N()); contours = []
        for _ in range(W()):
            start = (N(), N()); c = [start]
            ns = W(); assert ns >= 1
            for _ in range(ns):
                d = W(); assert d in (1, 2, 3)
                c.append((d, tuple(N() for _ in range(2 * d))))
            assert c[-1][1][-2:] == start
            contours.append(c)
        glyphs.append({"gid": gid, "from": (s, e), "place": place, "adv": adv, "contours": contours})
    assert pos == len(g)
    return {"upem": upem, "cap": cap, "glyphs": glyphs}

if __name__ == "__main__":
    sys.path.insert(0, __file__.rsplit("/", 1)[0])
    src = open(__file__.rsplit("/", 1)[0] + "/indep.py").read().replace("\nmain()\n", "\n")
    g = {}; exec(src, g)
    rd = Reader(sys.argv[1]); dump = sys.argv[2]; same = diff = 0
    for path in sys.argv[3:]:
        font = open(path, "rb").read()
        lines = g["parse"](subprocess.run([dump, path] + g["TEXTS"], capture_output=True, text=True).stdout)
        for text, line in zip(g["TEXTS"], lines):
            mine = decode(rd.raw(request(font, text)), text)
            if "refusal" in mine:
                ok = "refusal" in line
            else:
                ok = "refusal" not in line and mine["upem"] == line["upem"] and mine["glyphs"] == line["glyphs"] and \
                    (("None" if mine["cap"] is None else f"Some({mine['cap']})") == line["cap"])
            if ok: same += 1
            else: diff += 1; print("DIFF", path, repr(text), str(mine)[:200], str(line)[:200])
    print("wasmtime+page-decoder vs kernel host:", same, "same,", diff, "differ")
