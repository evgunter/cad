# Review LANE-B — `sym/valuation` at `1179ef43f4` (EX2: one valuation, sealed `Sym`)

Against merge-base `7f164d8698`. Clause: `crates/geom-core/README.md` EX2
(written by `0d6f36eef0`, not touched here).

## Verdict: APPROVE-WITH-FIXES — MAJOR 0 · MINOR 5 · NOTE 5

The seven claims hold where I could execute them: the numbers are sealed
in `sym::scalar`, one function numbers the build and the re-valuation,
no bits moved at any scalar I tried, and the guard rows kill every
numbering regression I planted. The fixes: a test gap on the algebra
side, a `register_equal` difference the item states one direction of,
two doors wider than their purpose, and docs the code contradicts.

## MINOR

**m1. No geom-core row holds that a geometric reading's form is its plain
formula's (claim 3).** `sym.rs:4364` (`form_in`'s `Reading` branch).
DEMONSTRATED: mutant 12 (a reading other than the twelfth takes a frozen
form of its own) survives the whole geom-core suite, run 48643027883 (the
only reds are my probes). Mutant 6 (every reading opaque, run 48642003485)
is seen only through `sin_of_a_twelfth`, by four rule-H rows.
`difference_dot`, the belly and the quartic are guarded only by
editor-core's symbolic columns. The missing row is
`LANE-B_a_reading_is_its_plain_formula_to_the_algebra` in `sym/LANE-B_probe.rs`
here (green at head, red under 6 and 12). `sure`.

**m2. A registration made on a reading no longer reaches its plain
formula (claim 3).** `sym.rs:5335` with `scalar.rs:350`. DEMONSTRATED
(probe `LANE-B_registrations_and_readings`, run 48643027883): after
`register_equal(difference_dot(q,o,n), r)`, `difference_dot(q,o,n) − r` is
proven and `plain_difference_dot(q,o,n) − r` is not. At the merge-base
the two are one node. The item states only the other direction, which I
confirmed. No shipped registrant registers a bare reading (`arc.rs:373-508`
and `sweep/src/swept.rs:800` register point coordinates), so nothing moves
today. `sure` of the behaviour; `likely` it wants a sentence and a row.

**m3. `Sym::lifted` is a general pair-writer at `pub(super)`.**
`scalar.rs:302` takes any `FnOnce(T) -> U`, `U = T` included. DEMONSTRATED
(probe `LANE-B_doors_a_sibling_can_misuse`): `x.lifted(|_| 42.0)` compiles in
a sibling module and puts 42 on `x`'s node. Its two callers are the named
ones (`Lift` is sealed), so nothing is wrong today, but the item's "no
other code in the tier (`sym.rs` and its siblings included) can write a
pair" is false as written. `sure`.

**m4. `Sym::reading` and `Sym::of(SymOp::Reading, ..)` take the plain
node on trust.** `scalar.rs:350`, `:326`. DEMONSTRATED (same probe):
`Sym::reading(Posed::SinOfATwelfth, x, &[])` gives the number `0.5` on a
node whose form is `x`'s; re-valuation answers `0.5`, so EX2's letter
holds, but nothing seals that the form and the operands are one real.
The operand order is kept in step by hand across two files (flattened at
`sym.rs:5562-5585`, unflattened at `scalar.rs:140-153`); the point row
catches a swap (mutants 4, 8), so it is guarded, not sealed. `sure`.

**m5. Docs the code contradicts (claim 7).** All BY-INSPECTION, `sure`.
- `scalar.rs:311` (`minted`): "every caller hands it a number `number` or
  `pair` made"; `hull` (`:446`) hands it `enclosure_hull`'s.
