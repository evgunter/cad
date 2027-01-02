# Reread of the mends of findings 1 and 2

Head `63e2b1cab41` (`newverbs/thread-by-size`), merge base with main `34abbac723`. Only the two mends were reread. Probes r1 to r8 are in `crates/editor-core/tests/sz_probes.rs`, and the mutants in `sz_mutants_reread.py.txt`.

## Verdict

**APPROVE-WITH-FIXES.** Both mends are right, and I could not break either. The head is red by its own tests, though: two fail here or on the hosted run, and each has a small cause in the unit (A and B). They must be green before the merge.

## Findings

**A. MAJOR for the merge, trivial to fix: a census test of `editor-core` is red, and the unit did it.** DEMONSTRATED, here and on the hosted run at all three tolerances.
`crates/editor-core/src/eval/wire.rs:2112` adds the decision `EvalRead::ThreadLength`, and `:2128` gives it words. `decision::census::every_rendered_decision_has_a_row_and_words` (`decision.rs:159`) wants a row in `Decision` for everything worded: "`editor_core::EvalRead::ThreadLength` is worded and has no row". The doc at `wire.rs:2109-2111` says that no refusal ever renders this decision, so its words are never read. It is red on no check run of the merge base.

**B. MAJOR for the merge, trivial to fix: a viewer test is red, and the unit did it.** Seen on the hosted run (`test (app)`, default eps), not run here.
`nodes::plain_text_tests::no_production_code_spells_a_sentence_by_the_kernels_door` refuses `.sentence().to_string()` in `crates/viewer/src/props.rs:2171-2174`. The merge base does not have that line. It came with the unit (`a2bb753469`) and not with the mends, so the head that I reviewed first had it too. **My first report missed it**: I ran the viewer's `all` binary and not its unit tests, and did not say so.

**C. NOTE: M6 against M7 is told to build "one construction of the same variables".** DEMONSTRATED (r7).
Two free lengths of one value are told which slot should read which variable. Two rows get only the general sentence, because `gap` (`coincide/replay.rs:874-885`) looks a symbol up among the free variables alone. It is true and less useful. Naming one row in both sizes is the way through, and nothing says so.

**D. NOTE: `observed` now follows an index too.** DEMONSTRATED (r8).
`Doc::observed` (`doc.rs:2085`) asks `computed().is_some()`, which takes in `Computed::ByCount`. A construction that reads an index counted by a measured count is now refused at the door and on load. Before, the door took it, the file loaded, and the run refused. That is the better answer, and it goes past sizes, so the PR body should say it. A file saved with such a read no longer loads; it could not have built.

**E. NOTE: nothing holds the document's scope in a row's symbol.** DEMONSTRATED by mutant.
With the scope left out of `RowLength::symbol_in` (`threads.rs:396`), all 25 tests of the two files pass. The code is right as written. It matters for a host that began as a copy of its part, where the two tables have one id. Leaving rows out of the symbols registered first (`coincide/replay.rs:343`) also survives; that affects order alone.

## Mend 1: a row's length is known by its row. HELD

| Input | Proof or key | Result |
|---|---|---|
| M6 and M6 of one table | structural | right |
| M6 and M7, both 1 mm | unproven | right |
| The same row in two tables | unproven | right |
| A row's pitch and a free length of 1 mm, or a typed 1 mm | unproven | right |
| M6's diameter and six times its pitch | unproven | right |
| `p + d` and `d + p` of M6 | structural | right |
| A written size that reads `a.pitch`, as its pitch or as its diameter | structural | right |
| `2 * p` and `p + p` of M6 | unproven | safe; two readers of one free variable do the same |

- Each of these gives the same answer after a save and a load, and after the table is renamed.
- **No stale answer.** I made 11 edits in a row with one kept proof store and one prior evaluation: M6 to M7, two rows swapping names, a row's number changed, the row removed and put back, and a size moved to another table. After each, the proofs equal a fresh door's, and the coincidences and keys equal a fresh run's.
- **Circles** drawn by a pitch and a diameter, through six redefinitions: every key equals a fresh run's.
- **An inlined part**: inlined twice beside a host with its own M6, the three tables stay three, and no two pitches are alike. The unit's own test covers a pinned part. I did not run a proof between a host's face and a pinned part's.
- **A pattern**: a row cannot read an index, so its length is one for every member. That is by inspection; the unit's test covers a written size in a family.
- M6 to M7 does rebuild the circle that reads only the pitch, as the author says.
- **Mutants**: the table, the row's name, which length, the symbols and the key by row are each held by at least one test (6 of 6 killed). The two in E survive.

