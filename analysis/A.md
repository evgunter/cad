# Review LANE-A: `sym/valuation` at `1179ef43f4` (EX2, one valuation)

Reviewed `1179ef43f4` against its merge-base with `origin/main`, `7f164d8698`.
I glimpsed no other lane. No PR comments read after PR 8855's body was referenced.

**Verdict: APPROVE-WITH-FIXES.** MAJOR 0 · MINOR 4 · NOTE 4 (+ 8 style).

The core holds under execution. One `number` serves build and re-valuation. The
readings re-value to their own bits. The ten corpus rows and the fixed box are
green at all three ε. The two parting re-pins are main's own counts, and
`tau`/`zero`/`one`/`chosen_point`/division keep `T`'s bits at every scalar I could
build. The findings: the seal is narrower than the text says (two `pub(super)`
doors let any `sym` module write a mismatched pair, and `lifted` and `hull` are
exceptions EX2 does not name); stale `Inv` prose; and two claims (3, 4) with no
guard in geom-core.

## Findings

**MINOR-1. The seal is `sym`-wide, not `scalar.rs`-wide, and EX2's exception list is
short by one.** (contract-API / spec deviation; DEMONSTRATED.)
`crates/geom-core/src/sym/scalar.rs:302` (`lifted`, `pub(super)`, any `FnOnce(T) -> U`)
and `:429` (`identity_over_free`, any closure) are reachable from every module under
`sym`. Probe `sym::revalue::LANE-A_seal_probe` (this branch) is a sibling of `scalar`:
- `Sym::param(x, 1.0).lifted(|_| 2.0)` gives number 2.0 on a node that `revalue`
  re-values to 1.0;
- `identity_over_free(|_| x + 5)` gives number 1.0 on a node that re-values to 6.0.

Both are green, which shows the forgery compiles and runs. The item's "no other code
in the tier (`sym.rs` and its siblings included) can write a pair" is therefore false.

Separately, `lifted` is an exception that EX2 (`crates/geom-core/README.md:358-361`
names only `meet_readings` and `free_identity`) never ratified. Through `SymOf::map`
with `lift::Embed`/`Bracket`/`Certified` (`lift.rs:51,65,81`), the `Sym<Interval>`
number is an embedding or bracket of the `Sym<f64>` number. It is not the node
evaluated at `Interval`.

The struct doc (`scalar.rs:36-40`) names `lifted`, so this is disclosed in the code.
It is not disclosed in the clause, and no issue file schedules it.

**MINOR-2. `hull` is numbered outside the one function, and three texts say
otherwise.** (doc / spec deviation; BY-INSPECTION, sure.)
`scalar.rs:446-455` numbers a `Hull` with `enclosure_hull` through `minted`. Three
texts contradict that:
- `minted`'s doc (`:311-312`) says "every caller hands it a number `number` or `pair`
  made";
- the struct doc's list of hand-written pairs (`:36-40`) omits hull;
- the item lists hull under "doors that number through it".

EX2's letter is "every other number is made by one function", and `Hull` is an op
with operands. Re-valuation declines a hull, so nothing drifts. The defect is the
text, and an exception the clause does not name.

**MINOR-3. Stale `Inv` prose, and a half-fix.** (doc; BY-INSPECTION, sure.)
- `crates/geom-core/src/sym/quotient.rs:69`: "**(i) The numerators of the `Inv` nodes
  above the form.**"
- `crates/geom-core/src/sym/manifest.rs:30`: "an `Inv` of a `sqrt` atom".
- `manifest.rs:283`: "under an `Inv`".

There is no `Inv` node any more. The diff rewrote the identical phrase in `sym.rs`'s
module docs ("an `Inv` of a `sqrt`" → "a reciprocal of a `sqrt`") but left its
`manifest.rs` twin. The item's sweep says these "speak of the form's reciprocal and
stand", but they name the node op. This is one class: sweep `rg '\bInv\b' crates/`.

**MINOR-4. Claims 3 and 4 have no guard in geom-core.** (test-gap; DEMONSTRATED by
surviving mutants, hosted geom-core whole suite.)
- **M5** made `Reading`'s arity 2, so every walk (closure, `reaches`, `form_in`'s
  expansion, `dag_size`, report) meets the `Group`. All 1366 tests green, run
  48649751989.
  - Editor-core's `sym_9_the_drive_writes_the_ladders_receipt` on M5 (run 48655273924) reads `SymCounts { symbolic: 1489, numeric: 1864, retried: 18, frozen: 428 }`, against 70 frozen at HEAD (the item's run 48616203179). Symbolic is unchanged, so the row fails only on its pre-existing 1489-vs-1436 pin (`sym_9_retry_interval.rs:467`), which is identical to HEAD's. No assertion reads `frozen`. A walk that meets groups is therefore invisible to every gate: the item's "no frozen column moved" was a reading by eye, and its row is already red.
- **M7** stopped settling a quotient's denominator under rule H
  (`sym.rs:3864`, `SymOp::Quotient => false`). All green, run 48650689421.

Rule H's denominator settlement is part of claim 4, and the walks' blindness to
groups is claim 3. Today only the editor-core slow receipts (and the corpus) would
notice either.

