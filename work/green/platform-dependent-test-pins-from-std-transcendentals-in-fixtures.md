---
id: platform-dependent-test-pins-from-std-transcendentals-in-fixtures
kind: issue
title: Tooling: a test pin fed by a fixture built on std sin/cos is a platform pin (the system libm's ulps); name such pins before a runner image moves them
status: open
opened: 2026-12-01
priority: P3
cost: M
---


Filed by the kept-cone-count lane on 2026-12-01, from the main-red on the
hosted runner (`main-red-a-cones-frame-census-reads-30-against-its-pin-of-29`).

**What happened.** `KEPT_CONE` (`crates/topo/src/ruled_region_rows.rs`,
`a_cones_circle_legs_read_no_chart_frame_at_the_escalation`) was pinned at
29 on a box whose system libm is glibc 2.39's, and read 30 on the hosted
runner (image `ubuntu-26.04`), on the same tree, at every eps row. The
count is a tally of queries at the band's escalation, and 102 of its 480
queries enter or leave the tally on one ulp of one coordinate of the
query point (55 of 480 on the torus twin), so any ulp that differs
between machines is a different count. Two things fed it the system
libm's ulps:

- **the kernel**, which was the measured cause: the belly's `hypot` in
  geom-core (`<f64 as Real>::harmonic_belly`, `harmonic_belly_near`),
  the only system-libm function on either census's path (41,547 calls on
  the cone's, 23,758 on the torus's). That class is
  `work/oneround/library-f64-calls-reach-the-system-libm.md`.
- **the fixture**, which built its points with std's sines (`on_cone`:
  `ALPHA.sin_cos()`, `u.cos()`, `u.sin()`) and its chart frames with
  std's too (`geom::test_support::reframed`). Moving these to the pinned
  `libm` did not by itself bring the two machines together (32 here, 33
  hosted), but a fixture on std's sines is a second, independent way for
  the same pin to part. This row is that class.

**Fixed in the PR that files this row:** the two `hypot` sites, and the
cone and torus census fixtures and `reframed` on `geom_core::Real`.

**The class, not fixed.** A pin that an ulp of its fixture can move, fed
by std `sin`/`cos`/`sin_cos`/`tan`/`atan2`. Hits in `crates/topo/src`
test modules and `*_rows.rs`:

| file | pin | std call |
|---|---|---|
| `ruled_region_rows.rs` | `KEPT_CONE` (a tally) | `on_cone`, `cone_rim`, `cone_edge_queries`; `reframed` — fixed |
| `torus_region.rs` | `KEPT_TORUS` (a tally) | `at`, `parallel`, `parallel_arc`, `meridian_arc`, `patch_edge_queries`; `reframed` — fixed |
| `ruled_region_rows.rs` | `a_ruled_faces_answer_about_the_bands_zero_depends_on_no_chart_frame`, cylinder half: every frame answers as the first on 1440 queries within 5e-9 of an edge | `wall` (`u.cos()`, `u.sin()`) — open |
| `sphere_region.rs` | `a_faces_answer_depends_on_no_chart_frame`: every frame answers as the first at the band's zero and escalation | `at` (`polar.sin()`, `az.cos()`, `az.sin()`) — open |

The two tallies are gone since 2026-12-26: each census row holds a ceiling
of one query in five, which no ulp reaches.

The last two are universal claims, not tallies: they hold on both
platforms today, and an ulp can only turn them red, never silently
re-pin them.

