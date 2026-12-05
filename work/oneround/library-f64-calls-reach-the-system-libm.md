---
id: library-f64-calls-reach-the-system-libm
kind: issue
title: Kernel library code calls the system libm on concrete f64 (hypot, powf, cbrt, exp, ln, and std trig that bypasses Real), against D9
status: closed
opened: 2026-12-01
priority: P1
cost: H
branch: oneround/system-libm
pr: 8258
closed: 2026-12-05
---


Filed by the kept-cone-count lane on 2026-12-01, from the hosted red on
the cone frame census (`KEPT_CONE`).

**The finding.** D9 routes the kernel's transcendentals through the
pure-Rust `libm` (`Cargo.toml`: "system libms differ across platforms in
the last ulp"), and `geom_core::Real for f64` does (`sin`, `cos`, `tan`,
`asin`, `acos`, `atan`, `atan2` are all `libm::`). But a method call on a
concrete `f64` (`x.hypot(y)`, `x.powf(y)`, `x.sin()` where `x: f64`, not
`T: Real`) resolves to std's inherent method, which is the system libm.
Such calls sit in library code, and one pair of them was on a pinned
reading's path: the belly's `hypot` (`<f64 as Real>::harmonic_belly` in
`crates/geom-core/src/real.rs`, `harmonic_belly_near` in
`crates/geom-core/src/exact.rs`) made the cone frame census read 32 on a
glibc 2.39 box and 33 on the hosted runner (image `ubuntu-26.04`, whose
archive carries glibc 2.43) from the same input bits. Those two sites are fixed in the PR that files
this row; the rest are not.

