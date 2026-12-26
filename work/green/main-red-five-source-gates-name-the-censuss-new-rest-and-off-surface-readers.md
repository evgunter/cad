---
id: main-red-five-source-gates-name-the-censuss-new-rest-and-off-surface-readers
kind: issue
title: "Main red: five source gates of the lint job name the census's new rest and off-surface readers"
status: open
opened: 2026-12-25
priority: P2
cost: E
---

The lint job is red for every PR that runs its gates, on main of 2026-12-25,
21:50 UTC. Seen on PR 11176, which changes documents only
([the job](https://github.com/evgunter/cad/actions/runs/51852989704/job/160310313064)):

- `scripts/gates/certification-interiors.sh`: `first_rest`, `opposed_rest`,
  `opposed_area`, `rests_over_area` and `rest_witness` in
  `crates/topo/src/census.rs` take a lane by value and name no bound that keeps
  a dual out.
- `scripts/gates/from-f64-allowlist.sh`: `crates/topo/src/census/off_surface.rs`,
  `stations` (`f64::from(k) / 8.0`) and `inside` (`0.5_f64.powi(k)`).
- `scripts/gates/line-distance-reads-distance.sh`: the same file,
  `.offset(p).norm() - radius.get()`.
- `scripts/gates/pin-cites-an-open-row.sh`:
  `crates/step-import/tests/poles_inside_a_seam_region.rs:188` cites a row that
  moved from `work/measuredoor/` to `work/boxfinish/`.
- `scripts/payload-rung-sweep.py --check`: `RestUnread` in
  `crates/topo/src/boolean/mod.rs` is on no curated list.

`off_surface.rs` came with PR 11129, and the rest readers with it or with the
PRs that it merged (11106, 11137). That is read off the history and not
bisected.
