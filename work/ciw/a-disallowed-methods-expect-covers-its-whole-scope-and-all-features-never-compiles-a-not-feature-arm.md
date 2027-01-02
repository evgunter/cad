---
id: a-disallowed-methods-expect-covers-its-whole-scope-and-all-features-never-compiles-a-not-feature-arm
kind: issue
title: The lint job's gating clippy cannot see a listed use under an expect written for another path, nor a cfg(not(feature)) arm
status: open
opened: 2026-12-13
priority: P3
cost: M
refs: [9047, 8457]
---

Found by the second review of BOXFINISH's PR 9047 (`boxfinish/anchor-place`).
That PR made the lint step's first clippy pass unforced
(`.github/workflows/ci.yml`, "clippy (--all-features)"), so each root's
`deny(clippy::disallowed_methods)` reds a use of a `clippy.toml`-listed
path in a scope that carries no `#[expect(clippy::disallowed_methods)]` of
its own. Two shapes pass it, for EVERY listed path:

- **B, an expect written for another path.** The lint names no path, so an
  `#[expect]` on a function covers every listed use in it. Planted by the
  reviewer: a call to `geom_brep::surface_anchored_at` inside
  `geom-brep/src/props/curved.rs` `require_one_chart_branch`, which
  carries a conic-centre expect. The lint step exits 0.
- **D, a `cfg(not(feature = …))` arm.** The gating pass is
  `--all-features`, so such an arm is never compiled; the
  `--lib --bins` pass without features is forced. Planted: a slide call
  under `#[cfg(not(feature = "probe"))]`. Exit 0.

The listed paths this covers are every `disallowed-methods` entry in
`clippy.toml`: the conic centre doors, the frame mints, the system libm and
libm's own trig, `geom_brep::surface_anchored_at` and
`geom_brep::AnchorPlace::new`. Also the reader door's `#[expect]`s (PR 8457),
which have the same fn-scoped shape.
`work/oneround/the-system-libm-gates-do-not-hold-a-scope-by-what-it-covers.md`
holds this for libm alone.

PR 9047 narrows its own two production sites to statement-scoped expects,
which keeps B out of those functions but not out of the class. Also out of
the gate's sight: examples and `demos/tour`, which deny nothing.


## The ellipse's centre-held doors too (2026-12-26, review of PR 11604)

PR 11604 lists `geom::Curve3::ellipse` and `geom::Ellipse::new`, so that no
section of a plane is minted at its centre. An `Ellipse::new` planted in
`EdgeCurveSpec::arc_of_circle` (`crates/geom-brep/src/certify.rs`), whose
`#[expect]` is for `Circle::frame`, lints clean. `scripts/conic_centre_census.py`
could count the two doors as it counts `Centre`'s, since its clippy is forced,
but its pins file only falls against the base: a door added to it reds on the
files that already hold a use (`geom/src/curves.rs`, the door's own home, and
`step-import/src/entities.rs`). So it takes a pins file that may be set once
for each door.
