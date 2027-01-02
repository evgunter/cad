# The tessellation budget — measuring over-tessellation (issue #320)

**Status: measurement complete; the SPAN half is FIXED (TESS-SPAN,
merged as #594; its binding spec was deleted with the other
closed-unit artifacts), and the SPLIT half is FIXED (TESS-SPLIT):
the shipped point selection is now the cell minimizer on the same
certified ellipse under the ratified A = 16 first-fundamental-form
aspect cap (`mesh::nurbs_cert::ASPECT_CAP` and
`NurbsFaceBound::split_steps` are the statement of record), with
the trimmed lane triangulating over the face's lattice metric — the
post-fix split ratio reads ~1.0 at constraint-inactive cells and
the CSV's `cap_bands` column says where the cap bound the rest
(`snap_bands` always reads 0).** #320 asked whether the NURBS-wall grid
sizing is "honestly tight … or systematically over-conservative", and
asked for measurement first. This document is that measurement, the
instrument that produced it, and what the numbers said a fix would
have to do — kept as the pre-fix record. Since TESS-SPAN the shipped
schedule sizes each knot-span cell from its own certified bound, so
the `span` factor below is REALIZED and the meter's columns were
re-derived ("The columns after TESS-SPAN", below); since TESS-SPLIT
the split factor is realized too, under the ratified aspect policy
below.

## The instrument

Four pieces, each usable on its own:

