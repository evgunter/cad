# Review: lune-width (PR 8281), single FULL

**Head reviewed:** `embedcorner/lune-width` @ `6a9e7a0faa`, base `main` (merge-base `e503d293f`).
**Brief:** `briefs/review-lune-width.md` @ `5d4c5701ff`, plus `docs/prompts/reviewer-style-lane.md`.
**Probes, mutant script:** `review/lune-width-probes/` on this branch. They use a private target dir, and the two sweep probes are meant to be dropped into `crates/sweep/tests/` and `all.rs`.

## Verdict

**Mergeable once one row is filed (MINOR-1).** No claim fails inside the scope the PR states: a face of **two** edges whose carriers are lines or circles. Every number in the trace re-ran exactly. All four mutants I re-ran red the rows the PR names. Claim 2 is **FALSIFIED** at the scope's edge. An in-band lune whose rim carries a vertex is a three-edge face. `lune` never reads it, and it **builds** in every cell (MINOR-1). Main builds the unsplit pose at these widths, so this is not a regression. But it is the same sliver, it is unfiled, and the PR body's "what this makes true" reads wider than this.

Confidence vocabulary: **sure** (executed, or read to the end), **likely** (read and argued, not executed), **unsure**.

## Claims

### 1. `span_height` brackets the true height: HOLDS (sure)
- **Executed.** `span_height_review_probe.rs::closed_forms` checks an ellipse `a=2, b=1` at both axis ends against its chord, for `α` from 1e-4 to 1, both parameter orders. The true heights are `1−cos α` and `2(1−cos α)`. Lower equals the truth to the ulp. Upper is `4α²`, a bound: 8× loose at the minor-axis end, because `K = a/b²` is the global maximum. `t1 < t0` reads the same.
- **Fuzzed.** `fuzz_brackets` ran 40000 random line, circle and ellipse spans, with sweeps up to ±6.2 rad (past a half turn), against random line and circle carriers. The carriers stand up to 0.3 off the span's ends, and some circles are barely wider than the half-chord, so `h > R` clamps. The bounds bracket a 20001-point dense maximum in every case, **to 1e-12 absolute**.
- At 1e-16 the f64 "lower" sits one ulp above the dense truth: `[7.9e-17, 1.1e-16]` against `2.3e-16`. That is NOTE-3.
- **By reading:**
  - The `δ` term is right: the chord's ends lie within `δ` of the carrier.
  - `K·L²/8` is right. Each component of the span square to the chord has `|g''| ≤ K` in arc length, so `|g| ≤ K·s(L−s)/2`.
  - `semi_axes_by_size` returns `(larger, smaller)`, so `a/b²` is the maximum curvature. `edge_arc_sup` is the carrier's speed bound times `|Δt|` (`a` on an ellipse, `R` on a circle).
  - The carrier's bulge: `h = |chord|/2 + δ`, clamped at `R`, bounds the half-chord between the feet. Past `R`, a sagitta of `R` holds for any point of the disc.
- **One unstated step (unsure):** the derivation reaches the carrier through "the chord point nearest", which can fall past the chord's ends once a span turns past a quarter turn. The fuzz included such spans and found no failure; the generous `K·L²/8` absorbs it. Nothing pins it.

### 2. The lune guard qualifies exactly the lunes: FALSIFIED (sure, by witness)
- **An in-band lune that escapes, and builds.** The pose is `a_lune_on_a_cap`'s one-cap pose with B's own seam turned to `φ_B = 0` instead of 0.4, so B's rim carries vertices at `(±1, d, 0)`, one inside each lune. Each lune is then a three-edge face: two rim arcs and the line on A's wall.
  - `review_split_dump` shows the union at `d = 1.2e-4` has **no** pair of edges sharing both ends near the node. The same pose at `φ_B = 0.4` has two such pairs.
  - `review_split_lune`, at `d = 1.2e-4` (w 7.2e-9) and `1.35e-4` (w 9.1e-9), both in band: **all six cells build**, ∪ in both orders and B ∖ A included. At `φ_B = 0.4` the same `d` refuses `Narrow(InBand)`.
  - Off-centre vertices (`z = d/3`, `−d/2`) refuse at the old per-vertex `InBand` in some cells and build in others.
  - **Why:** at a crossing the arc piece is about `d` long. The sine levered at it reads `d·d = 2w`, which is past escalate, so the pair is not even tied. This is the PR's own named blind spot ("a first-order reading levered at the same arm"), still open for a lune split by a vertex.
  - **Not covered** by the filed P3 row (carriers only).
