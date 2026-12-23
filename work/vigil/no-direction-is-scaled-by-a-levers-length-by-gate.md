---
id: no-direction-is-scaled-by-a-levers-length-by-gate
kind: issue
title: A gate counting a direction scaled by a lever's length (unit direction times .length()), so a packed sector bound cannot come back unseen
status: open
opened: 2026-11-30
priority: P3
cost: C
---


Filed by the departure unit (`oneround/sector-departure`), whose brief asked what `scripts/gates/` can hold of it. The text pattern is `(normalize() | dir… | .get()) * <expr>.length()` over `crates/*/src`. At that branch's head it matches ten lines: the link's seam in `topo::census` (`departure`, named temporary; `the-links-cone-takes-the-departure-record`), `topo::bound_side::BoundSupport::point` (production; `the-bound-side-reading-takes-the-departure-record`), and eight test fixtures that build a `BoundSupport::Conic` or a link input as a tangent times its extent (`bound_side.rs` ×4, `boolean/sectors.rs` ×2, `boolean/recl.rs`, `link/cone_fuzz.rs` ×2 counted per line). A gate pinned at that count, falling as the two units land, is a ratchet in the shape of `atan2-sites.sh`; it was not added there because a gate here owes the `--root`/`--selftest` plumbing and a row in `scripts/gates/README.md`, more than a few lines.

What the pattern cannot see: a scaled vector built in two statements (`let l = lever.length(); d * l`), or through `Vec3::new(x * l, …)`. The second half of the brief's ask, no bare `LeverBounds` in a sector predicate's signature, is held by the type: every sector predicate takes `geom_brep::sector_shape::CornerArm`, whose one constructor takes two `EdgeReach`es.
