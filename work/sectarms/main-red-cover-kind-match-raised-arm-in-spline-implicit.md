---
id: main-red-cover-kind-match-raised-arm-in-spline-implicit
kind: issue
title: Main red (lint): cover-kind-match reports a RAISED arm in geom-brep pair_section/spline_implicit.rs (1 -> 2)
status: closed
opened: 2026-11-25
priority: P1
cost: E
closed: 2026-12-11
branch: sectarms/cover-kind-match-arm
pr: 8954
---


`scripts/gates/cover-kind-match.sh` fails on origin/main `556dcd1c` against main itself:

> RAISED arm crates/geom-brep/src/pair_section/spline_implicit.rs: 1 -> 2

The file's latest commits on main are SECTARMS' (`f5029720f2`, `9f6ae62083`; the rim-pad-cells fix pass), so it is filed here. Re-home it if not. It keeps `lint`, and with it `gate ok`, red on every PR. Found by HELDRECORDS' removed-members lane (PR 7745), whose diff does not touch geom-brep. Owed: lower the arm back to its pin (read the kind through the cover registry), or justify the raise in the counts file. (filed by the HELDRECORDS orchestrator)

**Closed 2026-12-11 (SECTARMS): fixed in the counter, not the file.** The arm never rose. `spline_implicit.rs`' arm was split by PR 7499 (`09a71fc82b`): one site stayed (`spline_implicit.rs:425`, `pivot`) and one moved with its reader to `spline_implicit/cells.rs`, whose pin cites the origin (`# from crates/geom-brep/src/pair_section/spline_implicit.rs`). The counter's `raised` summed the tree's pins per origin (1 + 1 = 2) but held them to the base's pin for the origin path alone (1), so any base that already carried the split, main against itself included, read a rise. `84b9e092dc` (PR 7738, merged in `4c36c499e2`, 2026-11-24) made `scripts/gates/pin_ledger.py`'s `raised` sum the base's pins by origin the same way. A first-parent bisect of main over `556dcd1c..3d9e7decae^1`, running the gate with `GATE_BASE=HEAD`, finds `4c36c499e2` the first commit where it passes. On origin/main `1ca93cd852` the gate passes with no base and with `GATE_BASE=origin/main`. The pins are unchanged: `arm 1` in each file is the true count.
