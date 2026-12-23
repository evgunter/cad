---
id: the-mitres-feet-distance-freezes-at-sym
kind: issue
title: A box mitre's overrun chord is not the zero form at Sym at any budget, so its turn rows are unproven at the door
status: closed
opened: 2026-10-10
priority: P1
cost: H
branch: sym/lowterms
closed: 2026-12-11
---

Found by INTENT stage 4 C+D (`carriers-compare-in-canonical-form`),
measuring every box mitre as Ev asked (2026-10-06: "output definitions
plus rung 3").

The coincidence door replays a document at `Sym<f64>` with every
continuous variable a symbol (`editor_core::analysis::var_env_symbolic`),
in a deferring session (`geom_core::sym::deferred`), and discharges a
row's deciding margin afterwards. On a box 2 × 1.5 × 1 with both rims
filleted (r = 0.1), all 8 `BatteryTurn` rows
(`sweep::blend::battery::turn_at`, `fillet3_turn_isosceles`) fail to
discharge:

- the margin is `max(|cos₁ − cos₂|·arm, |y₂ − y₁|)`; its early form is
  `max(0, sqrt(?a + ?b + ?c))`. The angle term is the zero polynomial,
  so the isosceles fact is an identity; the feet distance (each foot a
  `line_meet` of a band's trimline with the third edge's line) freezes
  into three opaque atoms;
- the margin's DAG has 1563–1566 distinct nodes and 19 parameter symbols;
  the session froze 268 nodes;
- discharge costs 0.11–19.9 s per row, 53 s for the eight
  (`SymRetry::none()`), or 0.2–27.8 s and 80 s under the drive's
  `kept_atom` ladder. Release build.

The two feet are one function of the dihedral, so at an isosceles turn
they are one point as an identity. Done when the eight rows discharge
as theorems at the door, or when the reason they cannot is a measured
limit recorded here. The probe is `probe_mitre_at_sym` in
`crates/editor-core/tests/coincidence_door.rs` (ignored; run with
`--ignored --nocapture`, release).

The door pins the eight rows unproven
(`a_filleted_box_records_one_unproven_turn_per_corner`). The disc's joints
are a sibling of a different kind, a cost rather than an identity:
`the-blend-joints-prove-only-past-the-door-s-budget`.

## 2026-10-12 — the verdict reads the feet alone (overrun step 1)

`a-non-isosceles-turn-overruns-past-the-mitre` step 1 replaced
`fillet3_turn_isosceles` with two readings, both lengths
(`turn_verdict`): the gap between the feet along the third edge,
`(y₁ − y₂)·L̂` (`fillet3_turn_feet_gap`), and the overrun chord
(`fillet3_turn_overrun_chord`, a norm), recorded jointly. The angle
term is gone, and with it the half the algebra closed: on the same
box, replayed at Sym, the gap renders as a sum of three frozen atoms
and the chords as `max(sqrt(…), sqrt(…))` over frozen atoms, so the
eight rows stay unproven. The gap takes no square root now, yet its
three atoms (the feet's `line_meet`s) still freeze.

## 2026-12-10 — the gap is proved; the chord's components are not the zero form at any budget

Re-measured on main at `f1ad5e46` (`measure_the_box_mitre_at_sym` on
hosted `probe.yml`, opt-level 1, with `deferred::explain_frozen`
printing the nodes each Zero's early form froze). The row's DAG is now
532–535 nodes over 8 parameter symbols, and the door discharges the
eight rows in 0.86 s, replay included (20–28 ms a row).

- **The feet gap discharges.** `fillet3_turn_feet_gap`'s early form
  is `0`, so the row's title no longer holds: the feet's `line_meet`s
  no longer freeze.
- **The overrun chord is what is left unproven.** At the door (256
  terms) it renders `max(sqrt(?a + ?b), sqrt(?c + ?d))`. The four
  atoms are `Powi ^2` nodes frozen on the term bound, and each squares
  one horizontal component of `foot − end` (`turn_reading`'s
  `chords`). The vertical component is the zero form.
- **That component is not the zero form, at any budget.** Row 0,
  `SymRetry::none()`. Throughout, the foot's form is 27 terms over 27
  (degree 5) with no `sqrt`. The `end` (the far band's trimline
  crossed with the mitre plane, which passes through the two
  cylinder axes' `line_meet` and is normal to `e₁ − e₂`) grows with
  the budget, and the component freezes at every budget tried:

  | budget (terms) | discharge | what froze |
  |---|---|---|
  | 256 (the door's) | 28 ms | the `Powi ^2`s |
  | 1 024 | 33 ms | the `Powi ^2`s |
  | 4 096 / 16 384 | 62 / 163 ms | the four component `Sub`s |
  | 65 536 | 1.7 s | the `end`'s `line_meet` products |
  | 262 144 / 1 048 576 | 20 s / 14–20 s | the component `Sub`s; `end` is 89 971 terms over 8 099 (degree 16) |
  | 4 194 304 / 16 777 216 | 117 s / 116 s | the `Powi ^2`s, over components read WHOLE: 605 796 terms over 61 710 (degree 20), not zero |

  At 16M terms the component's form is read whole and is not zero.
  With the wall in place no budget proves the row (the wall-lifted
  run below says why).
- **What the identity needs.** The only atoms in the component are
  the two requested edges' lengths `Lᵢ = sqrt(uᵢ·uᵢ)` (and one
  `abs`). The mitre plane contains the third edge because the axes'
  crossing lies on the corner's bisector `e₁ + e₂`, and
  `(e₁ + e₂)·(e₁ − e₂) = 0` holds only through `Lᵢ² = uᵢ·uᵢ` (rule
  A), with `|e₁ × e₂|² = 1 − (e₁·e₂)²` beside it. Rule A runs per
  node only on forms of at most `EARLY_AB_TERMS` (512) terms
  (`sym.rs`, `form_in`), and the top rung reduces only the margin's
  root, which is a `max` of norms. The `end`'s forms pass 512 terms
  at the axes' `line_meet`, and from there the `Lᵢ` powers are
  multiplied out and never reduced. The forms grow because the
  quotient keeps every denominator product and takes no polynomial
  GCD (`form.rs`, `quotient.rs`: "It is NOT a polynomial GCD").
- **With the wall lifted the identity closes, at a cost no door can
  pay.** Run 48516734553 set `EARLY_AB_TERMS = usize::MAX` at 16M
  terms (a probe commit only). Every chord component's numerator is
  then the zero polynomial, over denominators of 503 964–503 970
  terms (degree 21). The `end` is 90 688 terms over 90 688. Row 0
  took 9 351 s, and still did not discharge: each `Powi ^2` squares
  `0 / D` and freezes on `D²`
  (`a-zero-numerator-keeps-its-denominator-and-freezes-its-square`).
  So the rows are theorems of the tier's own algebra (rule A). Only
  the per-node wall's cost keeps them unproven.

**The fix is a design question, not a dial.** The freeze starts where
the `end`'s quotient outgrows the per-node rule-A wall. Three
candidate fixes act on the whole class (any reading whose identity
runs through `|ê|² = 1` inside a form past 512 terms):

1. Reduce `sqrt(X)² → X` inside the normal form itself (`Poly::mul`
   keeps each `sqrt` atom's exponent below 2), so the ring is
   polynomials over `Q[params][√X…]`.
2. Take polynomial GCDs, or keep denominators factored, so the
   `line_meet`-over-`line_meet` quotients stay small enough for the
   wall.
3. Raise or remove `EARLY_AB_TERMS`, which its docs call "a cost
   wall, not a reach".

Each changes the tier's normal form or its bounds (ERROR-DESIGN E12's
identity test), so none is taken here. The eight rows stay pinned
unproven (`a_filleted_box_records_one_unproven_turn_per_corner`,
recourse `Budget`). Its message now names the chord.

## 2026-12-10 — the real DAG replayed offline in lowest terms

A measurement, not a design. A probe-only exporter
(`geom_core::sym::deferred::export_dag`, test
`probe_export_mitre_and_disc_dags`, at `8ed42548d6` on branch
`sym/mitre-measure`, reverted there after the run) wrote each row's
margin DAG from the door's own session on hosted CI (probe run
48611878482). The DAG is smaller than it was: 532 nodes (rows 0–3) and
535 (rows 4–7), 8 parameter symbols, 14 `Sqrt` nodes, 20 `Inv`, one
`Max`, no aliases. Two roots per row: the feet gap (a dot product) and
`max(sqrt(|chord₁|²), sqrt(|chord₂|²))`. The disc's joints are 2054
nodes each (61 `Sqrt`/`Abs`, 44 `Sin`/`Cos`, `Atan`, `π`).

The replay (python-flint 0.9, `fmpq_mpoly`) evaluates the DAG
bottom-up under four representations. Atoms are keyed by their
argument's lowest-terms form in every mode. `sqrt`/`abs` carry
`s² = X` / `a² = X²` where the mode applies them, and a denominator is
kept root-free by conjugates at each `Inv`. Constants fold (A0),
`sqrt(0) = 0`, and `max(a, a) = a`. "Terms" means numerator +
denominator; the kernel's `within` bounds each half, and its `mul`
refuses a product of more than `max_terms` term *pairs*, so both are
shown. Wall time is python on the shared laptop under load.

| mode | rows | gap = 0 | chords = 0 | max terms (num+den, deg) | nodes > 256 (sum / one half) | largest product, pairs | s/row |
|---|---|---|---|---|---|---|---|
| (a) no cancellation, roots opaque, rule A ≤ 512 | 0–7 | — | — | blows past 100k at node 405/532: 3,541,125 + 395,530 (93,014 at node 402) | 19 before it; first at node 298 | — | aborted |
| (b) held keyed factors + trial division + root relation | 0–7 | yes | yes | 3203 (1691 + 1512, 8/8) | 24 / —; first at node 130 | 35,511 | 27–65 |
| (b1) (b), the new key split by known keys and root arguments | 0–7 | yes | yes | 1543 (1197 + 346, 7/6) | 22 | 20,358 | 19–20 |
| (b2) (b1) plus a square-free split of the remainder | 0–7 | yes | yes | 354 (276 + 78, 5/4) | 16 / 10 | 20,358 | 9.5–17 |
| (c) full GCD + root relation | 0–7 | yes | yes | 354 (276 + 78, 5/4), node 282 (`Sub`) | 16 / 10; first at node 283 | 20,358 (52 products past 256) | 8.5–27 |
| (d) full GCD, roots opaque, rule A once at the end | 0 | yes | **no** | 106,722 (102,849 + 3,873, 18/18), node 412 | — | — | 62–69 walk, then ~20 min for the end rule A |

Rows 0–3 read identically, and so do rows 4–7; their DAGs differ only
by a few `Add`/`Neg` nodes.

- **Lowest terms with the root relation in the product (c) proves
  every row**: both feet-gap and both chords reach the zero form,
  components included. Only 3 algebraic atoms survive keying:
  `sqrt(|q₁ − p|²)`, `sqrt(|q₂ − p|²)` and `sqrt((h + 1)²)`, the `|h|`.
  It does **not** fit the door's 256: one numerator reaches 276 terms
  (10 nodes have a half past 256), and the largest single product is
  20,358 term pairs. The kernel's `mul` pair gate would refuse 52 of
  the walk's products at 256. A door that ran (c) would need about 280
  terms per half and a pair gate near 20k, or a product that is not
  gated on `|a|·|b|`.
- **(d) does not prove the chords.** The gap closes, since it holds
  no root. The chord components keep numerators of 1082 and 1322
  terms (degree 9) after rule A. The reason is nesting: the
  normalisation's `|ê| = sqrt(ê·ê)` is keyed as a fresh atom (slots 8
  and 10 over 7 and 4) whose argument is 1 only modulo the inner
  root's relation. Once it is opaque, it appears to an odd power, and
  no end-of-walk `s² = X` folds it. So the relation has to act
  *inside* the walk, before an outer atom is keyed.
- **(b) against (c)**: they first differ at node 129, an `Inv` of a
  sum carrying both edge roots (the `line_meet` denominator
  `(ê₁ × ê₂)·n`, `ê = d/s`). Rationalising it by conjugates gives the
  norm `L₁·L₂·C²`, where `Lᵢ = |qᵢ − p|²` are the two `sqrt` atoms'
  arguments (degree 2, 9 terms each) and `C` is the 2-D cross term
  (degree 2, 11 terms). (b) keys that norm as one factor (degree 8,
  1512 terms). The numerator is divisible by `L₁·L₂` but not by the
  whole key, so trial division never fires. The missed factor is
  `L₁·L₂`, a 78-term degree-4 shared GCD. The next miss (node 314)
  is `C` against the held `C²`. Splitting a new key by the root
  arguments and the held keys (b1) recovers `L₁·L₂`. A square-free
  split of the rest (b2) recovers `C`, and then (b2) equals (c) at
  every size above. Keyed factors are therefore enough here, provided
  the key minted at an `Inv` is split against the atoms' own arguments
  and made square-free.
- **(a)** reproduces the blow-up: millions of terms by node 405.
- **The disc** (`the-blend-joints-prove-only-past-the-door-s-budget`):
  the two support-axis rows (126/129 nodes) reach zero in ≤ 9 terms
  under every mode. The two joints are a different kind and this
  replay does not decide them. Their margin is `|Δ|·min(…)`, and `|Δ|²`
  closes only through trig rules this replay does not model: B
  (`sin² + cos² = 1`), and `sin`/`cos` of dyadic multiples
  (1/16 … 1) of one angle plus `atan(1)`. Every form in every mode
  stays ≤ 28 terms there, so their cost at the door comes from the
  trig rules' expansion, not from quotient growth.

The replay scripts (`replay.py`, `comps.py`, `bdiag.py`, `fac.py`)
and the exported DAG (`dags.txt`) are in the lane's scratch directory,
`~/.local/share/cad-work/sym-mitre-measure/scratch/`, on the measuring
machine.

## 2026-12-10 — built in the kernel (`sym/lowterms`)

The design below, built in `crates/geom-core/src/sym/form.rs` (the
normal form) and `crates/geom-core/src/sym/gcd.rs` (the GCD), measured
on the exported DAG (`dags.txt` above) replayed through the kernel's
own walks (`plain_form` / `early_form`, `SymRules::shipped()`) by a
probe-only test on branch `sym/lowterms-dagprobe2` (never merged), on
hosted CI at the test profile (opt-level 1). Each line is a row's two
roots (feet gap, chords) through both walks.

| build | budget | rows proved (early walk) | largest early form (num, den) | largest product, pairs | s/row |
|---|---|---|---|---|---|
| step 1: root relation in the product, keyed denominators, trial division, budget split | 256 | 0/8 (10 nodes freeze) | 221, 90 | 2,916 | 0.09 |
| step 1 | 512 | 0/8 (10 freeze) | 457, 61 | 47,961 | 14.6 |
| step 1 | 4096 | 8/8 | 758, 61 | 30,810 | 3.1 |
| step 2: + new key split by root arguments | 256 / 4096 | as step 1 | as step 1 | as step 1 | as step 1 |
| step 3: + square-free split and GCD per key | 256 | 0/8 (10 freeze) | 246, 90 | 5,184 | 0.35–0.45 |
| step 3 | 384 | 0/8 (10 freeze) | 369, 158 | 3,025 | 0.6–0.97 |
| step 3 | 448, 512, 768, 4096 | **8/8** | **395, 78** | **30,810** | 0.52–1.10 (512) |

- **Step 3 is what fits the door**: the forms the walk holds fall from
  758 to 395 terms a half, and every row proves from 448 terms up. The
  denominator is the replay's 78; the numerator is 395 against its
  276, and the representations differ in one place: the replay made
  denominators root-free and the kernel does not (below).
- **Step 2 moved nothing on these rows** in the kernel: the root
  argument split finds no key the square-free split does not, because
  a root below the line is its own key here (below). It is not shipped
  as a separate pass; the square-free split subsumes it.
- **Denominators are NOT rationalised** (the recorded choice). The
  first cut made them root-free by conjugates, as the replay did; it
  cost 9 shipped rows (rule D's halves and pushforward, rule F's
  `D = 0` edge, `arc`'s vertex gap, `m10_10_r2`'s rule D box, the
  kept-atom shapes): those rules read `1/|t|` and `1/sqrt(1+X²)` as
  written. A root below the line is a key of its own, whose square the
  settle step turns over (`1/s² = X.den/X.num`), and `N/s` becomes
  `(N/X.num)·s·X.den` wherever `X.num` divides `N`.
- **The GCD** (`gcd.rs`): a modular dense-recursive Brown GCD over
  Z/p for primes below 2⁶², images combined by CRT and rational
  reconstruction, the result verified by exact division over Q; a
  constant image proves the pair coprime and exits. Square-free split
  by `gcd(f, ∂f)`. Chosen over a PRS over Q (coefficient swell past
  the 256-bit ring) and FLINT (C/LGPL). Two exact shortcuts skip it: a
  key sharing no indeterminate with the numerator, and a linear key
  (irreducible, so a failed division is its answer).
- **The budget split**: `max_terms` bounds a held half after
  reduction; `SymBudget::max_work() = 128 · max_terms` bounds a
  product's term pairs and the GCD/division work, failing typed. 128
  is the mitre's ratio (30,810 pairs at 395 terms, ×78) rounded to a
  power of two, so the door at 512 terms affords 65,536 pairs. A
  square whose reduction is past the budget is held (the atom's power
  kept, as the retry ladder's kept atom keeps it) rather than freezing
  the node: freezing lost `the_kept_atom_shapes_close_without_the_ladder…`.
- **The door's budget is set to 512 on this branch**
  (`coincide/replay.rs`), derived above: 448 is the measured threshold.
- **The door at 512, measured — and past its class.** Census of the
  door over the corpus (`coincidence_door::census_the_door_over_the_corpus`
  and `measure_the_box_mitre_at_sym`, un-ignored on measurement-only
  branches, hosted, test profile; runs 48656169895 for main and
  48656157023 for this branch):
  - the box: all **8** `BatteryTurn` rows prove, 0.27–0.77 s each,
    4.66 s for the document's door against 1.03 s on main (8 unproven);
  - the corpus: rows proved move on ONE document, `die`, 30 → 50 (no
    row anywhere stops proving; its `VertexFusion` budget refusals go
    56 → 0); but the door's time goes from about 62 s to about 990 s:
    `die` 30.1 → 831.9 s, `die_composed_tour` 16.9 → 80.1 s,
    `crossing_slots` 1.7 → 53.7 s, `corner_table` 2.6 → 8.3 s,
    `die_tool` 1.0 → 4.3 s, every other document within noise.
  That is the brief's stop condition (a cost far past the door's
  class), so the lane stopped there and reports it rather than press
  on. Open for the orchestrator: whether the door takes 512 at that
  cost, or a budget per row (the box needs 448 on 8 rows; `die`'s
  rows are what costs), or 256 with the box unproven. A census of this
  branch at 256 is run 48659991197 (`sym/lowterms-census256`).
  Answered below: the cost was the implementation, not the form.
- **No geom-core row stops proving**: the whole suite is green on this
  branch (hosted run 48658920066, 1359 tests). The re-baselined rows
  read the same with a rule's dial off because the normal form now
  does what the dial did: `decide_4_root_quotient_rows` (the exact
  quotient's folds, the shared factor, the trade, rule G's
  conjunction), `sym_rule_e_rows` (rule E's rows, its ring loss closed,
  the monic sign convention), `sym_9_retry_rows` (the rule-E retry
  fixture closes at the first attempt).

## 2026-12-10 — the door's cost brought back into its class

The census at 256 (run 48659991197) was slower than at 512 (`die`
1265 s), so the budget was not the lever; the orchestrator's call was
to profile and fix on this branch, target the corpus door within ~2×
main at the box's budget. Profile: a probe-only test
(`coincidence_door::lowprof_door`, branch `sym/lowterms-prof`, never
merged) timing each op class inclusively around the door on `die` and
`crossing_slots`, hosted, test profile.

| `die`'s door | whole | `reduce_roots` | `Poly::add` (in it) | `Poly::mul` calls | gcd | gcd calls (one / split / declined) |
|---|---|---|---|---|---|---|
| as built (run 48667460679) | 805 s | 633 s | 402 s, 3.96 M calls | 8.0 M | 124 s | 11,233 |
| + fixes 1–2 (run 48672524893) | 279 s | 6.4 s | 0.3 s | 0.22 M | 204 s | 10,851 (8,179 / 20 / 842) |
| + fixes 3–5 (run 48679792804) | 86 s | 5.9 s | — | 0.22 M | 7.2 s | 5,856 misses of 9,027 asks (9,017 / 0 / 10) |

(The probe's own timers inflate the whole; the census below is the
clean number.)

- **Where the 30 → 1265 s went**: (a) the root relation summed its
  result by re-merging a growing polynomial once per term and rebuilt
  `X.num^k·X.den^(h−k)` once per term — quadratic in the numerator;
  (b) the settle step's gcd of an ~800-term numerator against a key in
  ~4 indeterminates ran Brown's dense recursion over every
  indeterminate of both, 12 ms for a coprime pair and 164 ms for one it
  declined, and 55% of the asks repeated a pair already asked. Rows
  that freeze and rows that prove pay alike: the cost was per op, not
  in failing rows.
- **The fixes** (all exact; none changes a form):
  1. `reduce_roots` sums into one ordered map and builds each power's
     factor once (`form.rs`).
  2. A product of two forms with no root key below either line
     cancels across (Henrici: a key of one operand can share a factor
     only with the other's numerator), so two small settles replace
     one of the whole product (`Form::mul_crossed`).
  3. The settle step's gcd is remembered per (numerator digest, key
     digest, work bound), thread-local, emptied at 16,384 entries
     (`settle_gcd`).
  4. **Coprime proved on a projection** (`gcd::projected_coprime`): the
     numerator's indeterminates the key lacks are set to fixed points
     of Z/p and Brown runs in the key's indeterminates alone; a
     constant image proves the pair coprime over Q (the argument is in
     the function's docs: the gcd lies in the key's indeterminates,
     is p-integral with leading coefficient one by Gauss, and divides
     the projection). Checked on the door: run 48685879875 recomputed
     the full gcd, unbounded, at every pair the projection called
     coprime — 0 disagreements over the 10,191 asks on `die` and
     `crossing_slots`. A unit row pins a shared factor past the key's
     indeterminates (`a_factor_shared_past_the_keys_variables…`).
  5. Brown's grouping by leading exponents uses a map, not a linear
     scan.
- **Census at 512 after the fixes** (run 48679737746 against main's
  48656169895, both hosted, test profile; every document over 0.5 s
  on either side):

| document | main | before (512) | after (512) | rows proved main → after |
|---|---|---|---|---|
| `die` | 30.1 s | 831.9 s | 70.3 s | 30 → 50 |
| `die_composed_tour` | 16.9 s | 80.1 s | 29.0 s | 0 → 0 |
| `corner_table` | 2.6 s | 8.3 s | 4.7 s | 0 → 0 |
| `crossing_slots` | 1.7 s | 53.7 s | 3.8 s | 0 → 0 |
| `die_tool` | 1.0 s | 4.3 s | 2.8 s | 0 → 0 |
| `die_composed` | 2.5 s | — | 2.5 s | 0 → 0 |
| `axis_projection` | 2.5 s | — | 2.4 s | 2 → 2 |
| every other document | | | within noise | unchanged |
| **corpus total** | **61.4 s** | **~990 s** | **120.3 s** | no row lost |

  Every proof kind's count is at least main's on every document.
  The total is 1.96× main, inside the target.
- **At the branch's head, paired** (main at the branch's merge base and
  the branch dispatched together, so on like runners: runs 48706318049
  and 48706329261; with the constant-binomial rationalisation and the
  sorted product below): `die` 29.8 -> 66.1 s, `die_composed_tour` 16.3
  -> 24.7 s, `corner_table` 2.6 -> 4.5 s, `crossing_slots` 1.7 -> 3.4 s,
  `die_tool` 1.0 -> 2.5 s, every other document within noise; **corpus
  total 60.6 -> 109.2 s, 1.80×**, no proof kind's count below main's on
  any document. The box's eight turns prove at 0.12–0.18 s each (main:
  unproven, 14–24 ms). Single runs of one tree vary by about 10–15%
  between runners (the unpaired head census read 146.5 s with every
  document, `kiss_carry` and `revolves_on_one_axis` included, ~13%
  slower), so the paired pair is the number.
