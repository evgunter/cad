---
id: ssi-match-exit-picks-the-crossing-nearest-a-chord
kind: issue
title: ssi/ends: match_exit pairs an uncapped march's exit with the unused crossing nearest where the leaving chord meets the side, a proximity guess; settle the exit onto the side and match by identity
status: closed
closed: 2026-12-24
pr: 10853
opened: 2026-10-04
priority: P1
cost: M
---



(SSI implementer on `ssi/neighbour-cap`, PR 4034, from the design of
`ssi-a-step-capped-by-a-neighbouring-crossing-can-spend-the-step-budget`,
which put it out of that unit's scope.)

## What

`Ends::match_exit` (`ssi/ends.rs`) ends a march from a crossing at the
unused crossing on the side its last step left through, within the
step's reach of the last inside state, and where two qualify (branches
converging on a side) takes the one nearest where the step's chord
meets the side. The chord's meeting point is an estimate of the exit:
the locus between the two states is an arc, not the chord. With the
crossing cap retired (PR 4034), a straight branch's march leaves the
wall in one step of up to the domain's diagonal, so the chord can be
long and its meeting point can lie far from where the locus crosses
the side. The certificate refuses a wrong pairing (limb 3), so no wrong
answer follows, but a wrong pick costs the branch a refusal
(`CrossingUnmatched`, or a refused candidate) where the right pick
would certify. Not met by a fixture.

**Met by a fixture, 2026-12-24** (SECTARMS, from the split lane of PR
10752), and P1 since. A round loft of radii 1.4, 1, 1.4 at z = 0, 1, 2,
straight between its sections, cut by the plane x = 1 − k·ε for k = 100,
30 and 10. Each wall's section goes 7.5e-8 m in `v` past the middle
section beside the wall's corner, comes back within the step, and the
step ends past the seam. The true exit is then on no side that the step
ends beyond, so it was no candidate at all, and the split refused
`WallSection(Unaccounted)`. All three split before PR 9607 moved the
steps. So the side cannot be read off the step's end either.

## Done when

The exit is the first crossing, on any side, that the locus itself meets
going forward from the last inside state: the locus is followed from the
one to the other, the way the surfaces' own direction runs. The
nearest-point pick retires, and a row where two unused crossings sit on
the side the step leaves pins the pick.

(First worded as a settle onto the crossed side with that side's
coordinate held. The fixture shows that the side is not known, so there
is nothing to hold.)

## Closed

`Ends::match_exit` follows the locus from the last inside state to each
crossing within the step's reach (`Ends::followed`), cutting the step
where its cubic leaves the locus. A first crossing that is another
branch's, or that the locus enters at, refuses. The rows are in
`ssi/ends.rs` (`an_exit_…`, `a_long_bent_step_is_followed_to_its_exit`,
`a_branch_handed_the_wrong_exit_is_refused_by_its_certificate`) and
`sweep`'s `a_cut_beside_a_lofts_seam_splits`.

- 2026-11-02 — moved from SSIMARCH to SSIARITH by `git mv` when SSIMARCH merged into SSIARITH, id and body unchanged (the track budget now counts only P0, P1 and unbanded rows, and SSIMARCH had fallen far under it).
