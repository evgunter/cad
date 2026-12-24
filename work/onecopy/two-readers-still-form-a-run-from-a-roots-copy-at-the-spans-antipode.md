---
id: two-readers-still-form-a-run-from-a-roots-copy-at-the-spans-antipode
kind: issue
title: curve_face::cross's place and Span::witness_params still form a run or a middle from a parameter's own copy at the span's antipode, which the two lanes can name a turn apart
status: closed
opened: 2026-12-15
priority: P3
cost: E
closed: 2026-12-16
---

Filed by `heldrecords/mirrored-cross` (2026-12-15), from its sweep.

## What

`Span::place_root` (`crates/geom-brep/src/curve_pair/span.rs`) now
names a root within the band of the span middle's antipode on the
upper copy at every scalar (`Span::root_branch`,
`curve_pair_span_root_antipode`). The end rule's runs then read alike in
both lanes. At `f64` `Period::near`'s mark is decided at the rounding.
At an enclosure it takes the upper copy where the box straddles. So a
root there could be named a turn apart in the two lanes, and the end
rule read mirrored runs from it: `cut_cylinder`'s two vectors parted on
this (`work/heldrecords/a-curve-face-cross-on-cut-cylinder-reads-its-ends-mirrored-between-the-lanes.md`).

Two more readers form a run or a middle from a parameter's own copy
about the middle. They do not go through that naming:

1. **`curve_face::cross::place`** (`crates/geom-brep/src/curve_face/cross.rs`)
   names each root `Period::angle().near(root, mid)` itself. It hands
   that copy to `place_root`, which now renames it. But it keeps its
   own copy for two things:
   - the hull of a joined end's run, `(lo.min(t), hi.max(t))`;
   - a refused root's window, `(lo.min(t) - reach, hi.max(t) + reach)`.

   At the antipode the two lanes can form either one a turn apart. A
   root joined at the antipode needs a run of at least a quarter turn
   on the surface, so the first is not seen on the corpus. A refused
   root there is not seen either. Unprobed.
2. **`Span::witness_params`** reads `mid_param(t0, t)` and
   `mid_param(t, t1)` with `t = self.branch(t)`, a foot of the other
   span's end. A foot at the antipode gets a witness a quarter turn
   below the start in one lane and one inside the span in the other.
   Unprobed.

## Owed

A probe of each at `Interval` with roots and feet at the antipode.
Then either the end rule's naming (`root_branch`, or a door it is
lifted into) at each site, or a reason, cited at the site, why no
answer rests on the copy there.

## 2026-12-16 — closed by PR 9336 (`heldrecords/mirrored-cross`)

`curve_face::cross::place` now takes its extents from the end rule's door; `Span::witness_params` keeps main's naming, and its residue is filed.
- `curve_face::cross::place` takes a joined end's hull from its certified
  run (`curve_pair::EndRun`), and names a refused root's window on the turn
  from the start (`Span::on_turn`).
- `Span::witness_params` keeps main's naming about the middle. Named as
  the end rule names a root, it parted 113 two-arc meets at the ends
  (PR 9336's review). Its antipode tie, gone since PR 10372, was filed as
  `work/boxfinish/witness-params-names-a-foot-at-the-antipode-a-turn-apart-by-lane.md`.
- `topo`'s `face_reading` carries one apex meeting per joined end.
- F31 states it for the end rule and its readers' extents, and names
  the witnesses' residue.
