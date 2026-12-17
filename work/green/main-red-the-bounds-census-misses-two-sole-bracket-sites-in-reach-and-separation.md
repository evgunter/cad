---
id: main-red-the-bounds-census-misses-two-sole-bracket-sites-in-reach-and-separation
kind: issue
title: Main red: geom-core bounds_census every_sole_bracket_bound_door_is_in_the_roster finds two unrostered sole-bracket sites, sweep blend/reach.rs (crossing) and topo separation.rs (misses)
status: closed
opened: 2026-11-25
priority: P1
cost: E
closed: 2026-12-02
pr: 8086
---

Filed by INSIDE's orchestrator (2026-11-25) on the report of the
`inside/quartic-disc-rounding` lane (PR 7754), which replayed it red in a
clean `origin/main` worktree. Not re-run by the orchestrator.

`crates/geom-core/tests/bounds_census.rs`
`every_sole_bracket_bound_door_is_in_the_roster` names two new sites
missing from its roster:

- `crates/sweep/src/blend/reach.rs`, a site the census reads as
  `"crossing"`;
- `crates/topo/src/separation.rs`, a site it reads as `"misses"`.
  `separation.rs`'s recent history is ORBIT's separation work
  (`orbit/separation-turned`, 2026-11-23 to 24), the likely source;
  the `reach.rs` site's source is not traced.

The lane that added each site owes rostering it (or the census's
reason it is not a sole-bracket door). No other row held it at filing
(grep of `work/` for the test name).

**2026-12-03, GERM's S5 lane (PR 8072).** Replayed on a clean
`origin/main` at `140aaa45e`. The roster now also misses
`crates/geom-brep/src/pcurve_cache.rs` `limb2_twin` (PR 7880's, per
`work/onehome/main-red-the-seamless-pipes-build-at-1e-12-since-7880-against-their-frame-cost-pin.md`)
and `crates/topo/src/clearance.rs` `stated_conic`. PR 8072 rosters
`stated_conic` (it changes that function), and leaves the other three
to this row.

## Closed (GREEN, lane `green-p1-batch-a`, PR 8086)

Rostered, not held. On the 2026-12-02 nightly (run 46817639255, 1e-6 row)
the census named three arrivals, and each now has a roster line with its
disposition (`crates/geom-core/tests/bounds_census.rs`):

- `crates/sweep/src/blend/reach.rs` `crossing` (BAND, `9eaebfea72`):
  a Selection. It keeps `n·τ` only where its bracket's magnitude clears
  zero.
- `crates/topo/src/separation.rs` `misses` (ORBIT, `b18870a5b8`): a
  Payload. The point's bracket goes into an f64 `Aabb` and stops.
- `crates/geom-brep/src/pcurve_cache.rs` `limb2_twin` (TANG,
  `7f99220ae1`): a Selection, a basis axis picked on the axis's
  bracket midpoints.
- `crates/topo/src/clearance.rs` `stated_conic` (GERM's `bc32ea7b6e`, a
  later arrival named by GREEN's probe run 47051226843): a Payload. GERM's
  PR 8072 rostered it on main as well; the merge keeps 8072's wording.

The owners' logs have the lines.