## Mend 2: what follows a definition follows a size. HELD

- A slot that reads a measured length through a size is refused at the door, as through a definition. So is a block whose height reads a size that measures it.
- The claim over `s.diameter`, and over a formula of it, now holds.
- `VarDef::computed` matches every kind with no wildcard, and dropping `Size` from it fails two tests.
- I read each remaining use of `.defined()` and `VarDef::Defined` in `editor-core`, and the ones in the viewer and Python that ask what a variable is. No other walk skips a size. What is left either asks for a plain definition on purpose (a constant zero, an anonymous formula) or concerns anonymous variables, which a size never is.

## What I ran

- `editor-core`, lib and `all`, per-PR profile: 4006 run, 4004 passed. The failures are A and `every_suite_file_is_aggregated`, which is my own two probe files.
- The unit's two test files, 25 tests, all passed, the slow proof row among them.
- Probes r1 to r8, and the first round's p1, p5, q1, q2, q3 and q7 again.
- 9 mutants, reverted.
- Hosted, read and not run: lint, the Python suite and the slow set pass; `test (app)` fails on A and B; `viewer app feature` fails on B alone.
- Not run: the viewer and Python suites here, and the rest of `editor-core`'s slow set.

Reread 12:09 UTC, 2027-01-02.

---

# Review of PR 12432, "A thread's size is a value of a document, read from a table"

Frozen head `5d652b3520dc96e7479e2ca8afa942639f507a48`, unit `5a83828b1ba..5d652b3520d`.
Probes: branch `newverbs/review-size-zrftmo-probes`, `crates/editor-core/tests/sz_probes.rs` (p1–p10, q1–q8) and `sz_mutants.py.txt`.

## Verdict

**NOT-MERGEABLE-AS-IS.** One MAJOR: the coincidence door certifies as structural a flush that only holds because two different rows list the same number. Finding 2 belongs in the same fix round. Both are local repairs, and the rest of the unit is sound: the numbers are right, no edit that I tried left a stale body, and the load checks hold.

## Findings

### MAJOR

**1. Two different sizes are proven flush when their rows merely share a number.** DEMONSTRATED (q1, p2).
`crates/editor-core/src/doc.rs:4166-4192` (`size_in`) binds a row's lengths as plain constants. `analysis.rs:1627-1653` (`var_env_symbolic_pinned`) gives a symbol to each *free* variable only. So in the symbolic run a row's pitch is an exact constant, and two rows that list one number cancel.

- Input: the corpus document `blocks_on_one_floor`, two blocks with heights `a.pitch` and `b.pitch`. `a` is row X (5 m, 1 m) and `b` is row Y (6 m, 1 m).
- Result: the two end caps come back `Proof::Structural(CarrierVerdict)`, and 2 of 9 coincidences are structural. The `unproven-coincidence` finding for the end caps goes away.
- Control: the same heights as two free lengths typed `1 m` give `Unproven`, and 1 of 9 structural.
- Two *written* sizes are right, since their quantities are free variables.

For whom: the author of a model whose parts meet only because M6 and M7 both have pitch 1 mm. They are told that the flush follows from the model. One `DefineVar` of either size breaks it. In the shipped table these pairs share a pitch: M1.6/M1.8, M2.2/M2.5, M6/M7, M8/M9, M10/M11, M14/M16, M18/M20/M22.

It breaks VR8 (`VARIABLES.md:97`: two typed `5 mm` are distinct). It also breaks the unit's own comment at `param_source.rs:124-126`, which says that a row's length is keyed by the size's identity "as a free variable's is its id". The key does that and the symbolic environment does not. No test covers it.

### MINOR

**2. An observed length hidden in a size passes the door that should refuse it, and a legal claim fails.** DEMONSTRATED (p1, q3). *Fix before merge.*
`Doc::observed` (`doc.rs:2083-2088`) lists `Defined | Pose | Pose2`, and `observed_outputs` (`doc.rs:2170`) reads only `.defined()`. Neither knows `VarDef::Size`. Take a written size whose diameter is the measured output `m`:

- A slot reading `s.diameter` is accepted, saved and loaded. The same thing through a plain definition is refused with `ConstructionReadsObserved`. The run then fails.
- A block whose height reads a size that measures that same block is accepted too, and fails in the run.
- A claim over `s.diameter` fails, although claims may read a measurement. The same claim over the plain definition holds.

