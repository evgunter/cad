---
id: main-red-a-thin-slabs-end-faces-refuse-at-f64-in-generic-poses-since-pr-8408
kind: issue
title: Main red (slow set): the thin slab's end faces refuse at f64 in its generic poses since PR 8408
status: closed
opened: 2026-12-20
closed: 2026-12-22
priority: P1
branch: embed/thin-slab-trace
---


## Finding

Found by BOXFINISH's nightly-1220 lane (`boxfinish/nightly-1220`),
triaging nightly run 50585610945 on `3cee88e99a`.

`sweep::all`
`a_thin_slabs_end_face_is_read_whole::a_thin_slabs_end_faces_are_read_whole_in_every_pose`
(`crates/sweep/tests/a_thin_slabs_end_face_is_read_whole.rs`, the
verdict list near line 296; EMBEDCORNER's row, PR 9513) is red at every
ε row: in the generic poses (turned, a hundred units out, mirrored, at
non-dyadic coordinates) the `(f, h) = (1.002 | 1.1 | 1.5, 1.0)` slabs
refuse at `f64` on the pair `1v1`/`3v1`. First lines:

```
verdicts the slab may not read: [
    "(1.002, 1.0) turned about a generic axis, at f64: Refused 1v1/3v1",
    "(1.002, 1.0) a hundred units out, at f64: Refused 1v1/3v1",
    "(1.002, 1.0) mirrored across a generic plane, at f64: Refused 1v1/3v1",
    "(1.1, 1.0) turned about a generic axis, at f64: Refused 1v1/3v1",
```

EMBEDCORNER's open
`a-slab-whose-cap-and-thickness-are-both-near-k-eps-spends-the-pair-budget-at-its-end-specks.md`
is the same family of slab and should hear of this; the red itself is
the merge below.

## The merge

**PR 8408 (`embed/near-run`, merge `a2e32723fa`).** Hosted
`probe.yml`, default ε, slow set: green at `770ef2e487` (run
50624783479; only a `[skip ci]` render commit lies between it and the
merge's first parent), red at the merge (run 50623963341), and red at
`38b58a5266` and on main `984fda1259` (run 50615707091). Green at the
row's own merge `2e51a9a516` and at `8e1442706f` and `e60d1d2db0`.

## Reproduce

```
cargo nextest run --profile ci -p sweep --ignore-default-filter \
  -E 'binary_id(sweep::all) & test(a_thin_slabs_end_face_is_read_whole::)'
```

## Also red off the hosted runners (2026-12-20)

BOXFINISH's line-edge lane (PR 9641) read it red in a cloud session
container (plain features, default `ε`): on main `3fff436b67`, the
merge base of that PR's fix pass, and identically on the PR's head
`bae0796c50`. The PR's reviewer read it red the same way with the PR's
change reverted, so the PR does not touch it. The verdicts were the
nine above, every one `Refused 1v1/3v1` at `f64` in a posed copy, and
the as-built slabs read `Embedded`. The command was `cargo nextest run
-p sweep -E 'test(/a_thin_slabs_end_faces_are_read_whole_in_every_pose/)'`.
That lane filed it separately at first, on GREEN's slate, and withdrew
that row as a duplicate of this one.

- 2026-12-21 — **PR 9690 moves three of the nine** (BOXFINISH `boxfinish/boxed-vector-walls`). On its head this row refuses six verdicts, not nine. The three "turned about a generic axis" `f64` verdicts no longer refuse `1v1/3v1`; they read a verdict the list admits. The slabs are extruded along a leaning vector (`frame.transform_vec(v3(eps, 0, h·K·eps))`). That PR builds a vector slab's line walls as the sketch frame turned onto the segment and spun about it by the vector's lean, where they used to be minted from a cross product, so each turned wall moves by rounding. The six "a hundred units out" and "mirrored" verdicts still refuse as above.

- 2026-12-22: a trace lane re-asks it on main and on the heads of PRs 9713 and 9718, whose placement moves this ask's bounds, before any repair. The tier is named if a repair is built. (EMBED orchestrator)

## Traced (2026-12-22, `embed/thin-slab-trace`): the refusals are right, the row's expected list is wrong

**Verdict.** On the edge (`h = 1`) a long wall's far edge stands `K·ε`
from the cap, no more. `[topology.tiers]` asks a part off what two
faces share to be more than the band away. PR 8408 built that ask, and
it refuses the pair `1v1`/`3v1` before the walk reaches the caps
`1v1`/`2v1`, which stand the same `K·ε` apart. The row admits a refusal
of the caps only. No kernel repair is built, and the expected list is
not edited here.

### What refuses

Six verdicts at the default ε. They are the same, to the digit, on main
`cf43dad81f`, on `embed/rest-trim-bound` `a7cf847e34` (PR 9713) and on
`embed/rest-head-strata` `475cd2f76a` (PR 9718): **neither PR clears
any of them.** All six are the part ask (`clearance::part_distance::ask`),
never the wholeness ask or the walk. Each names the shared edge `9v1`,
and the part is wall `3v1`'s far edge `1v1` against the cap `1v1`. The
payloads do not move with `f` (1.002, 1.1, 1.5):

| pose | refusal | length or bracket | band |
|---|---|---|---|
| a hundred units out | `Sliver`, `length` | `(9.99999920658359e-9, 9.999999206583593e-9)` | `(1e-9, 1e-8)` |
| mirrored | `BandGap`, `separation` | `(9.999998912268993e-9, 1.0000000821439764e-8)` | `(1e-9, 1e-8)` |

The row prints the first as `Refused`, because its `refusal_word` has no
`Sliver` in its list of kinds. The three turned slabs no longer reach the
question: PR 9690 is in main (the 2026-12-21 entry above).

On main at the other ε rows (the same probe binary):
- 1e-6: non-dyadic refuses `Sliver`, mirrored `BandGap`; a hundred units
  out is embedded.
- 1e-12: only mirrored refuses, `BandGap`.

### The true distance

**Closed form.** The bottom cap is `[0, 2] × [0, w]` at height 0, and the
top is the same moved by `(ε, 0, H)`, `H = h·K·ε`.
- The far edge of a long wall runs over `x` in `[ε, 2 + ε]` at height
  `H`. Its feet for `x ≤ 2` lie on the cap's edge, so its distance is
  exactly `H`.
- The end wall whose far edge has its feet inside the cap: `H` too.
- The other end wall's far edge has its feet `ε` outside the cap:
  `√(H² + ε²)`, which is `1.0049876·K·ε` at `h = 1`, `K = 10`.

So at `h = 1` six of the eight cap-and-wall pairs, and the two caps,
stand exactly `K·ε` apart, and two pairs stand 0.5% past it. Off the edge
(`h = 1.01`, `1.1`) every one is past the band.

**On the body as `f64` holds it.** An oracle outside the kernel reads the
segment against the cap (the hull of its four vertices) in exact
rationals over the probed coordinates:

| ε | pose | `d/(K·ε) − 1`, wall `3v1`'s far edge | verdict |
|---|---|---|---|
| 1e-9 | as built | 0 | embedded |
| 1e-9 | a hundred units out | −6.28e-7 | `Sliver` |
| 1e-9 | mirrored | +2.7e-10 | `BandGap` |
| 1e-6 | non-dyadic | −4.6e-12 | `Sliver` |
| 1e-6 | mirrored | −1.9e-13 | `BandGap` |
| 1e-12 | mirrored | −5.1e-7 | `BandGap` |

- **A hundred units out**: the part is within the band, by 6.3e-15 m,
  which is half an ulp of a coordinate near 100.
- **Mirrored**: the excess is 2.7e-18 m, a hundredth of an ulp of a
  coordinate near 1. The other five edge pairs of that slab read between
  −2.9e-9 and +2.7e-10. The bracket is 1.9e-15 m wide, a few ulps. No
  tighter bound decides it honestly.

Over every part the ask read at `f64`, on all five slabs and five poses
at three ε rows: no `Clear` (4068) stands under `K·ε`, and no `InBand`
(36) stands at or past it.

### One loose bound, which does not decide this row

Mirrored, the two pairs `1v1`/`6v1` and `2v1`/`4v1` stand
`1.00499·K·ε` apart and read `AtBand`, low end `9.99999996e-9` and
`9.9999994e-9`. They are behind `1v1`/`3v1`, which refuses first, so
tightening them moves no verdict here. The refusal follows the
orientation, not the mirror: the slab extruded in a turned frame, never
moved, refuses them too. The cause is traced in
`a-part-past-the-band-beside-a-plane-faces-trim-by-less-than-eps-refuses-when-turned`.

### What the row needs

**Recommended: admit the part.** In
`a_thin_slabs_end_face_is_read_whole.rs`:
1. `a_verdict_the_slab_may_read` admits, on the edge, a refusal of
   `1v1`/`3v1` beside `1v1`/`2v1`. Off the edge nothing changes. The
   row's subject holds: no refusal names an end face.
2. `refusal_word` lists `Sliver`.
3. `VERDICTS` re-pins ten rows at the default ε. The strict list is
   compared only after the first assertion passes, so four of them are
   hidden today:

| slab | listed | read |
|---|---|---|
| the three `h = 1` slabs, a hundred units out | `Pairs` / `BandGap 1v1/2v1` | `Sliver 1v1/3v1` |
| the three `h = 1` slabs, mirrored | `BracketBudget 1v1/2v1` | `BandGap 1v1/3v1` |
| the three `h = 1` slabs, turned | `BracketBudget 1v1/2v1` | `extrusion_obliquity` |
| `(1.5, 1.1)`, turned | `Embedded` | `extrusion_obliquity` |

**The turned slabs are a loss of cover.** Their shear is exactly `ε`, the
band's zero, and turned it reads `1.0000000000000003e-9` or
`1.000000000000001e-9`, so the extrude door refuses four of the five
before the question is asked. A shear below `ε` (`0.9·ε`, say) would let
them reach it. That moves every row's geometry a little, so all fifty
verdicts would be measured again.

**The other choice** is to keep `h = 1` as built only, and ask the generic
poses off the edge. Those verdicts turn on the last ulp, and off the edge
the poses still read the end faces whole. It drops the pin that an
on-edge pose refuses typed.

### Evidence

The probe and the oracle are commit `3e1ec5d67e` on this branch, reverted
by the next one: the edits to `part_distance.rs` and the row print each
reading under `THIN_PROBE=1`, and `scratch/thin-slab-oracle.py` and
`scratch/thin-slab-summary.py` read the log. Local runs, debug build.

## Repaired (2026-12-22, `embed/thin-slab-trace`): the test row, no kernel code

The EMBED orchestrator took the first choice above, with limits.

**Review tier: single, FULL, letter S**, logged here before any draw: the
change moves expected verdicts, so a reviewer checks that none of them
hides a defect. The review found none, and its findings are taken in
below.

`crates/sweep/tests/a_thin_slabs_end_face_is_read_whole.rs`:
- **The admission is the band's edge.** A slab's height is `AtTheBand` or
  `Past`. Only at the band may a slab refuse, only as a distance read at
  the band (`Sliver`, `BandGap`, `BracketBudget`; never a budget spent),
  and only on `1v1`/`2v1` or `1v1`/`3v1`. Any other verdict but `Embedded`
  is red.
- **Exactly at the band is clear.** The as-built slab stands `K·ε` apart to
  the bit and is pinned `Embedded`: the kernel's comparison is `>=`. DESIGN
  says "more than":
  `design-says-more-than-the-band-where-the-kernel-reads-at-least`.
- **Every slab reaches the question.** The lean is `0.9·ε`.
- **"Turned" is two placements, each named.** Past the band at `f64` the
  slab is extruded in the turned frame. The rest are the finished as-built
  slab turned:
  - at `h = 1`, because the extrude door refuses the turned height at ε
    1e-12 (`9.999999999999998e-12`) at `f64`, and at every ε at
    `Interval`;
  - past the band at `Interval`, because the finish refuses:
    `a-turned-extrusion-one-band-thin-is-refused-orientation-undecided-at-interval`.

  At `f64`, ε 1e-9 and 1e-6, the door does build the turned slab at
  `h = 1`, and a row of its own asks it: `1v1`/`3v1` and the two loose
  pairs refuse as on the turned one.
- **Verdicts are read by type**, and the faces are named by where they
  stand as built. `f64` and `Interval` are two rows.

**The verdicts at the default ε.** Every slab past the band reads
`Embedded`. At `h = 1`, the same for each of the three `f`:

| pose | `f64` was listed | `f64` now | `d/(K·ε) − 1` at `f64`, `1v1`/`3v1` | `Interval` now |
|---|---|---|---|---|
| as built | `Embedded` | `Embedded` | 0 | `Embedded` |
| turned (the finished slab) | `BracketBudget 1v1/2v1` | `BandGap 1v1/3v1` | −8.68e-9 | `BandGap 1v1/3v1` |
| a hundred units out | `Pairs`, `BandGap 1v1/2v1` | `Sliver 1v1/3v1` | −6.28e-7 | `BandGap 1v1/3v1` |
| non-dyadic | `Embedded` | `Embedded` | +5.03e-9 | `BandGap 1v1/3v1` |
| mirrored | `BracketBudget 1v1/2v1` | `BandGap 1v1/3v1` | −9.25e-9 | `BandGap 1v1/3v1` |

The distances are of the bodies the row asks, in exact rationals over
their stored vertices (the review's oracle, re-run). The slab extruded
turned stands within 2.1e-17 of the edge. In closed form each pair stands
at `K·ε`, so each refusal is right: none comes from a loose bound. At
`Interval` every slab was listed as refused at the extrude door.

**The other ε rows have a check of their own**: at every ε, turned and
mirrored, a slab at the band must read `BandGap 1v1/3v1` naming a part.
With the part ask off it reads the caps instead, and is red.

**The loose pairs are pinned as loose**: a cap and the end wall whose far
edge has its feet outside it, `√(K² + 0.81)·ε = 1.00404·K·ε` apart
(`1v1`/`6v1`, `2v1`/`4v1`), asked alone of each mirrored slab. The
bracket's low end must be under the band and its high end nearer the true
distance than the band, so a pair at the band is red there. A pair that
stops on `RunCuts` shows no bracket and is not counted as loose. Three at
`Interval` do, at every run, and are listed by name: `1v1`/`6v1` of `f = 1.1`
at 1e-9 and of `f = 1.002` at 1e-6, and `2v1`/`4v1` of `f = 1.1` at 1e-6.
`Embedded` there is the bound tightened.

**Mutants**, at ε 1e-9 and at 1e-6 alike (local build, not committed; the
first two in the kernel):

| mutant | red |
|---|---|
| the part ask off | both scalars' rows, at the turned slab's part; the row extruded turned |
| `1v1`/`3v1` read at half its distance | both scalars' rows, `(1.002, 1.0)` as built, `Sliver 1v1/3v1`; the row extruded turned |
| the admission widened to every height | `a_refusal_is_admitted_only_at_the_bands_edge`, at `h = 1.01` |
| the loose pin asked of a pair at the band | both scalars' rows, at the loose pin; the row extruded turned |

**Runs.** The file's four rows are green at ε 1e-9, 1e-6 and 1e-12, both
scalars, on main `396052fc6c` merged (PR 9718 in it). Local runs, opt 1.
