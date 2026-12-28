---
id: a-polished-pair-in-a-found-meetings-ring-is-dropped-unread
kind: issue
title: A polished pair whose point lies in a found meeting's ring is taken for that meeting with no gap or window read, so a polish that strays there loses a crossing
status: closed
opened: 2026-12-24
closed: 2026-12-26
priority: P1
cost: H
---


Found by the Fable review of PR 10842, on main too. **Measured** with places
drawn at random; no pose is known to reach it with the steps the walk takes.

## What is so

`Found::read_with` (`crates/geom-brep/src/curve_pair.rs`), its `Ring::In(at)`
arm: a polished pair whose point is in the ring of a meeting already found
stands for that meeting, and neither its gap, its window nor its places are
read. That is right where the pair's pieces hold that meeting and no other. If
the polish left the pieces it started from and landed in another meeting's
ring, the pieces are settled with their own meeting unread, and the answer
lacks it with no refusal.

Every other reader of a polished place reads there: a gap in the band is read
by its own places, and one off the band by its window.

## The pose

ε 1e-9; the same counts at 1e-6 and 1.37e-12.

- `a`: the quadratic `(-1,0,0), (-0.5,0,0), (0,0,0)` over `[0, 1]`.
- `b`: the quartic `(0,0,0), (0.5, 0.5Δ, 0), (0.5,0.5,0), (-0.5,0.3,0),
  (-0.5,-0.3,0)` over `[0, 1]`, at Δ of 0, 1e-12, 1e-6 and 1e-2.

They meet at the origin, an end of each, and cross at `(-0.39288537, 0, 0)`,
`b`'s `t = 0.8516685`. `meet` reads both. Under
`polish::wild::during(seed, …)`, every held polish answering a random place of
its run, for the seeds `(1..=400) × 0x9e3779b97f4a7c15` (wrapping):

| order | both meetings | the crossing missing, answered `Ok` | refused |
|---|---|---|---|
| `(a, b)` | 0 | 5 | 395 |
| `(b, a)` | 0 | 6 | 394 |

## A pose with the walk's own steps

Found by the second review of PR 11002 (`analysis/opus-first/boxfinish-walk-answers`), on main too. A polyline leaves
the line, turns back across it on a leg too short to hold a stop's middle, and goes on, the whole fold a few tens of
the band's escalation wide. Every stop beside that crossing polishes over the fold, into the ring of the meeting that
the polyline left. At ε 1e-9, 138 of 16,000 readings of drawn folds answered without the crossing. Rounded to `C¹`
the fold loses it as well. The rows are `geom-brep`'s `curve_pair/fold_rows.rs`.

## What holds it today

The bound on a polish step alone (`walk::step_taken`, ledger row F35): a kept
step moves the pair less than sixteen times the walk's slack, so a place stays
near its pieces. Nothing reads that it did. The other callers of
`polish::pair_held` pass no bound.

**PR 10798 gave it more room.** A piece now stops where its reach is not
proved past the band (`walk::stops`), which can be longer than the old
floor, and the bound on a step goes by the pieces' slack. That PR's lane
ran 32,500 random pairs on the merged walk (near-tangent, uneven tangent,
crossing and mixed) against a dense search: no meeting lost and none
invented. The fold above shows it, on main as well. The last sentence of `stops`' doc, that a
piece stopped too early "cannot make a wrong one", is false here; PR 10418
corrects it.

## Owed

What would hold it is open. The ring's answer should rest on a reading that
the pair's own pieces hold no meeting but the found one, or the pair should be
left to its window where nothing says so.

**Closes when** the pose above, with places drawn at random, reads both
meetings or refuses at every seed, as a row beside
`joint_rows::a_wild_polished_place_leaves_a_refusal_or_the_pairs_own_meetings`,
and that row's claim no longer stops at one meeting.

**A pose is known since 2026-12-25, with the walk's own steps, on main** (found by
a review of PR 11002): a polyline that starts on the other edge, folds back within
a tenth of a micron and crosses it there. Main answers with the start's meeting
alone. PR 11050 is the cure, and
`joint_rows::a_fold_beside_a_shared_start_loses_no_crossing` holds the pose.

**Closed by PR 11050.** The pose is
`joint_rows::a_wild_polished_place_loses_no_second_meeting`: it reads both meetings or
refuses at every seed. What is left is no lost meeting but an undecided place that
is not said: `work/attempts/a-piece-that-passes-in-the-bands-gap-is-settled-unread.md`.