- **One more fix after the first census**: `Poly::mul` past 1,024 term
  pairs collects every product and sorts once (stable, so each
  monomial's sum is taken in the inserting loop's order and the ring
  refuses where it did) instead of inserting each product into a sorted
  vector, which shifted it once per new term.

## 2026-12-10 — the branch against the whole editor-core suite

The first full editor-core run of the branch (run 48682437624, slow set
included) failed 16 rows. Two fail on main as well (run 48691468691,
the same 16 at the branch's then merge base's successor):
`fix_loop_polygon_expr` (main's, untouched here) and `sym_9`'s
receipt, whose pin main reads 1489 against 1436. One more
(`recourse_roster`) was main's, fixed there and merged. What the branch
moved, and what it did about it:

- **A loss, fixed**: two of the literal D-tab's
  `carrier_matches_mapped_source` margins went numeric (`[174, 6] ->
  [172, 8]`). Their DAG froze at a sum over the denominators
  `2⁵³·sqrt(N) + sqrt(M)`, constants only, whose common denominator
  carried the binomials' coefficients past the ring's bound. A key
  that is a binomial in roots of CONSTANT arguments (or a rational and
  one such root) is now taken above the line by its conjugate
  (`form.rs`, `rationalize_constants`): its norm is a non-zero
  rational, so no zero source enters. A key over a parameter is never
  touched (the rationalisation that cost 9 rows, above). The literal is
  back at main's `[174, 6]`.
- **Gains, re-pinned with what moved**: `sym_9`'s receipt 1489 (main)
  -> 1517 theorems, none through the ladder; `m10_9`'s registry buys `r2_link`
  4 -> 0 (the tier proves them) and the bracket 58 -> 77;
  `decide_3`'s `r2_link` mapped source `[160, 20] -> [180, 0]`, its
  wall slots `[103, 5] -> [108, 0]`, the bracket's `carrier_on_surface_1`
  `[235, 8] -> [243, 0]`; the parameter D-tab `[166, 14] -> [172, 8]`;
  the mated-box heading row proves (its pin, and
  `coincide/a-heading-through-a-chart-on-a-mated-copy-outgrows-the-doors-budget`,
  closed); the door's `Budget` recourses on `blocks_on_one_floor` and
  `shaft_and_bearing` read `OneConstruction` in both member orders
  (`boxfinish/an-unproven-plane-pairs-recourse-follows-operand-order-under-the-term-budget`
  closed).
- **Fixtures whose premise lowest terms removed**, re-cut rather than
  dropped: the retrying pad no longer retries at the drive's default
  budget, so its rows read it at 64 terms (22 retries); the freezing
  plate's frozen set went 1,044 -> 0, so its row drives at 16 terms (6
  frozen); the bracket certifies whole at `1e3·ε`, so the duplicate row
  drives it at `2e3·ε` (two leaves). The blend-turn quiet row's turns
  now prove, so it asserts that; the two clauses it read have no
  fixture left (`the-quiet-law-has-no-unproven-blend-turn-left-to-read`).

