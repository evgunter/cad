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

## With the pair chart in: the separator at the notch corner (2026-12-20)

Measured on `embed/round-hole-notch-measure` (main `69edb32daf` with
`embed/docbox-pair-chart` `381e0ee0fb` merged; gate profile, default ε,
the gate's ask logged and passed; the instrumentation is
`round-hole-measure/instrument.patch` there, the log `gate-log.tsv`).

**Still 10 of 20 refuse** `Budget { Pairs 65536 }`, all at
`Sym<Interval>`, numbered from 0: asks 5 and 7 on `2v1`/`3v3`, 8 and 10
on `2v1`/`4v1`, 11, 13, 17 and 19 on `1v1`/`4v1`, 14 and 16 on
`1v1`/`3v3`. The f64 asks and the other five `Sym<Interval>` asks are
`Embedded`. Each refusing ask runs 10 to 30 s.

**Where the budget goes.** The document: the unit square with a bottom
vertex at `(0.5, h)`, a round hole, extruded; `1v1` and `2v1` are the
caps, `3v3` and `4v1` the V's walls. They share the edges `13v1`,
`14v1` (top) and `1v1`, `2v1` (bottom), which meet at the notch's
corner vertex, `9v1` on top and `2v1` below. The refusing leaves hold
`h ∈ [−0.031, −0.008]`, a corner of 176° to 179°, close to the leaf
where it turns straight.

- In every ask, nearly every departure split is a pair whose two faces
  present and no separator parts (the departure's last split,
  `injective.rs` `departure`). In asks 5, 7, 11, 13, 17 and 19 the cap's
  piece holds the corner (`Zero::Point` at `9v1` or `2v1`, beside the
  shared edge's side) in all of them; in 8, 10, 14 and 16 in 38k to 63k.
- The separators that fail (`read_apart`): `Linear` and `Graph` through
  the shared edge, 76k to 172k reads per ask with neither side signed,
  and 38k to 63k with one side unsigned.
- **Ask 11's refusing pair, traced**: the cap `1v1`'s cell `u ∈ [0.469,
  0.5005]`, `v ∈ [−0.031, 0.001]` holds every member's corner (`9v1` at
  chart `(0.5, h)`), and the wall `4v1`'s cell is at the wall's notch
  end. The failing `Linear` separators pass through the corner,
  `q = (0.5, [−0.031, −0.008], 1)`. The ones off the wall's normal read
  its `x` over `[0.011, 0.044]`. Both widths are the members' own: the
  corner moves and the wall turns with `h` (value = expression = member
  range), so no pair-level reading narrows them.
- Besides, in asks 8, 10, 14 and 16, 8k to 28k departures stop with
  the cap unpresented (`Local`) at the two-line corner's convexity
  (`present_plane`'s `pieces`, `leans_in(lean(n1, bv)) && leans_in(lean(n2, a))`)
  and at the cap's `base` lean in `capped`. Each reads two vectors that
  both carry `h`. Not checked against members: these may be the box
  read twice in one formula.

**Classification.** (b): a departure at the notch corner, whose vertex
moves over the leaf by more than the cells and whose walls turn. It is
real spread, not a lost correlation, and waits on the placement mend
(fork 1). The secondary cap readings in asks 8, 10, 14 and 16 are a
candidate (a), unmeasured; they would not clear an ask on their own,
since those asks' corner-held departures spend the budget too.
