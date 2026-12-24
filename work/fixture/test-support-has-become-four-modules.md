---
id: test-support-has-become-four-modules
kind: issue
title: sweep's test_support is several modules in one file, with f64/_at twin pairs of which three are avoidable
status: open
opened: 2026-09-08
priority: P4
cost: E
---


## The shape

`crates/sweep/src/test_support.rs` is 1185 lines and holds four
different kinds of thing behind one module gate. Its header states the
gate and the S52 rule that fixtures live in one place; it says nothing
about what else has moved in.

1. **Fixtures** — `cube:70`, `dome:141`, `waisted:281`,
   `domed_cavity:316`, `lantern`, `spool`, `sphere_zone`, `bowl:919`,
   `hemisphere_on_flat_base:986`, `ball_poled_z:345`, the rod family
   `:1097`. The module's stated subject.
2. **Selectors** — `rim_arcs_at:193`, `arcs_at:252`,
   `one_edge_rim_at:221`, `rod_creases:1115`. A different question from
   "what body does this suite build on": these answer "which entity of
   it does this row mean".
3. **Assertion walkers** — `assert_naming_totality:609` (a body-wide
   record walk that panics with its own report) and
   `assert_promises_either_side:791` (a claim about the TEXT of a
   recourse sentence, which touches no body at all).
4. **Closed-form volume algebra** — `mod pappus:819` with
   `pappus_volume:859`, plus `waist_fill:900` and `wedge_fill:959`.
   These are derivations a row checks the kernel against; they are
   oracles, not fixtures, and an oracle living beside the fixture it
   grades is how an oracle quietly starts reading the kernel.

## The twin pairs

Six fixtures exist twice, once at `f64` and once generic, because the
interval lane needs the second and `f64` callers did not want the turbo
fish: `revolved_about_y`/`_at:109/121`, `waisted`/`_at:281/288`,
`ball_poled_z`/`_at:345/351`, `bowl`/`_at:919/926`,
`hemisphere_on_flat_base`/`_at:986/992`, and the rod pair at `:1097`
and `:1104`. One generic function whose
`f64` use sites read `foo::<f64>(…)` would do; whether the ergonomic
cost is worth removing twelve declarations is the decision, not made
here.

## Rim tables for some fixtures and not others

`waisted:279` documents its three rims as `(radius, station)` pairs in
its doc comment, for `rim_arcs_at` to be called with. `dome:141` does
not, so its callers state `(1.0, 0.0)` at each site and its BORE rims —
two rims of one radius `0.5r` at two stations, which a radius-only
seed scan cannot tell apart — are computed in a review probe
(`crates/sweep/tests/review_blend4_r4_probes.rs:226`) rather than
stated where the fixture is built. (`seed-finder-home-reads-only-the-y-station`
now names every revolve fixture's rims by profile vertex, so this half
is answered for the fixtures it reached.) Whichever way it goes,
a fixture that mints latitude rims should say where they are, or none
should.

## Not fixed here

Splitting the module is a diff across every suite that names it, and
this unit's fence is the seed finders. Raised by the style review of PR
2129 (Q8).

## Growth (BLEND unit 7)

Unit 7 added the extruded N-arc family — `disc_of_arcs`,
`cylinder_of_arcs_at`, `bored_block_of_arcs`, `boss_of_arcs`,
`pocket_of_arcs` (fixtures), `circle_arcs_at_z` (a selector),
`assert_full_revolve_rim` (an assertion), `realized` (the one
realized-boolean helper), `prism_at`, and `walked_chains` (a
crate-private seam, the `ring_clearance` precedent) — taking the file
from 1191 to about 1400 lines. The header now names the seams; the
split above is where the N-arc family and the seam would land.

- 2026-12-23 — moved from STRUT to FIXTURE by `git mv` when STRUT closed (`docs/doc-ledger/strut-leaves-the-tracker.md`), id and body unchanged.

## State (2026-12-24, tracker clean-up)

The file is 3136 lines, with `cut_trace`, `keyed`, `lens` and `rims` already split out as submodules. The rim selectors the row lists by name are gone. The twin pairs below all still exist.

## Merged from `sweep-test-support-two-wrapper-conventions`

The extrusion family is generic in place, and five revolve fixtures are an `f64` wrapper over an `_at<T>` twin. The reason given for the wrappers, that the scalar cannot be inferred, holds for two of them:

- `waisted` and `bowl`: only the return type pins the scalar, so the `f64` name is needed.
- `revolved_about_y`, `ball_poled_z` and `hemisphere_on_flat_base`: an argument pins it, so the wrapper is avoidable.

`_at` also means two things here: "at scalar `T`" on the five pairs, and "at a placement" on `prism_at`, `loft_prism_at` and `arcs_at`. The fix is one rule in the module header (generic in place where an argument pins the scalar; `_at` means the placement) and the three avoidable wrappers deleted, done with the split. `crates/sweep/src/test_support/keyed.rs` cites the merged row by id.
