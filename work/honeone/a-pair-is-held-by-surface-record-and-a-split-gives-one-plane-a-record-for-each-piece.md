---
id: a-pair-is-held-by-surface-record-and-a-split-gives-one-plane-a-record-for-each-piece
kind: issue
title: An offset holds a pair's one section by surface record, and a split of a notched body gives one plane a record for each piece, so its edges choose apart
status: open
opened: 2026-12-29
priority: P1
cost: M
---

Found while building
`the-axial-offset-door-reads-a-cone-and-a-caps-section-once-for-each-edge`, and
seen in a kernel run.

`[one-way.region]` asks for one choice for a pair of surfaces in an operation.
Every offset door holds its pairs in one `PairSections`
(`crates/topo/src/offset_derive.rs`), by their two surface records. One
plane can be two records: a split of a body that a notch already parts gives
each piece of the section its own, on one origin and one axis. The edges on the
two pieces are then on two pairs, and choose apart.

**The pose.** A frustum of `tan α = 1/50` over `y ∈ [5, 20]`, its apex at the
origin and its axis `+y`. First the brick `[−0.05, 1] × [10, 11] × [−1, 1]` is
subtracted. Then the plane `x = 0.08` splits it, and the axis' side is kept.
`offset_charts_together` moves the wall in until its apex stands `20·ε` short of
the near end, both flats to `±0.8·ε` off the axis, and the end at `y = 5` by 1
along `+y`. The near piece's two edges take the hyperbola, and the far piece's
two the rulings. The body finishes, at ε = 1e-9, 1e-6 and 1.37e-12. It is the
pose of `two_edges_at_different_reaches_of_the_apex_take_one_section`
(`crates/sweep/tests/an_axial_offset_reads_a_cone_and_a_cap_once.rs`) with the
notch cut before the flat. There the one record holds the four edges to one
curve.

**What to build is open.** Either the split gives the pieces of one section one
record, or an offset holds a pair by what the operation already decided is one
surface. The second must hold only where the two pieces move together: moved
apart, they are two planes.

**A flat on a rod parts too, and needs nothing within ε of an axis.** Take the
flat on a rod of `surface-pair-sections-are-classified-by-tables-beside-route`,
which leans by `ε/2r`, with the notch cut before the flat. The two pieces are two
charts. Each moved by `topo::replace_faces_offset` in turn, the near one takes
two rulings and the far one the ellipse, and the body finishes, at the three ε.
Those are two operations, which the rule lets choose apart. That
`offset_charts_together`, which moves both in one, parts them too is by reading.

P1: a design page discloses the gap (`[one-way.region]`), and the body finishes
with two curves on what is one plane and one wall.

## The other readers that choose a held pair again

Each has a row of its own, and none is this one's to build. The *Not yet* at
`[one-way.region]` in `docs/DESIGN.md` links here for them, so whoever closes this
row moves the list to one that stays open, or takes the mark off if they are all
closed.

- here: C5's choice of a formula in the band,
  `a-plane-near-a-cones-apex-refuses-where-only-the-formula-is-open`;
- inside the Boolean: `a-boolean-reads-a-plane-pairs-section-once-for-each-chord`,
  `the-plane-wall-chord-reads-a-held-plane-cone-pair-at-its-own-reach`,
  `the-sectors-read-a-plane-cone-pair-at-their-own-window`,
  `the-guard-reads-plane-cone-on-its-own-classifier`,
  `the-certificate-reads-a-held-plane-cone-pair-on-its-own-classifier`,
  `the-cone-pairs-decide-their-apex-where-no-face-holds-it`;
- in a split:
  `a-split-reads-a-walls-section-over-one-face-for-an-apex-germ-and-a-sections-angle`;
- at import: `import-chooses-a-pairs-section-once-for-each-printed-edge`;
- the two tables of kinds, `route` and `pair_section`'s `arm`:
  `the-c5-kind-dispatch-is-spelled-twice`.