It fails loud, so it is not MAJOR. It is the clearest case under claim 5.

**3. An edit that changes only the pitch rebuilds nodes that read only the diameter.** DEMONSTRATED (q2).
A round shank of radius `0.5 * s.diameter`: M6 to a written 6 × 0.75 recomputes 2 of 2 nodes, and so does 6 × 0.75 to 6 × 0.5. The source key of a flow-bearing slot changes, from the row's tag to an expansion (`param_source.rs:127-138`), and then to the new anonymous ids of the retyped lengths. The PR body says in bold that the edit "rebuilds the nodes that read a length of that size which changed". The unit's test uses only a slot where this does not show. Nothing is stale.

**4. The nearest names offer a wrong thread for an inch name.** DEMONSTRATED (p6).
`threads.rs:48-56` takes the first run of digits as millimetres. `1/4-20` and `G1/4` are offered M1.6, M1.8 and M2, where the thread asked for is 6.35 mm or more across. `#10-24` is offered M10, M9 and M11. A name of 400 digits parses to infinity, every distance ties, and it gets M1.6, M1.8 and M2. `M6x0.75` is offered M6 first, with nothing said about the pitch being different.

**5. That refusal does not name the designed way through.** DEMONSTRATED.
`expr.rs:2309-2327` says "name a thread that the table has, or add this one to it". For M6x0.75 the design's answer is to write out the diameter and the pitch, and the sentence never says so.

**6. Python cannot catch `no_thread`, which the stub documents.** DEMONSTRATED (Python probe).
`Doc.eval` of a formula that reads a size with a missing name raises `EvalError` with variant `definition_refused`, and the table is spoken as `#1:f7e7…`, not `threads`. `pncad.pyi:4385` and `:4670` both promise `no_thread`. The unit's Python test checks only the message, so it passes.

**7. `SetVarValue` on a size or a table gives a way through that does not work.** DEMONSTRATED (p4, q7).
`edit.rs:8238-8252` and `:5392`: the refusal says to "redefine s as a free variable". Doing so is refused, because a variable's kind is fixed. It also says that a table "is defined by an expression". The sentence predates the unit for other kinds, and the unit added two more to it.

**8. `VARIABLES.md` was not updated, and three of its rules are now short.** BY-INSPECTION.
VR3's list of definitions (line 34) has no table and no size. VR5 (line 68) says that an `Expr`'s leaves are a `VarId`, a rational, `turn` and `0`, and a size's length is now a fifth. VR2 says that a name is optional, and these two kinds must have one. The unit changed none of this page.

**9. Most of the contract that the new code states is not pinned by a test.** DEMONSTRATED: 26 of 30 mutants survive the unit's Rust tests. They are listed under claim 10.

### NOTE

10. **Odd characters in a name load and print raw.** DEMONSTRATED (q6). `ThreadName::new` refuses only an empty name and outer spaces. `"M6\nx: built"` loads, and its refusal prints over two lines, so a file can forge a line of output.
11. **A written size of `-6 mm` or `0 mm` is accepted at the door.** DEMONSTRATED. A table's row with the same number is refused. The extrude fails later.
12. **A formula cannot read a size that the same edit mints.** DEMONSTRATED (q4). `Formula::fresh(1)` refuses with "read the entry as a thread's size", and no formula form does that. Reading it by name works.
13. **A bare size name in a formula is called undeclared.** DEMONSTRATED in Python: `"screw" is not a parameter this document declares` (`parse.rs:299`), and it is declared. By inspection, the viewer then offers to create a variable with that taken name.
14. **The viewer's inspector says that a selected size "is edited on its row in the Variables pane"** (`pane/properties.rs:78`, `:246`). That row cannot edit it. BY-INSPECTION. The missing editor is on a row; this sentence is not.
15. **Python has no list that shows a table or a size.** `vars` says that it "lists every named variable once" (`pncad.pyi:5541`) and omits both. It already omitted other kinds.
16. **Correction to the tracker row:** it gives M24 as held by `jscad-fastener` and `screw_thread_lib`. `bd-warehouse` 0.4.0 also lists `M24-3`. The number is right.
17. **Correction to the dispatcher:** the per-PR set of `editor-core` has now run on this head and passes. On the hosted side, 3 check runs succeeded and 19 were skipped, because the PR is a draft. So the gate proper is still to run.

