---
id: main-red-ten-slow-sweep-rows-no-row-holds-at-977a256b55
kind: issue
title: main red: six slow sweep rows of the 12-25 nightly are on no row
status: closed
opened: 2026-12-25
priority: P1
cost: M
closed: 2026-12-25
---

The nightly of 2026-12-25 (run 51731502766, head `977a256b551`), all ten
full shards. No row names these six. Every other red is named by some row,
matched by the test's name alone, so a closed row, or one that names the test
for another reason, counts there too; or it is in a file that SCALAR's own PRs
wrote, and SCALAR mends it.
SCALAR's orchestrator read this far and no further than each panic.

| row (`crates/sweep/tests/`) | red at | what it says |
|---|---|---|
| `self_intersection_proves_injectivity::a_section_seam_is_chosen_without_refusing_at_interval` (`:12103`) | least | the pencil's cut toward −π/4 at `Interval`: `LoopSelfMeetingUndecided`, `CoplanarSubSide` undecided over ±4.32e-12 |
| `contact_edge_must_carry::a_flat_and_a_tiny_corner_ball_are_told_apart_past_the_depth_floor` (`:667`) | least | `Uncertified { arm: Departure, spent: Some(40) }` |
| `self_intersection_proves_injectivity::a_flap_through_a_pencil_cuts_wall_at_its_seam_vertex_never_holds` (`:12608`) | least | "the cut splits": `LoopSelfMeetingUndecided`, `CoplanarSubSide` undecided over ±4.28e-12, as the section seam's row |
| `encl_curved_loft_shell::shelling_the_curved_loft_builds_or_refuses_at_a_walls_fit` (`:291`) | least | "the fit stopped at 1.3933457790761865e-10 on (62, 35)". PR 10920 changed the file since |
| `germ_sphere_torus_placements::a_sphere_and_a_revolved_rod_sharing_two_halves_of_their_section_are_embedded` (`:379`) | least | two faces refused as `BandGap`, `ClearanceRead::SelfGap`, 1.25e-11 to 1.50e-11 apart |
| `a_corner_walls_slices_stay_simple::a_random_loft_that_builds_holds_its_slices_volume` (`:227`) | 1e-6 | "CROSSING BUILT, corners true: 3": a random draw; what fails is not the crossing, see below |

- **The random loft, read again (2026-12-26, ATTEMPTS).** Its last assertion,
  the one at `:227`, asks that some loft with corners built, and prints the
  whole tally when none did. "CROSSING BUILT" is one count of that tally, and
  the row allows it by its doc. So the row fails when none of its few draws
  builds with corners.
  - The seed `0x3825bce9da701e15` is one such draw. At ε = 1e-9 on main at
    `e5036646f6d` it fails with "CROSSING BUILT, corners true: 2" and no
    "built, corners true". Thirteen of its thirty lofts there refuse as
    `NotFinished`.
  - On main at `9b05102b77e` the same seed passes at 1e-9 and at 1e-6, with
    five lofts built with corners and none refused as `NotFinished`. PR 10888,
    which builds lofts whose seams turn, merged between the two and is the
    likely cause. That is not bisected.
  - The nightly's own failure is the same: its seed is `0xf62b62ed7170a7f9`,
    and its tally has no "built, corners true". That seed passes too at 1e-6
    on `9b05102b77e`, with three.
  - So the row is green again on both seeds at those ε. A draw with no corner
    built can still turn it red, since nothing in it makes one build. At the
    least ε it now takes minutes
    (`work/loftmatch/random-loft-row-runs-for-minutes-at-the-least-eps-in-one-foot-search.md`).
- The two of `a_ball_and_rod_boolean_reads_what_its_doors_keep` were in the
  table and are mended: the kernel does no more work at 1e-6 than at the
  default ε. Their bound, one half, held only for a loop of many spans. The
  spans cut again are 0.75 of the certified spans and about 170 for the rod
  (0.92 and about 170 for the stub), and at 1e-6 the 170 is two fifths and a
  half of them.
- Two more were in the table and are mended: the ball through a conical
  hole's apex, whose row was out of date (PR 11082), and the barrel bossed at
  its rim and shaved, which the kernel refused
  (`main-red-a-barrel-bossed-at-its-rim-refuses-its-spline-join`, PR 11095).

## Closed (GREEN, lane B, round 9)

The six in the table, each run on main `a3c1da3fa4f` at the ε it was red:

- `a_section_seam_is_chosen_without_refusing_at_interval` and `a_flap_through_a_pencil_cuts_wall_at_its_seam_vertex_never_holds`: green at 1e-12 and red at 1.37e-12, so PR 9580's move of the least ε turned them. Pinned at the least ε on EMBEDCHART's `a-pencils-cut-moved-leaves-its-loop-self-meeting-undecided-at-the-least-eps`, the same loop as that row's.
- `a_flat_and_a_tiny_corner_ball_are_told_apart_past_the_depth_floor`: the same, pinned at the least ε on EMBEDGATE's `a-flat-and-a-tiny-corner-ball-refuse-at-the-departure-at-the-least-eps`.
- `shelling_the_curved_loft_builds_or_refuses_at_a_walls_fit`: the same, pinned at the least ε on SECTARMS's `the-curved-lofts-shell-fit-stops-short-at-the-least-eps`.
- `a_sphere_and_a_revolved_rod_sharing_two_halves_of_their_section_are_embedded`: settled on main by SECTARMS's PR 10953 (`34885c4619a`, bisected: red at `fa75ddb2cb6` just before it, locally and hosted).
- `a_random_loft_that_builds_holds_its_slices_volume`: red or green by its random draw at every ε, so not pinned. Held on LOFTMATCH's `the-random-corner-walls-loft-row-is-red-on-some-draws-at-any-eps`.
