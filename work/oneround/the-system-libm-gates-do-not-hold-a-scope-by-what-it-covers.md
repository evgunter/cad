---
id: the-system-libm-gates-do-not-hold-a-scope-by-what-it-covers
kind: issue
title: The system-libm census does not hold a certification site by its function, or see two cfg corners
status: open
opened: 2026-12-05
priority: P3
cost: M
---


Filed by ONEROUND's system-libm unit (PR 8258) from its review, on
`8c46b3392`. The two instruments are `scripts/system_libm_census.py`
(the lint job's forced clippy over the library targets) and
`scripts/gates/system-libm-calls.sh` (the wiring, and the pin of
every `allow`/`expect` scope of `clippy::disallowed_methods` at
`scripts/gates/system-libm-scopes.counts`: 153 in 70 files).

**(i) The scopes pin counts spellings, not what a scope covers.**
Each of these, written over a std call in a library file, moves no pin
and passes the viewer job's or the interval job's plain clippy:

```rust
#[cfg_attr(not(test), allow(clippy::disallowed_methods))]
pub fn a(x: f64) -> f64 { x.sin() }

#[allow(clippy::style)]
pub fn b(x: f64) -> f64 { x.cos() }

#[allow(clippy::all)]
pub fn c(x: f64) -> f64 { x.tan() }
```

and a call added inside a pinned scope moves nothing either, e.g. in
`interval-transcendentals/src/trig.rs`, under its module's
`#![expect(clippy::disallowed_methods, ...)]`, a function returning
`x.exp() + x.hypot(1.0)`: that job's fmt, clippy and the gate pass. In
the lint job's crates the forced census reads through every attribute
and names all four, so the exposure is the viewer on a full-tier run
(`--workspace --exclude viewer`) and `interval-transcendentals`.

**(ii) `CERTIFICATION_SITES` is keyed by (file, callee), not by the
enclosing function.** A `libm` trig site moved to another function of
the same certification file, or one added as one is removed, keeps the
count; a rise is red.

**(iii) Of the 153 pinned scopes, 151 sit in crates the forced census
already reads through any attribute.** There the pin does no work for
this lint's purpose and is a per-file count of the conic doors' scopes
(another census's), which a lane adding a conic `#[expect]` must move;
it earns its keep only for the viewer and `interval-transcendentals`.

**(iv) Not seen**: `cfg(not(debug_assertions))` items (neither library
pass compiles them, `debug_assertions` being on in every profile here),
and a call in a macro defined in a crate the scoped run did not select.

**A row this unit moved off every pull request.** The adversarial row
`mesh cert::tests::cert_cone_bounds_the_true_deviation_on_triangles_built_to_break_it`
went to the slow set in this unit (it read 0.250 s scaled against the
0.25 s bar, for a test in a file the unit edited; alone, base and head
alike at about 0.18 s), in the same unit that respelled `cert_cone`'s
trig. It now runs on a pull request that edits `crates/mesh/src/cert.rs`,
at the nightly and by `probe.yml`, not on every pull request.

**What would close it**: hold a scope by the calls under it (the
census's forced reading, run over the viewer and
`interval-transcendentals` too, in place of the pin), key the
certification sites by function, and say or close (iv).

## Merged from `system-libm-scopes-counts-is-a-per-file-copy-of-every-disallowed-methods-scope` (2026-12-24, tracker clean-up)

A second cost of the pin in (iii): it counts every `allow`/`expect` of `clippy::disallowed_methods`, whatever listed method the scope is for. So each new hazard site written the way `scripts/gates/README.md` prescribes edits `system-libm-scopes.counts`, the exact count per file that the same README says a census never compares against (PR 9047 added `crates/topo/src/props.rs 3`, for no libm call).

## 2026-12-26: (i) and (iii) are closed, (ii) and (iv) are left

CIW removed the scopes pin: `system-libm-scopes.counts` and the half of
`system-libm-calls.sh` that counted `allow`s and `expect`s. What it covered is
now read by the census itself, through any attribute:

- the viewer job runs the forced pass over the viewer under `app`, natively
  and at wasm32;
- `interval-transcendentals`' own job runs it over that crate, where
  `trig.rs` and `invtrig.rs` may call by name the `libm` trig they pad
  (`PADDED_TRIG`) and nothing else, so a std `exp` under their file-wide
  `#![expect]` is red.

So each spelling in (i) is red in both jobs, and an `#[expect]` for another
listed method edits no table.

**Left:** (ii), `CERTIFICATION_SITES` keyed by function; and (iv), the
`cfg(not(debug_assertions))` items and a macro's call in a crate that a scoped
run did not select.
