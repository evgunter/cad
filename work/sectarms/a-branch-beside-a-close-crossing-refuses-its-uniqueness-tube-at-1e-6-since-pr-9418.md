---
id: a-branch-beside-a-close-crossing-refuses-its-uniqueness-tube-at-1e-6-since-pr-9418
kind: issue
title: geom-brep: two arms that leave a wall's side 1e-4 apart are answered joined across the gap at 1e-6, or refused, since PR 9418
status: open
opened: 2026-12-22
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

## Read again in PR 11224: the answer is paired across the gap

The pin's stop moved, and the row stays red. The section is no longer
refused at gap 1e-4: it certifies two branches, one along the wall's low
side between the two bottom crossings (the Hermite, 1e-4 m long) and one
from top to top. The locus joins each bottom crossing to its own top.
Between the crossings the locus dips `2·gap²` = 2e-8 m past the side, so
every point of both carriers is within 4e-8 m of it, and what is wrong
is which ends are joined.

Main (13ba55f33c) gives the same pairing where its spans fall for it.
`arms_wall` at gaps 2e-5 to 1e-3, the poses where either tree joins or refuses, at
three ε:

| ε | main pairs across the gap at | main refuses at |
|---|---|---|
| 1e-7 | 5e-5, 7e-5, 1.5e-4 | 2e-5, 1e-4 |
| 1e-6 | 2e-4 | 2e-5 to 1.5e-4, 3e-4 to 5e-4 |
| 1e-5 | 8e-4, 1e-3 | 1.5e-4 to 7e-4 |

PR 11224 pairs across it at every one of these. From
gap 6e-4 at 1e-6 and 2e-4 at 1e-7 both trees answer the two
arms.

The cause is the side rule of limb 3's one-arc proof
(`crates/geom-brep/src/ssi/one_arc.rs`, `side_piece`): a window whose
image runs within ε of a side reads the stretch of that side as its one
piece, both arms' crossings on it joined, so a carrier from top to top is
"one arc" through the stretch, and the chord between the crossings is
another. A box that is not wholly within ε of the side counts the four
solutions instead, which is the refusal this row was filed on. So the
question is not the tube's: it is whether a chain may pass from one
crossing of a side to another through a side's piece in its middle, when
the crossings are decided apart.
