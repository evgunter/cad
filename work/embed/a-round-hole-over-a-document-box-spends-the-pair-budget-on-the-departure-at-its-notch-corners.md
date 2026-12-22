---
id: a-round-hole-over-a-document-box-spends-the-pair-budget-on-the-departure-at-its-notch-corners
kind: issue
title: A plate with a round hole over a document box spends the pair budget on the departure at its V-notch's plane pairs, where the notch vertex's height moves over the box
status: open
opened: 2026-12-20
priority: P1
refs: [a-body-over-a-document-box-spends-the-pair-budget-at-its-plane-corners]
---


Split from `a-body-over-a-document-box-spends-the-pair-budget-at-its-plane-corners`
(2026-12-20), whose slab half closes with the pair-level chart image
(`embed/docbox-pair-chart`). This is its round hole's half.

## Finding

`editor-core`'s
`witness_premises_rows::a_flip_on_a_body_with_a_round_hole_is_refused_named`,
gate profile, default ε, the gate's embedding ask logged and passed
(measurement branch `embed/document-box-measure`, `docbox-measure/REPORT.md`):

- On `origin/main` `3c66131e17`, 10 of 20 asks refuse `Budget { Pairs 65536 }`,
  all at `Sym<Interval>`: `1v1`/`3v3` six times, `1v1`/`4v1` twice,
  `2v1`/`3v3` twice. The five `f64` asks and five `Sym<Interval>` asks
  are `Embedded`.
- With the pair-level chart image (`embed/docbox-pair-chart`), still
  10 of 20, the refusing pairs reshuffled (`1v1`/`4v1` four times,
  `1v1`/`3v3`, `2v1`/`3v3`, `2v1`/`4v1` twice each).

**Where the splits go.** Every ask's splits are departure splits on
the four plane pairs `{1v1, 2v1} × {3v3, 4v1}`. The leaf has one
parameter, over `[0, 0.094]`. The V-notch's bottom vertex `9v1` stands
at chart `(0.5, v)`, `v ∈ [−0.125, −0.031]` on face `1v1`: the value's
enclosure, the expression's first-order enclosure and the members'
range are the same, so its spread is real, not a lost correlation.
The first reading to stop, by `present_plane`'s `Local` returns (traced
on main):

- asks 5 and 7: `along`'s span (5,521 distinct cells, 5,518 of them
  inside the edge at every member), the cone's far end in the corner
  reading (34k returns, on `3v3`) and the frame coordinates'
  certification (11k, on `4v1`);
- asks 8, 10, 14 and 16: the corner's convexity (`leans_in` of each
  edge's far end) and the cap's `base`, on the notch faces `1v1`/`2v1`,
  4k to 10k each; not checked against members;
- asks 11, 13, 17 and 19: under 1,100 `present_plane` refusals against
  about 60k departure splits. The faces present and no separator
  certifies. Not traced.

**The notch cells.** `along`'s straddling cells lie beside `9v1`:
their span along the edge `8v1`→`9v1` is past its end at some members
and inside at others (member margins from `+0.026` to `−0.0045`), or
past it at all of them, while at every member each is about `0.05` or
more clear of that edge and of the vertex. The edge is local to them
only through its enclosure over the family, so one presentation is
asked of a family whose members want different ones; halving the
cell does not part them, splitting the parameter box would.

## Next

1. Trace the separator on asks 11, 13, 17 and 19, where the faces
   present and none certifies: which separator, which reading, and
   whether it is the box read twice or a member spread.
2. Re-measure the notch cells with the pair-level chart in. The
   family-against-member question (what the embedding question
   certifies for a family whose members want different presentations,
   and whether the gate asks it over the box or per member) goes to
   designers only if they still refuse then.

## Asks 11 and 17 read `Embedded` with the moving corner's part 2 (2026-12-21)

Measured by the moving-corner build, part 2 (`embed/moving-corner-anchored`, PR 9706), at `Sym<Interval>`, gate profile, default ε, against main:
- **ask 11**: `Embedded` in 0.16 s, 468 splits; main refuses at the pair budget in 8–25 s;
- **ask 17**: `Embedded` in 0.16 s, 472 splits; main refuses at the pair budget.

Asks 13 and 19 were not measured, nor were asks 5, 7, 8, 10, 14 and 16. The `f64` asks were unchanged: `Embedded`, with the same splits.

That no `f64` verdict moves is not so by construction. The shared spelling moves a corner's origin and both its chords for every pinned two-line corner at every scalar, and the one-fact read now also applies to a corner at the stored vertex and to one spelled from `e2`'s end. A composed read cannot sign at `f64` (both its records are band passes). The claim held over the rows measured: the round hole's `f64` asks above; the first reviewer's three `f64` body rows among `sweep`'s box family, slab, notched rod, cone top and flush union rows, with the read on, off and with main's spelling; and the second reviewer's six `f64` and four `Interval` body rows (the tongue's three `at_f64` rows, the revolved notch at `f64`, the narrow faces, the slit ring by bracket, and their `Interval` twins), with the read on and off.

In both measured asks each two-fact read was decided through the composed sum of the recorded residuals (the edge's end pin at the vertex and check 5's), both recorded as identities. The corner reads it rests on are the vertex-alone plane's anchor and the composed read.

**Where the harness lives.** The run was taken at `718934115d` by a harness the lane did not commit. The nearest re-runnable one is the scope measure's: `embed/moving-corner-scope-measure` @ `c0ecaaeb46`, `moving-corner-measure/round-hole/` (`instrument-s.patch` adds `editor-core`'s `witness_premises_rows::scratch_notch_leaves`, run by `rh-run.sh` with `CAD_LEAVES` set to the ask's leaf), written against an earlier head, so it has to be re-applied by hand.

**Nothing in the suite re-takes these numbers.** The fast set holds the slotted plate, which takes the same reads at `Sym<Interval>` through tier 3's chain (`injective::presentation_rows::corner_on_its_edge_rows::a_slot_whose_floor_moves_is_embedded_in_pose_{0,1}`), but no row asks the round hole.

Open on this row: asks 13 and 19 (not measured), and the asks the first section traces to other causes.

## Re-measured on main (dispatched 2026-12-22)

`embed/moving-corner-remeasure` measures this again after PR 9706, with no test-only switch (brief `briefs/measure-moving-corner-after-part2.md` on `embed/w3-briefs`). It takes all 20 asks (EMBED orchestrator)
