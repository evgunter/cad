---
id: a-nets-speed-table-is-rebuilt-on-every-ask
kind: issue
title: a projected net's per-span speed table is rebuilt on every ask, where the second order's is memoised
status: closed
opened: 2026-12-05
priority: P1
cost: M
branch: sect/span-speeds-held
pr: 10528
closed: 2026-12-24
---

Filed by the unit `a-sphere-or-torus-face-a-spline-section-bounds-meshes`
(PR 8033, from its delta review).

## What

`geom_brep`'s `pcurve_cache::speed::net_stretches`
(`crates/geom-brep/src/pcurve_cache/speed.rs`) maps the whole net to
`Interval` and calls `geom::NurbsCurve3::span_speed_upper_bounds` on every
ask, whatever span is asked: the whole net's interval speed pieces are
rebuilt each time. The second order's twin,
`NurbsCurve3::accel_upper_bound_over`, reads a table memoised on the net
(`accel_spans`).

## Measured (release, one ask of a whole edge)

About 10 ms at 184 controls, 22 ms at the corpus median (about 450), 50 ms
at 1,100 and 170 ms at 2,937, linear in the controls; the restriction of
the parts adds about a quarter. A mesh asks once per half-edge, so a body
with a 2,937-control section pays about a third of a second for its two
half-edges at each tessellation.

## What a fix owes

The per-span table held on the net as `accel_spans` is (or on the image),
at the certification scalar, with a row that an ask of a short span of a
long net costs what its parts cost.


## Partly read once (2026-12-05, PR 8331)

The chord schedule (`mesh`'s `chords::Schedule`) asks one half-edge's image over many pieces, so PR 8331 reads the net's spans once per half-edge: `geom_brep::Pcurve::speed_reader` builds a `SpeedReader` holding `pcurve_cache::speed::NetSpans` (the net in interval arithmetic and its `span_speed_upper_bounds`), and every piece asks through it. Before that the per-piece rebuild was the 10–20 ms each piece cost on the first graded build's net cells (2–35 s a cell). What this row records is left: each half-edge still builds its table once per tessellation, and nothing memoises it on the net.

## A second reader pays for it (2026-12-23, PR 9891)

`NurbsCurve3::length_upper_bound` (`crates/geom/src/curves/nurbs.rs`)
builds the same per-span pieces on every ask, at the caller's scalar.
`topo`'s `region::window_middle` asks it twice for each window a leg's
crossing of a spline edge leaves unread. In
`torus_region::tests::a_spline_patch_reaching_a_crest_reads_no_wrong_side`
that is 5,034 windows at about 1.4 ms each, 7.0 s of the row's 17.5 s
(opt-level 1). The memoised `speed_upper_bound` is no substitute: it is
the whole curve's, so the window's reach would be looser where the speed
varies. The table held on the net, at each scalar asked, serves both
readers.

## Two more readers in a boolean (2026-12-24)

At `f64`, in the unit ball ∪ the rod: `curve_pair::walk`'s
`Read::of` asks `span_speed_upper_bounds` 5 times for 2 curves
(0.46 × 10⁹ instructions), and `contact::RowSpans::of` (PR 9707) 44 times
for 8 curves (4.0 × 10⁹). The second gains from a table on the net only
once the net outlives the check that builds it:
`work/sect/an-edge-on-a-loop-builds-its-clamped-view-again-at-every-certification.md`.

## What was built (2026-12-24)

Reproduced through the public API: a cone (base radius 0.97, height
4) ∪ a rod of radius 0.56 along `z`, whose section leaves through the
cone's base, so its edges are short spans of stored nets.

**A curve holds its speeds by knot span**, each span cut on its first read
and at the scalar asked. The value kept is each piece's upper and lower
bound, so `length_upper_bound`, `span_speed_upper_bounds`,
`speed_upper_bound` and `speed_lower_bound` read one cut. An ask of a
stretch cuts the spans it meets and no other, and an ask of what is held
cuts none. Clones share it, a derived curve does not, and a symbolic
session neither reads nor fills it. `SpeedReader` and `NetSpans` are gone:
`net_stretches` reads the net's own brackets, which hold their speeds.

Knot spans cut (callgrind's calls of the one cutter,
`geom_core::spline::derivative`'s `shared_pieces`, at `f64`; the
second-order bound's are in both columns):

| | before | after |
|---|---|---|
| cone ∪ rod | 98,230 | 20,900 |
| ball ∪ rod | 42,636 | 11,222 |

Each result is the same body bit for bit. The row
`a_short_ask_of_a_long_net_cuts_its_own_spans_once` pins the count.

What else grows with the stored net is in
`work/pcert/a-projected-mint-picks-a-sector-on-every-span-of-its-net.md` and
`work/pcert/an-edges-limb-two-frames-its-carriers-whole-net-again.md`.

**What is held is a curve's own cells at one scalar.** A curve built again
on the same net cuts again. The count and who does it are in
`a-spline-built-again-cuts-its-speeds-again`.
