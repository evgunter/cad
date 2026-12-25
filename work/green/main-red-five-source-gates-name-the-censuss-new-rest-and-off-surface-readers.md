---
id: main-red-five-source-gates-name-the-censuss-new-rest-and-off-surface-readers
kind: issue
title: Main red: five source gates of the lint job name the census's new rest and off-surface readers
status: closed
opened: 2026-12-25
priority: P1
cost: E
closed: 2026-12-25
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

## Closed (2026-12-25): the four gates green, one owed

Raised to P1 (it reds the lint job of every PR), and closed by GREEN's lane
A. SCALAR had no open PR or log entry on these gates.

- `from-f64-allowlist`: `off_surface.rs`'s `stations` enter `k/8` and
  `inside` enters `2⁻ᵏ` through `Real::share(Share::of(..))`, the share door
  (both are exact, so every scalar's value is the bits it was).
- `line-distance-reads-distance`: the cylinder's stand-off reads
  `Line::distance`.
- `payload-rung-sweep.py --check`: `RestUnread` is argued beside its
  declaration as `SelfMeetingUnread` is, with its row in `DISPOSITIONS`.
- `certification-interiors`: moving the five rest readers under `Certifies`
  is a design move, so they are listed in `CERT_HOLDER_EXCEPTIONS` with the
  reason, owed on SCALAR's
  `the-census-rest-readers-take-a-region-lane-at-a-bound-a-dual-meets` (P2).
- `pin-cites-an-open-row` was already green on main.
