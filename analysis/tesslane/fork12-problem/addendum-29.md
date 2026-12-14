# Fork 12 — addendum 29: the ci set and pole map on the rebuilt arm (2026-12-14)

The same for both of you. Addendum 28 is closed: both of you said yes
to the principle with "or inside another rim's chord span" and to the
"Why" in three shapes. The lane's report is at the foot, word for
word; I have checked none of it. It was sent before the lane read my
last four messages, so it does NOT yet carry: floors built run-wide
(its floor points are lines "on the faces holding them"); the fold
round on 1v11; triangles against today's main (its figures are plain
division → end lines); the largest growth on one face; end lines per
run; faces with no line and ends outside the outermost lines; the
near-threshold slivers; the five tolerances; the odd-n control.

## What it says against your bounds

- **Outcomes:** no face worse or better under plain, own-face or
  run-wide; pole map 39 / 9 under all three; nothing meshes with the
  removal and refuses without.
- **Rounds:** under end lines (either form) no face's fold or
  correction rounds rise. Under plain, one (the wide tilted cylinder,
  0 → 1 at one δ).
- **The spindle face: case (a).** After the count fix its rounds do not
  rise (0 and 0). Its triangles go 400 → 480 through floor lines its
  neighbouring cylinder's rims carry.
- **The 60:** 58 were short of a step a rim's carrier asked, cured; 2
  are floor-short (two full-circle rims of one cylinder, 20 by a floor
  against 8).
- **route_disagree 0** on every run.
- **Laid once:** 21 pairs on one rim within the read; an end served 103
  times under run-wide; 62 column clusters merged. Shortest piece laid
  1.6e-11 of a step; 63 rims of 1,993 carry a piece under a sixteenth
  of a step. All mesh.
- **Triangles, plain division → run-wide end lines** (my sums of the
  lane's rows): 298,210 → 300,094, +0.6% overall; by kind, sphere
  +0.06%, torus +0.09%, lattice cylinder +2.7%, walked cylinder +0.3%,
  lattice cone +4.8%, walked cone +9.5%, other +0.3%. Against today's
  main is asked for and not in yet.

## For you

1. Does anything here send it back, or change a word?
2. The `For Ev`'s brackets this fills, as I would write them unless
   you say otherwise:
   - spindle line: struck (case (a): nothing is said);
   - the rounds item under "What it costs": struck (no face's rounds
     rise under end lines);
   - "on the mesh crate's test set and the sphere pole map: no outcome
     changes";
   - "*One case is not claimed.* … None on the test set.";
   - short chords: "63 rims of 1,993 carry a piece under a sixteenth of
     a step, the shortest about a hundred-billionth of a step";
   - "*No tolerance is read.* Points closer than the fold read can
     resolve are laid once (21 on the test set; an end serves for a
     point beside it 103 times)";
   - triangles: waits for the figure against main and the largest face.
3. The walked-cone figure (+9.5%) is the largest by kind. A walked
   face reads no lattice; it grows because its rims take the run's
   points. Is that inside "what it costs" as written ("its rims' ends
   add lines"), or does a walked face in a run want a word?
4. **Is this enough to open the PR to Ev**, with the figure against
   main and the 1v11 trace filled when they land, and the rest (the
   near-threshold slivers, the five tolerances, the odd-n control, the
   pole-guard cell, the two neighbour cells) listed in the body as
   still being measured, each with what it could change? Or name what
   must be in first.

---

## The lane's report, word for word

(lattice-node-out) The ci set and pole map on the consolidated arm (DIV2), removal off: plain / (c) / (b). Probe @ a238e62f37. Baseline: removal off, no hack.

Outcomes, identical red set under all three: the baseline's 2 rows, plus
- moved pins: the pi6 cone count, route_rows k-stream/bytes, the wrap-tip cap bytes;
- the probe artifact: patch_memo's read count.
No face worse, none better, under plain, (c) or (b). Pole map 39 / 9 under all three. So on the ci set and the map, "meshes with removal, refuses without" is empty under (c) and (b).

Rounds:
- Plain: one face rises, a_wide_tilted_cylinder 3v1, corrections 0 → 1, at one δ (24 triangles).
- (c) and (b): NO face's fold or correction rounds rise.

The count fix:
- n set by a lattice on 1,867 rims and by a rim's carrier (sagitta step) on 126.
- The 60 under-chorded rims: 58 were short of a STEP a rim side asked (the carrier's), and are cured. 2 are FLOOR-short: both are full-circle cylinder rims of survives_near_axis_vertex_arc_endpoint's cylinder 3v1 (edges 3v1 and 4v1), count 20 by a floor against a step ask of 8 and a division of 8. They keep their 20 points as lines on the faces holding them.

THE SPINDLE FACE (survives_near_axis_vertex_arc_endpoint 4v1) after the fix: case (a). Its rounds no longer rise (0 fold, 0 corrections, as the baseline). Its triangles go 400 → 480, through the floor lines its neighbouring cylinder's rims carry. Not further read.

Per-run logs (DIV2BODY totals):
- route_disagree = 0 on every run, under all three (no ring closing with a twist on the ci set).
- 0 non-affine rims.
- Laid once (two points within `cert::rounding_allowance` in space on one rim) 21. An end served 7 (plain), 99 (c), 103 (b). Column clusters merged: 0 (plain), 26 (c), 62 (b).
- Where those acted: r1_probe, r2_bytes, mirror_nappe_cones and backref_integrity (plain). Under (c)/(b) also: the two cylinder-pocket oblique-rim rows (6 each), a_hole_in_a_concave_arcs_lens (3), tall_thin_cylinder (2), the oblique washer (2), the notched pipe (1). Under (b) also mirror_nappe_wedges (12), the apex-free cone strip (4), every_lane (2), no_fixture (2).
- Shortest piece laid on any rim: 1.6e-11 of a step. Pieces under 1/16 of a step: 54 rims (plain), 63 ((c) and (b)) of 1,993. All mesh.

Triangles (faces meshed in both), plain → (c) = (b):
- sphere 105,411 → 105,477 (14 faces changed)
- torus 81,598 → 81,648 / 81,672
- lattice cylinder 7,405 → 7,485 / 7,607
- walked cylinder 50,358 → 50,493
- lattice cone 21,353 → 22,385
- walked cone 3,121 → 3,416
- other 28,964 → 29,044

So on the ci set (c) and (b) are indistinguishable in outcome and rounds. Only cell A separates them, in (b)'s favour.

Next, in order: what the wide tilted cylinder's one correction round answered; the odd-n turned-chart control; D (the one-rim cells' two ends); B and C; `repeat_columns`' cell; the memo-key paragraph; the sliver cells ×1e3 and +1e6.
