---
id: ssi-r3-a-state-landing-in-band-outside-the-slab-escalates-the-open-end
kind: issue
title: ssi/march: on the ℝ³ lane a step whose settled end lands in the band outside the slab escalates the open end, where a step shortened to the face would decide it
status: closed
opened: 2026-10-05
closed: 2026-12-26
priority: P2
cost: M
branch: ssi/region-bounds-the-search
---


(SSI implementer on `ssi/neighbour-cap`, PR 4034.)

## What

`SlabExit::after_step` (`ssi/march.rs`) decides `ssi_branch_open_end`
on the march's settled next state. Where that state lands within the
band's escalate edge of a slab face, outside or inside, the decision
escalates (`TraceDecision::BranchOpenEnd`) and the whole op refuses,
though the branch plainly crosses the face. A branch that runs into a
face at a shallow angle crosses the escalation zone over a length of
the zone's width over the angle, and its steps land in it often: this
is a systematic defect of deciding the end at a step's state, not one
step's luck.

The clipped north loop of
`a_seed_settled_outside_the_slab_is_no_branch_and_the_arc_is_still_found`
(`tests/m5_pr7_ssi.rs`), its slab's top face swept over ±5 mm in 601
positions (`probe2_slab_face_sweep` on
`analysis/neighbour-cap-review/4034-r2`), 423 of which cut the loop:

| ε | main (128a6e0c5d; 396e5a8843 alike) | PR 4034 |
|---|---|---|
| 1e-6 | 153 escalate | 225 escalate, and 1 `ssi_step_progress` |
| 1e-9 | 0 | 2 |

PR 4034's residual test keeps shorter steps near the face than main's
curvature-sized ones, so more of them land in the zone. Halving a step
whose predicted end lands in the zone (tried in PR 4034) moved 105
of the escalations to `ssi_step_progress`, where the march near the face
could not step out of the zone at all; doubling it moved none. The row
stands down at ε 1e-6, naming this file.

## Done when

A march whose step crosses a slab face ends at the face whatever band
its settled end lands in (for example by deciding the branch's end at
the face crossing the boundary search finds, rather than at the step's
end), the sweep escalates at none of its 423 cutting positions at
ε 1e-6, and the row certifies there.

## The seed is the same class (SECTCONE's lantern-weld lane, 2026-12-17, PR 9518)

`open_end::seed` (`ssi/march.rs`, the open-end decision's module)
decides `ssi_branch_open_end` on the settled seed's slab margin, and a
seed settling in the escalation band escalates
(`TraceDecision::BranchOpenEnd`). Where the seed settles is the seed
generator's and Newton's choice, as where a step lands is the
stepper's, so a seed in the zone refuses the op on sampling luck, not
on the slab or the geometry. `SlabExit::after_step` and `open_end::seed`
are this row's two places. The third margin of this class in the march,
the closure's return, is read off no sample any more: it is read where the
trace crosses the plane through its seed (`meeting`).
That says nothing of these two: an in-band open end chooses between ending
the branch and marching on, and which reading is sound there (or
deciding at the face crossing, as "Done when" says) is this row's.

- 2026-12-24 (`shell/marched-moved-edge`): the offset lane meets this too, since the ball
  it reads a moved edge's section over cuts the pair's loops. At ε 1e-6, 11 of 12 poses
  of pipe tees and rods on a frustum refused at such a cut (`ssi_branch_open_end`, or
  the ruling sweep's `ruling_cut` and `ruling_branch_cut_straddle`). The lane now reads a
  wider ball where the cut lands in the band (`crates/topo/src/replace_face.rs`,
  `region_width`), and none does. When this is built, that ladder has only the sweep's
  own cuts left to serve.
- 2026-12-29 (`shell/opening-mode`, PR 12068): **a boolean of two ordinary rounds
  that cross square refuses here at ε 1e-6**, as `GermSectionUnbuilt`, whose cause
  is `BranchOpenEnd`, and builds at 1e-9 and 1.37e-12. The pose: a rod of radius
  10 mm about `z`, `|z| ≤ 30 mm`, its half with `y < 0` cut 3 mm lower, and a rod
  of radius 6 mm about `x` through `(0, 0, 30)`, either taken from it or united
  with it. The margin is -9.549e-6 in both, inside (1e-6, 1e-5). With 9 mm and
  5 mm it is -4.499e-6. Turning the big rod's seam does not change it. Whether it
  builds moves with the small radius. This is the fixture
  `crates/sweep/src/test_support/slid_seam.rs` at a tenth of its size, with that radius set, `t` its inset
  (each round is drawn `t` smaller, and the groove `t` larger), and `✗` where some
  boolean of it refused; the cause was read at 6 mm alone:

  | small radius, mm | groove, `t` 0 | groove, `t` 1 mm | bar, `t` 0 | bar, `t` 1 mm |
  |---|---|---|---|---|
  | 5.8 | ✓ | ✓ | ✗ | ✓ |
  | 5.9 | ✗ | ✓ | ✗ | ✓ |
  | 6.0 | ✗ | ✓ | ✗ | ✗ |
  | 6.1 | ✓ | ✓ | ✓ | ✗ |
  | 6.2 | ✗ | ✗ | ✓ | ✗ |
  | 6.3 | ✓ | ✗ | ✓ | ✓ |

  The fixture stands at ten times this size, at 60 mm, where it builds at all three ε.

## Closed, 2026-12-26

`BallExit` asks only which side of the sphere a state or a settled seed
is on, exactly, and ends the branch at the crossing its bisection finds.
It decides no margin, so it has nothing to escalate, and
`ssi_branch_open_end` is gone. A state landing just *short* of the sphere is
the same class one step later: the residual test asked that a leaving
step have its midpoint inside, so the step halved into the band and
refused as `StepProgress`. In space the surfaces run on past the sphere,
so a step is now judged by its residual alone (`Exit::reads_at`).
The clipped north loop named above can no
longer be asked for, since no door takes a box. The pair a region does
cut stands in for it: two drums over a ball whose radius is swept in 601
positions at ε 1e-6 (`cylinder_pair_section::a_region_carries_wherever_a_step_lands_beside_its_sphere`
keeps eight of them).
