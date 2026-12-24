---
id: two-sites-on-one-conic-edge-give-pairs-of-one-chord-that-now-tie
kind: issue
title: Two sites on one conic edge give pairs of one chord that the half-turn parted and that now tie: free in an all-mutual round, JoinPairsTied outside one
status: open
opened: 2026-12-21
priority: P2
cost: M
---


Found by PR 9734's dual review (both reviewers, open question 3), filed
in its fix pass.

Since PR 9734 `boolean::join::first_pair` (`crates/topo/src/boolean/join.rs:2201`)
orders a round's pairs by the chord alone (`nearest_sign`, `:2069`); the
retired turn lane put a pair whose partner lay past the germ's half-turn
round its conic after every pair whose partner did not, then the chord.
Two sites on one conic edge, mirrored in an axis of the conic, give two
pairs of identical chord. The half-turn parted them whenever their arcs
differed; now they tie. In an all-mutual round the tie is free (the
involution theorem, `work/onecopy/an-argmin-by-decided-comparison-is-spelled-three-ways.md`, closed);
in a round that is not all mutual it refuses `JoinPairsTied`, where the
retired order built.

Pinned at unit level only, on the aspect-10 ellipse of `first_pair_rows`:
- `two_pairs_of_one_chord_the_half_turn_parted_tie_and_refuse`: germs
  `+10°, +(−10°), −0°, −5°`; head refuses `JoinPairsTied` in both scan
  orders, where the half-turn order (emulated in the row, not main's
  code) built `(0, 3), (1, 2)`.
- `a_round_not_all_mutual_commits_by_the_chord_where_the_half_turn_chose_otherwise`:
  germs `−0°, +20°, +250°, −300°`, no tie; head commits `(0, 2), (1, 3)`,
  the half-turn order `(0, 1), (2, 3)`, neither refusing. So the decided
  commit order changed too, in a round that does not alternate in sense
  (outside the geometric premise the onecopy note states).

No production pose is known. Reviewer r2 instrumented `first_pair` to
panic on a non-mutual round holding two or more pairs with a carrier
read: 8,631 fast rows of `topo sweep` met only the synthetic row above
(run 50852752364); the slow set was not instrumented.

## Done when

A body-level pose is found whose conic-edge germs meet such a round and
its outcome is pinned (a refusal that is honest, or a ranking argued to
keep the matching), or an argument shows no admitted pose meets a round
that is not all mutual with two pairs on one conic edge.
