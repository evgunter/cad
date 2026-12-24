---
id: a-branch-beside-a-close-crossing-refuses-its-uniqueness-tube-at-1e-6-since-pr-9418
kind: issue
title: geom-brep: the branch beside a close crossing (gap 1e-4) refuses at 1e-6 since PR 9418: the uniqueness tube's narrowest box holds four boundary solutions
status: closed
opened: 2026-12-22
closed: 2026-12-23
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

## Closed (2026-12-23)

The march at gap 1e-4 and 1e-6 first lays a carrier that doubles back
along its own arc by 5.2 ε. Nothing read how a carrier runs along its
arc, so that carrier went on to the later steps, and the section refused
on a box holding four boundary solutions. The certificate now holds a
carrier to running its arc once
(`a-spline-carriers-reversal-between-stations-certifies-into-a-finished-body`):
it refuses the first carrier, and the next one certifies. Both arms
certify at 1e-6, and the pin is off.
