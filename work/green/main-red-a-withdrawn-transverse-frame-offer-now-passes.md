---
id: main-red-a-withdrawn-transverse-frame-offer-now-passes
kind: issue
title: main red: offer_rows' withdrawn transverse_frame_reach_past_tangency offer now passes at 4.95e-10
status: open
opened: 2026-12-11
priority: P0
cost: M
refs: [8992]
---

`topo boolean::refusal_routes::offer_rows::every_withdrawn_tolerance_stays_withdrawn` (slow set) is red on main: probe run 48872965324 on main, 2026-12-11, panics at `crates/topo/src/boolean/offer_rows.rs` (`every_withdrawn_tolerance_stays_withdrawn`): case `transverse_frame_reach_past_tangency`, "at 4.949999999999999e-10 the withdrawn offer meets MarchRefuses(\"limb 3 (uniqueness tube) is undecided\"): Pass". Its withdrawn offer now passes, so either the arm should offer again or the case's expectation moved. Likely from today's limb-3 merge (`5b06e77b2b`). Found by PR 8992, which edits the file (and so runs its slow rows) without touching the case table or the Boolean.