| piece | what it is |
|---|---|
| `mesh::budget` | The per-face MEASUREMENTS, taken inside the kernel behind the crate's `budget` feature — and only what nothing downstream can recover: the trim box, the cells the schedule built, the certified bounds the sizing read, the worst per-triangle certificate, and (armed for it) the sampled deviation. One hand-off per NURBS face. No schema, no arithmetic, no assertion. |
| `tools/tess-meter` | Everything downstream of the measurements: the counterfactual schedules, the split optimizer, the row for every face (a planar cap's chart and triangle count are in the body and the mesh, so the meter is not asked to report them), and the CSV. Outside the kernel workspace, because a change to how the numbers are READ must not reach the lane that produces them. |
| `mesh::nurbs_cert::nurbs_cell_bounds` | The certificate assembly reported PER KNOT-SPAN CELL instead of maxed over the patch. A second path, deliberately, so the shipped bound stays bit-identical. Its honesty is falsified cell by cell against densely sampled true second partials. |
| `demo-tour tess-budget` → `tools/tess-lint` | The sweep (every tour scene, one CSV) and the consumer (report + regression gate). Same two-halves shape as the K-telemetry sweep and `k-lint`. |

```sh
scripts/tess_budget_sweep.sh /tmp/b.csv        # add --sizing-only to skip resampling
cd tools/tess-lint && cargo run -- /tmp/b.csv --top 20
# gate against the committed sweep:
cargo run -- /tmp/b.csv --baseline ../../docs/tess-budget-data/tess-budget-baseline.csv
```

## Gating

The meter is **opt-in** (`mesh`'s `budget` feature, forwarded through
`pncad` to `demos/tour`), and it is gated at the MODULE boundary, not
at the call sites: with the feature off, `budget::armed()` is a
constant `false` and every recording branch in `tessellate` and
`trimmed` folds away, so a shipped kernel carries no telemetry state.
The tessellation lane itself has no `#[cfg]` in it — the call sites are
shared and only the module behind them changes, which is what keeps the
two configurations from drifting. `arm`/`take` exist ONLY in the armed
half, so a build without the feature fails to compile the sweep rather
than writing an empty CSV.

The MEASUREMENT TYPES (`FaceMeasure`, `CellMeasure`) are public either
way: they are the contract with `tools/tess-meter`, which reads them
without needing the instrument compiled in, and they are data. What the
feature gates is the instrument — `Mode`, `arm`, `take`, the
thread-local, and the recording the lane does between them.

The default `cargo test` therefore exercises the inert half; the armed
half has its own CI row (`cargo test -p mesh --features budget`), run on
every PR that builds `mesh` and every night. The sweep and the
`tools/tess-lint` gate against the committed baseline run in the
nightly's `k-lint (release-budget)` row. **No `assert!` in `mesh` is
reachable only under a feature**, so no build flag can add a panic to
the tessellation path (which is not the claim that the path cannot
panic).
That row also carries the
per-triangle certificate falsifier
(`probe_review::z1_per_triangle_certificate_falsification`), which
drives the deviation pass at 12 samples per edge and asserts on
`worst_ratio`. **The assertion is in the suite, not in the lane**: the
kernel reduces the samples to the largest `|S − Π| / (cert + ε)` any
sample on any triangle of the face reached, which is the per-triangle
claim as one number, so no build of the kernel can turn
`tessellate`'s typed-error contract into a panic.

The sweep resamples `|S − Π|` on every emitted triangle unless
`--sizing-only` is passed; without that pass it costs one tessellation
per scene and nothing else, because the sizing columns are read off
sizing the lane already performed. Both run in ~4 s over the whole tour
in release.

The committed baseline is `docs/tess-budget-data/tess-budget-baseline.csv`
(WITH the resampling pass). Its first line is a
`# tess-budget-cut: <commit> <date>` record of the tree it was swept
from, written by `scripts/tess_budget_cut.sh` (which
`tess_budget_sweep.sh` calls, and which derives the commit rather than
taking one); `tools/tess-lint` prints it beside every verdict and
needs it to date an uncovered scene. Its row count is the file's own
and grows with the tour, and every re-cut is an ordinary commit under
"Re-cutting the baseline" below, so **no count over this file is
written into this document as a CURRENT reading** — what it says today
is one command and one test, both cited under "The census today".

**Three passages do carry counts over this file, and all three are
FROZEN**, labelled at their own sites: the pre-fix block under "The
finding", which reads a tree that no longer exists; the comparison
that reads that block against the committed baseline, in the same
section, which is a reading of one NAMED past cut and of no other;
and the M9-5 measurement under "Re-cutting the baseline", which is the
size of one past event. None is re-taken and none may be. The rule
above is about live readings; a dated record that got re-taken would
stop being the thing it records.

**It is NOT the cut this document's measurement was taken from, and
its numbers are not the ones quoted below.** "What the four numbers
meant", "The finding" and the four numbered sections after it are all
the pre-fix sweep, in that tree's column vocabulary — one contiguous
run, with "The census today" immediately before it as the only live
reading in the document. Taken
before TESS-SPAN and TESS-SPLIT shipped, against the whole-patch
schedule of the time, with the total-slack figures from that same cut.
The tree it was swept from no longer exists and no committed artefact
holds its numbers, so those figures are history and are not
re-derivable from anything — which is exactly why they are still
literals here while the live census is not. Read the committed file as
the gate's reference point and the figures below as the pre-fix record
they are labelled as; the block itself says which of its column names
have since moved. CI runs the
sweep `--sizing-only` and gates on REGRESSION against it; what the
rules ARE is rostered in `tools/tess-lint`'s module docs and nowhere
else, this document included.

What the gate READS is the part worth stating here, because it is what
makes `--sizing-only` sound: triangle counts, the sizing columns, and
the identity columns its per-face join checks itself against — chart,
trim box and the whole-patch divisions (`tess_lint::IDENTITY_COLUMNS`).
Whether a row carries the sizing block is not among them: `parse`
refuses a row whose block disagrees with its chart, so block presence
never reaches the join. (It read *"triangle counts and the sizing columns
only"* here until this edit. That has been false since the join gained
its precondition, and every added rule made it more so.) It never
reads `worst_dev` or `dev_samples`, which is why the resampling pass
is a cost the gate has no use for, and why re-cutting the baseline
drops the flag.

## The columns after TESS-SPAN

TESS-SPAN moved the shipped schedule onto the per-cell sizing this
document measured, which would have blinded a meter whose "shipped
grid" column was defined as the whole-patch product. The CSV was
re-derived (spec D-4) so BOTH regression kinds stay visible:

* `grid_cells` — the grid the lane ACTUALLY built (per-cell), read off
  the sizing hand-off. The gate's numerator.
* `patch_cells` (with `nu`, `nv`, `muu`, `muv`, `mvv`) — the retired
  whole-patch-sup schedule, recomputed by the meter as a
  COUNTERFACTUAL. `patch_cells / grid_cells` is the **held** span
  gain; a silent revert to whole-patch sizing multiplies `grid_cells`
  by it, which fires the triangle gate and the slack gate both.
* `span_cells` — **removed.** It was identically `grid_cells` (the
  same `band_schedule` sum, `Σ nuc·nvc`), so the **agreement** ratio
  built on it was 1.00 by arithmetic rather than by check, and neither
  of its two numbers counted a realised candidate. It is gone rather
  than re-derived — see "Why there is no realisation column", below.
* `name` — the face's durable name, where the sweep could reach one:
  `editor_core::StableName` (N1) rendered through its ratified
  structural serialization with `,` swapped for `;` so the token is one
  CSV field. It is EMPTY on every face whose scene was not built from
  an evaluated document, which is most of the tour — the tour holds
  `Body`s, and only the scenes that still hold the evaluation when they
  hand the body over can name their faces. Empty is the honest answer
  there, not a gap: nothing joins on this column yet, and the ordinal
  is still the join key. **Whether its coverage reaches the case a
  join would fix is a reading of the committed file, and the census
  takes it in two places rather than this document restating either.**
  `these_scenes_carry_both_a_sized_row_and_a_name` names the scenes
  carrying both a sized row and a name;
  `the_name_column_separates_these_pairs` names the same-shape pairs a
  name tells apart where no identity column does, which is the condition under which `C15` becomes dischargeable for a
  pair. Both are in `tools/tess-lint/tests/baseline_census.rs`, both
  were written as disjointness claims, and both are POSITIVE today —
  so the coverage this column adds has reached the rows the per-face
  join defect lives on, on the scenes those two tests name.
* `opt_cells`, `span_opt_cells` — as before (cheapest split under the
  whole-patch bound / per cell). `grid_cells / span_opt_cells` is the
  gate's per-face recoverable-slack ratio, now carrying the split
  factor PLUS the banding forfeit, summed.

What guards `band_schedule` itself: (i) the per-triangle certificate —
`NurbsCellGrid::cert` reads the raw per-cell bounds independent of the
schedule, so an undersizing bug ends in refinement then a typed
refusal, and is falsified per-triangle under the `budget` feature's
deviation mode; (ii) this gate's growth rules against the committed
baseline; (iii) the committed render cells. **The stated blind spot: a
schedule bug that makes the grid COARSER while still certifying is
invisible to a growth-only gate** — accepted because the certificate
is the guarantee, and recorded here so the gate is not read as more
than it is.

## Why there is no realisation column

The removed column was described as verifying the lane's REALISATION
of the schedule — candidate generation, dedup, counting. It never did.
The question the removal answers is not "how do we make that number
real" but "is a realisation check worth having", and the answer is no,
for four reasons that are about the check rather than about its cost:

1. **A realisation ratio cannot see the blind spot named above.** That
   blind spot is a SCHEDULE bug. A realisation ratio divides what the
   lane built by what the schedule asked for, so a wrong schedule
   moves both sides together and the ratio stays where it was. The
   paragraph above is not the specification for such a check; it is
   the reason the check is not the guard, and it already names the
   three things that are.

2. **Both directions of a genuine realisation failure are watched by
   instruments that read the mesh rather than a predicted count — one
   of them exactly, the other approximately.** Realise the grid
   COARSER than the schedule asked and the triangles are larger than
   the cell bound admits, so the per-triangle certificate — computed
   from the realised triangle's own uv extents, per triangle, with no
   tolerance — refuses. That direction is caught exactly. Realise it
   DENSER (a dedup that stops deduping, a band emitted twice) and the
   triangle count grows, which is the gate's first rule — but that
   rule is a SCENE TOTAL at `GROWTH_TOLERANCE`, so a densification
   worth less than 5% of a whole scene's triangles passes it, and the
   slack rule cannot help because its numerator `grid_cells` is the
   schedule's own sum and never sees realisation. The dense direction
   is therefore bounded rather than caught. A realisation ratio would
   not close that gap either — see 3, which is why its tolerance
   could not be set any tighter than this one.

3. **The ratio would have no principled target, so its tolerance
   could only be read off the baseline.** `per_cell_candidates` states
   the mismatch itself: a shared cut line carries the union of BOTH
   adjacent bands' column points, candidates outside the trim box are
   dropped, and the end columns of each band are excluded. A realised
   point count is therefore a function of band structure and trim box
   that equals neither `Σ nuc·nvc` nor any other stated value. Any
   tolerance on it would have to be widened until today's sweep went
   green — which is the objection this document already makes to
   absolute thresholds, one level down.

4. **Nothing consumed it.** The gate reads triangle counts and
   `grid_cells / span_opt_cells`; the agreement ratio reached one
   printed figure and one report column and decided nothing.

**The third option, named so the rejection is on the record: keep a
realisation column with an honest name and NO assertion, as a reported
number.** Since the old column was a literal duplicate of
`grid_cells`, that option is not "keep it" but "build a new one" — and
4 says nothing wanted the number while 2 says the realised total is
already reported, as `triangles`, from the mesh rather than from a
count of candidates. A second reported number that nothing reads and
that duplicates an existing one in a different unit is what was just
removed.

`grid_cells` remains and is still the schedule's own sum; what it is
is stated where it is declared. The report prints `held / split /
total`. **The gate's rules are rostered in one place —
`tools/tess-lint`'s module docs — and this document does not keep a
second copy.** A roster restated here is a roster that drifts: read it
there, where the rules and the code that runs them cannot disagree.

## The census today

What the committed baseline says NOW is not written here, in either
direction. One command prints it:

```sh
cd tools/tess-lint && cargo run -- ../../docs/tess-budget-data/tess-budget-baseline.csv
```

— faces, triangles, the Hessian-sized faces and their two shares, and
the four grid-cell totals, each on its own line under its own column
name (`grid_cells`, `patch_cells`, `opt_cells`, `span_opt_cells`) with
the held and recoverable factors printed as their formulas, every one
of them folded through the same `SceneTotals` the gate uses.

**The command and the test are not the same census, and it is worth
knowing which covers what.** The executable home is
`the_committed_baseline_sizes_this_much`, in
`tools/tess-lint/tests/baseline_census.rs`, which reads the same
committed file on each `cargo test` and fails naming what a re-cut
moved. It asserts the sweep's triangles and NURBS triangles, all four
cell sums and the two factors, every one of which the command prints
too. The command prints MORE: the face counts, the two percentages,
and the constraint-activity line, which neither census asserts.

**The two percentages come from different censuses, and that is the
part worth getting right.** `% of the mesh` is NURBS triangles against
total triangles, and both are asserted in the sizing census itself —
it is a quotient of two of the figures above. `% of faces` is sized
faces against all faces, and neither operand is there; that pair is
the face-identity census's (rows, sized rows, the scenes holding
them), which sits in the same file. So what separates the command from
the tests is not which quantities they cover but what each DOES with
them — the command is a reading you ask for, the two censuses together
are a guard that runs unasked. A census has one home and every other site
points at it; this document is one of the sites, and the block below
is not a second copy of that census — it is a different measurement
of a different tree.

