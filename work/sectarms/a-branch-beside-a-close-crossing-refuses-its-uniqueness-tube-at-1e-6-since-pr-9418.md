---
id: a-branch-beside-a-close-crossing-refuses-its-uniqueness-tube-at-1e-6-since-pr-9418
kind: issue
title: geom-brep: two arms that leave a wall's side 1e-4 apart are refused at 1e-6, where they were certified before PR 9418
status: closed
opened: 2026-12-22
closed: 2026-12-29
priority: P2
cost: M
---


Found by GREEN's lane A (`green/four-rows-1220`), from
`work/green/main-red-four-rows-red-before-the-nightly-1220-window-that-no-open-row-names.md`.

## Measured

`m5_pr7_ssi::a_branch_beside_a_close_crossing_is_sampled_by_its_own_curvature`
(`crates/geom-brep/tests/m5_pr7_ssi.rs:5761`, its row body below it)
says both mirror arms certify "at every ε". At ε 1e-6, gap 1e-4, the
section refuses: "ssi: at 14 rungs the uniqueness tube was a graph but
not proved one arc; at the narrowest, a box of the chain holds 4
boundary solutions, not two: a second arc, or the locus leaving and
re-entering the box's region". The default ε and 1e-12 pass.

Bisected locally (first-parent, `cargo test` at opt 1, ε 1e-6) to
SECTARMS's PR 9418 (`sectarms/rimzero`, merge `0f3e8f91ec`): its first
parent `609bb72ba9` passes, the merge refuses. The 12-15 nightly
(`659e1a5898`) passes the row and the 12-16 one (`065417abc3`) refuses
it; hosted probes 51172921241 (`065417abc3`) and 51172916812 (main
`4a8d1258f4`) read the same refusal. PR 9418's body names the
`m5_pr7_ssi` rows it moved (the corner planes within ε outside the
wall, re-aimed) and not this one; it measured at the default ε.

GREEN pinned the row red at 1e-6 alone with `pinned_red::row` on that
message.

## The question

Why does PR 9418's Q1/Q2 change (a side decided Zero read as one
coincidence; the row is the edge) leave gap 1e-4's tube at 1e-6 with a
box holding four boundary solutions, where it proved one arc before?
Fix the section so both arms certify again at 1e-6, then drop the pin.

Reproduce:

    CAD_TOLERANCE_EPS=1e-6 cargo nextest run --profile ci -p geom-brep --ignore-default-filter \
      -E 'test(=m5_pr7_ssi::a_branch_beside_a_close_crossing_is_sampled_by_its_own_curvature)'

(the pinned row passes; take the pin off to see the refusal)

## The wrong pairing beside it, refused since PR 11224

Near these gaps the section was also answered wrong: two branches, one
along the wall's low side between the two bottom crossings and one from
top to top, where the locus joins each bottom crossing to its own top.
Between the crossings the locus dips `2·gap²` past the side, so every point
of both carriers was within ε of it, and what was wrong is which ends were
joined. `arms_wall` on main (13ba55f33c), of the gaps asked:

| ε | main pairs wrongly at | main refuses at | both answer the two arms from |
|---|---|---|---|
| 1e-9 | none asked | 2e-6 to 1.5e-5 | 2e-5 |
| 1e-7 | 5e-5, 7e-5, 1.5e-4 | 2e-5, 1e-4 | 2e-4 |
| 1e-6 | 2e-4 | 2e-5 to 1.5e-4, 3e-4, 5e-4 | 6e-4 |
| 1e-5 | 8e-4, 1e-3 | 1.5e-4 to 7e-4, 1.5e-3 | 2e-3 |

PR 11224 refuses at every gap of the middle columns.

The cause was the side rule of limb 3's one-arc proof
(`crates/geom-brep/src/ssi/one_arc.rs`, `side_piece`): a window whose image
runs within ε of a side holds that side's stretch as its one piece, both
arms' crossings on it joined. A chain that comes to such a stretch or
leaves it is now refused where the partner crosses the chain's own part of
it at two points decided more than ε apart (`joins_two_arms`,
`OneArcRefusal::JoinsArms`). The rows are `m5_pr7_ssi::`
`two_arms_are_not_joined_across_the_gap_between_them` and
`an_arm_that_ends_beside_the_side_is_not_joined_to_the_other`; the second's
two poses main refuses, counting four solutions in a box.

Two chains that rule does not read. No pose is known that reaches either,
and 540 aimed at them (PR 11224's review) paired none wrongly:

- one that starts exactly at a crossing, runs along the side to the other
  and leaves up the other arm: one change of sign is left on its stretch;
- one that lies along the side for its whole length, which is taken for the
  side's own edge.

What is left is this row's first question: the two arms refuse at these
gaps, and should certify.

## Closed

At 1e-6 the march at gap 1e-4 first lays a carrier that doubles back along its
own arc by 5.2 ε. Nothing read how a carrier runs along its arc, so that
carrier went on to the later steps, and the section refused. The certificate
now holds a carrier to running its arc once
(`a-spline-carriers-reversal-between-stations-certifies-into-a-finished-body`):
it refuses the first carrier, and the next one certifies. Both arms certify at
1e-6, and the pin is off.
