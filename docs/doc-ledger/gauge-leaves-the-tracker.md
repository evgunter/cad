# GAUGE leaves the tracker — 2026-12-23

GAUGE (the boolean and split gates' coverage: arms no row reaches, guards
that repeat) opened 2026-10-08 at REACH's closing cut. It was down to
twenty P3 and P4 rows, which no sitting would dispatch on their own, and
several named code that is gone. Its plan set no exit criteria and says
that it closes without a walk.

## Where the open rows went

| row | where |
|---|---|
| `torus-window-perp-room-charge-is-unpinned-and-box-test-oracles-cancel` | done in the closing PR: the two test oracles left. `perp_room` is gone |
| `split-gate-approx-arm-has-no-whole-split-row` | done in the closing PR (`sweep`'s `a_split_clears_or_refuses_a_finished_approx_walled_body`) |
| `an-approx-face-on-line-edges-has-no-finished-fixture` | closed: `a_boolean_against_the_twisted_approx_body_refuses_typed` pins the refusal on a finished body, by the face rule |
| `gate-maximal-faces-may-miss-coincident-curved-faces-on-different-keys` | closed: tier 3's check 12 asks the merge's own test of every adjacent pair, curved kinds and two keys included (`merge_faces::unmerged_pairs`, `pair_continues`) |
| `census-touch-guard-needles-miss-a-point-free-call` | closed: the guard is gone from `census.rs` |
| `split-gate-torus-ring-fallback-has-no-door` | closed: a torus is a ring by type, a spindle is its own kind, and the fallback is gone |
| `split-gate-spiric-edge-arm-has-no-row` | closed: the gate passes a spiric edge |
| `boundary-crossing-cuts-cannot-see-an-over-tight-face-box` | closed: `cover.rs`'s `every_support_is_its_faces_extreme_and_an_aimed_cover_holds_it` holds each chart kind's box to the face's own extreme, on both sides |
| `a-carried-vertex-on-face-row-at-a-pinch-is-unprobed` | `work/cleavetail/` |
| `door-arms-only-a-hand-split-operand-reached` | `work/cleavetail/` |
| `planar-door-consumers-survive-the-sense-dropping-mutant-at-topo` | `work/cleavetail/` |
| `no-row-asserts-the-operand-gate-and-the-sweep-agree` | `work/cleavetail/` |
| `cut-in-refusals-no-probe-reaches` | `work/cleavetail/`, re-scoped to the two refusals left |
| `the-sphere-recut-recharts-operand-clones-outside-the-kept-verdict` | `work/cleavetail/` |
| `coincident-shell-has-no-fixture-for-its-unpaired-and-mixed-arms` | `work/cleavetail/` |
| `a-pair-curve-with-partner-curves-on-both-sides-refuses-shared-vertex-crossings` | `work/cleavetail/` |
| `a-run-only-struts-hold-has-no-pose-past-the-unit-row` | `work/cleavetail/` |
| `two-crossing-pairs-sharing-both-vertices-refuse-non-manifold-result` | `work/cleavetail/` |
| `the-ruled-section-tables-carry-their-rulings-as-any-curve` | `work/cleavetail/` |
| `split-section-area-spells-the-planar-winding-sum-a-third-time` | `work/onehome/` |

The moved rows went by `git mv`, ids and bodies otherwise unchanged.
CLEAVETAIL's paths cover GAUGE's. Its band 11500-11599 closes with it.

Recover the program, plan and log files and the closed rows at
`53c87b10a1ec54df7fbb2284fada1b171b287c57`:

    git show 53c87b10a1ec54df7fbb2284fada1b171b287c57:work/gauge/<FILE>