## What the four numbers meant (pre-fix record)

**Pre-fix vocabulary.** `uniform_cells` and `span_cells` are the #547
tree's column names, not this tree's — the first is today's
`patch_cells` under a different point selection and the second was
removed. The table under "The finding", below, is the decoder; read it
first if these names are why you are here.

All four are ratios of GRID CELL COUNTS over the same trim box with the
same `ceil` discipline, so they compare directly.

The per-triangle certificate is `Q/4` with
`Q = muu·a_u² + 2·muv·a_u·a_v + mvv·a_v²`, and the lane budgets a
triangle at two grid cells per axis, so a grid `(h_u, h_v)` is legal
exactly when

```
muu·h_u² + 2·muv·h_u·h_v + mvv·h_v²  ≤  δ_s .
```

That is the interior of an ellipse in `(h_u, h_v)`. Every "cheaper"
grid counted below is a point of that same region — nothing here is
achieved by weakening a certificate.

* **split** = `uniform_cells / opt_cells`. The shipped schedule reaches
  the region through the decoupling `2·a_u·a_v ≤ a_u² + a_v²`, which
  lands on a particular point of it, not the cheapest one.
* **span** = `uniform_cells / span_cells`. The shipped grid against one
  sized per knot-span cell from that cell's own certified bound —
  #320's own hypothesis, metered.
