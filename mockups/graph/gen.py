#!/usr/bin/env python3
"""Hand-faked mockups for PR 8380: (A) recipe-graph pane, (B) lanes in the tree."""
import sys
out = sys.argv[1]

# The example recipe: a plate, two holes cut, a fillet, a bracket mated to it,
# a clearance measure checked by an assertion, and the assembled product.
# (id, label, kind glyph)
NODES = [
    ("base", "sketch base", "S"), ("plate", "extrude plate", "E"),
    ("ha", "sketch hole a", "S"), ("pa", "extrude pin a", "E"),
    ("cuta", "subtract cut a", "−"),
    ("hb", "sketch hole b", "S"), ("pb", "extrude pin b", "E"),
    ("cutb", "subtract cut b", "−"),
    ("round", "fillet round", "F"),
    ("brk", "instance bracket", "I"), ("place", "place bracket", "P"),
    ("gap", "measure gap", "M"), ("chk", "assert gap ≥ 2", "A"),
    ("prod", "assemble product", "∪"),
]
LABEL = {n: l for n, l, _ in NODES}
GLYPH = {n: g for n, _, g in NODES}
# (from, to, class, seat) — class: m material/shape (solid), r reference (dashed), o observed (dotted)
EDGES = [
    ("base", "plate", "m", "profile"), ("ha", "pa", "m", "profile"), ("hb", "pb", "m", "profile"),
    ("plate", "cuta", "m", "from"), ("pa", "cuta", "m", "tool"),
    ("cuta", "cutb", "m", "from"), ("pb", "cutb", "m", "tool"),
    ("cutb", "round", "m", "body"),
    ("brk", "place", "m", "source"), ("round", "place", "r", "mate face"),
    ("round", "gap", "r", "a"), ("place", "gap", "r", "b"),
    ("gap", "chk", "o", "value"),
    ("round", "prod", "m", "member"), ("place", "prod", "m", "member"),
]
SEL = "cuta"
up, down = set(), set()
def walk(n, fwd, acc):
    for a, b, _, _ in EDGES:
        s, t = (a, b) if fwd else (b, a)
        if s == n and t not in acc:
            acc.add(t); walk(t, fwd, acc)
walk(SEL, False, up); walk(SEL, True, down)

BG, PANEL, TXT, WEAK = "#1e1f22", "#2b2d31", "#e6e6e6", "#8a8f98"
SELC, UPC, DNC = "#f2c94c", "#56a0f5", "#f08c4a"
FONT = 'font-family="DejaVu Sans, Helvetica, Arial, sans-serif"'

def tone(n):
    if n == SEL: return SELC
    if n in up: return UPC
    if n in down: return DNC
    return None

def svg(w, h, body):
    return (f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}" {FONT}>'
            f'<rect width="{w}" height="{h}" fill="{BG}"/>{body}</svg>')

def dash(c):
    return {"m": "", "r": ' stroke-dasharray="7 5"', "o": ' stroke-dasharray="2 4"'}[c]

def tabs(x, y, w, names, active):
    s = f'<rect x="{x}" y="{y}" width="{w}" height="30" fill="#232428"/>'
    cx = x + 8
    for t in names:
        tw = 12 + 8 * len(t)
        on = t == active
        s += (f'<rect x="{cx}" y="{y+4}" width="{tw}" height="26" rx="4" fill="{PANEL if on else "#232428"}"/>'
              f'<text x="{cx+8}" y="{y+22}" font-size="14" fill="{TXT if on else WEAK}">{t}</text>')
        cx += tw + 6
    return s

def legend(x, y):
    s = ""
    items = [("selected", SELC), ("reads (upstream)", UPC), ("read by (downstream)", DNC)]
    for i, (t, c) in enumerate(items):
        s += f'<rect x="{x}" y="{y+i*20}" width="12" height="12" rx="2" fill="{c}"/><text x="{x+18}" y="{y+i*20+11}" font-size="12" fill="{WEAK}">{t}</text>'
    yy = y + 70
    for i, (t, c) in enumerate([("material / shape", "m"), ("reference", "r"), ("observed value", "o")]):
        s += f'<line x1="{x}" y1="{yy+i*20}" x2="{x+30}" y2="{yy+i*20}" stroke="{TXT}" stroke-width="2"{dash(c)}/><text x="{x+38}" y="{yy+i*20+4}" font-size="12" fill="{WEAK}">{t}</text>'
    return s

