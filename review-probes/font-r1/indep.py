#!/usr/bin/env python3
"""Reviewer probe: the reader's lines beside HarfBuzz (C, via uharfbuzz) and its own outline drawing.
usage: indep.py DUMP_BIN FONT... ; texts from TEXTS below."""
import subprocess, sys, collections
import uharfbuzz as hb
from fontTools.pens.recordingPen import RecordingPen
from fontTools.ttLib import TTFont

TEXTS = ["R2","PN-4471 REV B","AVATAR To We","office affluent fjord first","Ø12.5 ±0.1",
 "M6×1 -> == != <= >= www ***","Größe ñandú","e\u0301cole","Ёлка ГОСТ","Ωμέγα","سلام","بِسْمِ اللَّهِ",
 "یہ ایک جملہ ہے","שלום","שָׁלוֹם","नमस्ते कि क्ष र्क","বাংলা ক্ষ","ਪੰਜਾਬੀ","ગુજરાતી","தமிழ் கொ","తెలుగు","ಕನ್ನಡ",
 "മലയാളം","සිංහල","ไทยนี้","ខ្មែរ","မြန်မာ","བོད་ཡིག","漢字","한국어","ܫܠܡܐ","ᠮᠣᠩᠭᠣᠯ",
 "fi fl ffi Ta. V, L'", "a\u200db", "x\u00a0y", "1/2 3⁄4", "A\u0308\u0301", "É", "ﬁ", "--> <-- |> ::", "ก็ น้ำ", "ที่นี่"]

def parse(out):
    res, cur = [], None
    for ln in out.splitlines():
        k, _, rest = ln.partition(" ")
        if k == "text": cur = {"glyphs": []}
        elif k == "refusal": cur["refusal"] = rest
        elif k == "upem":
            p = rest.split(" cap "); cur["upem"] = int(p[0]); cur["cap"] = p[1]
        elif k == "g":
            v = rest.split(); cur["glyphs"].append({"gid": int(v[0]), "from": (int(v[1]), int(v[2])), "place": (float(v[3]), float(v[4])), "adv": (float(v[5]), float(v[6])), "contours": []})
        elif k == "c":
            cur["glyphs"][-1]["contours"].append([tuple(map(float, rest.split()))])
        elif k == "s":
            v = rest.split(); n = int(v[0]); pts = list(map(float, v[1:]))
            cur["glyphs"][-1]["contours"][-1].append((n, tuple(pts)))
        elif k == "end": res.append(cur)
    return res

def hb_outline(font, gid):
    pen = RecordingPen(); font.draw_glyph_with_pen(gid, pen)
    contours, cur = [], None
    def close():
        nonlocal cur
        if cur is not None:
            if len(cur) == 2 and cur[1] == (1, tuple(cur[0])):
                pass  # a lone point, which HarfBuzz draws as a line to itself
            elif len(cur) > 1:
                last = cur[-1][1][-2:]
                if tuple(last) != tuple(cur[0]): cur.append((1, tuple(cur[0])))
                contours.append(cur)
            cur = None
    for op, args in pen.value:
        if op == "moveTo": close(); cur = [tuple(map(float, args[0]))]
        elif op == "lineTo": cur.append((1, tuple(map(float, args[0]))))
        elif op == "qCurveTo":
            assert len(args) == 2, args
            cur.append((2, tuple(float(c) for p in args for c in p)))
        elif op == "curveTo": cur.append((3, tuple(float(c) for p in args for c in p)))
        elif op in ("closePath", "endPath"): close()
    close()
    return contours

def main():
    dump = sys.argv[1]; stats = collections.Counter()
    for path in sys.argv[2:]:
        data = open(path, "rb").read()
        try:
            face = hb.Face(data); font = hb.Font(face)
        except Exception as e:
            print("hb cannot open", path, e); continue
        out = subprocess.run([dump, path] + TEXTS, capture_output=True, text=True)
        if out.returncode != 0: print("DUMP FAILED", path, out.stderr[-300:]); stats["dumpfail"] += 1; continue
        lines = parse(out.stdout)
        for text, line in zip(TEXTS, lines):
            buf = hb.Buffer(); buf.add_utf8(text.encode()); buf.guess_segment_properties()
            hb.shape(font, buf)
            infos, poss = buf.glyph_infos, buf.glyph_positions
            tag = f"{path.split('/')[-1]} {text!r}"
            if "refusal" in line:
                r = line["refusal"]
                has0 = any(i.codepoint == 0 for i in infos)
                if r.startswith("NoCharacter"):
                    stats["refused-nochar" if has0 else "REFUSED-NOCHAR-BUT-HB-HAS-ALL"] += 1
                    if not has0: print("!! nochar but hb has all:", tag, r)
                else:
                    stats["refused-other"] += 1; print("refusal:", tag, r)
                continue
            if any(i.codepoint == 0 for i in infos):
                stats["SILENT-NOTDEF"] += 1; print("!! line given though hb has .notdef:", tag); continue
            gl = line["glyphs"]
            if len(gl) != len(infos):
                stats["DIFF-count"] += 1; print("!! count differs:", tag, len(gl), len(infos), [g["gid"] for g in gl], [i.codepoint for i in infos]); continue
            pen = [0.0, 0.0]; bad = None
            clusters = sorted(set(i.cluster for i in infos)); n = len(text.encode())
            for g, i, p in zip(gl, infos, poss):
                if g["gid"] != i.codepoint: bad = f"gid {g['gid']} vs {i.codepoint}"; break
                k = clusters.index(i.cluster)
                exp = (0 if k == 0 else i.cluster, clusters[k+1] if k+1 < len(clusters) else n)
                if g["from"] != exp: bad = f"from {g['from']} vs {exp}"; break
                if g["place"] != (pen[0]+p.x_offset, pen[1]+p.y_offset) or g["adv"] != (p.x_advance, p.y_advance):
                    bad = f"place {g['place']} adv {g['adv']} vs pen {pen} off {(p.x_offset,p.y_offset)} adv {(p.x_advance,p.y_advance)}"; break
                pen[0] += p.x_advance; pen[1] += p.y_advance
                want = hb_outline(font, i.codepoint)
                if g["contours"] != want:
                    bad = f"outline of gid {i.codepoint}: {len(g['contours'])} vs {len(want)} contours"
                    for a, b in zip(g["contours"], want):
                        if a != b:
                            k = next((j for j,(x,y) in enumerate(zip(a,b)) if x!=y), min(len(a),len(b)))
                            bad += f"\n   at {k} of {len(a)}/{len(b)}\n   ours {a[max(k-1,0):k+2]}\n   hb   {b[max(k-1,0):k+2]}"; break
                    break
            if bad: stats["DIFF"] += 1; print("!! differs:", tag, bad)
            else: stats["same"] += 1
        # capital height
        try:
            tt = TTFont(path, fontNumber=0, lazy=True)
            os2 = tt["OS/2"]; stated = getattr(os2, "sCapHeight", None) if os2.version >= 2 else None
            cap = next((l["cap"] for l in lines if "cap" in l), None)
            if cap is not None:
                if stated and stated > 0:
                    if cap != f"Some({float(stated)})": stats["CAP-DIFF"] += 1; print("!! cap", path, cap, stated)
                    else: stats["cap-stated-same"] += 1
                else:
                    stats["cap-not-stated"] += 1; print("cap not stated:", path, cap, "upem", tt["head"].unitsPerEm)
        except Exception as e:
            print("fonttools:", path, e)
    print(dict(stats))
main()