## Claims

1. **Right numbers: HELD.** All 23 rows equal the ISO coarse series as I know it, `ISOthreads.js` of `jscad-fastener` 3.0.5, and the `M{d}-{p}` names of `bd-warehouse` 0.4.0. `screw_thread_lib` 0.0.6 agrees on M8, M12, M20 and M24. No first-choice size from 1.6 to 24 is missing. I did not have the ISO text itself.
2. **Numbers stand once: HELD** for save and load. The file holds the rows once and a reference; written lengths keep their unit.
3. **Refuses by name with a way through that works: BROKEN** (findings 5, 6, 7, 13). The run refuses by name in a slot, a variable, a claim, Python and the viewer, and heals when the size is re-pointed. A cycle and a size over a non-table are refused typed. After a table is deleted, declaring a new one of the same name does not heal its sizes; re-pointing them does. A count that reads a size was not run.
4. **Rebuilds exactly the readers: BROKEN, on the safe side** (finding 3). I found no edit that rebuilds too little. With a pitch reader and a diameter reader: M6 to M7 rebuilds 1, an identical second table 0, 6 × 0.75 to 6 × 0.8 rebuilds 1, the same size again 0.
5. **Every pass knows the two kinds: BROKEN** (findings 1 and 2). These work: rename, delete, splitting out and inlining a part, a family through a size, sensitivities (6.0, as expected), and 64 Monte-Carlo samples. Intervals ran only inside the coincidence proofs. Undo of an edit to either kind, and a part pinned by another document, were not run.
6. **Files: HELD**, with note 10. Zero, negative, non-finite, unknown unit, repeated name, missing source, spaced name, unnamed table and wrong kind all refuse typed. An empty table loads, and so does a size whose name is missing, which is by design. Older files: the committed `.pncad` documents are untouched by the unit and their tests pass.
7. **`Dimension` to `VarKind`: HELD.** The sentences say no less, and Python's `var_kind_mismatch` carries `thread_size` and `thread_table`. "is declared thread's size" lacks an article.
8. **Nearest names: BROKEN** (finding 4). `m6`, `M 6` and `M6x0.75` are sensible.
9. **Bears part 2 and what follows: MOSTLY.**
   - One call that cuts a thread has what it needs in `s.diameter` and `s.pitch`.
   - A table from another document needs a second definition arm beside `Threads`, and nothing has to come out.
   - What would have to change is the source and the standard. `source` is one free string for a whole table (`threads.rs:203`), so a clearance column or a tolerance class with its own source has nowhere to name it. The 60-degree flank is stated only in the module's doc (`threads.rs:11`), so a second standard with another angle needs a field that files written now do not have.
   - It is held as `[variables.text]` holds a font: in the document, one value, nothing looked up on the machine.
10. **Tests can fail: BROKEN for most of it.**
    - *Killed (4 of 30), by the unit's Rust file:* the door's check of the table's kind, unsorted nearest names, a negative length, a lookup by prefix.
    - *Killed by the unit's Python test, read and not run with the mutant:* a name with spaces around it.
    - *Survive, and my probes show a changed answer:* the load check of the table's kind; a wrong pitch for M14; a wrong pitch for M1.6; a carried size keeping the source document's table; a written size keyed by its id; a size not bound for each member of a family; a size not reaching its index; the table left out of a size's reads.
    - *Survive, and my probes show no change either:* case-blind lookup; the key without which length it is; a row counted as a constant; an infinite length; a diameter left unchecked for sign; an empty name; a diameter of any dimension; an unnamed table at load; an unnamed size or table in a fresh entry; a fresh size left out of the check on fresh reads; the unit lost on load; size equality not bit for bit; a stale size not cleared; a size not expanded; a read of a size counted once; the check that a written size reproduces; a claim's reads skipping a size. Some of these may be equivalent.
    - No other `editor-core` test makes either kind (searched), so a mutant that survives the unit's file survives that suite.
11. **Guide, stub and docs true: BROKEN** (findings 6, 8, 14, 15). The guide's example runs, through `test_guide.py`.

## Deviations

- A table is a definition arm, where DESIGN says that it is free or read from elsewhere: disclosed in the PR body.
- No clearance and nothing else listed by pitch: disclosed, on the row.
- Both kinds must be named: disclosed in the PR body, **SILENT** in `VARIABLES.md`.
- The new expression leaf and the new definitions: **SILENT** in `VARIABLES.md`.
- Row lengths are constants in the symbolic run, against VR8: **SILENT**.
- The rebuild claim is wider than what the code does (finding 3): **SILENT**.