* **both** = `uniform_cells / span_opt_cells`. Not the product.
* **total** = triangles against `triangles · worst_dev / δ`, summed
  over the faces the sweep resampled: the deviation budget that went
  unspent. The softest number of the four — `worst_dev` is a SAMPLED
  sup (so it under-reports deviation and over-reports slack) and the
  `deviation ~ h²` scaling is a first-order extrapolation.

## The finding (the pre-fix sweep, #547)

**Neither this block nor "What the four numbers meant" above it is a
reading of the committed baseline, and neither may be re-derived from
one.** Both are the #547 measurement, taken before TESS-SPAN and
TESS-SPLIT shipped and in the vocabulary of that tree; the difference
between them and the census above is those two fixes landing, which is
what this document exists to record.

**The tell, and exactly what it proves. It is a comparison between two
NAMED cuts, and it is frozen as one.** Its second operand is the
baseline at **cut `3f55f361b22e`** (2026-09-08), whose sized rows were
still this block's 64 faces; every figure below that is not the
block's own is that cut's.

**How to re-sum it, because the cut's name is not where its rows
live.** A `# tess-budget-cut:` line names the tree the sweep READ, so
the baseline committed AT `3f55f361b22e` is the PREVIOUS one — it
predates the `name` column and carries `opt_cells` 94,154 and
`span_opt_cells` 44,446, the pre-retune pair. The rows this passage
reads were committed at `715977e6a`, and

```sh
git show 715977e6a:docs/tess-budget-data/tess-budget-baseline.csv
```

is what to sum: 1353 rows, 64 of them sized. Follow the cut's own SHA
instead and the check fails against the wrong file.

It is not re-taken against the baseline as it stands: the corpus has
grown sized faces since that cut's 64, so a comparison against today's
columns would carry that growth as well as the two fixes, and separate
nothing. How many there are now is the census's, under "The census
today", and is deliberately not written here.

At that cut, the two columns that are pure OPTIMA over the certified
ellipse, `opt_cells` and `span_opt_cells`, read within 2.2% and 0.7%
of the figures below (93,066 against 95,090; 44,162 against 44,457),
while the two that describe a shipped schedule moved by about 3.4x.
The optima are schedule-independent, so a change of sizing rule moves
only the schedule columns. Corpus growth or a certificate change moves
the optima as well (`a4eb03ae`, CERT-10, moved four faces' bounds and
shifted both the optima and the built grid), and so does the meter's
own resolution, since a finer split scan lowers an optimum column
without a face moving. Two optima within a few percent therefore say
that the 64 faces and their certificates are still the block's, and
that what moved was a sizing rule.