# ---------- A: the recipe graph pane ----------
def mock_a():
    W, H = 1180, 820
    # hand-placed layered layout (what the layout unit would compute)
    col = {"base": 0, "plate": 0, "cuta": 0, "cutb": 0, "round": 0, "place": 2, "prod": 0, "gap": 2, "chk": 2,
           "ha": 1, "pa": 1, "hb": 2, "pb": 2, "brk": 3}
    row = {"base": 0, "ha": 0, "hb": 1, "brk": 4, "plate": 1, "pa": 1, "pb": 2,
           "cuta": 2, "cutb": 3, "round": 4, "place": 5, "gap": 6, "chk": 7, "prod": 6}
    BW, BH, X0, Y0, DX, DY = 170, 40, 60, 80, 205, 84
    pos = {n: (X0 + col[n] * DX, Y0 + row[n] * DY) for n in col}
    gx, gw = 20, 860
    s = f'<rect x="{gx}" y="20" width="{gw}" height="{H-40}" rx="6" fill="{PANEL}"/>'
    s += tabs(gx, 20, gw, ["Features", "Recipe graph"], "Recipe graph")
    s += f'<text x="{gx+gw-210}" y="42" font-size="12" fill="{WEAK}">fit · zoom · ☐ around selection</text>'
    defs = ('<defs><marker id="ar" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto">'
            f'<path d="M0,0 L10,5 L0,10 z" fill="{TXT}"/></marker></defs>')
    edges = ""
    for a, b, c, seat in EDGES:
        (x1, y1), (x2, y2) = pos[a], pos[b]
        sx, sy, tx, ty = x1 + BW / 2, y1 + BH, x2 + BW / 2, y2
        hot = (a in up | {SEL} and b in up | {SEL}) or (a in down | {SEL} and b in down | {SEL})
        op = "1" if hot else "0.35"
        my = (sy + ty) / 2
        edges += (f'<path d="M{sx},{sy} C{sx},{my} {tx},{my} {tx},{ty-2}" fill="none" stroke="{TXT}" stroke-width="2" opacity="{op}"'
                  f'{dash(c)} marker-end="url(#ar)"/>')
        if seat in ("tool", "mate face", "from"):
            edges += f'<text x="{(sx+tx)/2+6}" y="{my-4}" font-size="11" fill="{WEAK}" opacity="{op}">{seat}</text>'
    boxes = ""
    for n, (x, y) in pos.items():
        t = tone(n)
        dim = t is None
        stroke = t or "#555a63"
        boxes += (f'<g opacity="{0.4 if dim else 1}"><rect x="{x}" y="{y}" width="{BW}" height="{BH}" rx="6" fill="#33363c" stroke="{stroke}" stroke-width="{3 if n==SEL else 2}"/>'
                  f'<text x="{x+10}" y="{y+26}" font-size="14" fill="{WEAK}">{GLYPH[n]}</text>'
                  f'<text x="{x+30}" y="{y+26}" font-size="14" fill="{TXT}">{LABEL[n]}</text>'
                  f'<circle cx="{x+BW-12}" cy="{y+12}" r="4" fill="#4caf50"/></g>')
    s += defs + edges + boxes
    s += f'<text x="{gx+16}" y="{H-32}" font-size="12" fill="{WEAK}">Option A — the Recipe graph pane (a tab beside Features). Selected: cut a. Greyed: not in either cone. Dot = the tree row\'s status badge.</text>'
    # side: viewport placeholder + legend
    s += f'<rect x="900" y="20" width="260" height="{H-40}" rx="6" fill="{PANEL}"/>'
    s += f'<text x="916" y="48" font-size="14" fill="{TXT}">Legend</text>' + legend(916, 66)
    s += (f'<text x="916" y="250" font-size="12" fill="{WEAK}">Click a box = select, as a tree row.</text>'
          f'<text x="916" y="268" font-size="12" fill="{WEAK}">Hover a box = light its body.</text>'
          f'<text x="916" y="286" font-size="12" fill="{WEAK}">Hover an arrow = its seat name.</text>'
          f'<text x="916" y="304" font-size="12" fill="{WEAK}">No editing here: forms do that.</text>')
    return svg(W, H, s)

