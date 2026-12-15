# Fork 12 — addendum 50: what the fold is made of; two answers owed from before (2026-12-15)

The same for both of you. Data only; nothing new is asked beyond
addendum 49's section 4. If you have already answered 49, say only
what this changes. The implementer's two reports are below, word for
word; its figures, not re-run by me.

In short:

- The section edge on the folding face nearly holds the angle: it
  runs from the rim's end at −315.573° to −315.515° and back, bowing
  0.058° into the face. Its chord point at 45° round the tube
  (−315.532°) is the fold's first corner.
- The fold's triangle with the rim's end in place of the division
  point is the right way round by a wide margin (+0.87, +0.87, +0.95
  of |n| against −0.64, −0.64, −0.995).
- main lays no column at −315° on that face and no rim point there:
  it divides the face's window, not the turn, and its nearest column
  to the end is at −270.382°.
- The controls under the corrected clause: all 100 mesh, triangle
  totals equal to the earlier clause; the two-rim and cell A runs move
  by 1 to 4 ulps on a few vertices.
- On the forced cell, the face that "dropped" two lines dropped only
  interior lattice nodes, by the clearance; its rim carries the chord
  points at both lines and the shared edges hold the same points on
  both sides.

---

## What the fold is made of (01:02Z)

Item 3, what the fold is made of (tube 0.001, end 1e-2 rad inside, δ 1e9). Positions and dots come from the dump. The "with B1" variants are computed from the torus formula, which I checked against the dumped triangle (dot/|n| −0.638 and −0.995, against the dump's −1.44e-3 and −2.25e-3 over 2.26e-3).
- 13v1 is the SECTION edge on face 8v1 (plane x = 0.71414 against the tube). It does NOT hold the angle. Its u runs −315.573° (B1, on the top rim v 90°) → −315.532° (B17, v 45°) → −315.515° (B18, v 0°) → −315.532° (B19, v −45°) → −315.573° (B0, v −90°). So it spans 0.058° of u over the tube's half-turn in v: it nearly holds the angle, bowing 0.058° toward the face. B17 is its chord point at v 45°.
- The fold (B17, N10 (−270°, 45°), B32 (−315°, 90°)): |n| 2.26e-3; dot/|n| −0.638 at B17 and N10, −0.995 at B32. Reversed.
- The same triangle with B32 replaced by the end B1 (−315.573°, 90°): |n| 7.56e-4; dot/|n| +0.870, +0.870, +0.954. The RIGHT way round, by a wide margin.
- The mirror fold (B23 (−44.468°, −45°), N4 (−90°, −45°), B31 (−45°, −90°)): the same numbers (−0.638, −0.638, −0.995). With B2 in place of B31: +0.870 / +0.870 / +0.954.
- Inferred: the division point B32 sits 0.573° INSIDE the face from the end B1, on the top rim. The triangle from the v-45° section point to a node 45° away turns over when its top corner is B32 rather than B1. In 3D B32 lies beyond the chord B17→N10's side, seen from the tube's normal: the tube is 1 mm across against a 45° (0.79 m) column.
- Main on 8v1: its columns are −270.382°, −225.191°, −180°, −134.809° and −89.618°. That is main's own division, offset so it fits the face's window (it divides the window, not the turn). It lays NO column at −315° and no rim point there. Its rim 5v3 points are B4 (−270.382°) … B8 (−89.618°) and the end B3; the nearest point to the end B1 is −270.382°. Main's rows are −45°, 0° and 45°, with 15 nodes laid.

Item 1's sweep (main, State 2, State 3) is running; item 2's tube sweep is running too, in part (W-0.01, W-0.003 and W-0.001 at gaps of 1e-3 to 6e-2 rad).

## The controls, and the clearance question on the forced cell (01:01Z)

Two owed answers, measured.

CONTROLS under the corrected clause:
- Refusals: none; 100/100 mesh, no round.
- Triangle totals on the 28 runs where main meshes: one-rim 2808 (main 2452), two-rim 1816 (main 1284), cell A 842 (main 590). These equal the old-clause State 3 exactly.
- Canonical (order-free) bytes against the old-clause State 3: one-rim 50/50 identical. Two-rim 20/20 and cell A 30/30 MOVED at equal triangle counts.
- On r 0.1 c 0.8 two-rim at δ 1e9: the same 105 vertices. 6 differ, each by 1–4 ulps (for example x 6.758467795500691e-1 against 6.75846779550069e-1). Inferred, not traced: the old clause put a merged line at the face's own end; the corrected one puts it at the run's least member. Those ends are 1 ulp apart, so the lattice nodes on that line move by an ulp.

1v11 CLEARANCE (forced cell, from the same run's POLY dump):
1. Yes. 1v11's rim 6v1 (a full circle) crosses both lines and carries chord points there: B39 at u −333.1981 (θ 26.80) and B42 at −26.8019 (θ 333.20).
2. Only interior lattice nodes were dropped. No rim chord point is missing.
3. The shared edge 6v1 has the same point list on both sides. Checked directly by point id: 1v11 holds B39, B40, B41, B42 at −333.1981, −330.1597, −29.8403, −26.8019, and 3v1 holds the same ids at 26.8019, 29.8403, 330.1597, 333.1981 (the same θ). Likewise 8v1 between 2v5 and 6v1: B52–B55 on both. Ids are shared, so the positions are identical.

Next, as you ordered: the tube-0.001 gap sweep (main, State 2, State 3), then tubes, then the fold's anatomy, then the column-only / rim-only split.
