# Review of PR 10651, frozen head `929b0f5a22`

## Verdict: NOT-MERGEABLE-AS-IS

One MAJOR, five MINOR, nine NOTE.

Where the stored vertex is on both carriers, `joined` held up: I found no second
crossing left out, apart from ones inside the disclosed rounding charge. Where the
vertex is off an arc by less than ε, which `Consistency::Decide` accepts, a line and
that arc can cross up to about a millimetre from the vertex, and the reader answers
the vertex alone with `joined` empty. Production refuses such loops today as
`NonSimple Crossing`. The differential reads the pair and rules that "neither is
wrong", and the oracle behind the PR's zero cannot flag a pair that holds a line.

My probes are on this branch: `curve_pair/review_probe.rs`, `curve_pair/review_dump.rs`,
`crates/profile/src/review_probe.rs` and `review/`.

## MAJOR

### M1. A line that crosses an arc away from their shared vertex is excused, with `joined` empty (DEMONSTRATED)

`crates/geom-brep/src/curve_pair/pose.rs:2976-2980` (`line_beside_conic`, `Owed::Other`).

**One input, ε 1e-9** (`review_probe::one_loop`; exact check `review/exact.py`):

```
line (1, -1e-4) -> (0, 0);  arc centre (0, 10 - 0.8e-9), radius 10, sweep 0.5, from (0, 0);  line back
```

- By rational arithmetic the line starts 0.05 m outside the circle, is 0.8 ε inside it at
  the vertex, and crosses it 7.97e-6 m (about 8,000 ε) from the vertex.
- Validation today: `NonSimple { segments 0 and 1, Crossing }`. `seg` gives the crossing at its place.
- The instance, with the vertex named by `sharing`: one point, `End(Stop)` on `End(Start)`, `joined []`.
- The differential's `judge_pair`: `Ok(Some(OneStretchNamedElsewhere))`, "Neither is wrong".

**How often and how far.** All at ε 1e-9 except the last bullet.

- `whole_loops`: 20,000 drawn loops of a line, an arc and a line, radius 0.05 to 10 m, vertex off
  the circle by 0.01 to 0.95 ε. In 12,325 the first two cross more than 20 ε from the vertex. The
  instance excuses 3,927 of those. `seg`'s pair reader refuses 2,044 of the 3,927, and 1,455 of
  those loops are refused as `NonSimple`.
- `a_vertex_off_its_arc`: 40,000 pairs, radius to 1 km. The farthest excused crossing that `seg`
  refuses is 4.9e-4 m off (radius 611 m), and 1.3e-3 m where `seg` excuses it too.
- 557 of the drawn loops cross like this and validate today, so `seg` is not clean here either.
- The edge door does the same for a line and an ellipse arc (`draw_joints`, family 1), and over a box.

**Cause.** The module docs say "A found meeting accounts for the root at it, and for no other",
for a pair given in one plane (`pose.rs`, "A root at a found meeting"). The circles' arm does
that (`one_with`, `at`, `left`). The line's arm does not: it takes the vertex for the root on its
side, offers only the reflection, and never asks whether the vertex is at that root.

**Why it blocks.** The PR's own "What to attack" 1 calls this "a wrong profile passing silently",
and PR 10614 would excuse the vertex on this answer. The sliver between the two is under ε deep, so
the maintainers could rule it harmless. The contract would then have to say so. Today
`Meetings::joined`, C5's new sentence and the body all say the opposite. The base has the same gap
(by inspection), so this is an unmet claim and not a regression.

## MINOR

### m1. The zero in the body rests on an oracle that cannot see a crossing with a line (DEMONSTRATED)

