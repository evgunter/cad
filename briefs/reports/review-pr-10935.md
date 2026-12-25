# Review of PR 10935 at `ae163ddca8` (base `213e36fee7`)

**Verdict: APPROVE-WITH-FIXES.** No value moved, the gate does what it is for, and I found no `construction` marked `cap`. One finding should be fixed before the merge: ten of the twelve `unsettled` markers have a class by the gate's own rule, and the row now states a different question for them (finding 1). The rest are sentences and small gate fixes.

Kept rows and patch: branch `scalar/review-bounds-gate`, one commit `d5e86d136e` on the frozen head (findings 3 and 4).

## Findings

**1. MAJOR, BY-INSPECTION, `sure` of the class, `likely` for each constant alone. Ten of the twelve `unsettled` constants are `construction` by the header's own tie rule.**
- `scripts/gates/work-bound-says-what-it-is.sh:25-28` says that a constant that is two classes and cannot be split is `construction`.
- `crates/geom-core/src/sym/question.rs:41-45` already says that the question's `BUDGET` is "Part of the construction, and no cap": what it leaves unproved is spelled the other way, and the body is built on that spelling.
- The same ask runs the shipped ladder with only `decision_read`, `registered` and `read_door` off (`RULES`). So it also reads `COEFF_BITS`, `WORK_PER_TERM`, `REDUCE_STEPS`, `EARLY_STEPS`, `EARLY_AB_TERMS`, `ATOM_DEPTH`, `ROOT_TERMS`, `MAX_MULTIPLE`, `MAX_HALVINGS` and `turn.rs` `STEPS`.
- Spent there, `proves_zero` answers `None`, and two builders take the other spelling:
  - `crates/profile/src/seg.rs:1075`: a quotient direction and not an axis literal.
  - `crates/sweep/src/extrude.rs:1177`: the coordinate as computed and not `T::zero()`.
- `ALIAS_DEPTH` and `ENCLOSE_DEPTH` are honest as `unsettled`. The ask does not reach them, since their rules are off.
- The tracker row lists `BUDGET` through `proves_zero` as a construction (`a-reached-cap-has-no-typed-refusal-of-its-own.md:435`), but its `Not settled` entry (503) asks only whether more work can lose a proof. If that is ever answered "no", the ten would be marked `cap`, which is the costly mistake.
- For `COEFF_BITS` and `WORK_PER_TERM` the row itself says that freezing fewer nodes can lose a proof. So "read, and not known" is not true of those two on any reading.
- Not shown by a run: that each one is met inside the question's 64 terms. `WORK_PER_TERM` may not be reachable there. `COEFF_BITS` should be, from a few products of full-mantissa literals.

**2. MINOR, BY-INSPECTION, `sure`. `unspendable` does not tell a reader that the result can turn on the number.**
- "No factor may reach it" stands only under `construction` (header, line 18), and the help text's "Why" (line 72) speaks only of `cap` and `construction`.
- The body says that where a count always runs in full and the result turns on it, "the reason says so". That holds for `JACOBI_SWEEPS`, and partly for `PROJECT_SEEDS_PER_SPAN`. It fails for:
  - `crates/geom/src/curves/nurbs.rs:226` `SPEED_PIECE_SPLITS`: "every piece is read", while its own doc says that "refinement is not monotone". Raising it can lose an answer.
  - `crates/geom/src/surfaces/nurbs.rs:73` `STRETCH_PIECE_SPLITS`: its doc says four pieces read "less on some rows".
  - `crates/sweep/src/blend/battery.rs:226` `CHAIN_SAMPLES`: "every sample is read".
- One sentence in the header and one in the help text would close it: a count that always runs in full takes no factor either, and its reason says what turns on it.