## The design (weighed 2026-12-10, three designers, two rounds)

**What is wrong.** The cause is the representation, not the 512-term
wall. The quotient form records how a value was computed, not what
the value is. Each sum multiplies its two denominators together, and
nothing divides a common factor back out. The real mitre graph,
replayed in exact arithmetic, shows it:

| posture | largest form |
|---|---|
| today's | 3.5 M terms |
| lowest terms, roots knowing their squares | 354 terms (276 over 78) |

Under the second posture all eight rows reach the zero form.

**The final state.** One invariant replaces rule A's walled pass
(`sqrt`/`abs`), rule E's cancellation steps, the zero normalisation,
the constant-denominator fold and the `0/D` freeze. Each of those
approximated it piecemeal.

- **The form is a quotient in lowest terms.** A multivariate GCD
  defines it.
- **The denominator is stored as keyed factors.** The factors are
  pairwise coprime and square-free, and never multiplied out. A sum
  takes the factors' least common multiple.
- **Cancellation runs cheapest first.** Trial division by the held
  keys is the fast path; the GCD comes after.
- **`sqrt` and `abs` know their squares inside the product**
  (`Poly::mul`). The relation acts as a product is formed, not in a
  later pass behind a size wall. That is forced by the nested root
  `|ê| = sqrt(ê·ê)`: its argument is 1 only once the inner root's
  relation has acted. Measured: with roots opaque and rule A applied
  at the end, the chords stay non-zero, at 106 722 terms.