**NOTE-1. The revalue guard row, and `revalue_mirrors_every_op_as_sym_builds_it`, cannot
see a mis-numbered entry.** (test-quality; DEMONSTRATED.) Build and re-value now share
`number`, so their equality holds by construction:
- **M4** (`Quotient` as `a·(1/b)`, run 48649290837): killed only by the point op-table
  row and `least_turn_spelling_probe`.
- **M9** (`HarmonicBelly`'s `o` and `n` swapped in `number`, run 48651611318): killed
  only by the op-table row.

The teeth are the op table (against `Interval`'s own op) and the revalue row's
`parted` check, which killed M2 (a reading reverted to the plain node, run 48648335438).
The revalue row's doc (`revalue.rs`, "red where a reading's node is numbered by
anything but the function re-valuation calls") is honest only about the wiring.

**NOTE-2. `harmonic_belly`'s guard samples set `phase = (0, 0)`**
(`scalar.rs:505`). A swap of `x[11]`/`x[12]` in `number` (`:151`) is invisible to both
guard rows, because the inputs are identical. BY-INSPECTION, sure.

**NOTE-3. The reciprocal's own per-node work is gone** (`sym.rs:3875-3882`). Before,
the `Inv` node ran rule-H linearise, the A/B reduction, `cancel_shared` and a budget
check on `recip(b)` alone, and froze alone if `recip` refused. Now the whole quotient
freezes on a refusal, and the reductions run once on the product. I believe this is
equivalent on every reachable input, since `recip` refuses only on a constant's
`exp2` overflow. The evidence is the unchanged `SymCounts`, not construction.
BY-INSPECTION, unsure.

**NOTE-4. `dag_size` now counts each reading node as well as its plain child**
(`deferred.rs:219-226`). It is a diagnostic only (`coincidence_door.rs:1687,3531`),
and "distinct nodes" stays literally true. sure.

## Per claim

1. **Sealing.** Read `scalar.rs` end to end and grepped every `Sym {` and door caller.
   Outside `scalar.rs`, the fields are unreachable. Within `sym`, two `pub(super)`
   doors forge (MINOR-1, probe), and `hull` and `lifted` are doors outside
   `number`/`pair` (MINOR-1, MINOR-2). `of`'s arity check and `operands`' "slot 1 is a
   group" are `debug_assert` only (S5). `opaque`/`param`/`free` are inputs, as EX2
   allows.
2. **One valuation.** Holds. No other op table remains: `rg 'SymOp::Add\b'` hits only
   `number` and the form's `combine`. `evaluate` numbers every op through `number`,
   and `Select` passes the arm it reads twice, as before. `sin_cos_pair` and
   `quartic_pair` take `pair`'s outputs, and `number(Sin/Cos/QuarticDisc/Depth)` takes
   the same `pair`.
3. **Readings invisible.** By construction, every walk reads `kids()`, so it holds.
   `form_in` gives a reading its child's `Arc` and propagates `unknown`. The
   registry walk aliases the reading's own id and inherits its child's alias. The
   only guard is editor-core (MINOR-4, M5).
4. **Quotient.** The `settles` mapping matches (numerator unsettled, denominator
   settled, as `Mul`/`Inv` were). A0's zero rule sees `Mul`. `Sym::div`'s number is
   `a / b` at `f64`, `Interval` and `Dual<f64>`, tangent and decoration included
   (probe `division_is_ts_quotient`). I did not build `Probe` (feature `probe`).
   Rule H on the denominator is unguarded (M7), and NOTE-3 applies.
5. **Bit-identity.** Hosted, at HEAD, `test(/revalue_corpus::/) |
   test(at_sym_a_fixed_box_is_the_build)`, slow, 17 tests each: green at the default ε
   (48637403047), 1e-6 (48645999361) and 1e-12 (48645419939).
   - **Re-pin, independently replicated:** branch `sym/valuation-review-LANE-A-mb` is
     `7f164d8698`, with the pins set to the branch's values and the drift assertion
     removed (run 48638651291). Both rows passed the `(compared, checks)` pin, the
     moved floor and the parting. They failed only on the laundered set (`drifted`
     478 and 234, the defect this unit fixes). So main reads (3251, 7448) and
     (2557, 4030).
   - **Constants:** probe `constants_are_ts_bits_at_every_scalar` is green.
     `tau`/`pi`/`zero`/`one`/`sin_of_a_twelfth` hold `T`'s bits at `f64`, `Interval`
     (bounds and decoration), `Dual<f64>` and `Dual<Interval>`, inside and outside a
     session. `chosen_point_is_intervals_bits` is green over five boxes.
   - **Receipts:** I did not re-run them; I relied on the item's runs.
6. **Guard rows have teeth.** Each mutant ran hosted against geom-core's whole suite.

   | Mutant | Run | Result |
   |---|---|---|
   | M1: reading re-valued through its plain child | 48647891363 | killed by both rows |
   | M2: `difference_dot` reverted to the plain node | 48648335438 | killed by the revalue row (`parted`) |
   | M3: hand pair, posed number on the plain node | 48648814010 | killed by both |
   | M4: quotient as `a·(1/b)` | 48649290837 | killed by op table and `least_turn` |
   | M6: reading opaque to the form | 48650209231 | 4 rule-H rows red, all `sin_of_a_twelfth`-shaped |
   | M8: quartic `Δ`/`D` swapped | 48651151047 | killed by both |
   | M9: belly `o`/`n` swapped | 48651611318 | killed by op table |
   | M5: walks meet groups | 48649751989 | **survived** |
   | M7: denominator not settled under rule H | 48650689421 | **survived** |

   Under M6, no geom-core row sees `difference_dot`, `harmonic_belly` or the quartic
   readings made opaque.
7. **Docs.**
   - Honest: `revalue.rs`, `revalue_corpus.rs`, `point::evaluate`'s doc,
     `INTENT-LITERALS-SPEC.md:45`, the "Corpus reach" and "Verification" sections.
   - Not honest: the sealing sentence and the "doors that number through it" list
     (MINOR-1, MINOR-2), and the `Mul(_, Inv(_))` sweep's "doc mentions stand"
     (MINOR-3).

## Spec deviations

Against EX2: `lifted`, an unnamed exception (MINOR-1), and `hull`, numbered outside
the one function (MINOR-2). Both are disclosed in code or in the item, not in the
clause, and neither has a schedule (Q6).

## Style (not gating)

Q1, Q2, Q3, Q4, Q5, Q7 and Q8 were exercised. For Q8, I read `scalar.rs` (552 lines)
whole. `sym.rs` (~8000 lines) I read only around every hunk.

- **S1.** `combine`'s `SymOp::Reading => Some(a.clone())` and `Group => None`
  (`sym.rs:3969-3970`) are dead: `form_in` returns before `combine` for a reading
  (`:4362-4375`), and no walk reaches a group. That makes a second spelling of "a
  reading's form is its child's". Compare `Quotient`, which says `unreachable!`.
  (sure)
- **S2.** `SymNode::literal`'s doc (`sym.rs:1384-1386`), "the one spelling of a
  literal's node: what `from_f64`, `zero` and `one` intern", is now false. They intern
  `Sym::of(SymOp::Lit, x.to_bits(), [])` (`scalar.rs:345`), so there are two spellings
  of one node, and only `plain_constant` reads the first. (sure; Q4)
- **S3.** `Posed::of` (`scalar.rs:73-83`) is a hand-written census of the enum's
  variants. A variant added to `Posed` but not to it makes `number` return `None`,
  and `reading` then reaches `unreachable!`. This is the "a fix closing a list adds a
  census" trap. (likely)
- **S4.** The group layout ("three to an entry, or two and the next") is spelled
  twice, in `group` (`:202-218`) and `operands` (`:169-181`), and nothing ties them.
  (likely)
- **S5.** `of`'s arity check (`:327`) and `operands`' group check (`:173`) are
  `debug_assert`s. In release, `Sym::of(SymOp::Reading, QuarticDisc, [p, q, s])` from
  any `sym` module numbers a quartic and stores `q` where a group belongs. It is
  contrived, since `of` is `pub(super)`. (unsure)
- **S6.** `lifted` takes any closure where a `Lift` would document intent. This is
  the same door as MINOR-1. (likely)
- **S7.** `number(Sin)` and `number(Cos)` each run the full `sin_cos` pair. This is
  harmless, but the build pays once and re-valuation twice per pair. (sure; perf
  only)
- **S8.** `revalue_mirrors_every_op_as_sym_builds_it` (editor-core) is now nearly
  tautological (NOTE-1), and its doc's "a drifted arm is a false laundering" is a
  class it can no longer see. (likely)

## Rubric

- **Idiom/structure, 4.** One module, one `number`, doors that cannot be misused from
  outside `sym`. Dead `combine` arms and the hand-kept layout and census take a point.
- **Test quality, 3.** The reading and quotient mutants die, but claims 3 and 4 have no
  geom-core guard (M5 and M7 survive), and the equality half of the revalue rows is
  tautological.
- **Doc/comment honesty, 3.** The sealing overstatement, hull listed among the
  "numbered through it" doors, and stale `Inv` prose against a sweep that claims they
  stand.

## Executed

- **Local** (geom-core, build slot): `cargo test -p geom-core --lib -- sym::` at HEAD
  plus probes, 125 passed. The probes by name: 7 passed (5 LANE-A probes and the 2 guard
  rows).
- **Hosted `probe.yml`:**
  - corpus and fixed box at 3 ε: 48637403047, 48645999361, 48645419939;
  - merge-base re-pin replicate: 48638651291 (48638603527 cancelled, wrong filter);
  - mutants M1–M9: 48647891363, 48648335438, 48648814010, 48649290837, 48649751989,
    48650209231, 48650689421, 48651151047, 48651611318;
  - M5's editor-core receipt: 48655273924.
- **Probe refs** (all mine): `sym/valuation-review-LANE-A` (report and probes),
  `-e6`, `-e12` (HEAD), `-mb`, `-mut-M1` through `-mut-M9`.

Probes at `6dece4475f`; this report is the commit on top of it (the branch head).
