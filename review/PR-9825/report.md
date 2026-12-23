# Review of PR 9825 (`oneround/main-reds`)

Frozen head `9752c4817d32e5b7c29a2517c422361b52c637ea`, merge base
`ae39766ecc`. Nothing later on the branch was read. The PR has since moved
to `b906976722`, and its body now describes that later head.

## VERDICT: NOT-MERGEABLE-AS-IS

One reason: the frozen head turns an existing default-set row red (M1). The
row pins, by name and in its doc, the behaviour the fix reverses. The fix
itself held up. In every probe that completed there was no false `On`, no
false `Off`, no body that built and now refuses, and no newly answered arc
the exact oracle rejects. If the row is restated deliberately and m1 is
answered, what is left is APPROVE-WITH-FIXES.

## Findings

### MAJOR

**M1. An existing gating row is red on the frozen head, and the contract it
pins is reversed.** DEMONSTRATED. Confidence: sure.
`crates/geom-brep/src/curve_face/slack_end_rows.rs:518`,
`a_far_roots_run_in_the_gap_beside_a_held_end_refuses`, assert at `:569`.
The row is not in `.config/nextest.toml`'s slow list, so the PR's own gate
runs it. Its doc says these arcs must refuse because "a two-valued reading of
that run, as not joined, answered these arcs"; the head answers them. With
the old walk put back (stop at the first gap) the row passes at all three ε,
so this diff is the cause. The 23 arcs that now answer each pass the row's
own oracle, `settled_meetings`. What is shown is therefore a pinned contract
reversed with its row left red, not a wrong answer.

```
$ CAD_TOLERANCE_EPS=<1e-6|1e-9|1e-12> <geom-brep lib tests> a_far_roots_run_in_the_gap
slack_end_rows.rs:569:5: assertion `left == right` failed: (answered, refused)
  left: (60, 0)
 right: (37, 23)
test result: FAILED. 0 passed; 1 failed          (the same at each ε)
```

The body as first read did not mention this row. The body as edited at
2026-12-23 00:34Z says a later head restates it, with the same 60 / 37 + 23
figures. I have not read that restatement.

### MINOR

**m1. The change contradicts a sentence of the geom-brep README, and the PR
does not say so.** `crates/geom-brep/README.md:1708-1710` (clause C5): "A run
with a point in the gap, an end included, or whose certificate did not
finish, joins neither way, and a root whose place turns on such a run
escalates over it." Read literally, a run with one point in the gap and
another decided off escalates; the head reads it `Off` and answers. The
sentence came with `188181b769` (PR 9733), which Ev approved on 2026-12-22.
There is a counter-reading: the sentence is about runs left undecided, and
the old walk already answered `Off` when an off middle came first.
Confidence: sure that the literal text and the code disagree and that the PR
is silent; unsure whether this is a design change that needs Ev or a wording
fix. It needs an explicit answer before merge.

**m2. "An off middle anywhere answers `Off`" is not true.**
`carrier_distance.rs:507-510` says "wherever in the run that piece lies", and
the body says "anywhere". The walk is depth first, earlier half first. After a
gap middle, the left half can hold a stretch wholly in the gap, which halves
without end and spends all 64 pieces before the right half is read. The run
then reads `Uncertified` although half of it is decided off. Confidence: sure.
Measured over runs whose first middle is in the gap, whose ends are within ε,
and which truly go past Kε:

| ε | runs | still `Uncertified` | differs when the carrier is reversed | furthest off, missed |
|---|---|---|---|---|
| 1e-6 | 2794 | 268 | 296 | 44.4ε |
| 1e-9 | 4191 | 197 | 221 | 41.0ε |
| 1e-12 | 353 | 6 | 6 | 29.2ε |

It refuses loudly, as the base did, so this is a false claim and an
incomplete fix rather than a regression. In this sample `Off` was only ever
found at piece 2 or 3, never later. The row under "Rows to lift" is red on the
head and shows one case.

**m3. Which diagnosis is kept is not pinned.** The doc promises "the first
such reading's diagnosis". A mutant that keeps the last one instead survives
all 22 rows run in `slack_end_rows`, `end_gap_edge_rows` and `end_rule_rows`.
A refusal's reported margin can change with nothing going red. This is a
reporting path, not a soundness path. Confidence: sure for those three
modules; the rest of the crate was not run against the mutant.