**3. MINOR, DEMONSTRATED, `sure`. The header says that a loop to a bare number is read, and four spellings pass.**
- `for _ in 0..(64)`, `0..8 * 4`, `0..1 << 6` and `0..0x40` are all green. The header lists as blind "a bare number anywhere **but** in a `for _` range".
- No such loop stands in the three crates today: I ran a wider scan through `site_scan.py`.
- The branch widens `NUMBER` and plants the four. All 98 markers and both self-tests stay green.

**4. MINOR, DEMONSTRATED, `sure`. After the move to `lib.sh`, a dead row reader is followed by a false red.**
- In `gate_row_faults` (`scripts/gates/lib.sh:152`), `index=$(gate_row_index)` runs inside a caller's command substitution, where `set -e` is off. So it goes on with no index.
- Reproduce: a tree with an **open** row cited, and a dangling symlink `work/other/zz.md`.
  - Base: one message ("the work/ row index (awk) exited 2"), status 2.
  - Head: the same message, then "cites work/live/owner — that row does not exist under work/ … or file one", status 1.
- It never turned green: `gate_ok`'s choke point holds when no citation is told as missing. The harm is a second message that sends the reader to file a row that exists.
- The branch adds `|| return`. Both gates then give one message and status 2.

**5. MINOR, DEMONSTRATED, `sure`. An `unsettled` marker may name something that is no open row.**
- `work/live/plan` (no status) and `work/live/program` (kind `program`) both pass, because the call passes `any` (line 142).
- The help text asks for "the open work/<program>/<row> that asks", and the body says that the row has to exist and be open. `pin-cites-an-open-row.sh` refuses both, with `strict`.
- `strict` cannot simply be switched on: its message (`lib.sh:160`) speaks of a pin.

**6. MINOR, BY-INSPECTION, `sure`. The help text leaves out the tie rule.**
- Someone whose bound both refuses and picks something sees five words and "a cap may be raised". Nothing tells them that the mixed case is `construction`.
- That is the case that goes wrong, and only the header has it.

**7. MINOR, DEMONSTRATED, `sure`. The gate reds test code that is not in a `mod`.**
- A `const` or a `for _ in 0..64` in a `#[cfg(test)] fn` or a `#[cfg(test)] impl` reds, though the header says "in the non-test source". So does a `const` under `#[cfg(any(test, feature = …))]`.
- The message has no answer for test code.
- A test's constants in a `#[cfg(test)] mod`, or in a file named `*_rows.rs`, `*_fuzz.rs` or `test_support*`, are not read. The header does not name the file rule.

**8. NOTE, BY-INSPECTION, `likely`. Two `cap` reasons leave out half of the effect.**
- In `crates/sweep/src/blend/build.rs`, a try that fails for any reason sets `hi = size` (594), a spent budget among them. So the size that a refusal states turns on `CELL_BUDGET` and `EDGE_PIECES`.
- That same effect is why `HALVINGS` and `MOST_EDGES` are `construction`.
- I would keep both as `cap`, since nothing but a refusal's text moves. The reason should say it.
- `INVERT_MAX_CELLS` is of the same kind: `carrier_image.rs` `standoff` then states the band's edge and not the distance.

**9. NOTE, DEMONSTRATED, `sure`. Other spellings pass and are not in the header.**
- A `static N: usize`, a tuple, `Option<usize>`, a range, a nested array (`[[usize; 2]; 4]`), an array of `Cap`, `r#N`, and two constants on one line under one marker.
- The other way round: a constant with a literal name in a `macro_rules!` body **is** read, though the header calls macros blind.
- No unmarked bound of these shapes stands in the three crates now.

## Claims