`crates/profile/src/plane_differential.rs`, `a_joint_that_the_instance_excuses_has_no_crossing_but_its_own`.
A line's size is `f64::INFINITY`, so `flatter` is infinite and `place² > 2·flatter·ε` is never true.
For any pair with a line only `deep > ε` can fail, so a second crossing under ε deep passes wherever
it stands. `a_crossing_apart` in `tests/common/plane_differential.rs` has the same hole ("so is any
beside a line, which is its own tangent"). The draws also put every vertex on both carriers, so M1's
class is never drawn. On that drawn class the zero is right: my 80-bit judge agrees (claim 1).

### m2. `every_draw_of_the_reach_fuzz_agrees` still fails at this head (DEMONSTRATED)

`CAD_TOLERANCE_EPS=1.37e-12 CAD_FUZZ_SEED=2005`, effort 1: red. One seed in 36 that I ran.

```
Arc c (-0.9829600101601534, -0.22732380473783076) r 1.40374342399966 start 1.7825173020545815 sweep 0.0027562542555599036
Line (-1.277946523849344, 1.1450750283875062) -> (-1.2928403870831866, 1.141873584777604)
"seg reads [Crossing] at (-9.459e-13, -2.034e-13), a AtEnd"
```

The reader is not wrong. Its meeting is named at an end and its point is the root, 4e-13 m from the
line's start and 1e-12 m from the arc's. `judge_kind` asks for an end within `slack` (about 4e-14) of
that point, where the reader's rule is the band's zero. A row that is red about one run in 36 at
the least ε will be red in the slow set.

### m3. The reach fuzz does not go red when the reader loses `joined` (DEMONSTRATED)

With `joined` always empty (mutant M0), all three `every_*_of_the_reach_fuzz_agrees` pass: 192 pairs
at `f64` move to "a stretch as a point", which is a named difference and is allowed. `fuzzed` also reads
every pair, the `joint` source's too, with no shared vertex, so the fuzz never runs `sharing`. One
separate row carries the whole claim on drawn joints, and it has m1's hole.

### m4. Parts of the new answer are pinned by no row (DEMONSTRATED)

These survive `in_one_plane_rows`, the short rows of `plane_differential`, and the wider rows named:

- **M8**, the index in `joined` always 0: also survives the four `every_*` rows. No reader checks which
  meeting an entry belongs to, and a caller with two shared vertices needs that.
- **M14**, a joined meeting's point left in the chart's coordinates (`plane.rs:342`): the same rows.
- **M15**, `rise` read off the first conic alone, and **M16**, the square root dropped from
  `cut_deep`'s place: also survive the `pose`, `joint`, `meet` and `found_meeting` rows, and `every_joint`.

Every row asks only whether `joined` is empty, or whether an entry is at an end.

### m5. A far end within the escalation of the joint is not named (DEMONSTRATED)

`Meetings::joined` promises "a span's other end, where the stretch runs over a whole span". A leg up to
10 ε long lies on its neighbour all the way, its far end is ringed onto the joint (`Found::ring`, whose
edge is the band's far one), and `joined` is empty. In 19,916 draws, 200 legs of about 3 to 10 ε were excused
so: lines, arcs and ellipses. A root within about 10 ε is dropped the same way. Validation catches a
segment that short, so this is a gap in the doc for a sketch and a real one for edges on a record.

## NOTE

- **N1. The chord rule is not in the public doc** (`pose.rs`, "A root at a found meeting").
  Two curves may cross up to `√(2rε)` from the vertex with `joined` empty, by definition. Seen where the vertex is
  off its carrier: 7.2e-6 m, 0.86 ε deep (an arc and an ellipse arc, radius about 0.03 m). `Meetings::joined` and C5 do not say so. DEMONSTRATED.
- **N2. The body understates what the rounding charge hides.** It gives a crossing 3e-9 m off and under
  1e-18 m deep. I drew two arcs of radius 1.884 m that cross 1.3e-4 m from the joint, 6.6e-15 m deep,
  at ε 1e-12, excused. The reach grows as the bends near each other. DEMONSTRATED.
- **N3. Sound joints that are named** (claim 2): about a dozen, over five files of 2,500 to 8,000 draws,
  nearly all osculating pairs of large radius or 1 km off, most with an ellipse. Loud. DEMONSTRATED.
- **N4. `sharing` checks its ends only in debug builds** (`plane.rs`). In release a wrongly named pair of
  ends is a meeting with no reading. A second call replaces the first's vertices. BY-INSPECTION.
- **N5. Nothing in the type makes a caller read `joined`** (claim 4). `points` is public beside it, and the
  warning is prose on the field. BY-INSPECTION.
- **N6. The refusal shares in `SOURCES` are fitted**, as their doc says ("over what it refuses today").
  `SEG_REACHES` is derived. BY-INSPECTION.
- **N7. `(Said::Run, Said::Points)` is accepted with no referee**: an overlap by `seg` against any
  meeting at all is named, wherever the meeting stands. BY-INSPECTION.
- **N8. C5's text in `crates/geom-brep/README.md` gains two rules** (what a meeting names, and `sharing`).
  The page is in DESIGN's companion table. The body does not say whether they are a design choice that waits
  for Ev or a description of the code. BY-INSPECTION.
- **N9. The `KNOWN` rows marked `Drawn` accept any named difference**, `StretchAsAPoint` (where `seg` is
  right) among them, so a new wrong answer of that name is silent there. BY-INSPECTION.

## The claims

| # | Claim | Result | What I ran |
|---|---|---|---|
| 1 | No second crossing is silent | **Broken** (M1), and held where the vertex is on both carriers | `draw_joints`: about 36,000 joints in six runs, all nine pairs of line, circle and ellipse, both orders and doors, ε 1e-6, 1e-9 and 1e-12, 1 km off, and over boxes. Judged in 80-bit arithmetic. `draw_lenses`: 15,337 two-leg loops, none excused that crosses inside or is no wider than ε |
| 2 | A sound joint has nothing joined | Held, but for N3 | The same draws, and 15,000 cusps on touching circles: 12 named, all at up to 1 km off, and `seg` refuses those too |
| 3 | The far end is said, a span under ε included | **Broken** (m5) for a leg under 10 ε | Family 3 of `draw_joints` |
| 4 | `sharing` is needed, and is enough | Needed: held, by the PR's boxed row and mutant M11. Forgetting it is told by a refusal over a box and by the doc only at `f64` | N4, N5 |
| 5 | Two ellipses let no fold through | Held where the vertex is on both. Off them, silent crossings within N1's chord rule | `draw_joints` |
| 6 | A box's answer holds of its members; `Dual64` and `Sym` are no weaker | Held for a line's end boxed against an arc: 1,741 boxes excused, no sampled member crosses. `Dual64` said what `f64` did on 4,000 pairs. `Sym` and boxed arcs: not settled | `a_box_excuses_only_what_each_member_is` |
| 7 | The charge is needed and no wider than its rounding | Needed: at zero, three rows fail. 100 times wider: four rows fail. The rounding is in the stored radii, so no re-posing of the arithmetic removes it, and I found no better-conditioned form. Whether 16 half-ulps is the least: not settled | Mutants M1 and M12, `cusps_far_off` |
| 8 | What is left out | Held. My count over 40,000 draws, doubled: 20,220 / 2,294 and 16,368 / 1,100, against the row's 20,087 / 2,200 and 16,429 / 1,089. "None crosses" holds only for vertices on both carriers | `slivers` |
| 9 | Every other answer is unchanged | Held. 10,000 pairs, 50,000 answers by `meet` and by the instance, at `f64` and `Interval`, compared as text with the base: the readers in space are identical, and the instance differs on 3, each a refusal that is now an answer | `review_dump`, `review/diff.py`. The census, `half_angle`, ring paths and `topo` suites were not run |
| 10 | The differential proves what it says | **Broken** (M1's ruling, m1, m2, m3) | Above |
| 11 | The rows can go red | Partly (m4) | 18 mutants, below |
| 12 | The deviations are sound and complete | Two are not in the body, below | Read |

### Mutants (`review/mutants.patch`, switched by `MUT`)

- **Red:** `joined` emptied (M0), or only its ends (M9) or only its roots (M10) kept; the charge at zero (M1)
  or 100 times (M12); `one_with` always true (M2); the found root offered again (M3); nothing owed across the
  extremes (M4); `cut_deep` off (M5); `beside_the_found` off (M6); two lines' crossing solved again (M7);
  shared ends still read (M11); no touch for a line (M13).
- **M17**, the rounder circle for the flatter: red only in `found_meeting_rows`.
- **Survived:** M8, M14, M15, M16 (m4).

## Spec deviations

- **In the body:** the slivers, the open kind, the two ellipses, the far fine band, the cost and the rounding
  charge. Each has a row, except the wider refusal over a box at a very shallow angle, which the body
  states and for which I found no row.
- **Not in the body:**
  - "Each disagreement is fixed in the reading": the `InstanceRefuses` differences (24% of the `joint` source)
    are filed as one class with "neither is wrong", though `seg` answers them.
  - "The change in `profile`'s CI test time from the new dependency's build" was to be measured and in the PR.
    It is not there. The slow rows alone are listed at about 75 s in `.config/nextest.toml`.

## Rubric

- **Idiom and structure: 3.** `Owed` splits its cases well, but the rule "a meeting accounts for the root at
  it" is written in one arm of three, which is M1.
- **Test quality: 3.** Many good rows, and most mutants die. The main oracle is blind to lines, and
  what `joined` holds is not pinned.
- **Honesty of docs and comments: 3.** The body is candid about its limits, but its headline zero and the
  "for no other" sentence are not true of a line and an arc.

## Style

Questions exercised: Q1 to Q8. The ones that matter most are marked **(!)**.

- **(!) One rule, three spellings** (Q1). "The root at a meeting" is `one_with` in `coplanar_circles`, `rise` in the
  ellipse arm, and nothing in `line_beside_conic`. The differential has a fourth in `a_crossing_apart` and the
  joint row a fifth in `place² > 2·flatter·ε`. The last two repeat the reader's own definition, so they cannot
  fault it. Confidence: sure.
- **(!) A referee that takes its rule from the thing it judges** (Q3). The body says the third measure "is
  neither reader". Its arithmetic is its own and its threshold is the reader's. The same may be so of the "own
  rounding" allowance, `2·rounding_charge`. Confidence: sure.
- **`Difference` has fourteen variants, each with a paragraph of ruling** (Q2, Q7). The ruling is prose on a
  variant, and `judge_pair` decides it by a long chain of `else if`. A wrong classification reads as a verdict, as
  in M1. Confidence: likely.
- **Four geometry kits in `profile`'s tests** (Q1): `Shape` with feet and distances in `seg_reach_fuzz.rs`, another
  `Shape` in `tests/common/plane_differential.rs`, `passes_through` in `src/plane_differential.rs`, and
  `off_the_host` in `in_one_plane_rows.rs`. Confidence: sure.
- **Hand-written lists of rows** (Q2). `every_row` and `every_plane_row!` name tests by hand. They are complete
  today (I compared them with the files). A new row left off is still held in part as it runs, but the "still there"
  half is lost. Confidence: likely.
- **`joined` is `(usize, Meeting)` beside `points`** (Q7). An index into a sibling list is an invariant by
  convention, and M8 shows that nothing holds it. A meeting that owns what it took in would not need one, and
  would be hard to ignore. Confidence: likely.
- **`joined` means two things** (Q5). `Span::joined` names an end's vertex, `Meetings::joined` names what a
  stretch took in, and C5 uses both a few lines apart. Confidence: sure.
- **"Filled for every pair"** (Q5). It is `Box::default()` for runs and in the callers that rebuild a `Meetings` from
  a refusal (`topo/src/validate.rs`, `step-import/.../singularity.rs`), where what was joined is lost. Confidence: likely.
- **`pose.rs` is 5,329 lines, over 1,150 of them module docs** (Q8). This PR adds another section, and two of its
  new lines run well past the wrap. M1's gap sits between that section and "A found meeting need not be a root",
  which describe the line's arm differently. Confidence: likely.
- **A constant with a reason that ages** (Q6). The `0.27` and its siblings are measured shares with no register that
  takes them again except the assertion's upper side. Confidence: unsure.

## What I executed, and what I did not

- **Run at the frozen head:** the three reach-fuzz rows and the joint row at ε 1e-9, one seed, green; `every_draw`
  at ε 1.37e-12 over 36 seeds, one red (four more were cut short, with no verdict). `scripts/work.py lint` passes.
- **Run at the head with my probes and switches added, no mutant on:** `in_one_plane_rows` and the short rows of
  `plane_differential`, green.
- **Built with `cargo` directly** and not through `with-build-slot.sh`, but for the first build.
- **Not run:** the integration suites of `profile`, the whole `curve_pair` suite (cut off after about five
  minutes), `topo`, `step-import`, `sweep`, clippy, rustdoc, the cost table, PR 10614's probes, and any effort above 1.
- **Isolation:** I read no other review or analysis branch, and no PR comment.
