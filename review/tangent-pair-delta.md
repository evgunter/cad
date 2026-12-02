# Review: PR 8036 tangent-pair, fix-pass delta `76814241d1..b92229082a`

**Verdict: APPROVE-WITH-FIXES.** There is no MAJOR. Every claim HOLDS, except census counts, which I did not re-run (UNSURE). The fixes are two MINORs: an unpinned soundness premise and a spliced doc comment.

## What I executed (dev profile)
- Probe row `review_probe_own_edge_sign` (this branch, `injective.rs`), calling `graph_of` directly. The own edge is an arc of span up to 3.5 rad, under two cylinder walls: up/down (truly parted) and up/up (overlapping, so any parted verdict is false). Radius is exact `1` and Interval `1±1e-9`. Each certificate is signed at `band()` and at ε = 1e-6.
- Mutants: `review/tangent-pair-delta/mutate.py` and `run.sh`, each run over the 265 `injective::` rows. Outputs are in `out/`. Under `alwaysown` I also ran the whole `topo` lib (3,436 run).
- CI jobs and logs for `b92229082a`; the diff `b92229082a..723e2d19f4`.

## Claims
**1. The own-edge sign read is sound: HOLDS (probes; inspection).**
- `graph_of` is the only production constructor of `Psi::Graph` (`:9634`; every other construction is a test row). So the slope hull is on every path that offers one. The own slope `m·d/advance` (`:9622`) is hulled with the run's (`:9627–9630`). `gradient_norm`/`lipschitz` read it (`:8035`, `:8049`).
- Probe results, identical at both radii:
  - A piece that turns back (half-width 1.75 rad, or two walls whose hull turns): `None`.
  - Pieces up to `π−1e-14`, `π−1e-9`, `π−1e-6` and `π−1e-3`: `None`. This is conservative. `edge_piece` widens by about 1.5e-8, and `arc_deriv`'s interval sin/cos over a wide piece reaches 0, so nothing is ever positive by rounding.
  - A piece 1e-12 wide (shorter than the band at both bands): `Some`, and it parts up/down correctly.
  - Up/up: never parted, on any case.
  - No false certificate in any case.
- See N1 on where the slope does *not* carry the magnitude.

**2. The one-home helpers: HOLDS (bit-identical by inspection; base suite green).**
- `across(s) = f·at(±1)`. The old sites computed `vmid(f)·(±1)` for `heading` and `corner_axes`; `by_axis` always pairs `xs` with U. For `sign_on`, the old site computed `rate(f)/(g|f|)·(±1)`.
- `Psi::rate` is a sum of interval dots in `v` (`:7989ff`). Interval negation is exact and outward rounding is symmetric, so `rate(−f) = −rate(f)` and `|−f| = |f|` bit for bit.
- `Zero::leaving` covers exactly heading's old `Side|Past|Through`. The variants named as differing do differ, for the reasons the PR states:
  - `shared_normal` takes `Side|Past`, since `Through` lies on no shared edge.
  - `graph_of` takes `Side`/`Curve`, since past and through sides are read under a plane only (`past_read`/`through_read`).
- My extra mutant `acrossflip` (drop the `at(±1)`) reds 16 rows. They include `two_faces_leaving…` and `a_cone_crossing_a_posed_sphere…is_not_certified`, so the sign of `across` is pinned by soundness rows.

**3. Mutant table: HOLDS.** Every row reds as the PR reports:

| mutant | rows red |
|---|---|
| `chord` | `a_side_grazing…` alone |
| `negheading` | 7 liveness rows; `two_faces…signed_on_one_side…` stays green |
| `aminusb` | `the_bisector_parts…`, `a_crease…` |
| `always` (run) | probe row, `the_graph_does_not_run_on…`, `the_runs_other_edge…` |
| `nodir` | `the_runs_other_edge…` |
| `runlength` (1e-6) | `the_graph_runs_on_along_an_arc…`, probe row |
| `ownlength` (1e-6) | `the_graphs_own_edge…` alone |

- The two new rows red for their stated reasons.
- **But see M1:** `alwaysown` (own sign test dropped) reds nothing.
- `ownlength9` (length at ε = 1e-9) stays green: the row's 1e-7 piece is longer than that band. This is as its doc states ("at ε = 1e-6").