**m4. The item filed for PR 9017 describes the wrong failure.**
`work/oneround/main-red-the-s2-probes-gate-sequence-takes-fillet-half-turn-since-pr-9017.md`
is titled "no longer data-independent within a class" and asks whether the
reading should "not take it data-dependently". On the head the row's two
data-independence asserts pass; what fails is the pinned tail list
(`review_s2_probe.rs:102`), because `fillet_half_turn` now sits between
`fillet_leg_reach` and `fillet_leg_fit`. The attribution to PR 9017 is right
(C8). Whoever takes the item is sent after a property that still holds.
Confidence: sure.

### NOTE

**n1. The mesh header's "one ulp (2.2e-16 m)" is two ulps.**
`d9_mesh_goldens.rs:58`, and the body. The corners move from
0.7999999999999998 to 0.8, a difference of 2.22e-16; an ulp there is
1.11e-16. The metre figure is right and the count is not. Confidence: sure.

**n2. `cut_cylinder`'s doc does not add up.** `revalue_corpus.rs:716-722`
gives 2569 + 2 + 296 + 208 = 3075, but the row pins 3081. "Net of what it
replaced" would lower the total, not raise it, so 6 decisions have no stated
source. The boss, plate and torus arithmetic does add up. Confidence: sure of
the sum; unsure what the 6 are.

**n3. The plate row now compares about half the checks it did.** Paired checks
went from 7542 to 3563, then 4061. The streams stop at the first difference,
so every later check goes unread in this row. The PR says so and names the
ONECOPY item that owes the fix, but the re-pin leaves nothing that goes red
if the lost half is never recovered. The row still pins its parting and its
choices. Confidence: likely.

**n4. "These are the end reads" is not visible in the boss row.** With the
head's end reads removed, `boss_union`'s in-step and check counts do not move
in the row or in the full census (8678 compared, 4779 checks both ways): a
middle read replaces each end read one for one. This does not refute the
+3 across PR 9591, which I did not rebuild. Confidence: unsure.

