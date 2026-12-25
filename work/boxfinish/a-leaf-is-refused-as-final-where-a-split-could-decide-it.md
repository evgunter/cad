---
id: a-leaf-is-refused-as-final-where-a-split-could-decide-it
kind: issue
title: Two readings call a leaf's refusal final where a smaller leaf could decide it: a reach carried as a T, and a bound that grows
status: closed
opened: 2026-12-23
closed: 2026-12-24
branch: boxfinish/a-reach-has-one-type
priority: P1
---

ERROR-DESIGN E6: a leaf is refused as a sliver, and not split, only where
no smaller leaf could decide its question. A margin under a bound that
shrinks with the box meets it (`Allowance::no_smaller_bound_decides`,
`crates/geom-core/src/predicate.rs`). Two readings do not.

**A reach carried as a `T`.** `decide_reaching_signed`
(`crates/geom-core/src/solved.rs`) decides `value − reach` and
`value + reach` as plain margins, so a reading wholly in the band is
recorded as final though the reach shrinks with the box. For example, at
ε = 1 nm and `K·ε` = 10 nm, 13.1 nm less a reach of 10 nm reads 3.1 nm and
is final, where the same number as an `f64` bound is split. Its callers:
`topo::region` (`spread`, and the read beside it), `topo::ray_walk`
(`closest`), `geom_brep::curve_pair::on_surface` (`of_its_own` and the
chart's section). `topo::link` `settle_reported` has the same shape: it
decides a distance moved by its slack, a `T`, as a plain margin.

What shows the fix: `value`'s own reading says it. Every smaller reach
puts the margin between the reading here and `value`'s, so the refusal is
final exactly where `value` alone is in the same side of the band. The
refusal is recorded inside `decide_reported`, so the finality has to be
settled there: the reach goes in the margin as a term of its own, or it
becomes the `f64` bound that `decide_lengthened` takes
(`a-foots-reach-has-three-types-and-its-absence-two-spellings`).

**A bound that can grow on a smaller box**: an enclosure's lower end, or a
position. The rule takes every bound from zero to this one as possible,
and not a larger one. For example, 5 nm less the lower end of
`[0, 4.5]` nm is final on the whole box; over a last piece the end is
4.2 nm, the margin 0.8 nm, and it reads zero. Two callers pass one:
`topo::boolean::ops::interior_cuts` `height_against_tube` (a tube piece's
ends along the axis) and `topo::boolean::face_reading` (a box's face,
`bool_touch_run_box_apart`). `topo::replace_face`'s `bound_within_eps`
is gone: the gap that it took is measured (`gap_within_eps_along`).

What shows the fix: the door is told which way its bound goes, or a bound
that can grow is never final.

Both cost certified mass, never a wrong certificate: a leaf is refused
that a split would decide. How much is unmeasured. Found by the second
review of PR 10008, by unit probes; no document is known to reach either.

## Closed

A reach is a margin's term (`Margin::less_reach`, `plus_reach`), so finality
reads the value alone. So does the reach in `OnSurface::place`'s clearance
from an edge's ends, a caller this row did not list. `topo::link`'s slack,
which is no reach, goes in as a bound (`Held::bound_read`), under which
nothing is final. A bound that a smaller box may move either way goes in by
`Margin::less_unsettled`, under which nothing is final either:
`height_against_tube` and the run box. `one_record`'s limb, the number an
edge's certificate drew, which this row did not list, is a part of an upper
bound (`Margin::upper_bound`), whose refusal is never final. The two ends of
one reading under a reach (`Margin::within`, `Margin::either_way`) are final
by the reading alone too. `bound_within_eps`, which was never called final, is
gone.