1. **Classes: held for every `cap` and the `floor`. The other two parts are findings 1 and 2.**
   - I read all 11 caps to a reader that refuses, leaves the question open or reads a looser bound.
   - `PIECE_BUDGET`: `on_carrier.rs` `walk_kept` drops a kept piece when it runs out, and `curve_pair/span.rs` `pieces_near` answers the whole span. Nothing is built from either.
   - `MOST_TURNS`: the poison goes through `Real::max`, which propagates NaN, to each reader.
   - `FIT_REMOVAL_BUDGET`: both callers refuse.
   - `RETRY_FORMS`: an ask opens a fresh session, so earlier work cannot spend it.
   - `PATIENCE`: a floor "as evidence" is fair, and the reason is worded so.
   - No `unspendable` marker rests on "another bound ends the loop first".
   - Two doubtful in the safe direction:
     - `deferred.rs:148` `LAST` is `unspendable`, while its reason says what happens past it ("reads as unproven"), which is `cap`.
     - `min_norm.rs` `MINOR_CYCLES` is probably `unspendable`: each cycle drops a point of a corral of about five, and 8 are allowed (`likely`).
   - The six groups of the body: 1 to 5 hold. In 6, "the reason says so" does not.
2. **Reasons: held, with two exceptions.** I checked 16 of the 21 `construction` markers against the code:
   - `one_foot.rs`: four. `min_norm.rs`: three. `pieces.rs`: two. `build.rs`: three.
   - `PROJECT_MAX_ITERS`, `nearest_on.rs` `FOOT_STEPS`, `NEAREST_MAX_PIECES` and `INVERT_DEPTH`.
   - The exception among them: `MAJOR_CYCLES` says "the last iterate … that a floor or a separator is read along", but `hull_norm_inf` takes the iterate with the greatest floor, and not the last.
   - `report.rs:421` `TEXT_BUDGET` says "spells the form shallower", but the explanation under the same constant is cut off, with a line that says where.
3. **`unsettled` is honest: falsified for ten of twelve** (finding 1).
4. **The gate sees what its header says: mostly held; findings 3, 5, 7 and 9 are the gaps.** Planted one at a time:

   | Planted | Result |
   |---|---|
   | no marker: module, `impl`, fn, `pub(crate)`, two lines (after `=`, after `:`), under a doc comment | red |
   | no marker, in a `#[cfg(test)] mod` | passes, as the header says |
   | wrong class; `-` or `--` for the dash; no reason; dash and no reason | red |
   | marker across a blank line, or above an attribute | red twice (unmarked, and stale) |
   | marker two lines up, with a comment or the doc comment between | passes, and rightly |
   | marker two lines up, with another constant between | red |
   | `unsettled` on a closed row; `for _ in 0..64` | red |
   | `for _i in 0..=N - 1` | passes: the bound is a name |
   | constant that a macro call declares, or `$n` in `macro_rules!` | passes, in the header |

5. **Cost to other programs: held, with findings 6 and 7.**
   - The unmarked message stands by itself, and its example fits a stranger's constant.
   - It reds with no question of work on `[usize; 4]` indices, a version number, a bit mask, magic bytes and a hash prime. `unspendable — no loop: …` answers each in one line. That is decided and tolerable, though "a table, a version" would be better examples than "a seed".
   - The message for a bare loop does not print the classes. It points to "this gate's header", without a path.
   - `pin-cites-an-open-row.sh`: output identical to the base's gate on the frozen tree and on eight planted citations (open, closed, missing, moved, moved and closed, with `.md`, a plan). The one difference is finding 4.
6. **Nothing moved: held.** With comments removed, the crates' diff is the five constants and their loops, with the old values (64, 8, 64, 8, 4). The last two are now `u32` where they were `i32` by inference, and the loop variable is unused.
   - The nine docs keep what they said is taken. `PROJECT_MAX_ITERS`, `INVERT_DEPTH` and `MOST_EDGES` are `pub`, and rustdoc does not show a `//` marker. So their docs no longer say "no cap" or name `[failure]`, whose text is "its docs say so" (NOTE, `sure`).
7. **The row's text: held as a list, falsified as a statement.** All 12 constants are named and unit 6's section matches the tree. The question that it gives for them is the wrong one (finding 1). The section says that the old phrase still stands in `geom-brep` and `topo`; it also stands in `question.rs:41` and `inversion.rs:97`, as the body says and the row does not.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 only for the files that I name. The three marked **▲** matter most.

