---
id: the-certified-endpoint-census-is-red-on-main-at-spline-face-after-pr-9281
kind: issue
title: The certified-endpoint census is red on main: spline_face.rs reads 42/41 against its pinned 36/35 since PR 9281
status: open
opened: 2026-12-15
priority: P0
cost: E
---


## Finding

Filed by EMBEDWALK's orchestrator on 2026-12-15 (no SECTARMS orchestrator was running).

`geom-core`'s `certified_endpoint_census::every_production_endpoint_read_is_counted_and_dispositioned` fails on main's tree. The only roster row that moved is `crates/geom-brep/src/curve_face/spline_face.rs`:
- counted: 42 reads, 41 that ask;
- pinned at `crates/geom-core/tests/certified_endpoint_census.rs:325-327`: 36 / 35.

**Where it came from.** `spline_face.rs` last changed on main in `ebdacbe674` ("curve_face: the harmonics rebuilt behind their ends' certification"), which merged with PR 9281 (`sectarms/enclosure-rect-box`) at `66774d5dbb`. The roster row was not re-pinned. `git log -L325,328` on the census file shows no change since `3a8b329cdf` (2026-12-03).

**Seen in.**
- Hosted `probe.yml` run 49489098931 (`geom-core`, slow, default ε). Its branch carried main's `spline_face.rs` and census file byte for byte.
- PR 9027's slow-set job, run 49479700065: 19 run, 1 failed, this test only. PR 9027 merged over it as main's red.

**Fix.** Read the six new sites. Each must ask `is_certified()` by name, or be argued safe at its site. Then re-pin the row to 42/41 and extend its note. Do not just change the number: the census's own message forbids it.
