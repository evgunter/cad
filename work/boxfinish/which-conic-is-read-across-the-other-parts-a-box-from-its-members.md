---
id: which-conic-is-read-across-the-other-parts-a-box-from-its-members
kind: issue
title: Which of two conics is read across the other is picked off the record, so a box parts from its members with nothing open
status: closed
closed: 2026-12-28
opened: 2026-12-25
priority: P1
cost: M
---


**Found by the review of PR 10942**, which did not bring it.

`conic_conic` (`crates/geom-brep/src/curve_pair/pose.rs`) reads one of two conics across
the other's plane, and picks which by how steeply each crosses
(`EdgePairPose::Across`, ledger row F33). The pick is `k_stats::choose`, which leaves
nothing on the record. A tie or an undecided difference reads the first.

Where the two cross alike, `f64` picks by rounding and a box reads the first. The two
readings leave different records. So the box parts from its member with nothing open, and
a leaf that parts is refused and never split.

**Measured by the reviewer** (`rv_rotated_symbolic` on `review/ball-cull`,
`crates/geom-brep/tests/ball_cull_review.rs`): a unit ball's rim and a quarter of its
meridian that ends on it, over `Sym<Interval>`, a box of ±1e-10. In 24 of 60 random frames
the records part with nothing open. In the world frame the two tie exactly, so an
upright rod with a half ball on it does not show it.

**The pair is cured.** Two conics across planes are one question
(`curve_pair::by_either_way`), whose record is where they meet and neither reading's own
margins. The 60 frames agree, also with the pick turned over
(`curve_pair::either_way_rows`). `EdgePairPose::PlaneApart` stays open beside an answer
in 227 of 20,000 drawn pairs, as before: a member whose planes are not read apart goes on
to readings of its own, and nothing shows that none of them refuses.

**A document certified by an earlier head** of the cure, which let go the doubt of two tests that
this one keeps. The rod with a bell below, with PR 11083 merged, certified in one leaf at `h` of
1e-10, 1e-8 and 1e-6; at 1e-3 `SeparatingRead::Gap` is left open, which is another row's. On the
cure as it stands the same solids, built and joined by the kernel's own calls, leave 5,368 verdicts
alike in both lanes at those three `h`, and nothing open. It was not driven as a document there.

**What is left** is the half ball on a rod in one turned frame, on a tree where the
upright one certifies.

`docs/predicate-dimension-audit.md` says under F33 what the two readings leave.

**Closes when** a turned rod with a half ball on its cap certifies as the upright one
does.

## A document (2026-12-25)

An upright rod with a bell shows it, at `f64` against `Sym<Interval>`: radius 1, length `2 ± h`, a 60°
flare of tube radius 0.5 on its rim, on main `a20b551eab`. At each `h` of 1e-10, 1e-9, 1e-8, 1e-7 and
1e-6 the first verdict that parts is the 1,085th of 6,182, a `geom::ConicRead::HarmonicCrest`:
Positive at `f64` and Negative over the box. At 1e-8, 12 of the 31 crests are turned.

The two lanes solve different conics. At `f64` the height read is `0.433·cos θ − 0.25·sin θ`, the
flare arc's (swing 0.5, its tube radius). Over the box it is `−sin θ`, the rim circle's (swing 1). The caller is
`curve_pair::pose::transverse`, under `conic_conic`. The arc's plane holds the rod's axis and the rim's is square to
it, so the two cross alike, which is the tie above; the pick itself was not printed. No verdict before
it parts.

## Read 2026-12-26 (nothing run)

Can a member that is not read `EdgePairPose::PlaneApart` go on to a reading that refuses? By
reading, yes. In `conic_conic` (`crates/geom-brep/src/curve_pair/pose.rs`) it goes on to `cleared`,
then to both `EdgePairPose::Swing` readings. Where neither swing reads zero, one in the gap is
returned as the refusal, and past those `transverse` has refusals of its own.
So by the code's shape alone the open `PlaneApart` cannot be let go: whoever takes it off the
record has to show that the swings decide over the same box. Whether a drawn pair does refuse
there was not looked for.

## Closed (2026-12-28)

The rod with the half ball certifies in one leaf, none refused, in each of three frames at ±1e-8, 1e-6 and 1e-3: the
world's, one turned 0.3 about x and then 0.4 about z, and one turned 1.1 and 0.7. `editor-core`'s
`a_half_ball_on_a_turned_rod_certifies_in_one_leaf` holds it, turned 0.4 about z.

The upright one does show the pick, against what is said above: at a member rounding parts the two by 5.6e-16 and one
is named, over the box the difference straddles zero and the first is read, and no record says so.