# ---------- B: lanes in the tree's gutter ----------
def mock_b():
    order = [n for n, _, _ in NODES]
    idx = {n: i for i, n in enumerate(order)}
    W, RH, Y0 = 760, 40, 70
    H = Y0 + RH * len(order) + 70
    # greedy lane assignment: a value's lane runs from its row to its last reader
    last = {n: max([idx[b] for a, b, _, _ in EDGES if a == n], default=idx[n]) for n in order}
    lanes, lane_of = [], {}
    for n in order:
        if last[n] == idx[n]:
            continue
        for k, busy_until in enumerate(lanes):
            if busy_until < idx[n]:
                lanes[k] = last[n]; lane_of[n] = k; break
        else:
            lanes.append(last[n]); lane_of[n] = len(lanes) - 1
    LX, LW = 40, 22
    gut = LX + LW * len(lanes) + 10
    s = f'<rect x="20" y="20" width="{W-40}" height="{H-40}" rx="6" fill="{PANEL}"/>'
    s += tabs(20, 20, W - 40, ["Features"], "Features")
    cy = lambda i: Y0 + i * RH + RH / 2
    pal = ["#9aa0a6", "#7fb3d5", "#c39bd3", "#76d7c4", "#f7dc6f", "#f0b27a", "#aed6f1"]
    for i, n in enumerate(order):
        t = tone(n)
        if n == SEL:
            s += f'<rect x="24" y="{Y0+i*RH+2}" width="{W-48}" height="{RH-4}" rx="4" fill="#3d3a2a"/>'
        s += (f'<g opacity="{0.45 if t is None else 1}"><circle cx="{gut+10}" cy="{cy(i)}" r="4" fill="#4caf50"/>'
              f'<text x="{gut+24}" y="{cy(i)+5}" font-size="14" fill="{WEAK}">{GLYPH[n]}</text>'
              f'<text x="{gut+44}" y="{cy(i)+5}" font-size="14" fill="{t or TXT}">{LABEL[n]}</text></g>')
    for n, k in lane_of.items():
        x = LX + k * LW
        c = pal[k % len(pal)]
        i0 = idx[n]
        s += f'<circle cx="{x}" cy="{cy(i0)}" r="5" fill="{c}"/>'
        s += f'<line x1="{x}" y1="{cy(i0)}" x2="{x}" y2="{cy(last[n])}" stroke="{c}" stroke-width="3"/>'
        for a, b, cl, _ in EDGES:
            if a == n:
                j = idx[b]
                s += (f'<line x1="{x}" y1="{cy(j)}" x2="{gut+4}" y2="{cy(j)}" stroke="{c}" stroke-width="2"{dash(cl)}/>'
                      f'<circle cx="{x}" cy="{cy(j)}" r="3" fill="{c}"/>')
    s += (f'<text x="36" y="{H-34}" font-size="12" fill="{WEAK}">Option B — lanes in the tree\'s gutter (git-log style). A lane runs from the row that makes a value</text>'
          f'<text x="36" y="{H-18}" font-size="12" fill="{WEAK}">down to its last reader; a tick into a row = that row reads it. {len(lanes)} lanes open at most for this 14-node recipe.</text>')
    return svg(W, H, s)

open(f"{out}/option-a-recipe-graph.svg", "w").write(mock_a())
open(f"{out}/option-b-tree-lanes.svg", "w").write(mock_b())
print("ok")