**4. Nothing moves from `Crosses` or a pinned refusal: HOLDS (CI); census UNSURE.**
- `test (kernel)` is green on `b92229082a` (job 143714428523), which covers its negatives and pins.
- `723e2d19f4` has `b92229082a` as ancestor. Its diff is trace-only (`clearance.rs` `_dbg_rows`/`eprintln`, `TMP_` hooks in `injective.rs`/`validate.rs`).
- This settles my earlier N2 (measure base ≠ head). I did not re-take the counts.

**5. CI: HOLDS.**
- On `b92229082a`, `test (kernel)`, `test (app)`, `corrupt input`, `merge ref` and `change filter` are green.
- `lint` is red only on `bit-identity-consumer.sh`, at `extent.rs:2745/2746/2795` and `cover/tests.rs:2715` (inherited). The `slow-set … b: n::z` errors are the gate's selftest fixtures.
- Mesh budget is still in progress and was not waited on.

## Findings
- **MINOR M1: the own edge's sign premise is pinned by no row (DEMONSTRATED).**
  - Mutant `alwaysown` (`if !graph_advances(advance)` → `if false`) leaves all 265 `injective::` rows green. The whole `topo` lib is green too, except the three rows that fail on the base as well (`offer_rows`, `square_search`, `face_normal`).
  - The fix pass changed exactly this premise. Its new row pins only liveness (the length mutant).
  - I found no false certificate under the mutant: my overlapping up/up pair stays unparted, because `sign_on` refuses. So this is a guard gap, not a demonstrated unsoundness.
  - Probably pre-existing: the old length test was likely just as unpinned. I did not check this at `76814241d1`.
  - The run's equivalent, `always`, is pinned by three rows.
- **MINOR M2: a doc comment is spliced (`injective.rs:1374–1398`, sure).**
  - `leaving`'s doc was inserted inside `Zero::along`'s doc block, without a gap.
  - As a result, `along` has no doc, and `leaving`'s rendered doc opens with "Whether this zero set … lies along `edge`" plus along's whole second paragraph.
- **NOTE N1: where the slope does not carry the magnitude.**
  - The claim "a small advance makes certification harder" holds where `m·c′ ≠ 0`. In my probe, `m = z ⟂ c′`, so `slope = [0,0]` and `lipschitz = 1` whatever the advance.
  - That case is still sound: ψ then does not depend on `γ` (it is the plane `m·p`), so the advance's magnitude is immaterial.
  - The `graph_advances` doc and the audit row (`predicate-dimension-audit.md:826`, "enters the run's slope") could say so. The audit row also names only the run's slope, though the own edge's slope is hulled the same way.
- **NOTE N2: a stale row in the five-more issue.**
  - `work/embed/five-more-injectivity-margins-are-levered-at-a-cell-of-the-sweep.md:27` still lists `self_intersection_graph` as a length levered at the piece's parameter span.
  - The audit row that cited that issue was rewritten and dropped the citation.

## Style
**Questions exercised:** Q1, Q2, Q3, Q4 and Q6 were exercised. Q5 was exercised for fn docs only. Q8 was not done end to end (the file is about 27k lines). I read `:1020–1050`, `:1370–1400`, `:1895–1960`, `:7985–8060`, `:8410–8450`, `:9500–9735` and the new rows.
- **S1 (sure).** M2's splice is the class "a doc inserted mid-block". I did not see another instance in the diff.
- **S2 (likely), Q1.** The fix mints a fresh small copy. `graph_of` checks `graph_advances(advance)` and then divides by `advance` (`:9619–9622`). `graph_run` does the same in one expression (`:9699`). The check-then-divide pair could live in `graph_advances` itself (returning the slope). Two spellings of one step is the shape that drifts.
- **S3 (likely), Q3.** `the_graphs_own_edge…` pins the own edge only against a band longer than its piece (it is green at ε = 1e-9). This is fine as stated, but the row cannot red for a length test at any smaller ε. Together with M1, the own edge has no soundness row at all.
- **S4 (unsure), Q2.** `graph_advances`'s doc runs 20 lines for a 9-line body. It argues the band's location ("that path is what keeps the band"), which no row guards (see M1 and N1).
- **S5 (likely), Q7.** `bisector`'s single orientation is cleaner. Its `Equal => None` now also refuses `apart` when `apart ⟂ a`. Before, `unit(apart)` returned that case. This is reachable only at `a·(a−b) = 1 − cos φ = 0`, which means `a = b`, where `apart = 0` anyway, so it is harmless.
