# Review: the read door (PR 8459) at frozen head `2214484da1`

## Verdict: NOT-MERGEABLE-AS-IS

The door's arithmetic held against everything I threw at it: no member escaped in 20,000 random programs. What blocks the merge is around it: three unit-owned rows are red in every build I made, a certified document is lost, an existing row runs 22× slower, and the drive-level soundness rows cannot see an unsound enclosure.

## MAJOR

1. **The three node-store rows are red in every build of this head I made; "built alone takes 3 leaves" did not reproduce.** DEMONSTRATED, sure.
   - `a_drive_serves_a_node_result_once.rs:136` and `a_nodes_result_at_the_symbolic_scalar_is_its_keys.rs:296` fail "retrying: the drive has more than one leaf" built alone (`-p editor-core`) at CI's profile (twice), alone at the repo's default profile, and alone with the midpoint fix reverted.
   - The merge base passes that premise.
   - `cargo tree` shows no workspace crate's features differ between `-p editor-core` and `-p geom-core -p editor-core`; only geom-core's third-party dev-dependencies and proc-macro-side features do.
   - **A likely source of the "by build" reading** (mechanism DEMONSTRATED, its bearing on the author's run unsure): on this toolchain two worktrees that share one `CARGO_TARGET_DIR` produce the same artifact hash. After I built the merge base there, `cargo test --no-run` in the head worktree said "Finished in 0.10s" and handed back the base's binary (no read-door tests in it). "3 leaves, 22 retried" is exactly main's documented behaviour.
   - Severity: if an answer really differed by build it would be a D9 failure. I saw no such difference; I saw a head that certifies the 1e4·ε pad whole at 64 terms, and fixtures whose premise is gone.
   - Consequence: claim 8 at drive level (store on or off, one thread or many) is untested on this head, because the rows stop at their premise.

2. **Certified mass is lost.** DEMONSTRATED on the head; main's side is the author's figure.
   - Tilted cut ± 0.05: `certified 0 refused 1` at the root.
   - Tilted cut ± 0.4: the leaves [-0.1, 0], [0, 0.1], [0.1, 0.2], [0.2, 0.3] are each refused `FlipCrossing` with empty evidence and are not bisected.
   - The door turns "bisect until certified" into a terminal refusal that names nothing. I did not trace the parting check, so I cannot say the door only exposes the other defect.
   - On main, PR 8455 changes what the drive does with such a leaf, so this answer may differ there.

3. **Cost: an existing row runs 22× slower.** DEMONSTRATED, sure.
   - `m10_7_r2_probes_interval::r2_a_zero_term_budget_reproduces_the_tier_off_verdict` takes 94.2 s on the head against 4.3 s on the merge base (default profile, same machine). At CI's profile the head takes 17.7 s.
   - The two modules `m10_7_r2_probes_interval` + `m10_3_driver_interval`, alternated twice: base 45.1 / 46.3 s, head 109.8 / 104.0 s.
   - The row still passes, so at a zero budget the door changes no verdict and is pure overhead in a many-leaf drive. That is a test dial, not the shipped budget, but "no leaf costs more than 1.03× main's" and the twice-main stop rule do not survive it.
   - Also `a_sliver_wrapped_…_sliver_terminal_not_budget` 5.2 → 8.7 s, and `a_planted_flip_…` 20.9 → 9.0 s (faster).

## MINOR

4. **The drive-level soundness rows cannot see an unsound enclosure.** DEMONSTRATED, sure. Both tilted-cut rows (member rebuilds at ± 0.025 and ± 0.4) stay green with the unary remainder dropped and with the product's cross term dropped.
5. **The author's unit rows miss six of my mutants** that only my probe catches. DEMONSTRATED.
   - Halved remainder (confirms override 4), flipped sign in the reciprocal's derivative, flipped ∂/∂x of `atan2`, a straddling `select` reading one arm, a straddling `abs` read as identity, an unscaled remainder in `lin`.
   - Three more were green on every row until I added one: range not rounded outward, memo kept across a moved bracket, expression alone in place of the intersection.
   - `the_first_order_enclosure_holds_every_member` is containment only; other rows do catch a 1000× wider enclosure.
6. **The normal-form method is close to dead.** DEMONSTRATED. `climbed` is false whenever the point reading refutes the margin, which is almost every margin with a definite sign.
   - `x·y − x·y + x − ½` over x ∈ [1, 2], y ∈ [3, 5] is `x − ½` at every member and stays undecided on [-0.5, 2.5].
   - The cost instrument reads `form (0, 0ns)` on all four documents. The body reports "only on a climbed ask" as a cost choice, not this consequence.
7. **PR body statements that are false on the tree.** BY-INSPECTION, sure.
   - "Main's side taken" for the node-store files: `a_drive_serves_…:53` still carries the branch's `bracket(1.0e4·ε)`; main has 1e3.
   - `a_nodes_result_…:288-292` says the pad certifies whole at 1e4·ε directly above `retrying(1.0e4, tol)`.
8. **`tally.zero_width` can only read empty.** BY-INSPECTION, sure, and it printed `{}` on all four documents. `read_in` returns before the tally when `opens` is false, and `opens` needs a moving axis. It is no evidence for E6.
9. **The shape report loses the blocking residual** for a margin the door read and left unsettled: `decide_sign` returns before `report::render_node`. BY-INSPECTION, sure.
10. **`Sym::enclosure_over_the_box` is `pub`, has no caller and no test,** and `clippy.toml` and the census name it as the sanctioned route. BY-INSPECTION, sure.
11. **The `#[expect]` reason on `upper` ("it decides no margin") is false for one caller:** `mate/solve.rs:443-445` reads `e.upper() < 0.0` as a sign at `Sym<Interval>`. It predates the unit; the reason text is the unit's. BY-INSPECTION, sure.
12. **Gate blind spots beyond the one the script names.** DEMONSTRATED by planting. `Bounds::lo(m.own_number()) > 0.0` inside `sym/` and `let f = <T as Decide>::sign_within; f(m, band)` both stay green. The census counts a span reported once (a `cfg(not(test))` item) as test-only (likely).
13. **The hosted run built the merge ref** (`77e70e0`, head + main at PR 9071), not the bare head. Its slow set is 122 tests scoped to the diff; `--selftest` runs only nightly. DEMONSTRATED.

## NOTE

- **`meet`'s "kernel bug" assertion is reachable** through `param_over` twice and `sign_within`: a node built over [0, 1], its bracket moved to [5, 6]. No production caller binds a symbol twice in a leaf. DEMONSTRATED by a row, likely harmless.
- **`Checked` decides on `first`'s expression where the value was poisoned by `meet_readings`** (an uncertified or disjoint second reading). Sound for the real; it reads past a defect signal in release. BY-INSPECTION, unsure.
- **The value's half of the intersection cannot produce a definite sign** (a definite sign of a ∩ b is one of a or of b); it matters only for an in-band `Zero` and the margin reported.
- **A node read twice keeps both remainders:** `x·y − x·y` reads ± 2·cross at first order.
- **`m10_6` golden at ε = 1e-6:** the planted flip's `refused sliver_terminal` mass rose. The body says "terminal sliver unchanged". BY-INSPECTION, likely.

## Per claim

| # | Result |
|---|---|
| 1 | **Held.** 20,000 programs, 1,528,521 member checks, 0 disjoint, 0 empty meets, 5,004 door decisions with 0 wrong signs; hull programs clean. Exact last-bit row on sums and products: clean. Limit: the reference is a point interval, so sub-ulp escapes show only on that row. |
| 2 | **Held.** No valid value with an undefined member in 13,743 held reads; 370 invalid-value decisions, none with an undefined member. `Held` matters only at `sqrt`. An unchosen `select` arm is sound through `between`. |
| 3 | **Held.** Posed readings and a met reading meet their formula's enclosure. Opaque, free and hull as stated. The assertion fires only through a moved bracket. |
| 4 | **Held by inspection.** The ± 0.4 opaque mutant was not run. |
| 5 | **Memo held** (session per leaf; a changed bracket clears it; my row is red where it is kept). **E6 held by inspection only:** no differential taken. |
| 6 | **Held by inspection.** The door's `Zero` is never `as_proven` and is counted numeric. |
| 7 | Order held. Of about 20 sampled raw bracket reads, two decide outside the door (`mate/solve.rs:443`, `topo/boolean/face_reading.rs:237-244`); both predate the unit. |
| 8 | Unit level held (sorted axes, pure walk, separate memos). **Drive level not verified** (finding 1). |
| 9 | Not checked beyond `decide_sign`'s record and count calls. The M29 leaves were not rebuilt. |
| 10 | Reproduced on the head, not traced; the reader door was not merged. |
| 11 | **Broken** (finding 3). The head's side of the author's table reproduces exactly, counts and times. |
| 12 | By inspection only: two forms and one flag per node walked, freed with the session or on a moved bracket, no per-ask retention. No 13 GB run. |
| 13 | **Partly broken:** finding 7. The `docm9` row no longer tests the search (its `PLATE_DEPTH` and `PLATE_CAP` never bind). `read: false` appears only where the tier is door-off by definition. |
| 14 | **Partly broken:** findings 4 and 5. Override 4 confirmed: halved is green on the author's rows, dropped is red. |
| 15 | The gate and census ran at step level and passed; the 8 uses match their pins; blind spots in finding 12. |
| 16 | **Held.** Five `Real` implementors, each with `LaneBox`. `Dual<Sym<Interval>>` would pass the door (no instantiation found). |
| 17 | No ratified clause changed. Now false and missed: `sym/scalar.rs:35-38` and `:535-608` ("Everything else is `T::sign_within` verbatim"), and `without_the_algebra`'s doc ("M10-9's set of rules") while it carries `read: true`. The `free_identity` exception is a decision E12's text does not carry. |
| 18 | **Held.** No plain `assert!`; the one `debug_assert!` declines in release. |
| 19 | See below. |
| 20 | Four slow-set reds as the override says. The census red is main's by inspection (the unit touches nothing under `crates/topo`). `test (kernel)` is green, with its slow-set step skipped. The "18 shared reds" cannot be checked from hosted logs. |

## End to end

The change solves the right problem, and the first-order method is the part that works: it takes the cut at ± 0.025 from four leaves to one. Three things are missing in practice. The door makes a leaf complete where it used to bisect, and the drive then refuses terminally on a parting that names nothing. The door has no cost bound where it reads and does not settle. And the second method is unreachable for the margins it would help.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7, and Q8 on `sym/read.rs` end to end.

- **Q1, sure.** `read.rs`'s `node()` is a fourth per-op walk over `SymOp`, beside `scalar::number`, `form_in` and `signed::enclose_indet`. Its derivative rules restate what `Dual<Interval>` already carries. I would also look at `point::evaluate`.
- **Q1, sure.** Three spellings of one intersection: `meet` (asserts), the inline meet in `make` (declines silently) and `Interval::meet_readings` (poisons). `read.rs:329`, `:456-461`.
- **Q1/Q4, likely.** The midpoint fix moved `mid` to `bracket_mid`; the parameter's own centre at `read.rs:629` still reads `mid_param`. A bracket near `f64::MAX` declines there.
- **Q2/Q5, sure.** A doc comment for `Tally` sits on top of `Path` (`read.rs:832-836`).
- **Q3, likely.** `a_free_variable_declines` asserts `is_err()` on a margin that is undecided whether or not the free variable is read.
- **Q5, likely.** The module's soundness section names `free_identity` as the one exception; `scalar.rs` lists `meeting`, the lift and the hull as well.
- **Q6, sure.** The cost table is a measurement with no guard: `read_door_cost_interval.rs` is six ignored instruments, and finding 3 is what an unguarded number looks like.
- **Q7, likely.** `Method::Declined` is a tally category inside the method enum; a thread-local `FORM` flag carries "the form settled it" from `read_in` to `decide_sign`; `Affine::clone_of` copies where the memo's `Arc` could be shared; every literal's form holds a vector of zeros per axis.
- **Q7, likely.** `SymRules::read` sits beside `decision_read`; `without_the_reads()` leaves `read` on. One word names two dials.
- **Q2, sure.** `a_drive_serves_…:49-60`: a stale reason, a missing reason and a doc that cites "`bracket`'s 1e3·ε".

## Rubric

- **Idiom and structure: 4.** One predicate, one door, an exhaustive match with no wildcard; the instrument plumbing is awkward.
- **Test quality: 2.** The unit rows miss six mutants, the drive rows miss a dropped remainder, and the determinism rows do not run past their premise.
- **Doc and comment honesty: 3.** `read.rs`'s own docs are accurate; the body, two fixtures and `scalar.rs`'s impl doc are not.

## Spec deviations

- **Reported:** opaque declines; hull reads its operands' hull; normal form only on a climbed ask; `LaneBox` a supertrait; ± 0.05 not asserted whole; census counted, not built; the list of things not measured.
- **Silent:**
  - no tour cost table (the brief names four drives; the body has two documents and a sentence);
  - asks by path are totals, not per leaf;
  - no cost against expression size, though the reach instrument exists;
  - member rebuilds cover the cut only, not the plate or the tour's first drive;
  - "the enclosure travels with the node" is a per-leaf session map keyed by node id;
  - the suite differential's text looks pre-merge;
  - the consequence in finding 6.

## What I executed, and what I only read

- **Executed:**
  - my probe and rows in geom-core (158 sym tests green on the head);
  - 22 mutants of `read.rs` and `sym.rs` against geom-core's sym rows, five of them again after I added rows;
  - three mutants through an editor-core rebuild (midpoint on the node-store rows; dropped remainder and dropped cross term on the tilted-cut rows);
  - the cost instrument and the ± 0.4 refusals on the head;
  - the node-store rows on three head builds and on the merge base;
  - per-test timing of two modules on base and head.
- **By my two read-only forks:** hosted CI at step level, the gate and its plants, the claim 7 sample, pins, texts, `LaneBox`, deviations.
- **Only read:** `drive.rs`'s leaf protocol, `signed.rs`, claims 6, 9, 12, 18.
- **Not done:** the reader-door merge, a zero-width differential, the memory run, the ε 1e-6 and 1e-12 rows.

## Rows pushed

Branch `<rows branch>`, head `<sha>`, file `crates/geom-core/src/sym/read_review_probe.rs` (wired from `read.rs` under `cfg(test)`). All green on the frozen head.

| Row | Red under |
|---|---|
| `random_programs_hold_every_member` | remainder halved; remainder dropped; clamp under `Checked`; derivative at the centre only; reciprocal derivative sign; product cross term dropped; `atan2` ∂x sign; `select` one arm; `min` spread sign; `abs` straddle as identity; `lin` remainder unscaled; parameter half-width halved; a door that never reads |
| `random_programs_with_hulls_hold_every_member` | the same, except clamp under `Checked` and never-reads |
| `the_enclosure_is_outward_at_the_last_bit` | the range rounded to nearest |
| `a_moved_bracket_is_read_afresh` | the memo kept across a moved bracket; a 1000× wider enclosure |
| `the_first_order_enclosure_is_within_a_stated_width_of_the_range` | a 1000× wider enclosure |
| `a_bracket_moved_under_a_built_node_reaches_the_doors_assertion` | records the head; red where the door reads the expression alone |
| `a_refuted_margin_is_not_read_on_its_normal_form` | records the head; red where the door asks the normal form on a refuted ask (not run) |
| `a_posed_readings_value_meets_its_formulas_enclosure` | no mutant run against it |
| `a_met_reading_is_read_on_its_first_readings_expression` | no mutant run against it |
