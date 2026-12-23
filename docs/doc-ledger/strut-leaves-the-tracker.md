# STRUT leaves the tracker — 2026-12-23

STRUT (one sweep rule with several homes: the strut rule, the chain model
and the walks beside them) opened 2026-09-20 in CARVE's priority-seam
cut. Its P0 and P1 slate is built and merged. Its plan set no
`## Exit criteria`, so it closes without an exit walk.

## Where the rows went

| row | where |
|---|---|
| `the-shallow-arc-grid-certifies-three-extrudes-it-refused-at-the-default-eps` | done in the closing PR |
| `the-coaxial-seam-rows-have-no-closed-form-volume` | done in the closing PR |
| `blend-mod-recourse-docs-accumulate` | done in the closing PR |
| `blend-public-types-keep-two-or-three-public-paths` | done in the closing PR |
| `extrude-arc-walls-are-ruled-in-n-not-w` (P2) | `work/lathe/` |
| `an-extrusion-along-a-tilted-direction-refuses` (P0, H, filed the day STRUT closed) | `work/lathe/`, beside the arc-wall row it cites |
| `sweep-body-makes-every-caller-derive-its-start-frame` | `work/lathe/` |
| `hand-rolled-rim-scans-outside-the-homed-selectors` (P2) | `work/fixture/` |
| `test-support-has-become-four-modules` | `work/fixture/` |

The moved rows went by `git mv`, ids and bodies unchanged.
`crates/sweep/src/extrude.rs` and `swept.rs` were already LATHE's;
`crates/sweep/src/test_support.rs` is FIXTURE's now. STRUT's band
7900-7999 closes with it.

Recover the program, plan and log files and the closed rows at
`bee7a05b6e1a2c0af9662fca1d9fbf975b7fb45b`:

    git show bee7a05b6e1a2c0af9662fca1d9fbf975b7fb45b:work/strut/<FILE>
