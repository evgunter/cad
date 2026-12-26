---
id: system-libm-scopes-counts-is-a-per-file-copy-of-every-disallowed-methods-scope
kind: issue
title: system-libm-scopes.counts pins every disallowed_methods scope per file, a copy of the tree the census rule rules out
status: closed
priority: P3
cost: E
refs: [8965, 9047]
opened: 2026-12-13
closed: 2026-12-24
---

Found by BOXFINISH's `boxfinish/anchor-place` (PR 9047). That PR shaped
its call-site pin to PR 8965's rule (`scripts/gates/README.md`, "What a
census compares the tree against"): `clippy.toml` `disallowed-methods`,
with an `#[expect(clippy::disallowed_methods, reason = …)]` at each site.

`scripts/gates/system-libm-calls.sh` then went red, because
`scripts/gates/system-libm-scopes.counts` pins, per file, every
`allow`/`expect` of `clippy::disallowed_methods` in the tree, whatever
method the scope is for. PR 9047 added `crates/topo/src/props.rs 3` to
it. Its scopes allow `geom_brep::surface_anchored_at` and
`AnchorPlace::new`, not a libm call. So every new hazard site written
the way the rule prescribes, for any listed method, edits this table,
and the table is the "exact count per file" the rule says a census
never compares against.

What it guards, a scope that hides a system-libm call from a plain
clippy run, could be read from the scope's own `reason` (a class such
as `libm:`), or by the census reading which listed method each scope
fires on. That decision is CIW's.

## Closed (2026-12-24, tracker clean-up): merged into `the-system-libm-gates-do-not-hold-a-scope-by-what-it-covers`

Its (iii) is this finding, and its closing removes the per-file pin that this row objects to.