**What each kernel library imports from the system libm** (undefined
symbols of the built rlibs, `nm -u target/debug/deps/lib<crate>-*.rlib`
filtered to libm's names; a symbol is listed once per object that
references it, so this is which functions, not how many sites; taken
before the two-site fix, so `geom-core`'s `hypot` is those two sites):

| rlib | system-libm functions |
|---|---|
| `geom_core` | `hypot` (and `fma`) |
| `geom` | `atan2` |
| `geom_brep` | `atan`, `atan2`, `cbrt`, `cos`, `sin`, `sincos`, `hypot`, `log2`, `pow` (and `fma`, `fmod`) |
| `topo` | `asin`, `atan2`, `cos`, `sin`, `sincos`, `hypot` (and `fma`, `fmod`) |
| `bvh` | none |

`fma` and `fmod` are exact, so they cannot differ; the rest can, by an
ulp. Each crate builds two rlibs here (with and without its test-support
feature); the table is their union, so a function may come from
`test_support` code compiled into the library.

**Non-test call sites, by a syntactic sort** (`.name(` in
`crates/{geom-core,geom,geom-brep,topo}/src`, dropping `#[cfg(test)]`
items by brace tracking and files named `*_rows.rs`, `*tests*.rs`,
`*fuzz*.rs`, `test_support*`, `review_*`, `seqgen.rs`, `*probe*.rs`):

| family | sites | where |
|---|---|---|
| `hypot` | 40 | geom-core 2 (fixed), geom-brep 30, topo 8 |
| `powf` | 35 | geom-brep 33, topo 2 |
| `cbrt` | 1 | geom-brep `pcurve_cache/line_incidence.rs` |
| `exp` | 8 | topo `boolean/section_cert/*search*.rs`, `search_kit.rs` |
| `ln` | 14 | the same four topo files |
| `log2` | 1 | geom-brep `pcurve_cache/spline_incidence.rs` |
| `log10`, `sinh`, `cosh`, `tanh` | 0 | |

The sort over-counts: a test module in its own file under another name
(`oracle.rs`, `rows.rs` inside a directory, `*_searches.rs`) is counted
as library code, which is most of geom-brep's `hypot` and `powf`. It
cannot count std trig at all: `x.sin()` reads the same on `T: Real`
(the pinned `libm`) and on `f64` (the system's), and only the type
tells them apart. The rlib table is the ground truth for which
functions; a per-site list needs the compiler (a lint on inherent `f64`
transcendental methods), not a grep.

**How the path was measured.** An `LD_PRELOAD` interposer over the 16
functions the topo test binary imports from the system libm, counting
calls and recording return addresses during one test: the cone census
calls `hypot` 41,547 times and nothing else, the torus census 23,758,
from exactly the two geom-core callers above. Bumping every `hypot`
result one ulp moves both counts. The same interposer says, for any
other pinned row, whether a system-libm call is on its path.

**A gate.** Fail when a kernel rlib's undefined symbols include a libm
function other than `fma`/`fmod`/`sqrt` (the `nm -u` filter above, over
the non-test-support build). It is mechanical, it sees std trig that a
grep cannot, and it holds the line at zero once the sites are moved.

**Not done.** The remaining sites are not moved: each changes the
kernel's last bits where it sits, so it wants its own run of the pins
near it. And the hosted reading was not reproduced bit for bit on a
local box: running the test binary against the hosted image's glibc
(2.43-2ubuntu2.7, fetched and checksummed) needs a downloaded loader
executed, which the lane's session did not permit; the hosted run of
the fixing PR is the evidence instead.

**Spec, 2026-12-04 19:56Z (before dispatch).** Letter M: about a hundred one-line respellings onto one home, hard only in what moves (pins, a knife-edge verdict, timings) and in a guard that cannot pass vacuously. **Tier: single FULL review, on Fable 5.2**: the respelling can be read and believed, but "nothing wrong moved" and "the guard sees every site" take more than reading. Brief: `~/.local/share/cad-work/oneround-forks/libm/impl-brief.md`. Branch `oneround/system-libm` off main.

## Re-taken on `6cd202bdd` (2026-12-04), by the compiler

**The site table above is mostly test code.** clippy's
`disallowed-methods`, keyed by type (`f64::hypot`, `f64::sin`, ...),
reports a call in a library or binary target twice (as itself and as
its test harness) and one under `#[cfg(test)]` once, so it is the
per-site list the syntactic sort could not be. Production sites on the
merge base, by crate (test-support fixture modules apart):

| crate | sites | functions |
|---|---|---|
| `geom-core` | 0 (the two belly sites were already `libm`) | |
| `geom` | 1 | `atan2` |
| `geom-brep` | 23 | `hypot` 11, `sin` 3, `cos` 2, `atan`, `atan2`, `cbrt`, `log2`, `powf`, `sin_cos` |
| `topo` | 2 | `atan2`, `sin_cos` |
| `sweep` | 0 | |
| `step-import` | 5 | `hypot` 2, `atan`, `sin`, `sin_cos` |
| `editor-core` | 16 | `atan2` 6, `sin` 3, `cos` 3, `log2` 2, `exp2`, `hypot` |
| `mesh` | 20 | `sin` 7, `cos` 6, `ln` 2, `log2` 2, `acos`, `powf`, `sin_cos` |
| `profile`, `quantity`, `test-utils` | 1, 2, 4 | `atan2`; `log10`; `powf`, `log10` |
| `viewer` (`app`) | 18 | `tan` 5, `sin_cos` 3, `sin` 2, `atan`, `cos`, `exp`, `log10`, `hypot`, `acos`, `f32::powf` 2 |

The `exp`/`ln` sites the sort found in topo's section-cert searches,
and most of geom-brep's `hypot`/`powf`, are `#[cfg(test)]`. Fixture
modules compiled into a library under `test-support`: 72 sites in
`sweep/src/test_support{,/keyed,/lens}.rs` and
`topo/src/test_support_{fixtures,meeting}.rs` (GREEN's row has them),
and one in `editor-core/src/test_support.rs`.

**The symbol table, re-taken** (`nm -u` on the non-test, no-feature
dev rlibs): `geom` `atan2`; `geom_brep` `atan2 cbrt cos hypot log2 pow
sin sincos`; `topo` `sincos`; `step_import` `atan hypot sin sincos`;
`editor_core` `atan2 cos exp2 hypot log2 sin`; `mesh` `acos cos log
log2 pow sin sincos`; `profile` `atan2`; `quantity` `log10`; `viewer`
`acos atan exp hypot powf sin sincos tan` (exact `ceil floor round
trunc fma fmod` left out). The row's `topo` `asin`/`atan2`/`cos`/`sin`/
`hypot` came from the test-support build. Dependencies: `num_integer`
imports `cbrt exp log` for integer-root estimates that Newton then
corrects to the exact integer; `num_bigint` imports `log2` for a
capacity estimate in `to_radix_le` (`Vec::with_capacity` before a
decimal conversion: no value reads it) and `cbrt exp log` through
`num_integer`'s roots; `spade` imports `asin` in `AngleLimit`'s `Debug`
alone.


## Closed

Built by `oneround/system-libm` (PR 8258; M, single full review; implementer and fix passes on Opus 5.5, review on Fable 5.2; dispatched 2026-12-04, so no experiment row). Every library `f64` transcendental reads the pinned `libm`; a clippy census over two library-only passes holds the system libm at zero in the lint job's crates, with `real.rs` and seven certification sites as its listed exceptions; the test-support fixtures are converted too.

- **Review:** one MAJOR at the first report (the census passed production calls), closed by the reviewer's own plants at the confirming read of `8c46b3392b` (APPROVE-WITH-FIXES, no MAJOR), then one text-only pass (`e3a4ae79f4`).
- **Hosted run 47498182891 on `8c46b3392b`:** every job green but `test (kernel)`, whose two failing tests are the base's: the flush union at 1e-12 (`work/green/main-red-a-flush-union-at-the-session-boxs-wall-escalates-its-endpoint-end-check-at-1e-12.md`) and the raw-door census (`work/green/main-red-the-raw-door-census-names-sixteen-lines-of-sweeps-test-support.md`, red on the merge base `ddcc86f33b` by the reviewer's run).
- **Left open, each on a row:** what the two gates do not hold (`the-system-libm-gates-do-not-hold-a-scope-by-what-it-covers`: three spellings of a scope and the interior of `interval-transcendentals`' two pinned modules pass in the lanes the census does not read; the certification table's count excuses a swap); the 4,334 calls in test-only code (`work/green/platform-dependent-test-pins-from-std-transcendentals-in-fixtures.md`); the conic census's repeat-count rule (`work/green/conic-census-reads-a-test-macros-double-expansion-as-production.md`).
- **Not executed by anyone:** the other ten seed rows' replays were the lane's alone; the viewer was not built by the reviewer.