**n5. A semantic conflict is coming.** `origin/splice/gap-end-escalates`
rewrites the same function and edits both `slack_end_rows.rs` and
`torus_ring_rows.rs`. It keeps the stop at the first gap that this PR removes.
Whichever lands second will have to choose between the two rules, not just
merge text. Confidence: likely (that branch's diff was read, not built).

**n6. The 64-piece budget buys nothing past piece 3 in the runs sampled.** See
C5 for the cost and m2 for the piece counts. Confidence: likely; the sample
is conics against cylinders, spheres and tori only.

**n7. An `Uncertified` run that a refusal then rests on has its record
spliced as superseded.** `run_within_reading`'s tail calls
`splice_superseded` for every reading but `On`. The head now puts up to 64
pieces behind that call instead of one. The shape predates the PR.
Confidence: unsure that it matters.

## Claims

- **C1, stands (executed).** Every caller was read. The boolean readers test
  only `== On`, so they cannot change. At the `cross` door the arcs that newly
  answer all pass the exact oracle: 36 at 1e-9 in one probe, and 73, 14 and 23
  at 1e-9, 1e-6 and 1e-12 in another. None went from answered to refused.
- **C2, stands (executed).** No false `On` at `f64` or `Interval`, and no
  `Off` on a run whose truth is on. The arm (walk finished, gap kept) looks
  unreachable, since a gap piece only ever halves; that part is reasoning.
- **C3, stands for the ends as handed (executed).** Swapping the two ends gave
  0 differences at `f64` and `Interval`, diagnosis included. Reversing the
  *carrier* does change answers (m2). At the door 2, 5 and 227 arcs answered
  in one direction and refused in the other at 1e-9, 1e-6 and 1e-12. Only 4
  of those (all at 1e-12) refuse on this predicate, so most of it is not this
  function's.
- **C4, stands on what completed (executed).** Six boolean operations per
  pose, old walk against head. A dome on a rim offset by k·ε (40 values of k):
  24 newly built at each ε, the unions tier-3 valid, volumes agreeing across
  operand order to about 1e-15. Hemisphere, torus at 45° and tilted tube: no
  change. Near-Villarceau rod on a torus: all 84 refuse both ways at 1e-6;
  **at 1e-9 and 1e-12 it hit my 500 s limit and gave no result.**
- **C5, measured.** Over 300 runs the old walk refused: 4.30 µs and 1.1 pieces
  per run before, 82.75 µs and 45.6 pieces on the head (test build). About 19
  times dearer per refused run, and bounded. See n6 on whether 64 is the
  right stop.
- **C6, stands for the main path (executed).** Eleven switches over 22 rows,
  with M1's row left out because it is red unmutated. The new row kills "stop
  at the first gap", "settle a gap piece" and "ignore the gap". Dropping the
  diagnosis, `On` with a gap kept at exhaustion, `Off` at exhaustion, ends
  unread, and `On` at exhaustion with no gap are killed by other rows.
  Survivors: `On` for (finished, gap), equivalent as in C2; ends in ascending
  order, which moves cost and not the answer; last diagnosis kept (m3).
- **C7, stands in part.** Mesh: executed either side of PR 9015's merge
  (`ae3e141ad`, `01aaf811f`). Same position and triangle counts, identical
  boundaries, only the four named corners move, and diagonals change. Torus:
  the sums check; the histogram was not re-taken. Revalue: rows green and sums
  checked except n2; the PR 9083, 9529 and 9514 attributions were **not**
  verified. My one attempt on 9529 suppressed the wrong recording channel and
  so tested nothing.
- **C8, one item checked end to end (executed).** The PR 9017 item: green at
  `bba16986e`, the merge's first parent, and red at the merge `7e5ad060d`. A
  stale pinned list, not a wrong answer (m4). The other three were read only.
  The PR 9446 item is the one to look at first: a boolean whose answer depends
  on operand order may be a wrong answer and not a moved count. Unsure.
- **C9, stands (read only).** No rounding bound is held, combined or decided
  at `f64` in the diff, and no text advises loosening ε.
- **C10, no hosted verdict exists for this head.** CI run 51196062550 was
  cancelled: every kernel, app, lint and slow-set job shows cancelled or
  skipped. Only `closure` (51196062491), the change filter and the merge ref
  finished green. Local runs are listed below.

## Spec deviations

- Reversal of the pinned far-root refusal (M1): SILENT in the body as first
  read; reported in the body edited after the freeze.
- Disagreement with the README's C5 sentence (m1): SILENT.
- PR 9529's recording leak left unfixed: reported in the body.
- geom-brep's whole slow set not run locally: reported in the body.

## Rows to lift

For `slack_end_rows.rs`. Compiled and run on the frozen head, where it is RED:
`left: Uncertified(Some(.. margin -2.256486164586846e-9 ..))`, `right: Off`.

```rust
/// **A run reads alike along its carrier and along the carrier turned
/// end for end.** The circle of radius 1 near a Villarceau circle of the
/// torus R 1 / r 0.25, ε 1e-9: the run's first middle stands 2.26ε off,
/// in the gap, its left half within 10.6ε, and its right half reaches 41ε
/// off. Read from the right the run is off.
#[test]
fn a_run_off_past_a_stretch_in_the_gap_reads_alike_from_either_end() {
    use super::carrier_distance::{RunReading, run_reading};
    let band = band();
    let surface = torus(1.0, 0.25);
    let circle = |turn: f64| {
        Curve3::Circle(geom::Circle::new(
            geom::Frame::new(
                Point3::new(
                    -5.394_822_480_091_442e-12,
                    0.249_999_999_223_397_77,
                    2.550_715_758_550_252_7e-8,
                ),
                Vec3::new(0.249_999_985_296_826_57, 0.0, 0.968_245_840_348_197_2) * turn,
                Vec3::new(
                    -0.242_349_996_994_912_8,
                    -0.968_168_844_457_555_6,
                    0.062_574_496_228_794_44,
                ),
            ),
            geom_core::Size::fixture(0.999_999_996_775_222_9),
        ))
    };
    let (a, b) = (3.581_415_678_010_538, 9.817_477_041_295_106);
    let there = run_reading(&surface, &circle(1.0), (a, b), band);
    let back = run_reading(&surface, &circle(-1.0), (-a, -b), band);
    assert_eq!(back, RunReading::Off, "read from the far end");
    assert_eq!(there, back, "the same run, its carrier turned");
}

```

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. **Q8 was not done**: I read
`run_within_reading`, its readers and the changed rows, but no whole file end
to end.

- **S1 (Q4).** `carrier_distance.rs:497-517` now carries a rule that the README
  states the other way (m1). The README is not in the diff. The place to look
  for more is any prose saying a gap point settles a run's reading, in
  `cross.rs`, `pose.rs` and the splice items. Confidence: sure.
- **S2 (Q5).** `carrier_distance.rs:182-201`: the `RunReading` variants are
  documented as facts about the run ("a point of the run decided past the
  band's zero"), but the walk reports what it found within a budget.
  `Uncertified` can hold a run with a decided-off half (m2). The function doc
  says "the walk read off"; the enum doc does not. Confidence: sure.
- **S3 (Q5).** `RunReading::Off`'s own doc admits a second meaning, a run
  "which decides nothing about the run". One variant means both "decided off"
  and "undecided, folded". This PR rests its argument on `Off` being a
  decision, which makes the overload worse. It predates the PR.
  Confidence: likely.
- **S4 (Q2, Q7).** `carrier_distance.rs:538-542`: that the second end is the
  cheap one to read first is a convention of one caller, held by a comment in
  the callee. Nothing enforces that callers hand `(root, end)`, and only the
  torus counts would notice, as a cost. Confidence: likely.
- **S5 (Q7).** An `Option` captured and mutated inside the bisection closure,
  then matched against the walk's result, is an awkward way to carry one
  fact. It needs a four-arm match in which one arm looks unreachable and
  nothing says so. Confidence: unsure, taste.
- **S6 (Q1).** The old behaviour is described in four places in one file: the
  `run_within` doc, the `run_within_reading` doc, the enum doc and the inline
  comment. This diff edited three of them and left the enum's. The same rule
  in several spellings is how S2 happened. Confidence: likely.
- **S7 (Q2).** `carrier_distance.rs:475`, "A run a piece's middle of which is
  not decided on the surface", and the two list items below it in the same
  form, are very hard to parse. Confidence: sure, taste.
- **S8 (Q2, class).** The revalue docs grow by a paragraph of history per
  re-pin ("then ... then ... main's later merges took 5 off"). The numbers in
  them are checked by nobody, and n2 is one that does not add up. The same
  shape is in the mesh goldens header (n1) and probably in any row whose doc
  narrates its pins. Confidence: sure of the pattern.
- **S9 (Q3).** The new row's fixture depends on a middle landing in the gap by
  symmetry, and it asserts that premise first, which is good. It covers only
  the easy side, an off middle found at the second or third piece; the case
  the doc's "wherever" promises has no row. Confidence: sure.
- **S10 (Q6).** "Not run locally: geom-brep's whole slow set" is disclosed
  without a schedule. M1's row is in the default set, so a default-set run of
  the one crate the kernel change touches would have shown it.
  Confidence: likely.

## Rubric

- **Idiom and structure: 4.** A small change in the right function, all
  readers fixed at once; marked down for the captured `Option` and the
  caller-order convention.
- **Test quality: 3.** The new row checks its premises and kills the mutant
  that matters; marked down for a red neighbour, the unpinned diagnosis and no
  row for a late off point.
- **Doc and comment honesty: 2.** Unusually open about attributions and gaps,
  and the mesh and PR 9017 attributions check out; but "anywhere" is false,
  the README clash is unmentioned, one item is mistitled, and two stated
  figures are wrong.

## What was executed, and what was only read

Executed, on the frozen head unless said otherwise:

- geom-brep `curve_face`: 448 passed, 1 failed (M1), 2 ignored at 1e-9 and at
  1e-12; 447 passed, 2 failed, 2 ignored at 1e-6. The second failure,
  `no_certified_miss_on_a_graze`, is red with the old walk too and is already
  filed.
- geom-brep `curve_pair`, conic distance and shared run: 330 passed, 1 ignored.
- topo `torus_ring_rows`: 5 of 5. mesh `d9_mesh_goldens`: 2 of 2. editor-core
  revalue rows: 12 passed, 1 ignored. The sweep row the PR closes with two rim
  neighbours: 3 of 3. Each at the default ε, 1e-6 and 1e-12.
- 11 behaviour switches on `run_within_reading`; randomised probes of runs and
  of the `cross` door at three ε; five body families (C4).
- Historic builds: `profile` at `bba16986e` and `7e5ad060d`; `mesh` at
  `ae3e141ad` and `01aaf811f`.
- `scripts/work.py lint`: ok.

The old walk was reproduced by a switch in the head's build, which also takes
the ends in ascending order as the base did. The merge base itself was **not**
built, so every "old against head" figure rests on that switch.

Only read: C9, three of the four filed items, the 9083 / 9529 / 9514
attributions, the splice branch, and the PR's hosted-probe claims. Not run:
geom-brep's, topo's and sweep's whole suites, clippy and the gate scripts.
