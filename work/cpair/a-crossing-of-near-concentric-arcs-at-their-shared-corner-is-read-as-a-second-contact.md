---
id: a-crossing-of-near-concentric-arcs-at-their-shared-corner-is-read-as-a-second-contact
kind: issue
title: Two near-concentric arcs' crossing at the corner they share is read as a second contact below 1e-9, so a valid thin lens is refused
status: open
opened: 2026-12-23
---

Found by the admission-floor unit when it ran
`crates/profile/tests/a_thin_loop_is_read_by_its_gaps.rs` at an ε its rows
are not written for. Measured on main `d110898afe`, with nothing of that
unit in it.

**The thin lens.** That file's `unit_lens(gap, clockwise)` is two arcs
over one chord 1 m long, the gap between them `gap` at its widest. Past
10ε it is a loop, and its row says so at five gaps. Over 597 gaps from
10.2ε to 40ε, each drawn both ways, the profile gate refuses these as
`NonSimple { kind: Crossing }`:

| ε | refused, of 1,194 |
|---|---|
| 1e-12 | 158 |
| 1.37e-12 | 174 |
| 1e-11 | 172 |
| 1e-10 | 152 |
| 5e-10 | 54 |
| 1e-9, 2e-9, 1e-8, 1e-7 | 0 |

The refusals are spread among the accepted gaps, so the verdict rides on
the last bits of the stored numbers. The row's own gaps at 1e-12 are ones
that pass.

**The shared crossing.** In `arcs_leaving_a_crossing_refuse_whether_or_not_they_reach_the_next`
the two arcs leave a corner that is itself a crossing of their circles,
and the second stops short of the other crossing. It should refuse as a
touch. Over 84 sweeps it does at each of 1e-12, 1e-9, 1e-8 and 1e-7, and
at each of 1.2e-12, 1.37e-12, 1e-11, 1e-10, 5e-10 and 2e-9 all 84 refuse
as a crossing. Both are refusals, so here only the reason is wrong.

**Where it is read, not yet traced.** `arc_arc`
(`crates/profile/src/seg.rs:2396`) computes the circles' crossings from
the two centres and radii. These circles cross at an angle of a few ε, so
a rounding of one ulp moves a computed crossing along both arcs by
roughly `u/ε`, which passes ε itself below about 1e-8. The crossing at
the shared corner would then land clear of that corner and be judged
(`crates/profile/src/validate.rs:2284`) as a second one. The corner is
stored, and a pair that shares it could be read from it.

**Where the rows stand.** The admission-floor unit moved one of the lens
row's gaps from 14.5ε to 14ε, which reads as a loop at each ε the suite
runs, and pins the shared crossing's `Crossing` at the least ε. Both name
this file.
