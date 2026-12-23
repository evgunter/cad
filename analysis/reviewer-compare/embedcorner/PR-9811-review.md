# Review: lens-1e12 (PR 9811), single review S, full

Frozen head reviewed: `08dda488c9eb14a7ea5f8faa01a269e4b5f340e0` (base `origin/main`; `gate ok` success on it).

**Verdict: APPROVE-WITH-FIXES.** MAJOR 0 · MINOR 4 · NOTE 7.

The refusal is honest, no `Embedded` reading is lost, the row is green at every ε of the ladder, and the
mutant evidence reproduces. The fixes are to the pin's selectivity and to three statements in the docs and
the PR body. None changes a verdict.

How I ran things: a local debug build of `topo`'s `all` on a clone at the head, with a scratch
instrumentation patch (`review/lens-1e12-measurement.patch`, MEASUREMENT ONLY, never applied to the PR):
env-gated prints of every sample of the minted edge's residuals, a `measure` test that prints each pose's
split exit, and env-switched variants (`LENS_MUT=M1`, `LENS_KM=off|narrow|point`). With no switch set the
patched binary gives the head's results. I ran no hosted probe of my own; the implementer's run
51201904703 I checked through the API.

## Claims

| # | claim | result | confidence |
|---|---|---|---|
| 1 | the refusal is honest | **HOLDS** | sure |
| 2 | the pin is narrow | **FALSIFIED in part** (MINOR 1, MINOR 2) | sure |
| 3 | no `Embedded` reading is lost | **HOLDS** | sure |
| 4 | the row is green at the four ε, both scalars | **HOLDS** | sure |
| 5 | the mutant evidence holds | **HOLDS** | sure |
| 6 | the docs are honest | **FALSIFIED in part** (MINOR 3, MINOR 4, NOTE 5) | sure |
| 7 | precedent and fit | **HOLDS in kind, not in strength** (MINOR 2, NOTE 2) | likely |

### 1. Honest: HOLDS (DEMONSTRATED)

Every sample of the minted section edge (wall `1v3` against split plane `4v1`), dumped at ε 1e-9 where all
nine are read:

| pose, `Interval` | residual half-width, samples 0–8 (e-12) | largest centre offset | my own distance check |
|---|---|---|---|
| turned | 0.63 0.47 0.84 0.90 0.68 0.74 **1.178** 1.167 0.63 | 1.6e-16 | ≤ 1.5e-16 |
| mirrored | **1.274** 1.51 1.88 1.65 1.34 2.33 **2.72** 2.23 1.28 | 7.9e-17 | ≤ 6.7e-17 |
| as built | ≤ 0.023 | 3.7e-16 | ≤ 3.3e-16 |
| a hundred units out | ≤ 0.114 | 3.2e-15 | ≤ 3.2e-15 |

"My own distance check" does not use `implicit_residual`: it takes the printed sample point's midpoint and
the printed wall frame and computes its distance from the axis minus the radius in 40-digit decimal
arithmetic. The turned wall's axis is the exact rotation of `z` by 0.7 rad about `(1,2,3)` to the printed
digits, so the surface is the right one. At `f64` the same carrier's residuals are ≤ 1.1e-16 in the turned
and mirrored poses. The carrier is on the wall and only the enclosure is wide. The span's end `t₀` is
`6.96e-13` wide turned (the body says `7.0e-13`) and `1.30e-12` wide mirrored.

### 2. Narrow: FALSIFIED in part

Holds (DEMONSTRATED): M1 reds; variant K's `WitnessSurfaceResidual` reds; a wall-residual-narrowed variant's
`carrier_on_surface_2` on the split plane `4v1` reds (NOTE 3); off the ladder at ε 5e-13 the mirrored pose's
`ParamWinding` refusal reds (NOTE 4). Fails: MINOR 1 (it accepts a residual certified off zero) and
MINOR 2 (it does not require the refusal it is named for).

### 3. No `Embedded` reading lost: HOLDS (DEMONSTRATED)

Each pose's split exit at ε 1e-3, 1e-6, 1e-9, 1e-10, 1e-11, 2e-12, 1.2e-12, 1e-12, 5e-13: at `Interval`
turned and mirrored never build; as built and a hundred units out always build; `f64` builds all four at
every ε. Turned refuses at `split_ring_path_turn` (`[0, 1.665]`) down to 1.2e-12 and on the wall residual
at 1e-12 and below. Mirrored refuses at `split_ring_path_turn` down to 1e-11 and on the wall residual from
**2e-12** down (sample 5, `±2.33e-12` at 2e-12).

### 4. Green: HOLDS (DEMONSTRATED)

Local, both rows, ε unset (which is 1e-9: `DEFAULT_EPS`), 1e-6, 1e-9, 1e-12: 2 passed each. Hosted run
51201904703: `probe (topo, eps 1e-12)` success, on `08dda488c9`, by the API.