- `scalar.rs:36-40` (`Sym`'s doc) lists three hand-written pairs and
  omits the hull, a fourth numbering (`number`'s doc and the item do say).
- `sym.rs:1384` (`SymNode::literal`): "the one spelling of a literal's
  node: what `from_f64`, `zero` and `one` intern". They intern through
  `Sym::of(SymOp::Lit, x.to_bits(), [])` (`scalar.rs:345`);
  `SymNode::literal` has one caller left (`sym.rs:5754`).
- `Inv` nodes in prose: `sym/manifest.rs:30`, `:283`, `sym/quotient.rs:69`,
  `tests/sym_rule_f_rows.rs:122`. The item says the first three "stand";
  they name a node that is gone (`sym.rs:460` was re-worded for that).
  The fourth is outside the sweep's pattern.

## NOTE

- **n1. `Quotient` is not `Mul(a, Inv(b))` step for step in the early
  walk** (`sym.rs:3877`). `Inv` had a memoised form of its own that went
  through `linearise`, the per-node reduction, rule E and the budget check
  before the product; a quotient normalises only the product, and runs
  `settle(b)` and `recip(b)` once per quotient instead of once per
  denominator. "What is proven is unchanged" is measured on the corpus,
  not structural. BY-INSPECTION, `unsure` any document differs.
- **n2. `closure` and `dag_size` count a reading beside its plain child.**
  DEMONSTRATED (`LANE-B_walk_counts`): plain 17, reading 18, no group.
  `leaf_need` is unaffected; `dag_size` is only printed. `sure`.
- **n3. EX2 calls a literal and π inputs; the code numbers them through
  `number`** (`scalar.rs:116`), and EX2 names two exceptions where the
  code has `lifted` and the hull too (both disclosed in the item). `sure`.
- **n4. Cost, not measured**: three `Vec`s and five interns per
  `difference_dot` (`sym.rs:5562`, `scalar.rs:350`); `sin_of_a_twelfth`
  computes a `sin_cos` at `T` it discards (`sym.rs:5630`). `unsure`.
- **n5. The quotient's rule-H settlement has no row (claim 4).**
  `sym.rs:3864` (`SymOp::Quotient => i == 1`). DEMONSTRATED as a surviving
  mutant: mutant 11 (denominator not settled) passes the whole geom-core
  suite, run 48642151195. The two inputs I ran answer the same under it
  (`a/sin(τ/12) − 2a`; a denominator `sin(τ/12) − ½`, where the numeric
  channel is invalid first), so it looks unobservable behind the output's
  settle; then the line wants a sentence saying so. By reading it is the
  settlement `Inv`'s child had. `unsure`.

## Per claim

1. **Sealing.** Read every constructor; no derive makes one; `Lift` is
   sealed (`lift.rs:23`). Holds for the struct literal; doors: m3, m4, the hull.
2. **One valuation.** `number`/`pair` behind `of`, `reading`,
   `sin_cos_pair`, `quartic_pair` and `point::evaluate`; `hull` is the
   disclosed exception. Probe `LANE-B_constants_are_the_scalars_bits`: the
   constants, literals, `/`, `sin_cos`, `powi`, `atan2`, `select`,
   `difference_dot` and the quartic at `Sym<T>` are `T`'s bits at `f64`,
   `Interval`, `Dual<f64>`, `Dual<Interval>`, `Sym<Interval>` (green).
   `sym/signed.rs:281` values atoms from forms, not nodes; it predates this.
3. **Readings invisible.** Read `reaches`, `reaches_op`, `closure`,
   `dag_size`, `report`, `form_in`, `combine`, `leaf_need`. Five readings
   proven equal to their plain formulas; a registration on the plain node
   reaches the reading. m1, m2, n2.
4. **Quotient.** `(a/b)·b − a`, `1/10·10 − 1`, `a/b − a·(1/b)`,
   `a/b − a·b⁻¹`, `a/sin(τ/12) − 2a` proven; a zero-form denominator
   proves nothing. `a / b` bit for bit at the five scalars; `Probe` is a
   newtype of `f64` (read, not run). n1, n5.
5. **Bit-identity.** The ten rows and the fixed box on `1179ef43f4`:
   default ε 48637692034, 1e-6 48641352960, 1e-12 48642354990, all green.
   Re-pins: run 48618596073's log reads `(2557, 4030)` and `(3251, 7448)`,
   as claimed (its probe branch I did not inspect). `tau`: `repr_bits`
   equal at `Interval`, Debug-equal elsewhere. `chosen_point`:
   `repr_bits` equal over eight boxes. `sym_9` (48643754622, head): symbolic 1489,
   numeric 1864, retried 18, frozen 70, the five columns main reads in
   48625051151 (red against its pin on both, GREEN's row).
6. **Teeth** (run 48643027883; the same table in 48641046416):

   | mutant | revalue row | point row |
   |---|---|---|
   | 1 a reading is its plain node, numbered plain | RED | RED |
   | 7 the original defect (posed number, plain node) | RED | RED |
   | 2 re-valuation reads a reading through its child | RED | RED |
   | 3 a quotient numbered `a·(1/b)` | green | RED |
   | 4 / 8 the belly's or the dot's operands swapped | green | RED |
   | 5 the quartic's two numbers swapped | RED | green |
   | 6, 12 a reading opaque to the algebra | green | green |
   | 11 quotient denominator unsettled | green | green |

   Every numbering mutant dies. 6, 11, 12 are not these rows' to kill
   (m1, n5). Mutant 3 over the whole suite (48643371087) is also red in
   `least_turn_spelling_probe::the_measure_at_a_dual_or_symbolic_scalar_is_the_f64_measure`.
   At mutant 0 the geom-core suite is green beside the probes (48643252288:
   1373 of 1374; the one red is the matrix, which fails on purpose to print).
7. **Docs.** `revalue.rs`, `revalue_corpus.rs`, `m10_p_lift.rs`,
   `INTENT-LITERALS-SPEC.md` read true; the item's raw-slot list omits
   `sym.rs:4225` and `sym.rs:4366-4389`, both correct reads. m5, n3.

## Spec deviations

EX2's exception list is short by `lifted` and the hull (n3); disclosed in
the item, no followup filed. Nothing else departs from the clause.

## Style

Exercised Q1 (prose and constants sweeps over `scalar.rs`, `point.rs`,
`revalue.rs`, the `Lit` spellings), Q2, Q3 (the matrix), Q4 (`Inv`,
`Mul(a, Inv(b))`, "carrying `T`'s value" over `crates`, `docs/*.md`), Q5,
Q6, Q7, Q8 (`scalar.rs` end to end; `sym.rs` at the hunks and walks only).

- **The fix mints small instances of what it closes** (two tables of one
  fact, in step by hand): the literal's node spelled twice (m5), the
  operand order encoded in one file and decoded in another (m4), and
  `Posed::of`'s hand-written list (`scalar.rs:73`; it fails loud). `sure`.
- **`reading` would be harder to misuse if `scalar.rs` built the plain
  formula** (`sym.rs:5562-5631`: four callers each build a plain node,
  flatten operands and name a `Posed`). `likely`.
- **Three node-building spellings in one module** (`of`, `reading_node`,
  `sin_cos_pair`'s closure, `scalar.rs:368-395`); `Reading`'s second slot
  is read past its arity (`scalar.rs:170`); `form_in`'s
  `unwrap_or_else` (`sym.rs:4368`) covers a child already in the memo. `unsure`.
- **`report::explain_node` prints a reading without its payload**
  (`sym/report.rs:293`); the revalue row's `tau` entry cannot fail on
  parting (`revalue.rs:186`) and could say why. `likely`.

## Rubric

- **Idiom / structure 4.** One module owns the fields and the function; m3, m4 hold it back.
- **Test quality 4.** 7 of 7 numbering mutants killed; nothing on the algebra side (m1, n5).
- **Doc / comment honesty 3.** Short and mostly true; four places the code contradicts (m5).

## Executed

Hosted `probe.yml`: 48637692034, 48641352960, 48642354990 (editor-core,
three ε, frozen head); 48643754622 (`sym_9`, frozen head); 48641046416,
48643252288 (geom-core, probes at mutant 0); 48642003485 (mutant 6),
48642151195 (11), 48643027883 (12), 48643371087 (3). Read, not
dispatched: 48618596073, 48625051151. Local `cargo`: none completed. The
build waited 27 minutes for the slot, then compiled geom-core's lib tests
for 24 minutes at load average 22 without finishing; I withdrew it to
free the slot, so every geom-core probe ran hosted. Target dir deleted.
Probes and runtime-switched mutants (`scalar::LANE-B_mutant`) are on this
branch (`sym/LANE-B_probe.rs`, `scalar.rs`, `sym.rs`), not for merge.

## Disclosures

- Isolation: one `ls` of `~/.local/share/cad-work/sym-valrev/` showed the
  names `ana`, `briefs`, `LANE-A`, `row-notes.md`; I opened none. `gh run
  list` output was filtered to my refs before printing. I did not read
  PR 8855; the item's "Decided" section and EX2 were my source.
- Probe refs beside the review branch (probe.yml cancels a run when its
  ref is dispatched again): `sym/valuation-review-LANE-B-g`, `-e6`, `-e12`,
  `-s9`, `-m3`, `-m6`, `-m11`, `-m12`. I force-pushed `-m3` and `-m11`
  once, which the repo's rule forbids even on a scratch ref.
- No method relaxation received. Branch head: the commit carrying this file.