## Scores

- **Idiom and structure: 4.** `VarRead`, `SizeDef::try_map` and one `ThreadSize` over two payloads fit the crate well. The lists over `VarDef` that do not fail to compile are what let finding 2 in.
- **Test quality: 2.** The unit's ten tests are clear and two of them drive real edits, but 26 of 30 mutants survive, two wrong shipped pitches among them.
- **Honesty of docs and comments: 3.** The PR body is candid about its deviations. The bold rebuild sentence, the stub's `no_thread` and the unrevised `VARIABLES.md` are not true.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q7, Q8 on the `editor-core`, Python and viewer parts. Q6 is answered under Deviations. The first two matter most.

- **Q1, Q7. `doc.rs:2083`, `doc.rs:2170`, `repetition.rs:692`, `edit.rs:1119`. Sure. Matters most.** Four places ask "is this variable computed from others?", each with its own `matches!` or accessor and no exhaustive match. The unit updated two and missed two, and the two it missed are finding 2. The class is a partial list over `VarDef` that a new kind falls through in silence. The crate's encoder refuses wildcards for exactly this reason (`param_source.rs:80`).
- **Q4. `VARIABLES.md:34`, `:68`. Sure. Matters most.** The page states closed lists of definitions and of leaves, and the unit extended both. Whoever reads VR5 to learn what an expression can hold is told something false.
- **Q4. `persist/check.rs:1757-1760`, `edit.rs:3584-3592`. Sure.** The fields became `VarKind` and the docs beside them still say "dimension" ("The dimension the definition reads it at"). The class is a type changed under prose that describes the old one.
- **Q3. `a_threads_size_is_a_row_of_its_table.rs:450`. Sure.** `assert_eq!(rows.len(), 23)` is the only check on the whole shipped table, and M6, M8 and M10 are the rows whose numbers other tests touch. A typed-in table is the one part that a reader cannot verify by reasoning.
- **Q2. `param_source.rs:124-126`. Likely.** The comment says that a row's length behaves as a free variable does. That holds for this key and nowhere else, and nothing enforces it. The symbolic environment does the opposite.
- **Q5. `threads.rs:48`. Likely.** `number` reads as the number that a name holds, and it is the first run of digits taken as a diameter in the row's unit. That is an assumption about metric names inside a type that is meant for any standard.
- **Q7. `refactor.rs:3473-3484`. Unsure.** `placeholder` builds a size on a row named `carried`, which no table has, so that it can be replaced later in the same action. It works, and it puts an invalid value through a public door to get round an ordering.

## What I ran

- `editor-core`, lib and `all`, per-PR profile: 3992 run, 3991 passed. The one failure, `every_suite_file_is_aggregated`, is my own two probe files.
- `editor-core`, slow set: stopped after 280 of 1653, since the rest would have taken hours here. 275 passed and 4 were cut off by my stop. One failed: `a_boolean_over_a_wide_box_leaves_its_nominals_record`, which an open row already has as red on main (`work/pointlink/main-red-an-edge-face-search-over-a-wide-box-reads-an-edge-enter-where-its-nominal-does-not.md`). I did not run it on the base myself.
- `editor-core`, 475 tests from both sets picked by name (definitions, variables, refactoring, repetition, snapshots, sensitivities): 471 passed. The other 4 share a process-wide collector and failed only because I ran them in one process; each passes alone.
- The Python suite: 1237 tests, 1233 passed and 4 skipped as nightly-only.
- 18 Rust probes and one Python probe. One (`p7_files`) panics on a mistake of mine, and q6 replaces it.
- 30 mutants, switched at run time in one build, over the unit's ten Rust tests and over my probes. They are reverted; the unit's `src` is unchanged on my branch.
- The viewer's `all` binary: 957 passed and none failed when I stopped it at 7 minutes, so it was not run to the end (1916 tests). The ones that the unit touches (`named_source`, refusals, recourses, properties, undo) were run to the end apart: 132 passed.
- Not run: the hosted gate, other crates' suites, clippy, release builds, undo through these two kinds, a part pinned by another document, a count that reads a size.

Started 05:24 UTC, reported 06:56 UTC, 2027-01-02. No time lost to a queue: only my own builds held the slot.
