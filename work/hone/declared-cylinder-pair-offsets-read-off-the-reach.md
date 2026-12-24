---
id: declared-cylinder-pair-offsets-read-off-the-reach
kind: issue
title: cylinder_pair_overlap reads each cylinder's stored origin against the other's axis, levered from the stored origins
status: closed
opened: 2026-10-07
closed: 2026-12-24
priority: P2
cost: M
refs: [cylinder-offsets-read-at-a-stored-origin-off-the-reach]
---

Split off `cylinder-offsets-read-at-a-stored-origin-off-the-reach`
when that item closed: this site runs only on DECLARED pairs (Door 2's
cylinder enclosure, `declared_pair_overlap`, which consumes Door 1's
`ContactVerdict`), and the D10 hold (JOIN's log, Ev, 2026-10-03: no new
unit that meaningfully uses declared pairs or declared contact) keeps it
out of that unit. Parked until the hold lifts.

## What

`cylinder_pair_overlap` (`crates/topo/src/chart_region.rs`), the
`chart_region_cyl_offset` row: `perp_a`, `perp_b` are each stored
origin's distance from the OTHER description's axis, after
`chart_region_cyl_tilt` admits a tilt levered at
`hyp = √(reach² + r_max²)`, `reach` the trims' largest axial coordinate
about either STORED origin. It is sound (the lever grows with the stored
origin's distance), but both rows read further from the trims than the
trims are: a pair whose origins are stored 1000 m along refuses
`CarrierTilt` for a tilt that is in the band at the trims. Read the
offset at the feet of the trims' centre on each axis and lever `hyp`
about those feet.

The transfer parameter `c = (o_b − o_a)·â_a` beside it is NOT a defect:
B's chart `v` is measured from `o_b`, so `c` has to be `o_b`'s
A-coordinate, and to first order the transfer error's axis term is
`−[(q − o_a)⊥â_a]`, `q` each trim point's own foot on B's axis, whatever
`o_b` is.

Found by `tang/cylinder-offsets-at-the-reach`'s sweep.

## Re-pointed from the D10 hold (2026-10-08)

Waits on `intent-stage4-is-built`, not on the whole program: chart_region_cyl_offset runs only on declared pairs (declared_pair_overlap reads Door 1's ContactVerdict); the declared-pair seats retire at stage 4. (INTENT's re-homing of the parked rows, `work/intent/log.md`.)

## Released by stage 4 F (2026-10-11)

Stage 4 F (`declared-pairs-retire`) retired every boolean declaration: no author can declare a pair, the glue is what the margins decide, and the declare offer, the flush detector and the carried declarations are gone. What this row waited on has fired; re-read it against that tree.

Moved from LEVER to HONE on 2026-11-20, by `git mv`, when LEVER merged into HONE: LEVER held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one HONE carries.

## Not only declared pairs (2026-12-24, tracker clean-up)

No pair is declared any more. `chart_region.rs` `cylinder_pair_overlap` still reads from the stored origins, for every cylinder pair whose carriers are decided one. The rest of "What" stands.

## Closed (2026-12-24, tracker clean-up): merged into `chart-region-cylinder-pair-gates-tilt-and-offset-one-at-a-time`

One function, `cylinder_pair_overlap`, and the same two gates. That row already said the two fixes land together.
