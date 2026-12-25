---
id: main-red-four-gates-on-the-reading-of-rests-between-joined-pieces
kind: issue
title: main red: four gates fail on the reading of rests between joined pieces
status: open
opened: 2026-12-25
---

`bash scripts/run-gates.sh` fails on main at `f0c4c412e47` in four gates. All
came in with PR 11129 (merge `5a9ab4d7f53`). A push run on main skips the lint
job, so main's CI is green, and a PR that merges main can be red on them.

- `certification-interiors`: five functions take `lane: T::RegionLane` and name
  no bound that keeps a dual out, `crates/topo/src/census.rs:10176`
  (`first_rest`), `:10212` (`opposed_rest`), `:10694` (`opposed_area`),
  `:10744` (`rests_over_area`) and `:10796` (`rest_witness`).
- `from-f64-allowlist`: two unmarked sites,
  `crates/topo/src/census/off_surface.rs:116` and `:153`.
- `line-distance-reads-distance`: `off_surface.rs:174` reads a line's distance
  as `offset(p).norm()`.
- `payload-rung-sweep.py --check`: `RestUnread`
  (`crates/topo/src/boolean/mod.rs:4465`) is on no curated list.

**Done when** `scripts/run-gates.sh` passes on main.