**How the list was swept, and what the sweep cannot see.** Among the 145
files of `crates/topo/src` that call a std transcendental (1213 sites),
(1) every `.count()` or `.len()` whose next eight lines assert it equal
to a two-digit literal or a `SCREAMING` constant; (2) every `assert_eq!`
on a tally-named binding (`kept*`, `by_*`, `refus*`, `*count*`,
`census*`, ...); (3) every `assert_eq!` on `to_bits()` or on a float
literal of ten digits or more; (4) every caller of `refusal_class`,
`CHART_FRAMES` or `reframed` (the frame pins). Passes 1 to 3 found only
structural counts (a prism's 12 edges, "two arcs") and bit pins whose
fixtures call no transcendental (`props.rs`'s `PINNED`). Not matched:
one-digit tallies; a tally asserted more than eight lines from where it
is counted, or through `assert!(n == k)` or an inequality tuned to the
measured value; pins fed through a helper in another file
(`test_support_*`, `geom::test_support`) whose std calls the test file
does not spell; `crates/topo/tests/` and every other crate; and
transcendentals other than the trigonometric ones (`exp`, `ln`, `powf`).

**The tooling asked for.** A gate over test code that names a std
transcendental feeding a fixture (as `scripts/gates/atan2-sites.sh` does
for `atan2`), or a `test-utils` door for fixture trigonometry that is
the pinned `libm`'s, so that a count pinned on one box reads the same on
the hosted runner.

## Evidence from ONEROUND's system-libm census (2026-12-04)

clippy now reports every std transcendental by type
(`clippy.toml`'s system-libm entries), and
`scripts/system_libm_census.py` holds library code at zero. It lists
and does not hold the **test-support fixture modules compiled into a
library** under `test-support`, told apart by their file
(`test_support`/`test_support_<name>`, topo's `test_support_impl`
excepted): 72 sites on `6cd202bdd`, by enclosing function:

- `crates/sweep/src/test_support.rs`: `dome_profile` (tan), `ball_poled` (acos), `spool` (tan), `elbow_path` (tan), `sector` (sin), `segment` (sin), `angle` (atan2), `wedge_fill` (atan2,sin,tan), `rod_chord_at` (atan2,tan), `rod_section_cut` (acos,sin), `arc_run` (cos,sin,tan), `arc_polygon` (cos,sin,tan)
- `crates/sweep/src/test_support/keyed.rs`: `domed_cavity` (acos,tan), `sphere_zone` (asin,tan), `lantern` (asin,tan), `lentil` (acos,tan), `hemisphere_on_flat_base_at` (tan), `boss` (tan), `narrowed_boss` (tan), `domed_boss` (tan), `bored_cylinder` (cos,sin)
- `crates/sweep/src/test_support/lens.rs`: `disc_overlap` (acos), `ball_in_revolved` (asin,sin_cos)
- `crates/topo/src/test_support_fixtures.rs`: `cone_cap_in` (cos,sin,tan), `sphere_cap` (cos,sin), `wedge_on_a_block_top` (cos,sin), `tool_on_a_block_corner` (cos,sin), `tilted` (cos,sin), `opposed` (cos,sin), `cyl_wall_sheet_tilted` (cos,hypot)
- `crates/topo/src/test_support_meeting.rs`: `frame` (sin_cos), `notch` (sin_cos), `corner_sweep` (atan2), `turn` (sin_cos), `sunk_on_an_edge` (asin), `corners` (sin_cos), `bearing` (sin_cos), `fin` (sin_cos)

`geom/src/test_support.rs` and `editor-core/src/test_support.rs` have
none (the latter's one `atan2`, in `ang`, moved to `Real::atan2` with the census, because
editor-core's fixture module carries no `disallowed_methods` allow and
the viewer job's plain clippy reds it). Which pins read these is not
swept: their callers are the sweep and topo row files and `tests/`,
and the names `segment`, `sector`, `tilted`, `turn`, `frame` and
`corners` are each called from hundreds of sites. The census prints the
count on every lint run, so a conversion here shows as a falling number.

## The test-support fixtures are converted (2026-12-05)

ONEROUND's system-libm unit (PR 8258, its fix pass) moved all 73
test-support fixture sites (`sweep/src/test_support{,/keyed,/lens}.rs`,
`topo/src/test_support_{fixtures,meeting}.rs`) and the STEP golden
corpus builder (`step-export/tests/common/mod.rs`, 10 sites) onto
`geom_core::Real`/`libm`, and `scripts/system_libm_census.py` now holds
every library target, fixtures included, at zero. The section above
listing fixture functions is history; the fixtures no longer read the
system libm.

Measured on that PR: no pin moved, and what shows it is the diff (no
golden, digest or pinned literal changed outside `work/`) and the
suites (the twelve crates' fast set at the default ε and 1e-12, the
pin-named tests with the slow set, and the hosted kernel and app
jobs), not the arguments. The fixture bodies themselves did move where
an argument is not a constant: `arc_polygon`-shaped arguments (`cos`/`sin`
of `k·τ/n`, `tan(π/2n)`, n = 3..64) differ between glibc 2.39 and
`libm` on 114 of 4,216 evaluations, so those bodies changed by an ulp
here and there and the pins that read them still hold. The constant
arguments behind the byte goldens and bit pins (`elbow_path`'s
`tan(π/8)`, `narrowed_boss`/`domed_boss`'s `tan(π/8)` spelled
`FRAC_PI_2/4`, the STEP corpus's `tan(π/6)` and `tan(π/8)`, `asin 0.6`,
`acos 0.96`) gave the same bits under both on that box; no test holds
that equality, so it is an observation, not a guarantee.

A ±1-ulp nudge of the old fixtures' results flipped one
verdict (`sweep::all
pinch_faces_tessellate::a_face_through_two_vertices_on_one_point_tessellates`,
case "Lbot cyl fib4 psi=0.9 seam cp S", through `cylinder_of_arcs_at`
→ `arc_polygon`); it passes on the `libm` fixture.

**What this row holds now**: std transcendentals in test code that no
library target compiles — `#[cfg(test)]` modules, `*_rows.rs` and
`tests/`. The census prints their count on every lint run
(`--tests`): **4,334** listed calls on that PR's tree (merged with main at `1dc615c7b`). PR 7985's
`KEPT_CONE` was this kind (a rows file's own `sin_cos`).

## Merged from a-lofted-lens-blade-row-fails-in-a-release-build-and-no-row-holds-it

One more bit pin on a std fixture: `sweep::all a_lofted_lens_blade_certifies_its_sign::a_lofted_lens_blade_certifies_its_sign_and_its_number` (slow set) pins the blade's `volume` and `volume_pad` bits at the default ε, and `blade` places its stations with `sin_cos` and `powf`. That std is the cause is likely, not shown.

- 2026-12-15, a release build in one container (`671265c43b` and PR 9312's head): red, its panic not kept.
- 2026-12-20, a debug build of the `ci` profile in one container: `volume` `0.034605955568629186` against the pin of that day `0.03460595556862933`, and `volume_pad` `9.929642616849739e-7` against `9.929642618885146e-7`. The sign and the bracket above the pin passed.
- The pins now read `0.03460595556862922` and `9.929642551531614e-7` (PR 9849). Neither build was run against them.