- **▲ Q5, `sure`. Ten reasons are one sentence that is not about the constant beside it.** `sym.rs:3446`, `4863`, `4871`, and seven more in `sym/`: "it decides the form that a node takes, and whether more can lose a proof is not known (work/scalar/…)". It would read the same over any of them, and a reader of `MAX_MULTIPLE` learns nothing about multiples. At 174 characters they are also the longest.
- **▲ Q4, `sure`. `crates/geom/src/surfaces/nearest.rs:56-57` contradicts itself.** The doc says "past which nothing is answered", and the marker under it says that the nearest run reached is returned. The marker is right. This is a class: a marker put under an older doc without reading the two together. `deferred.rs:148` and `min_norm.rs` are others, and I would look at every constant whose doc was not touched.
- **▲ Q1, `sure`. The five classes are written out twice in one file,** in the header (15-24) and in `help_text` (61-72), and they already differ: the header has the tie rule and "No factor may reach it", and the help text has neither. The body and the row have a third and a fourth copy.
- Q1, `sure`. `gate_row_faults` is shared now, but its `strict` branch (`lib.sh:160`) speaks of a pin, and its "missing" text of "the open row that owns the fix". The second gate prints words that belong to the first.
- Q5, `sure`. "A cap may be raised by whoever calls the kernel" (line 72) is a promise that DESIGN `[failure]` marks *Not yet* for all but the offset fit.
- Q2, `likely`. `min_norm.rs`: `MINOR_CYCLES` is "the points it drops at most after each one added". It counts steps, and one step may drop several points.
- Q3, `likely`. The green line's count of bare `cap` constants is the only record of what is left to move, and no planted case reads it. A mutant that counts the typed `Cap`s too stays green.
- Q7, `unsure`. Reasons of the shape "no loop: a name" and "no loop: a degree" are plain and good. "no loop: past it the same product is sorted once" and "every step runs: how far the bracket is opened" took me a second reading.
- Q2, `sure`. `lib.sh:44-48`: the edited comment breaks after "and," in the middle of a line.
- Q6, `sure`. The disclosed remainders are all scheduled (see Deviations).

## What I executed

- The gate at the frozen head: green, 98 constants, 191 files, 1.5 s. Counts by class match the body's table and the nine bare caps.
- Its self-test and `pin-cites-an-open-row.sh`, plain and `--selftest`: green.
- About 65 planted trees, one case each, and the pin gate of the base against the head's.
- 15 mutants of the new gate against its self-test. 12 went red. Three stayed green:
  - The bare-`cap` count, reported under Style.
  - `==` read as a definition: harmless.
  - `i128`/`u128` dropped: the tree's own markers would then go stale and red.
- `scripts/run-gates.sh` on my branch: no gate printed an error. I did not run `--selftest` over all gates.
- Not run, as told: any build, test, clippy or doc build of a crate. So findings 1, 2 and 8 are by reading, and the link from a `pub` doc to the private `MAJOR_CYCLES` rests on the author's doc gate.
- Not read: the five `construction` markers outside my sample beyond their own docs, and how each `unspendable` count moves its result past the ones named here.

## Deviations

- **Disclosed:** `geom-brep` and `topo` in their own PRs (decided); nine bare `cap`s left (the gate counts them, and the row has them); crates above the three not run, and the Rust checks not repeated after the merge of main. The merge was clean and the crates' diff is comments and five names, so I judge that fine.
- **Disclosed, and better than the brief:** the row check moved to `lib.sh` in place of a second copy.
- **Silent:** the pointer to DESIGN `[failure]` left all nine docs (claim 6). The status on a dead index changed from 2 to 1 (finding 4).

The commit on my branch has the session's default git author and no trailer. The worktree is back at the frozen head, detached and clean.