### 5. Mutants: HOLDS (DEMONSTRATED; M2 by inspection)

M1 at 1e-12: `at_interval` red with the row's message bit for bit (`lo -1.1783551074099363e-12`), `at_f64`
green. K (samples at point stations, my re-implementation of `…-measure-point`'s one-line switch at the
`Intersection` arm): red, mirrored, `WitnessSurfaceResidual { 1v3 }`, sample 4294967295,
`±1.3416e-12`; turned reaches `split_ring_path_turn`. M2 accepts a superset, so it is green wherever K
reds: not run.

### 6. Docs: FALSIFIED in part. See MINOR 3, MINOR 4, NOTE 5. The CONIC row's status is unchanged (`open`, P2), and `work.py lint` passes.

### 7. Precedent and fit

The pin is of the kind `program.md`'s "or pinned refusing at a named exit" allows, and cites the same
CONIC row as `split_section_rings::the_anchors_interval_loss`. It is weaker than both precedents: each of
them reds when its pinned loss stops happening, and this one does not (MINOR 2). The ruling to pin and not
narrow I found no evidence against: the refusal is honest and neither pose builds at any ε.

## Findings

### MINOR 1 (DEMONSTRATED): the pin accepts a wall residual the kernel has certified off zero

`a_sliver_whose_wall_closes_a_lens_at_one_vertex.rs:186-192`. The match never reads the enclosure. With the
wall residual of the wide samples shifted by `3e-12` at the check (`LENS_KM=off`), the split's refusal is
`SurfaceResidual { 1v3 }`, sample 0, `Enclosure { lo: 2.3677e-12, hi: 3.6321e-12 }`,
`terminal_sliver: true`, `carrier_on_surface_1`: a carrier more than ε off the wall, by the kernel's own
reading. The pin returns `true` for it in both poses and `at_interval` stays **green** at 1e-12. The pin's
doc says the ellipse "is on the wall: every sampled residual is centred within `2e-16` of zero", and the
match holds none of that. A defect on both scalars would still red `at_f64`; one in the `Interval` lane
alone would pass. `terminal_sliver: false` and a `lo` below zero are both in the read string.

### MINOR 2 (DEMONSTRATED): the pin does not require the refusal, so it goes dead in silence