- **Transcendental atoms stay opaque.** A form past the budget still
  freezes into an atom.

**Budget.** `Form::mul`'s gate (`|a|·|b| ≤ max_terms`) is the wrong
gate under a form that cancels. The measured walk has 52 products
past 256 term pairs, the largest 20 358 pairs, and every one cancels
back under 300 terms. The budget splits into two bounds:

- a reach bound on a held form's size, per half;
- a work bound on a product, a division or a GCD, which fails typed
  (`Budget`).

The numbers come from the Rust prototype's time on the door. The
replay needs at least 280 terms per half and 20 358 pairs. The door's
256 was set by the old form's mitre cost and is re-derived.

**Build order.** Each step is measured on the exported rows.

1. The root relation in the product, keyed factored denominators,
   exact trial division, and the budget split.
2. Splitting new keys against held keys and root arguments.
3. An in-repo multivariate GCD (square-free split, then lowest terms).

The mitre rows are not pinned green before step 3. Steps 1 and 2 peak
at 1 543 terms.

**Not this.**

- A Zero decided by evaluating at random points (E7: "probability
  never enters inside a leaf").
- Re-spelling the construction.
- Raising the wall.
- Accepting the limit.

**Sequenced elsewhere.**

- The finite-field evaluation screen, which stops climbing early on a
  margin that is no identity. It is its own item. Within this build it
  is a test-only oracle.
- Rule B (`sin²`), and the disc's blend joints. Their forms stay at 28
  terms or fewer in every mode; their cost is the trig rules.
- FLINT is not linked. The kernel is MIT/Apache and C-free (precedent:
  `inari`'s backend), so FLINT is at most an offline oracle.

**Decided** (Ev, 2026-12-10, PR 8917): "yes, of course! good catch." E12's sentence now reads lowest terms, with `sqrt` and `abs` as algebraic atoms.

## 2026-12-10 — the fix pass after the two reviews

Both reviews (`review/lowterms-r1.md` on `sym/lowterms-review-r1`,
`review/lowterms-r2.md` on `sym/lowterms-review-r2`) found no false
proof and an exact gcd. What the adjudication took, and what was done:

- **The build under `sym-profile-testing`**: `signed.rs`'s test called
  `Form::quotient` with two arguments. The two profile rows it hid are
  re-cut to test their names: the `Terms` freeze is now a product past
  the WORK bound (two 130-parameter sums, 16,900 pairs against 16,640),
  and rule G's clock reads the split (`sqrt(x²/y²) − |x|/|y|`) and pins
  the exact quotient as asked and never dividing
  (`rule-g-s-exact-quotient-is-a-no-op-in-lowest-terms`).
- **The gcd memo's key** is now `(numerator, key, max_work, the ring's
  coefficient bound)`: the gcd reads the ring through its lift and its
  checking division, so a retry attempt at a wider ring is its own
  entry. Kept on the thread, where it was measured.
- **The per-node reduction memo** keys the session's rules, not the
  pass's: the pass's arithmetic knows the roots exactly where the
  session's rule A is on, so the kept-atom ladder's rule-A-off attempt
  is its own entry.
- **`Form::add` reduces root squares** in its numerator: a root below
  the line is a key of its own, so a cofactor carries it (`1/s + s`
  held `s²`). The doc that said otherwise is gone.
- **The keys' invariant, said as it is**: each key is monic and
  square-free, the keys one reciprocal mints are pairwise coprime, and
  two keys of a product may share a factor (`1/(x² − 1)·1/(x − 1)`);
  the form is still in lowest terms and canonical.
- **Budget effects that do not freeze are reported.** A gcd or
  square-free split out of work, an exact division at its step cap
  (now `max_work` steps, which is the old fixed 65,536 at the door's
  512 terms), and a root square held past the budget each note
  `form::fell_short`; the walk marks the node and every node above it
  (`Session::budget_short`), and `froze_on_its_budget` reads it, so a
  decision such a form leaves unproven reads `Budget`. Brown's
  univariate contents, gcds and interpolation are metered in `Work`.
- **`reduce_roots` is not refusal-identical** to a term-by-term
  substitution, and its docs now say so: it forms each power's factor
  before the size check, counts a cancelled monomial against the work
  bound until the pass ends, and reads the degree once per pass; where
  both build, the form is the same. The "all exact; none changes a
  form" of the speed-ups above holds for the forms both spellings
  build, not for where they refuse.
- **`Form::mul_crossed` is the whole product's settle only while every
  gcd answers** and both operands are in lowest terms; at the work
  bound the crossed form can be the more reduced. Its docs say so.
- **`sqrt_rational` splits a factor two out of a constant root**
  (`root.rs`): `sqrt(2f) = sqrt(2)·sqrt(f)`, so two dyadic constants
  that differ by a power of two meet as products of the same atoms.
  It changes the constant normal form, and was recorded only in commit
  messages before this line.
- **The dial-off row that stopped proving**:
  `decide_4_root_quotient_rows::the_split_spelling_is_what_the_quotient_trades`'s
  dial-off arm was `proven` on main and is `refused` here, so "no
  geom-core row stops proving" above was wrong for a non-shipped tier.
  The split spelling `sqrt(N/D) − sqrt(N)/sqrt(D)` met with the exact
  quotient off because the root was minted over `N/D` as written; in
  lowest terms `N/D` is `Q` before any root is minted, with the dial
  on or off, and meeting `sqrt(N)` would need `N` factored. The trade
  is right: the shipped tier refused it on main too, and lowest terms
  gives every tier the meetings the exact quotient gave one.
- **`sym_9_the_drive_writes_the_ladders_receipt`** read `retried 0` at
  the drive's default budget, so its ladder column was never written.
  It now reads the pad's leaf at 64 terms, where 11 of its 1510
  theorems are retried (hosted run 48722099660).
- **The `[178, 2]` reading** of the parameter D-tab, which an earlier
  entry on this branch pinned and then re-pinned `[172, 8]`: neither
  review reproduced it, in any order of the documents, with the gcd
  memo or without, at the head or at `97340a8e99` (r1: 48715425659,
  48715428838, 48717091612; r2: 48713330449, 48715110851). It is
  dropped as a reading of an older tree, not a defect of the branch.
- **The sweep for budget effects that neither freeze nor report**
  (grep `form_in` and `form.rs` for a fallback on `within` or on a
  `None`): the four above, plus `form_in`'s `Form::reduced` (this
  branch's; a budget refusal there now notes `fell_short` too) and
  three on main's ground that predate lowest terms — rule H's rewrite
  dropped past the budget, the per-node A/B pass skipped past
  `EARLY_AB_TERMS`, and its result dropped past the budget. Those three
  are filed, not changed: each moves recourse labels on main's
  documents. What the grep cannot see is a rule that gives up on a
  `None` from arithmetic deep inside it and mints an atom instead
  (`trig`, `root`, `turn`): a refusal noted there is read only when the
  node itself fails, and that class is unswept.
- **The census after the fix pass, paired** (main at the merge base
  `9007f10902`, the pre-fix head `efe187c279` and the fix pass's head
  `12e0dba886`, the probe commit on each; `census_the_door_over_the_corpus`):

  | tree | run | corpus door | `die` | `die_composed_tour` |
  |---|---|---|---|---|
  | main | 48724613036 | 58.5 s | 28.5 s | 15.8 s |
  | main, again | 48729307903 | 59.0 s | 29.2 s | — |
  | pre-fix head | 48729303385 | 104.8 s (1.78×) | 64.1 s | 23.1 s |
  | fix-pass head | 48724618817 | 129.7 s (2.22×) | 79.1 s | 28.8 s |
  | fix-pass head, again | 48726830232 | 119.1 s (2.02×) | 73.3 s | 26.2 s |
  | head, Brown unmetered | 48726818275 | 130.8 s | 78.4 s | 29.0 s |
  | head, sums not reduced | 48726825480 | 125.6 s | 76.3 s | 27.9 s |

  The fix pass costs about 15% over the pre-fix head and puts the door
  at the 2× line. Neither the metered Brown work nor the sum's root
  reduction is the cost (each variant runs as slow as the head); which
  of the remaining changes is (the memo keys, the saved short flags,
  `mul`'s reduce-then-settle) is not measured. No proof kind's count
  is below main's on any document: `die`'s `VertexFusion` reads
  `MarginIdentity` 24 → 40 and `PlaneLadder` `CarrierVerdict` 6 → 10.
- **What moved in the recourse, and whether the gains are real.** Against
  main, `die`'s 56 `VertexFusion` `Budget` rungs read 44
  `OneConstruction` and 12 more proofs; `blocks_on_one_floor`'s 3 and
  `kitchen_sink`'s 1 `PlaneLadder` `Budget` read `OneConstruction`. These
  hold with the fix pass's reporting on, so no gcd, split, division or
  held square fell short on them: they are lowest terms' gains, not a
  budget effect read as something else, and the boxfinish row's closing
  note stands. Against the pre-fix head, four rungs move the other way,
  `OneConstruction` → `Budget` (`die` 1 `PlaneLadder`; `die_pips`,
  `die_tool`, `die_composed` 1 `VertexFusion` each). With Brown's work
  unmetered, three of the four read `OneConstruction` again, so for
  those three the cause is a gcd out of work, which the pre-fix head
  hid. The pins in `coincidence_door` (`blocks_on_one_floor`,
  `shaft_and_bearing`) did not move: editor-core is green on them at
  `dea6317dea` (run 48721129563).
- **Filed**: `a-form-is-not-in-lowest-terms-past-a-declined-gcd` (P3)
  and `a-root-square-held-past-the-budget-breaks-e12s-no-power-of-two`
  (P3), the two E12 deviations the fixes leave, and
  `the-per-node-pass-and-rule-h-drop-a-reduction-past-the-budget-unreported`
  (P3), the sweep's three.

## Closed

Closed 2026-12-11 by PR 8960 (`sym/lowterms`), merged.
