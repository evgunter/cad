---
id: the-certified-endpoint-census-is-red-on-main-at-spline-face-after-pr-9281
kind: issue
title: The certified-endpoint census is red on main: spline_face.rs reads 42/41 against its pinned 36/35 since PR 9281
status: closed
opened: 2026-12-15
priority: P0
cost: E
closed: 2026-12-15
pr: 9403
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

## Closed

The six new reads are all in `window_harmonics` (`spline_face.rs`):
- **Two were guarded.** `lo.lo()` and `hi.hi()` rebuild each axis's harmonic behind `lo.is_certified() && hi.is_certified()`.
- **Four read the window `t` without asking it.** `t.lo() < t.hi()`, and `t`'s ends as exact points into the `ArcWindow`. Exact points carry no refusal of `t`'s. The callers (`Path::at`, `Path::tangent`) meet the read with `c.point_at(t)` or `c.derivative_at(t)` through `krawczyk::meet3`. That consults a coordinate of the read only where the direct evaluation certifies, and decorated arithmetic carries `t`'s refusal into it. So the result was safe, by that argument alone.

**Now the site asks by name.** `window_harmonics` refuses (`poison()`) where `t` does not certify, so `meet3` keeps the direct evaluation. That is what it already kept, so no bits move. The roster row is re-pinned to (42, 41). Its note now names `window_harmonics` (6) among the functions that refuse by name, and moves the remainder to its new home, `MeetingBox::length`. That read is still exact points off a certified isolation, handed to `decide_admit`, which refuses a length that is not finite.

The census is still red on main, on three topo files moved after this row was filed (`injective.rs`, `clearance.rs`, `separation.rs`). They are noted on GREEN's open `main-red-the-endpoint-census-reads-366-in-topo-injective-against-a-pin-of-364`.