`…:125-127` is an `||`. With the wide wall residuals read at their midpoints (`LENS_KM=narrow`, standing in
for CONIC's narrowing), the turned pose reaches `split_ring_path_turn`, the pin returns `false`, and the
pose passes. Nothing reds for turned when the cause it names is gone. Both precedents red there:
`split_section_rings.rs:1617` (`lost > 0`) and `:1678` ("pinned at ε 1e-12 and the split built"), and
`tongue_rows/rows.rs:1001` ("pinned unbuilt but builds; re-measure the pin"). Here the removal rests on
one sentence in the CONIC row. (The mirrored pose does red under that variant, for another reason: NOTE 3.)

### MINOR 3 (DEMONSTRATED): the PR body's territory line is wrong

The body says `python3 scripts/work.py territory --base origin/main` reports "0 paths in another program's
territory". On the head it prints `crates/topo/tests/a_sliver_whose_wall_closes_a_lens_at_one_vertex.rs:
owned by ciw, green; this branch is embedcorner's … 1 path(s) in another program's territory`. The body's
own option 3 says the file is "of ciw's and green's territory". `program.md` asks that the seam be
announced in the PR, and it is not.

### MINOR 4 (DEMONSTRATED): two measured statements in the docs are off

- CONIC row's new section and the PR body: "As built and a hundred units out, where the axis is exact,
  `t₀` is `2e-14` wide and the residuals `2.3e-14`". True as built (`2.2e-14`, worst `2.33e-14`). A hundred
  units out, `t₀` is `1.12e-13` wide and the residuals reach `±1.14e-13`, five times that. Both are far
  inside the band, so nothing follows but the sentence.
- Pin doc (`…:164`): "a residual sample encloses about `±1.2e-12`". Those are the first samples to refuse
  at 1e-12. The mirrored pose's samples run to `±2.72e-12` (sample 6), so its refusal starts at ε about
  2.7e-12 (shown at 2e-12), not just past 1e-12. The CONIC row and body give the mirrored figure only as
  "sample 0, `±1.274e-12`".

### NOTES

1. (BY-INSPECTION, sure) `read.contains("cause: Indeterminate {")` cannot fail once the prefix matches:
   `CertifyError::Escalated.cause` is the struct `geom_core::Indeterminate` (`certify.rs:798`), so the
   words are its type name. The body and the dispatch read it as a cause among several.
2. (DEMONSTRATED) `ε < 1e-9` is about 370 times looser than the onset I measured (2.7e-12); the precedents
   say `== 1e-12`. On the CI ladder the two are the same. The bound does one useful thing the body does not
   credit it with: a width grown past 1e-9 would refuse at the 1e-9 leg, where the pin is off, and red.
3. (DEMONSTRATED) The body says no kernel variant produces a `SurfaceResidual` on another surface in these
   poses. `LENS_KM=narrow` does: the mirrored pose then refuses `SurfaceResidual { 4v1 }`, sample 2,
   `±1.0246e-12`, `carrier_on_surface_2`, and the pin reds it. So the wall-key part of the match is not
   dead, and the mirrored pose has a second width past the band, on the split plane, which neither the
   pin's doc nor the CONIC row names. It comes from the same wide parameter, so the removal condition as
   written ("the mirrored one needs the parameter read narrowed too") stands.
4. (DEMONSTRATED) At ε 5e-13, off the ladder, the mirrored pose refuses `ParamWinding` (`±6.89e-13`) and
   the row would be red. Recorded, not asked for.
5. (BY-INSPECTION, sure) The CONIC row's new heading reads "the lens sliver's section edge off the wall at
   1e-12". The section under it shows the edge is on the wall.
6. (DEMONSTRATED) The three `embedcorner/lens-1e12-measure*` branches are still on origin
   (`e49518da92`, `fb5c44510c`, `58d5533e22`), as the body says they would be.
7. (BY-INSPECTION) I verified `t₀`'s width and the residuals of the width table; its frame, `ξ` and anchor
   rows I did not re-measure.

## Corrections to the dispatch

- Claim 7 says `tongue_rows` pins "the same CONIC row's loss". It does not cite that row
  (`rg an-arc-held crates/topo/src/tongue_rows` is empty), and the PR body's sweep calls its mirrored hinge
  "a plane-section edge, not an arc-held conic". Only `the_anchors_interval_loss` is the same row's.
- Claim 2 lists "cause Indeterminate" as a narrowing. It is not one (NOTE 1).
- Claim 4's "default ε, 1e-6, 1e-9 and 1e-12" is three values: the default is 1e-9.
- Claim 1's "±1.27e-12 mirrored" is the first refused sample, not the pose's width (MINOR 4).

## Style

Exercised: Q1 (prose and constants grep over the file and the two precedents), Q2, Q3, Q5, Q6, Q7, Q8 (the
whole test file, end to end). Q4 not exercised beyond the CONIC row: the diff removes no premise.

- **Q1, likely.** `…lens….rs:176` and `sweep/tests/split_section_rings.rs:1549` are two matchers for one
  CONIC row's 1e-12 `Interval` loss with different vocabularies: `eps < 1e-9` against `eps == 1e-12`,
  `starts_with` a prefix against three `contains`, no enclosure against exact bits, "width" against
  "loss"; `tongue_rows/rows.rs:968` is a third spelling of "at ε 1e-12" (`(e/eps − 1).abs() < 1e-9`).
  Other `sweep` rows the body lists as pinning `carrier_on_surface_*` at the tightest ε are where I would
  look for a fourth.
- **Q3, sure.** The acceptance gets easier as the enclosure degrades (any width, any centre, below 1e-9)
  and cannot red when the loss it names ends. MINOR 1 and MINOR 2.
- **Q2 / Q6, sure.** `…:153-175`: 23 lines of doc for 17 of code, carrying four measurements (`2e-16`,
  "about ten times", `±1.2e-12`, "neither pose builds at any ε") that nothing computes with or re-takes,
  and no reason at the claim site why they are unguarded. The removal instruction is "kept in step by
  hand" between this doc and the CONIC row.
- **Q5, likely.** `…:210-231` and the test's name say the row "reads it in every pose"; at `Interval` two
  of four poses are never read, and below 1e-9 they now stop one step earlier. Older than this PR, but the
  PR adds to it.
- **Q7, unsure.** The match is on a `Debug` string where the same file matches the verdict structurally
  (`…:253-259`). I would match the typed error (`cause.terminal_sliver`, `cause.margin`,
  `cause.predicate`) if those types can be named from a test; I did not check that they can.
- **Q7, likely.** The pose is told apart by `p.what.contains("turned")` on a display string (`…:124`), and
  the new helper inherits it. A pose flag on `Posed` would say it. Older than this PR.
- **Q8, likely.** `…:109-115` (`sliver`'s doc) now describes two refusal exits in one sentence with a
  nested "or, below ε, earlier, on"; it reads as accreted. The file is otherwise coherent at 279 lines.
- **Q1 (the body's sweep), unsure.** Its blind spot, a 1e-12 refusal hidden behind an earlier pose's
  panic, was checked for this file only. I did not sweep the other `at_interval` pose loops in
  `topo/tests`; any loop that asserts inside `for p in every_pose` has the same shape.

## Time

Total wall clock about 25 min. Build slot wait: none (slot free each time). Building: about 6 min (one
seeded build 3m23s, two instrumentation rebuilds 1m13s and 1m00s). Waiting on CI: none.