That comparison does not say which sizing rule moved, since a re-cut
after a schedule change and the change itself are one event. The
merges do: TESS-SPLIT (PR #951) took the tour's NURBS cells from
163,182 to 46,102, and 46,102 is what the committed file reads from
that cut on.

**The premise under the tell is what expired, and it is why the
comparison is pinned rather than re-taken**: the committed file's
sized rows are no longer those 64 faces. The two optima columns would
still be schedule-independent over one corpus; they are no longer over
the same corpus as the block.

**Two of the block's column names have since moved, and that is what
mis-reads it.** The block predates the columns it gets read against.
`tess_meter`'s field docs are the definitions of record for every
column named here:

| the block's phrase | the column then | the column now |
|---|---|---|
| `grid cells used` | `uniform_cells` — the shipped whole-patch-sup grid, at the AM-GM point | `patch_cells`, a counterfactual — the same whole-patch bound at TODAY'S point selection. **Not a rename** (below). `grid_cells` now names the shipped PER-CELL grid |
| `at the cheapest split` | `opt_cells` | `opt_cells`, unchanged |
| `sized per knot-span cell` | `span_cells` | REMOVED — it was identically `grid_cells` ("The columns after TESS-SPAN") |
| `with both` | `span_opt_cells` | `span_opt_cells`, unchanged |

**`uniform_cells` → `patch_cells` is a SUBSTITUTION, not a rename, and
the substitution is the whole of that column's move.** `patch_cells` is
`nu · nv`, and `nu`/`nv` are computed through the SHIPPED point
selection (`FaceMeasure::patch_steps` — since TESS-SPLIT the
aspect-capped cell minimizer) applied to the whole-patch bound, so the
column keeps meaning *"what per-cell sizing saves"* as the selection
moves. `uniform_cells` was the same bound at the AM-GM decoupled point.
At the cut above — same 64 faces, same trim boxes, and the same
whole-patch bounds bar CERT-10's four — 390,100 →
110,811 is **3.52x**, and it is the inner selection rule changing, not
the shipped grid getting smaller. It reads as the same selection change
measured against the optimum: `uniform_cells / opt_cells` was 4.10x in
the block, `patch_cells / opt_cells` 1.19x at that cut.

The genuine shipped-grid move is the other row — 154,129 `sized per
knot-span cell` against that cut's `grid_cells` 46,019, **3.35x** — and
it decomposes exactly: per-cell sizing sat 3.47x above the per-cell
optimum under the AM-GM split (154,129 / 44,457) and 1.042x above it
at that cut (46,019 / 44,162), and 3.47 / 1.042 = 3.33 against the
3.35 the two grids give directly. **The 0.7% residual is the two
DENOMINATORS, not the schedule**: the two readings measure the
per-cell optimum with different scans, and the decomposition is exact
only where they agree.
That closing of the recoverable factor is TESS-SPLIT, on the schedule
the lane actually ships.

**Both moves are ~3.4x, and the two are separate events measured on
separate columns.** A single "3–8x" over the pair is the mis-pairing
this section exists to refute: the 8.5x is 390,100 / 46,019, the
pre-fix whole-patch numerator over the later cut's per-cell
denominator, which is two column definitions apart and describes no
schedule that ever shipped.

**"The cheapest split" names two different columns in this tree and
the qualifier is the whole of the difference**: `opt_cells` is the
cheapest split under the WHOLE-PATCH bound, which is what the block's
`at the cheapest split` line means, while `span_opt_cells` is per-cell
sizing AND the cheapest split in each cell — the block's `with both`
line. `tess_meter`'s field docs are the definitions of record for
both. **Where to settle it on any given tree**: the command above
prints the two under their own column names, on adjacent lines, so a
phrase in an older document is resolved by reading the report rather
than by trusting a transcription of one.

Over the whole tour, each body at the δ the tour renders it at:

```
1025 faces, 1,149,528 triangles
  64 NURBS faces (6.2% of faces) carry 782,104 triangles (68.0% of the mesh)
  390,100 grid cells used
   95,090 at the cheapest split      (4.1x)
  154,129 sized per knot-span cell   (2.5x)
   44,457 with both                  (8.8x)
```

| scene | tris | split | span | both | total |
|---|---|---|---|---|---|
| lily/lily_leaf_a | 261,780 | 4.8x | 3.8x | **17.0x** | 26.8x |
| lily/lily_sepal_a | 101,102 | 4.2x | 3.2x | 12.0x | 30.6x |
| lily/lily_sepal_c | 100,106 | 4.1x | 3.2x | 12.0x | 25.7x |
| lily/lily_sepal_b | 99,592 | 4.1x | 3.2x | 11.8x | 27.7x |
| twisted_duct | 71,002 | 4.4x | 1.8x | 7.5x | 36.1x |
| s_duct | 43,196 | 4.6x | 1.6x | 6.1x | 42.5x |
| nonuniform_loft | 23,372 | 1.6x | 1.0x | 1.6x | 18.7x |
| loft_prism | 13,144 | 1.6x | 1.0x | 1.6x | 18.2x |
| lily/lily_leaf_b | 976 | 4.0x | 0.9x | 3.8x | 36.3x |
| lily/lily_leaf_c | 826 | 4.0x | 1.0x | 3.7x | 38.6x |

**Yes, measurably — and the dominant cause is not the one #320
guessed.**

### 1. (pre-fix) The u/v split, not the leaf, is the biggest single factor (~4x, everywhere)

`split` is ~4x on essentially every NURBS wall in the tour, including
the swept blades `leaf_b` and `leaf_c` that #320 held up as the
well-behaved siblings. It is not a property of the lofted leaf; it is a
property of the schedule.

The leaf's walls are **degree 1 in u** — ruled — so `muu = 3.8e-162`
(rounding dust for an exact zero), with `muv ≈ 0.4 … 3.0` and
`mvv ≈ 16 … 51`. The constraint degenerates to
`2·muv·h_u·h_v + mvv·h_v² ≤ δ_s`, a hyperbola whose cheapest point puts
`h_u` at the whole extent — ONE division across the flat direction —
and spends everything on `v`. The AM-GM decoupling instead charges the
cross term `muv` to BOTH directions, and so divides a ruled surface
70–78 ways across the direction it is straight in.

### 2. (pre-fix) The whole-patch sup is real, and secondary (~3.8x on the leaf)

`span` is 3.8x on `leaf_a` and 3.2x on the sepals, against 0.9–1.0x on
the swept blades — exactly the shape #320 predicted, on exactly the
faces it predicted it for. The leaf's 14 knot-span cells differ enough
that sizing the whole patch from its worst one costs nearly 4x. On a
uniform wall it costs nothing (and can cost a few percent, since a
per-cell grid pays a `ceil` per cell — `leaf_b`'s 0.9x is that, and it
is reported rather than clipped to 1).

### 3. (pre-fix) Together: the leaf's 261,780 triangles project to ~15,400

`both` is 17.0x on `leaf_a` — 130,177 grid cells against 7,659, all of
them certified by the same per-triangle bound. Its swept siblings sit
at ~900 triangles, so this does not close the gap #320 opens with;
`leaf_a` is a genuinely larger and more curved surface than
`leaf_b`/`leaf_c`, and the residue after sizing is real geometry.

### 4. (pre-fix) Beyond sizing, ~1.5x more sits in the certificate itself

Per leaf wall, the deviation side decomposes as
`δ/worst_cert · worst_cert/worst_dev`: budget slack 11.3–13.7x,
certificate slack 2.1–3.1x, total 24–36x. The `both` factor (17x)
recovers most but not all of that: the remainder is the Hessian bound
sitting above the deviation actually attained, which is what a bound
does. Chasing it means a tighter certificate, not a better schedule.

## What a fix has to deal with

Nothing here is a patch waiting to be applied. Three things a sizing
change must answer, all visible in the measurement:

1. **Anisotropy.** The cheapest split is a STRIP: `70 × 328` becomes
   `1 × 4905` on `leaf_a` face 2, a parameter aspect near 5·10³. The
   certificate does not object and nothing downstream has been asked.
   `opt_cells` is therefore an upper bound on what an aspect-respecting
   schedule would recover, and capping aspect honestly needs the
   surface's first fundamental form — parameter aspect is not 3-D
   aspect. The `span` factor has no such caveat.
2. **The chord pass shares these steps.** `nurbs_cert`'s grid steps
   also bound the boundary chord schedule of every adjacent edge (the
   adjacent-face tightening in `chords`), so a schedule change is not
   local to the grid. A chord is held to the steps of the rows of cells
   that it runs beside (`NurbsCellGrid::row_steps`), and not to the whole
   patch's.
3. **A per-cell schedule needs its grid lines on the cell boundaries.**
   That is what makes each triangle's certificate the certificate of
   the cell it is in. The cells are half-open — a knot is where a C¹
   surface's second derivative jumps — and the shared boundary is
   measure-zero, which the Taylor remainder already tolerates; it is
   the same fact the whole-patch assembly rests on at its own interior
   knots. That fact also certifies a triangle across a cut on the cells
   it covers, so the shipped schedule needs no line there: it lays one
   where that saves nodes, and always on a crease
   (`NurbsCellGrid::band_schedule`).

## Re-cutting the baseline

The gate compares differences, never absolute slack. The absolute
factors above are large and known; a threshold set above them would
certify nothing, and a threshold set below them could only be satisfied
by coarsening a demo's δ or simplifying its geometry — which destroys
the measurement this whole lane exists to keep.

When a growth is intended, re-cut:

```sh
scripts/tess_budget_sweep.sh docs/tess-budget-data/tess-budget-baseline.csv
```

and say WHY in the commit. A `vanished` finding is never re-baselined
without reading it first: a scene the sweep stopped covering improves
every total it used to appear in.

**A re-cut that moves what the censuses assert fails them, and that is
the alarm working — but they do not assert everything a re-cut moves.**
`tools/tess-lint/tests/baseline_census.rs` holds both — the
face-identity census and `the_committed_baseline_sizes_this_much` (the
sizing census) — and each reads the committed file and names what
moved. Between them they pin the row and sized-row counts, the scenes
carrying a sized face, the indistinguishable-pair structure, the chart
and trim box of every sized row, the sweep's triangles and NURBS
triangles, the four cell sums and the two factors. **What neither
reads is every other column**: `cells`, `bands`, `cap_bands`,
`snap_bands`, `realized_aspect`, `worst_cert`, `worst_dev`,
`dev_samples`, and the per-face
`nu`/`nv`/`muu`/`muv`/`mvv`/`mu1`/`mv1` values (`nu`/`nv` are read only
for whether they separate rows, never for what they are). A re-sweep
that moves those alone passes both censuses silently — `79420738f`
records exactly such a move, four `nonuniform_loft` rows shifting in
their last ulps, and it was caught by a human reading the diff, not by
a test.
Neither number is a target to preserve: read the new one, decide whether
the new corpus is what you meant, and write it in with the re-cut. They
exist so that no prose can go on describing a file it no longer
describes, over the figures prose actually quotes. A `cargo test`
failure is cheap; a number nothing can check is what put three
successive readers on the block above, each re-deriving the same
disagreement and none of them able to see that it was the fix rather
than the drift.

**An `uncovered` scene FAILS the gate, and the PR that grows the
corpus is the PR that folds it.** (One rule, described here for its
RECOURSE, as the two paragraphs above describe theirs. The roster of
rules stays in `tools/tess-lint`'s module docs.) A scene the fresh sweep has and the
baseline does not is a scene the gate never looked at: swept, measured,
printed and compared against nothing, with the verdict staying green
because there was nothing to compare it to. That is the decay #1038
named, and the ruling is that growth pays for itself — the same
panic-on-move discipline the rest of this tree runs on, one instrument
over. The genuinely NEW scene and the scene the baseline was already
outgrown by are one case here: same recourse, same PR, no way for the
gate to tell them apart at the moment it fires. Re-run the sweep into
the baseline, check the diff is ADDITIVE (a row that MOVED is a
separate finding this one was hiding — read it, do not fold it), and
commit the baseline with the scene. Well-behaved scene PRs already do
this voluntarily; at current churn the rule fires on the two or three
a week that do not.

**What the cut record adds is the reading, not the verdict.** The
baseline's `# tess-budget-cut:` line names the tree it was swept from,
so a scene absent from it can be dated: added after that cut, it has
been uncovered for one PR; older than it, it has been outside the gate
ever since and the next paragraph is about it. Before the record
existed those two were one undifferentiated "absent", which is how
five scenes sat outside the gate for weeks while it reported clean.
`scripts/tess_budget_cut.sh` derives the commit — the last commit to
write the file when the file is tracked and unmodified, the swept HEAD
(marked `-dirty` over uncommitted changes) otherwise — so the record is
never a typed value, and a sweep taken outside a git checkout records
none and says so rather than pretending.

**A re-keyed face is read before it is re-cut, and for the same
reason.** The per-face join is by ORDINAL. The CSV also carries a
`name` column — the face's durable derivation-path name, on the scenes
the sweep can reach an evaluation for — but no rule keys on it yet,
and it is empty on every row a re-key could be manufactured out of
(above), so `tess-lint` checks at each ordinal that both sides
describe one face (chart, trim box and whole-patch divisions; a row
whose sizing block disagrees with its chart is refused at the parse
instead) and stops comparing a scene
from the first ordinal where they do not. The finding names that
column and both readings. Establish what moved in the MODEL first: a
face genuinely replaced is a geometry change, a face merely renumbered
is not, and a re-cut taken before that reading commits whatever the
uncompared faces above it were doing. Some re-keys print as a `note:`
and do not fail the gate. Which ones, and why that is safe, is in
`tools/tess-lint/src/lib.rs`'s module docs ("A re-key is a finding
where it can cost a measurement").

**A re-cut that FOLDS IN uncovered scenes
restores coverage, it does not verify it.** This is the sentence to
read before treating a fold as good news, whoever is doing it. It is
also the sentence `tools/tess-lint` quotes back at whoever the gate
just stopped, so the line break above is load-bearing: the quoted
clause has to survive a `grep` for it as one string. Folding an
uncovered scene into the baseline buys comparison FROM NOW ON; it
cannot recover the window the scene spent outside the gate. Whatever
happened to its sizing in that interval is unaudited and is not
recoverable from the sweep data, so the values a fold blesses are
**current-state, not verified-optimal** — if the scene regressed in the
window, the fold enshrines the regression as the new reference.
*Coverage restored* is not *coverage verified*, and only an audit
closes the gap.

Measured instance (M9-5, PR #1037). **These five counts are the SIZE OF
ONE PAST EVENT, not a reading of the committed file — frozen, re-taken
by nothing, and deliberately so.** They are the corpus as VERBS-TESSFOLD
found it (`48559d61`); re-derived over today's file they come to 134,
because `benchlayout/benchlayout` (30 rows) was re-modelled and re-swept
as `bench/benchlayout` (18) by the montage-v3 tranche-2 renames at
`6d957702`. That is the scene moving, not this paragraph drifting, and
the current answer to "what is uncovered" is what rule 5 prints on any
sweep whose baseline has fallen behind. `tools/tess-lint`'s module docs
carry the same 146 under rule 5, with the same freeze and for the same
reason; they are a twin by intent, not a second census, because neither
is a reading anything re-takes.

The baseline cut at 31f052d2
predated five scenes already on the tour — `diechamfer` 68,
`benchlayout` 30, `diechamferblank` 26, `bench` 18, `hollowring` 4 =
**146 face rows** — swept, measured, printed and compared against
NOTHING on every run, while the gate reported clean. M9-5's own
baseline change was its 47 new rows only; the five scenes' fold was
executed by VERBS-TESSFOLD WITH the audit this section demands: each
scene's values verified against an expectation the fold does not
itself define (the chamfer scenes row-for-row against their
filleted/pipped twins, `hollowring` exactly against the torus grid
step (then `mesh::sizing::torus_grid_step`, one step for both chart
directions; the per-direction `torus_grid_steps` that replaced it is
what the current rows were re-cut against), the bench scenes against
their introducing PR's claim and the box-face arithmetic) before
landing as reference. The class —
a comparison gate whose coverage decays silently as the corpus
outgrows its reference, while its verdict stays green by not looking —
is **#1038**, sibling to #1023. The fold restored that instance's
coverage; what closes the class on the gate's side is the disposition
above (an uncovered scene now reds the row) plus the cut record that
makes the silence legible. Neither audits a window already spent
outside the gate, which is what the paragraph before this one is for.

## The split schedule's aspect policy (RATIFIED 2026-08-16, PR #568)

The #547 measurement located the dominant sizing slack (~4.1x,
every NURBS wall) in `grid_steps`' AM-GM u/v decoupling. Fixing
it means choosing a different point on the same certified ellipse
— and the unconstrained optimum is a degenerate STRIP (leaf_a f2:
70×328 under the AM-GM schedule, 1×4905 at the optimum; parameter
aspect ~5·10³).
Nothing downstream (render normals, sliver-sensitive consumers)
has been polled on strips, and an honest aspect cap cannot use
parameter aspect (parameter ≠ 3-D shape) — it needs the first
fundamental form. The options:

- (i) **Unconstrained optimum** — max cell recovery, degenerate
  strips. REJECTED in this proposal: mesh quality is a consumer
  contract we have not renegotiated.
- (ii) **RECOMMENDED: FFF-aspect cap at a named constant** —
  choose the ellipse point minimizing cells subject to the 3-D
  aspect (from the first fundamental form at the cell's Hessian
  sample points) not exceeding **A = 16**: one octave beyond the
  4–8 range typical quality bounds tolerate, capturing most of
  the measured 4.1x on ruled walls (where the honest optimum is
  mildly anisotropic, not a strip). A is a spec-time constant
  with its reasoning at the definition site; re-tunable by
  ordinary measurement + re-cut.
- (iii) **Status quo AM-GM** — forgoes the dominant factor.

**RATIFIED: option (ii) with A = 16** (Ev's approval on the
#568 thread, 2026-08-16, noting correctly that (ii) strictly
generalizes both extremes — A is the dial). Executed by TESS-SPLIT
(#951) over TESS-SPAN's sizing functions; `NurbsFaceBound::split_steps`
and `mesh::nurbs_cert::ASPECT_CAP` are the shipped statement of record.

**What A is for.** A regularizes the split optimizer: it stops the
cheapest point on the certified ellipse from collapsing into a strip
that admits Delaunay slivers beside every off-lattice point (the
hazard below). It is not a promise about mesh shape. The kernel makes
none (`[tolerance.chordal]`), and lanes outside the NURBS split, such
as the cylinder wall's one-row strips (issue 685), are not bound by it.
A shape promise would be a new decision, lane-independent, made for a
named consumer. A is a heuristic, not a principle. It is kept while
it earns its place, and it is open to replacement by the criterion it
stands in for: the sliver hazard below.

### The sliver hazard the schedule is built around

A lattice strip that is anisotropic where the CDT runs admits a
Delaunay-legal sliver of certificate ~`(aspect²+1)/8·δ_s` beside ANY
off-lattice point — trim chords, band interfaces' foreign columns,
anchor tops, refinement centroids — and no local insertion converges.
Delaunay is not stretch-invariant, so the trimmed lane does not run it
in raw UV: it runs it in the face's lattice metric (`(u/k, v)`, `k` a
power of two near the bands' mean realized aspect,
`mesh::nurbs_cert::lattice_metric`), where a ruled wall's strip is near
square. That is what keeps slivers out on ruled walls. A wall that a
straight section sweeps along a screw is laid on a chart that leans, and
its CDT runs in the plane that shows it rolled flat
(`mesh::nurbs_cert::Lean`), where of a cell's two diagonals the shorter
one in space is taken.

Bands are not aligned to a shared column count: each keeps its own
(`NurbsCellGrid::band_schedule`; the measurement that alignment keeps
no face sound over the metric is `work/tesslane/the-lower-malign-arm-is-unwitnessed`).
A band whose residual over the metric is large still slivers; such a
face refuses typed (`CertificateExceeded`). Two bounds hold a cell's 3-D
aspect: `mesh::nurbs_cert::ASPECT_CAP`, 16, on every face laid on its
surface's own chart, and `mesh::nurbs_cert::true_aspect`, `√8`, on a
leaning wall, whose plane squares no cell, so that the whole of the
aspect is residual there. Re-tuning the first does not move a thread.

Two live caveats. The cheapest split is a strip at a parameter aspect
nothing would choose, so `opt_cells` is an UPPER BOUND on a practical
schedule. And `nurbs_cert`'s grid steps are shared with the chord pass's
adjacent-face boundary tightening, so a schedule change is not local to
the grid.