- **The curve-alike skip** is argued safe in the coplanar case (likely). For two arcs through one chord, the `curve_alike` margin `½|Δbend|/κ_max²` is at least about `w·R²/c²`, which is at least the width. So an alike-Zero skip implies a Zero width, which then refuses `CurveAlike` at the vertex. I did not cover the 3D case.
- **`None` carriers** (ellipse against ellipse, splines) escape, as filed.
- **Two vertex keys at one point** (8188's lens): not exercised.
- **A pair read that is not a lune of one face:** none found (unsure). Every pair sharing both ends in the dumps is a cap arc pair, which is curve-alike, or the lune.
- **`same_way`:** I could not build an edge past a half turn against a chord that leaves both ends the same way either (likely). A cap cut on one side only gives a major arc against its chord, but that pair fails `same_way`, and the straight-first order already reads the arc off the line. So M8/M9 are unreachable through the doors I tried.

### 3. It only adds refusals: HOLDS (likely, by reading)
- `lune` returning `None` or `Some(Ok)` falls through to `tied`, `read_tie` and `settle`, unchanged from main. Only `Some(Err)` adds a finding and `continue`s.
- `settle`'s exception: two straight sides make `curve_alike` true, so they read `CurveAlike`, then `StraightPair`, as `HigherOrder` did. Two lines sharing both ends are curve-alike, so `lune` skips them.
- The `Negative → Unread` arm is unreachable: both bounds are sums of non-negative terms.

### 4. `CurveAlike` against `Narrow`: HOLDS (likely)
- **Units.** `½·κ_rel/κ_max` is dimensionless, and `levered_inv` by `κ_max` gives metres, as the door's own docs state.
- **Executed rows:**
  - curvatures 1 and 1+1e-12 read alike (`a_short_arm…`);
  - line against arc reads narrow;
  - M4 and M5 red both ways.
- **A line beside a very large circle** reads `½R`, which is Positive, so the pair is not alike and the cause is `Narrow`. As `κ_max → 0` the arm grows without bound, past any length of the body (Style S9).
- **Scale dependence.** One relative curvature difference reads alike for small arcs and different for large ones: alike iff `½(Δκ/κ)·R < zero`. That is consistent with a band in metres.
- **An undecided alike** (in band) reads "not alike", so the cause is `Narrow(Zero)` (NOTE-4).

### 5. Trace and band edge: HOLDS (sure)
Re-run (`review_trace`), all six cells, witness ε (zero 1e-9, escalate 1e-8):

| d | cells keeping the lune (A∪B, B∪A, B∖A) | A∩B, B∩A, A∖B |
|---|---|---|
| 30000 zeros (w 4.5e-10) | `Narrow(Zero)` ×4 findings | build |
| 50000 zeros (w 1.25e-9) | `Narrow(InBand)`, margin 1.250e-9 | build |
| 1e-4 (w 5e-9) | `Narrow(InBand)`, margin 5.000e-9 | build |
| 1.41e-4 (w 9.94e-9) | `Narrow(InBand)`, margin 9.9405e-9 | build |
| 1.42e-4 (w 1.008e-8) | build | build |

The volumes sit within their pads. The edge is at `√(2Kε)`, as stated.

### 6. Every move is a lune: HOLDS (sure)
- The widths read are the closed form `d²/2`, from the margins above.
- `keeps_the_lune` and `narrow` cannot pass whatever the result is. `narrow` needs a non-empty `ResultInvalid` whose every finding is a tie of the stated gap. A cell that `keeps_the_lune` misnames must build or it reds.
- `an_edge_near_a_node…` passes at the witness ε and at `CAD_TOLERANCE_EPS=1e-12`.
- The 1e-12 re-pin is right. The lune there is `4.5e-20` wide, a true Zero, and the MapResidual stays pinned in the cells that do not keep it. It need not stand as a finding.
- **Looseness (likely, pre-existing):** in `a_single_cap…`, at ε below the witness, the `Err(e) if !at_witness` arm passes any refusal but `EdgeInFace`, the lune cells included.

### 7. The mutant table: HOLDS (sure)
Re-run singly on the 21 rows the PR lists (`rows.sh`, `mutants.sh`):
- **M1** (`lune` returns `None`) and **M3** (both bounds ×4) red exactly the two lune rows and `a_single_cap…`.
- **M4** reds 4 unit rows, the dimple ×2 and the keel's lips.
- **M5** reds `a_short_arm…` only.

Two further mutants survive every `span_height` row (MINOR-2): **dropping `δ` from `upper`**, and **`K = b/a²`**, the least curvature.

### 8. The seam with gate-standing: HOLDS, with notes (likely)
- **The data is enough.** `TieGap` is the cause, so per `[failure.taxonomy]` ("a standing reads a payload field only where that field is the cause") `Zero` maps to `Unbuilt`, and `InBand(diag)` to `Margin(diag)`.
- **A second spelling, though.** In 8269, `TieRefused::InBand(cause) → Margin(cause)`. Here `Narrow(TieGap::InBand(cause))` needs a second arm with the same body (S4).
- **The standing depends on bound slack** (NOTE-2).
- **`NARROW`'s ending** matches `TIE`'s shape: lever, `Reading::AtRest`, `undecided!` prefix. `passes: Positive` against `TIE`'s `NonZero` is right for a width.

### 9. The sweep: HOLDS for the question asked (likely); the PR's sentence is overstated
- **For a qualifying lune of definite width:** the per-vertex sagitta levered at the arm is at least the width for a constant-rate lune. Positive stays Positive, so `tie.arm` readers cannot flip.
- **But "a lune whose width is not definite never reaches a kept tie" is false** for the lunes `lune` skips:
  - `None` carriers (filed);
  - curve-alike pairs whose 4× reading stays Positive;
  - split lunes (MINOR-1). These do not tie at all at the witness, but a shorter split piece could.

## MINOR / NOTE

- **MINOR-1 (sure): a lune split by a vertex escapes, and an in-band sliver builds.** Witness under claim 2, `crates/topo/src/tied_vertex.rs:247-256` (the two-key `ends` test). Unfiled. It needs a row, or the scope stated where the PR body says what it makes true.
- **MINOR-2 (sure): `span_height`'s `δ` term and its ellipse bound are unpinned.** `crates/geom-brep/src/span_height.rs:55-62,74,86`. Both mutants survive.
  - Every sweep row reads an arc off a line through its exact ends, so `δ ≈ 0` and there is no carrier bulge.
  - No row reads an ellipse span.
  - The probe's `closed_forms` would red `K = b/a²`.
- **MINOR-3 (sure): the refusal's sentence is false for its own witness.** `crates/topo/src/validate.rs:5380-5400` say "two edges leave a vertex along one direction". But `lune` runs before `tied` and refuses untied pairs. At `d = 1e-4` the PR says the pair "was never tied at all". The variant is `TiedVertexUnread`, and the module doc (`tied_vertex.rs:22`) says "Where the tie's two edges meet again".
- **NOTE-1 (sure): each lune is refused twice.** `lune` runs at both of its vertices (`tied_vertex.rs:505`), so one lune gives two findings, and the one-cap pose gives ×4.
- **NOTE-2 (likely): the bound's slack, not the operands, picks the standing.**
  - The ellipse `K` is the global maximum, `(a/b)³` loose at the minor end; that is 8× in the probe.
  - Circle against circle sums the bulges.
  - So a width truly in the zero reads a straddle, `Narrow(InBand)`, which is row 1, not row 2. The PR's open items name the circle case only.
- **NOTE-3 (sure): "lower" is not certified at f64.** The `T = f64` lower bound is round-to-nearest. The module doc says "never an over-read", but it over-reads by an ulp (probe). This is harmless, since the zero is about 1e7 ulps.
- **NOTE-4 (likely): an undecided alike reading becomes a definite claim.** Where `curve_alike`'s margin is in band, `zero_cause` returns `Narrow(Zero)`, and its sentence asserts "though they curve differently" (`tied_vertex.rs:169-209`, `validate.rs:5380`).
- **NOTE-5 (likely): the brief's premise was right**, apart from the 30000-zero error the lane already corrected. No other correction.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q7, Q8. Q8 covers `tied_vertex.rs` end to end; I did **not** read `validate.rs` (about 10k lines) whole. Q6 is covered only for the filed P3 row and MINOR-1.

- **S1 (Q1, sure):** `lune`'s `ends` closure (`tied_vertex.rs:247-251`) re-derives an edge's two vertices from `he_plus.start` and `he_minus.start`. `Body::edge_vertices` (`body.rs:1294`) and `crate::query::edge_ends` already exist and read `he_plus`'s start and end. That makes a third spelling.
- **S2 (Q1, sure, undisclosed copy):** `span_height`'s `bend` match (`span_height.rs:55-62`: `0`, `1/R`, `a/b²`) re-derives `geom::carrier_speed::curvature_hi` (`carrier_speed.rs:256`), which is `speed_hi/speed_lo²` on a conic. `conic_bend.rs:146-147` writes `a / b.powi(2)` a third time. No prose admits either copy. Look also at other `semi_axes_by_size` readers.
- **S3 (Q1, sure):** `same_way` (`tied_vertex.rs:214-225`) is `tied`'s `opposed` test (`:107-111`) again, with the same predicate name `tied_vertex_sense` and the same margin `dot·arm`. One decides Positive and the other Negative.
- **S4 (Q1, likely):** two in-band tie causes, `TieRefused::InBand(diag)` and `Narrow(TieGap::InBand(diag))`. Every consumer must name both to reach one standing: `TieReads` (`validate.rs:9869`), and 8269's `refusal`.
- **S5 (Q1/Q2, sure, a class):** `NARROW`'s `move_lever!` text (`validate.rs:3303-3313`) is repeated verbatim in `Narrow(Zero)`'s `move_recourse!` (`:5380-5389`). The same twin, already there, is `TIE`'s lever and `CurveAlike`'s recourse (`:3289-3298`, `:5371-5379`). Nothing keeps either pair in step.
- **S6 (Q3, sure):** no unit row reads `lune`. M1 reds sweep rows only. None of its guards has a direct row: `same_way` (M8, M9), the curve-alike skip (pinned only via the dimple), straight-first order, `None`-carrier fallthrough. M5 reds one unit row, so the per-vertex `Narrow(Zero)` has no integration pin.
- **S7 (Q4, sure):** `TieRefused`'s doc (`tied_vertex.rs:125-130`) still lists three causes, ending "a higher-order tie". `Narrow` is a fourth, and the paragraph tells a façade lane what to carry.
- **S8 (Q7, likely):** `TieReads` (`validate.rs:9869-9874`) gains arms for `Narrow(..)`, which `turn_of` cannot return (`turn_about` yields only `InBand` or `Unread`). The arms are dead, forced by exhaustiveness. A narrower return type would say so.
- **S9 (Q7, unsure):** `curve_alike`'s lever `1/κ_max` is not a length of the body. A line beside a 1e9 m circle is decided at a 5e8 m arm. It works, and the PR names the choice for review. My taste is a lever bounded by something the model contains.
- **S10 (Q7, likely):** a lune is a fact of a two-edge face, but it is read inside the vertex-pair loop. Hence NOTE-1's duplicates, and the gap in MINOR-1, where a face-level reading would see the three-edge sliver.
- **S11 (Q2, likely):** the module doc's lune paragraph and `lune`'s doc argue at length for skipping curve-alike pairs ("the sum says nothing"). The PR body's own "Open items" admit the same slack for curvatures that differ. That length is mild evidence the bound is the weak part (NOTE-2).
