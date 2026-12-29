# The landing census

What stands between `embedgate/gate` and main, measured at the gate tip
`9053a00a6d` and partly again at `embedgate/merge-main` `85793e605a`.

- `reds.tsv`: every red found at `9053a00a6d`, one line each. Class: `a` also
  red on main, `ab` red on main and stopped by the gate for a reason of its own too
  (the merge lane's check of 2026-12-24, on merge 5), `b` blocks landing, `t` gives no verdict in its cap where main
  passes, `c` needs a re-pin, `d` unclear, `h` a test that passes while a valid
  body in it is refused: also a blocker. The
  `cause` here is the first grouping, by face kinds or by the test's subject.
- `causes.tsv`: the `b` rows regrouped by the exit each body leaves at,
  wherever a refusal was logged. "Traced" means logged on the old gate. The
  merged-gate columns count only tests rerun there: the slow set and mesh by
  this lane, topo's and sweep's fast sets by the merge lane, default eps.
- `repins-owed.tsv`: existing tests whose expectation has still to change when
  the gate lands, what each pins today and what it would pin. Rerun
  at `300744510a`, which took four off: the far-off plate, two `sym_9` counts
  and the public surface door (that one by its source, as the build measured
  carries a patch the test would trip on).
- `repinned.tsv`: existing tests whose expectation the gate branch has changed
  already, `a706d710cd` to `300744510a`, read from the diff and not run. "Not
  the gate's" marks a kernel fix made on the branch, which lands with it. A
  test whose text is unchanged but whose result moves is not in it.
  Clauses are quoted from main at `f838576a79`. "Pin strength" names each pin that
  checks less than it did. The rows with none noted on `injective.rs`,
  `tongue_rows` and `clearance.rs` were judged by the diff reader alone.
- `ask-counts-300744510a.tsv`: what the question is asked in 60 sampled slow
  tests (`time-sample.tsv`): asks, repeats, pairs, splits, seconds.
- `ask-counts-b000da9d4a.tsv`: the same on the merged gate.
- `merged-gate-times.tsv`: the sample on both, taken in turn.
- `slow-ask-pairs.tsv`: each face pair of the slowest asks, asked alone.
- `time-bar.tsv`: the fast-set tests over their CI time bar on the merged gate.
- `hidden.tsv`: bodies the gate refuses in tests that pass. A valid one is a
  blocker, counted apart from the red tests. "Main builds it" holds where the
  body reached the at-rest question: the gate asks that last, after everything
  main checks. A pose refused before the question is not here. Not reread yet
  from `9053a00a6d`: `a_near_tangent_sliver_is_a_cone_of_its_own`,
  `a_section_ends_own_rounding…` and `split_through_a_union_pinch`.
- `pinned-pair-2e98bcd281.txt`: what the V-THROUGH tests stop on at PR 10025's
  head. `test:PASS` there means the test ran to its end past its refusals.
- `landing.tsv`: the blockers still refused at `b000da9d4a` at the default ε, by
  cause, with what is in flight. `reds.tsv`'s last column says what each test
  reads there.
- `trial.tsv`: the tests refused at `b000da9d4a`, run again on a trial merge of
  2026-12-23: `0df9d83fea` (merge-main-2) with PRs 9967, 10091, 10055, 10028 and
  10076, default ε. One row a test: its cause, who holds it, what it reads, the
  first refusal, and what freed it where that is plain. `raw/trialtab.py` writes it.
- `reds.tsv`'s last column, "held by", marks the tests that wait for a run from a
  closed fitted rim, and says on what: the stuck pair's extent read at zero, or only
  that the test passes with the length factor off.
- **A reading holds for its head alone.** `reds.tsv` and `rest.tsv` give the head
  of each row's reading and the latest reading with its own head. A green older
  than merge 3 is marked "to be asked again" (`raw/heads.py`).
- `rest.tsv`: the census's other tests on the same trial merge: each red or
  undecided one, each passing one with a refused body inside, and each that was
  red or undecided before and passes there. Its last column is the same test on
  main where the table has it as red on main too (`raw/resttab.py`).
- `pair-readings.tsv`: for 25 tests that refused a body without printing its
  pair, every refused pair, where it stops, and which lane holds the shape.
  `raw/pair-stops.txt` and `raw/pair-cells.tsv` are the logs it is read from.
- `length-factor-off.tsv`: 216 refused tests at `5b9a410aa4` (merge 3 and probes),
  default ε, with the certificate's length factor on and off (`PROTO_NOLEVER=1`).
  Off is a stand-in for a tighter bound and no proof that one is sound.
- `slow-set-tip-1of2.tsv`: half 1 of 2 of topo's and sweep's slow set on the gate tip
  `be8ea023f5`, default ε, opt 2, 900 s a test, one row a test: the verdict, the seconds,
  the refusal, and the bodies refused inside a test that passes.
- `passes-over-a-refusal.tsv`: the tests of both halves that pass while the gate refuses a
  body in them, with its cause and whether the body is valid. 33 are not in it: 29 that by
  name or doc want the refusal, and four whose refused bodies are leaves of a driven box,
  which the drive splits or reports.
  `causes.tsv`'s last column sums it by cause.
  Validity is read on merge 4 with the gate's refusal logged and let through, so that the
  test's own check judges the body: good evidence, no proof of embedding. The four tests
  with no such check have theirs printed in `raw/validity-probes.txt`.
- `slow-set-tip-rest-1of2.tsv`: the same for half 1 of 2 of every other crate, 1,115 tests.
- `slow-set-tip.tsv`: the whole slow set, 4,709 tests: both halves of topo and sweep
  (2,492) and of the other crates (2,217), with the refusals named alike (`raw/join2.py`).
  At the default ε 4,391 pass, 295 are red, 23 give no verdict. Its last three columns are
  main's own nightly of 2026-12-24 (`b5f71c32d3`, run 51517239357) at the default ε, 1e-6
  and 1e-12: another machine, and a 1,800 s cap. That main is two hours newer than the
  main the tip holds. `slow-set-tip-2of2*.tsv` are the gate lane's own files, whose tests
  outside topo and sweep are in the same tables.
- `gate-a644385f3ea.tsv`: the ten traced tests less one, and the reds of three causes that PRs
  since the tip were to free, on the gate at that head. The rest of the slow set has not been
  read there.
- `raw/slow-exact-checker-cost.txt`: `the_measured_documents_contradict_nothing_at_sym_interval`
  on the tip, by document and predicate: the build's time, the distinct definite margins, and
  what the test's own checker spends on a sample of each. The time is the checker's, at the
  smooth-contact reader's two margins, and main's PR 10178 ends it.
- `caught.tsv`: wrong bodies that main ships and the gate rightly refuses. They are no loss.
- `known-losses.tsv`: bodies main builds that the gate refuses and that need counting by hand. Some
  tests pin the refusal, so no count of reds shows them. The others main's own question
  refuses as well; their tests are red. The column on how a test reads says which.
  ARC-RETURN's shared arc of 64 eps was one: it builds on merge 5 (`139efb1dead`) at
  1e-9, 1e-6 and 1e-12.
- `slow-set-m5-1of2.tsv`: half 1 of 2 of topo's and sweep's slow set on merge 5 (`139efb1dead`),
  1,286 tests, default ε, 900 s a test, run in two parts on 2026-12-24 and 2026-12-28.
- `by-name-139efb1dead.tsv`: slow tests asked by name on merge 5 on 2026-12-28, default ε,
  3,600 s a test: those that had no verdict in 900 s, and those merge 5 was to free. Its last
  three columns are what the finish door was asked, in how long, and the dearest one body.
  `d2_no_input_reaches_a_panic` asks 4,893 bodies in 959 s: 504 s of it on its input
  `boss_union`, and 433 s of that at the fillet radius 1e-6, where 14 torus tubes against
  the box face `1v1` each run to the 65,536-pair budget and are refused, 27 to 39 s each.
  The two `cut_cylinder` replays were stopped by hand at 3,354 s and 2,178 s, not by the
  cap; main has no verdict on them at 1,800 s either.
- `landing-table.tsv`: a line a cause over the 295 reds and 23 no-verdicts of the slow set.
  A red with no refused body in it that main's nightly has too is MAIN; one with a refused
  body stays at its cause.
  It gives the tests, in how many the gate refuses a body, who holds it and how that is known.
  "By title" is a guess from an open PR's title, not a run. A body the gate refuses is
  taken for valid unless its cause says not (a pin, a re-pin, KISS-VOID); it is not
  checked one by one. `raw/landing_table.py` writes it.
- `traces.tsv`: the tests no lane held, each with its pair, the stop, and whether
  the body is valid, read at `be8ea023f5`. PRs 10310, 10311, 10451, 10498 and 10509 went
  into the gate after it. `raw/traces-on-the-tip.tsv` is the log.
- `no-verdict.tsv`: the 34 of them with no verdict, and whether a refused body
  already shows before the cap (`raw/undec.py`).
- `raw/missing.py`: the slow tests of a build that no run of the census has asked;
- `ask-log.patch`: refusal-log.patch and a line for each body the gate is asked, to
  `CAD_ASK_LOG`: its faces, seconds, cell pairs and verdict. It sits in the one function every
  door asks through, so a door added later is counted too. For the run on merge 6.
- `refusal-log.patch`: logs each solid the at-rest gate refuses, to
  `CAD_REFUSAL_LOG=<file>`. Measurement only; it applies to the gate at
  `50f58971d5`. With `slow-set.nextest.toml`, the cap, it is for the run of the
  whole slow set on merge 4.
- `witnesses.md`: solids to ask that no test builds.
- `raw/buckets.py`: counts the refused tests by arm, shared cell and face kinds.
- `raw/kinds.py <test>...`: runs tests under the pair logger, which re-asks
  each pair of a slow ask alone and writes its face kinds and verdict;
- `raw/pr-10100-gaps.txt`: V-NEAR and V-ARC-CORNER on `embedgate/gate-with-smooth-corners`
  (04b48b49c0): for each pair refused, the shortest edge at the corner they share
  (what says whether a finer floor helps), and below it the corners and the least gap between the faces at a distance r from it, in metres (`raw/gap3.py`).
  A curved edge's corner angle is its chord's;
- `raw/pr-10100-pairs.txt`: every pair refused in the tests run on that branch, with
  its kinds, shared cell and stop (`raw/stops.py`);
- `raw/fam-pairs.tsv`: what each pair of a slow ask costs alone, for the tests with
  no verdict and the five refusals new at `b000da9d4a`, as far as they have run
  (`raw/fam.py`);
- `raw/cell-traces.tsv`: for 24 of the tests the trial still refuses, each finding
  with the cells that no face was presented on, from the traced runs of 2026-12-22
  and 23 on older heads (line numbers are those heads');
- `raw/`: the local runs' results and the scripts that make the tables.
- `refusal-trace.patch`: logs each finding of the at-rest gate with its face
  kinds and the departure arm's exits (`CAD_GATE_LOG=<file>`);
  `CAD_GATE_PASS=1` then lets the body finish. Measurement only.

Not covered: the tests in `never-run.txt` have no result from anyone.
`unreached.txt` is the longer list the tip probes missed. The slow set was run
at the default eps alone.

## Merging main from PR 9827 (`56ce68e7be`) on

Two things break when it meets the gate, both met on a local merge:
- a doc-comment conflict at the head of `crates/topo/src/injective.rs`;
- `crates/sweep/tests/germ_sphere_torus_placements.rs` builds a `Budgets`
  without the gate's `max_decisions`.

`merge-6-a0016677372.tsv` is the census's tests by name on merge 6 (a0016677372), batch by batch as they are read; its first line says how each column was read.

`merge-6-against-main-9d6cc2903a.tsv` asks batch b's refused tests on main of 29 December, by main's own question; its first line says what that can and cannot tell.

`raw/rerun-on-main.sh COMMIT` asks the 89 tests of `main-same-refusal-names.txt` again, on any main commit: those refused alike on merge 6 and on main 9d6cc2903a (60 red, 27 that pass over a refusal, 2 without a verdict).

The rerun's list is `main-rerun-names.txt` since 29 December: those 89, the 14 embedded on 9d6cc2903a, and the 30 where main refuses a body but not as merge 6 does (133 in all). `main-sliver-where-merge-6-stops-otherwise.tsv` names the 12 of them main refuses `Sliver`. `over-a-box-files.txt` names the sweep, topo and mesh test files whose bodies hold a value over a box (`param_over`): where a loss like PR 12028's would show; not asked whole.

`solids-before-12036-against-main-5dbd3b19450.tsv`: main's own question of every
finished `f64` solid of 62 tests of mesh and sweep (the ball, rod, cone and donut
sections, and the slowest sliver and germ rows), one line a solid, at ε 1e-9.
`before` is main `8fcfe1457b7067140b38dcc58c63d4018f31ab59` of 28 December, which
holds neither PR 12036 nor PR 11224 nor PR 10576; `after` is main
`5dbd3b19450cdfa4fb4486b78838f805d7b05d57` of 29 December. **Of 1,151 solids asked
on both none is lost and 63 are won**; splits go from 436,042 to 201,356 and the
asks from 6,718 s to 1,085 s, four tests at a time on one box. All that landed
between the two commits is in the difference, not PR 12036 alone. All 1,400
solids asked at the second are `Embedded`. The 249 with no `before` are random
rods past the 700 s cap of the first run. Two tests' `before` figures (the rod a
millionth short of the pole, the donut turned a quarter) were taken with PR
12036's cut already in, since without it they had no end. The set holds no
closed spline wall and no fillet. `raw/ask-solids.py` asks the same tests again
on any commit and prints what moved; `raw/ask-every-finished-solid.patch` is the
probe it needs.

`sweep-slow-reds-2a4ce41365e.tsv`: the reds of the 707 tests in the 69 sweep test
files that ask the embedding question, slow set included, at ε 1e-9 (8) and
1.37e-12 (21), on PR 12051's head `2a4ce41365e`: where each stops and its text. The
last column is the same test on main `0ae19f465d`, the main that head was merged
with. All are red there with the same text, so none is PR 12051's.

`slow-tests-without-a-verdict-on-merge-6.tsv` counts, by file, the slow tests of topo and sweep that merge 6 holds and the census never read at any head: its lists were made on merge 5 and not made again. `.txt` beside it names them, less the thread lane's 52. A further 2,084 slow tests have a verdict at an earlier head only. The fast sets are the merge lane's and are not in either count.
`-small-crates.txt` names those of geom-brep, geom-core, mesh and step-export. No other crate was listed.

**Merge 6's counts are lower bounds**, here and in every table of it: they count the tests picked, not the slow set.

## A list is made on the head it is for

**No list of tests is carried over a merge.** After a merge, list the tests again on the new head, every crate, the slow profile included, and run `raw/check-list.py LIST HEAD`. It fails while a test has neither a verdict nor a stated reason. No count of a head is given as a total before it passes.

- `asked.tsv`: every test asked, passes too, with the head, the ε and the verdict. `raw/verdicts.py` makes its rows from a run's log.
- `not-asked.tsv`: the tests left out on purpose, with the reason.

`step-import-by-cause.tsv`: step-import's reds on merge 6 by cause, beside main's own answer.
`raw/main-ask-each-finish-40d88241647.patch` is the probe that asks main, with the door imports
come in by (`finish_assembled`); `raw/main-ask-each-finish.patch` does not have it.
