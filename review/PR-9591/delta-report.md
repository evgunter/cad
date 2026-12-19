# Delta read of PR 9591 after fix pass 1

Frozen head read: `f226cc42c4b8f761ea1a395858cd1bf0ca381004`. Base:
`git merge-base origin/main f226cc42c4` = `4e37c7343511e1ff1a2751e0e2d60897cfc4f5d5`.
My first read was on `1700ec43fb`; its report is `report.md` beside this
file. Scope: the diff from `1700ec43fb` less what the main merge brought
(42 files differ from the base), and what those changes touch.

Isolation: I read no other review of this PR, no review branch and no PR
comment. Two things named the other review to me and I report them: the
delta brief and the fix list (`briefs/conic-distance-walk-fix-1.md`, which
the brief says may be read) name the other review's branch and summarise
its findings one line each, and the PR body repeats those summaries. I
did not open that branch or its report.

## VERDICT

**NOT-MERGEABLE-AS-IS**, on D1. MAJOR 1 of the fix list is fixed and I
could not break it. MAJOR 2 is fixed at a span's start and not at its
stop: the refusal the fix builds is thrown away there, and the head still
answers with no meeting at an end standing on the surface. D1 is a
one-line cause with a one-line trial fix that I ran; with D1 and D2
settled this is APPROVE-WITH-FIXES.

## Findings

### MAJOR

**D1. At a span's stop, the end rule's refusal is dropped, and the door
still answers short a meeting.**
`crates/geom-brep/src/curve_face/cross.rs`, `place_past`, the window of a
`PlaceWhy::Unjoined` refusal (l. 2141–2144):
`(lo.min(r0 + by - reach), hi.max(r1 + by + reach))`.
`place_by_runs` does refuse the root (I traced it: the two places read
`Past` and `Joined(Stop)`), and hands back the run `(root, end)`. The
window code takes that pair as ascending. At the start it is (the root
lies before the arc); at the stop the root lies after the end, the pair
is descending, and the window comes out as the root's own `± reach`,
which lies wholly past the span. A window off the span refuses nothing,
so the answer goes out, with no meeting at the stop. On the lane's own
three carriers at the lane's own band (ε 1e-9), with arcs *stopping*
1e-5 to 1e-2 m before each crossing, 59 arcs whose stop stands inside the
zero band by the exact distance are answered with no meeting there; the
same arcs mirrored to the start are all met or refused. On my end-rule
battery (below) it is 68 arcs inside the box, 33 of which main refuses
and 35 of which main also answers short. The restated row
`a_root_beside_the_start_meets_there_or_refuses` reads `SpanEnd::Start`
only, which is why the gate is green; the issue file's "the P0 half is
closed" and the body's "no row answers 0 meetings there" are true of the
start alone.
Confidence: **sure**.
**DEMONSTRATED.** Row in Appendix A, appended to
`curve_face/slack_end_rows.rs`;
`cargo nextest run -p geom-brep zz_a_root_beside_the_stop --no-capture`:

```
SHORT the circle on R 100 / r 0.01 at 3.141688, Stop 2.9e-4 m from the crossing, the end 2.900e-13 m off the torus: answered, 0 meetings, none at the end
SHORT the circle on R 100 / r 0.01 at 3.141688, Stop 1e-3 m from the crossing, the end 1.000e-12 m off the torus: answered, 0 meetings, none at the end
SHORT the circle on R 1 / r 0.25 at 3.394273, Stop 1.2e-3 m from the crossing, the end 1.239e-10 m off the torus: answered, 0 meetings, none at the end
SHORT the ellipse on R 100 / r 0.01 at 0.785398, Stop 3.16e-4 m from the crossing, the end 4.469e-13 m off the torus: answered, 2 meetings, none at the end
  ... 59 lines in all, every one `Stop`, none `Start`
STOP-END ROW: 78 met, 59 refused, 59 answered short a meeting
```

With the window taken over the run in either order
(`lo.min(r0.min(r1) + by - reach), hi.max(r0.max(r1) + by + reach)`), the
same row reads `78 met, 118 refused, 0 answered short a meeting`, the six
rows of `slack_end_rows` stay green, and 69 of the 95 arcs my battery
flags become refusals (the other 26 are D5 and D4). That change is a
probe, not a proposal for the exact code: the fix should make the run's
order part of `Unjoined`'s contract and pin the stop with a row.

**D2. An end the bare `f64` distance does not decide Zero is read Off
before anything else, and that turns answers main gets right into answers
without the end's meeting.**
`crates/geom-brep/src/curve_face/carrier_distance.rs`,
`run_within_reading`, the loop over `[run.0, run.1]` (l. 472–486). Its
comment says an end in the band's gap is read off "as a two-valued
reading always read it". Main's `run_within` never read the ends: it read
piece middles and a bound, and it joined these runs. On my end-rule
battery, 285 arcs that both trees answer differ in exactly this way: main
gives the end's meeting (`Joined`), the head gives none at the end. In
all 285 the end's exact distance is within 1 % of ε. In 250 of them it is
*inside* the zero band (by up to 0.31 % of ε), and in 140 of those (63
battery rows, all inside the box) the crossing lies just outside the arc,
so the head's answer has no meeting for it at all. One of them: the
ellipse of row 8045 against the torus R 300 / r 299.99 at ε 1e-12, the
arc starting 1e-10 m past a crossing; the start's exact distance is
−9.9686e-13 m, the kernel's `f64` distance reads −1.0232e-12 m (a 2.6 %
error, ordinary on a 300 m torus at this ε), the end reads in the gap,
the run reads `Off`, and the answer is `meetings: []` where main answers
`Joined(Start)`. The ruling was that an end in the gap reads as main
does; here the head reads off an end main joined, and the cause is a
decision taken on an `f64` reading at the band's edge whose outcome is an
answer, not a refusal.
Confidence: **sure** of the behaviour and the counts; **likely** that it
is a MAJOR and not a MINOR. It is a regression of right answers to
answers short a meeting, inside the box; it is also confined to ends
within `f64` noise of |δ| = ε, a set my battery hits often only because
its stand-offs are round numbers. If the orchestrator's reading of ruling
(ii) is that the edge of the gap may go either way, this is a MINOR about
the comment and the body's claim.
**DEMONSTRATED.** Battery in Appendix B (`zz_ends_*`), base against head;
the example's bits: row 8045 of the battery's rows, arc
`(f64::from_bits(0x4017f8cc2481d737), f64::from_bits(0x401ff8cc2481d737))`,
crossing at `0x4017f8cc2481d5c0`. Output of the debug probe on head:

```
DBG row 8045 T[300/299.99@0] along-ell s=1e-3 tau=1e-2 dx=0e0 eps 1e-12 arc (5.992966242241713, 7.992966242241713) root 5.99296624224138 past 1e-10
        meetings: [],
DBG distance at 5.992966242241713: Some(-1.0231815394945443e-12)
EXACT row 8045 eps 1e-12: ... d(t0) -9.968627544167008e-13 ...
base, same arc: ans   J0:4017f8cc2481d5c2
```

A reading that would keep main's answers: read as off only an end the
band *decides* off, and let an end it does not decide fall through to the
pieces, as main's certificate did.

### MINOR

**D3. Main's right answers refused: 72 arcs, where the body says none.**
`cross.rs`, `place_by_runs`. A root strictly inside the span whose run to
the near end is not certified reads `Inside` one way and `Joined` the
other, and is refused. Main answers these (`Inside`, judged right by the
exact distance), and the head refuses 72 of 135,148 arcs main answers
right on my battery (49 with the start on the surface, 23 the stop). The
refusals are sound under the ruling; the body's "no answer turned to a
refusal" is a statement about the lane's 864 arcs and should say so, with
this count beside it. Confidence: **sure**.

**D4. The head answers geometry outside the session box that main
refused, past ε; nothing at this door refuses it.** DESIGN
`[tolerance.units]` says geometry outside the 1 km box is rejected at
construction; that check lives in `topo` (`points_in_session_box`,
`validate`), and `geom-brep`'s doors (`cross`, the root doors) take any
conic. So the door accepts these inputs, and by the brief's definition
the answers are wrong answers: on my batteries 2 whole-turn rows and 2
sub-arcs (a root 1.26e-12 to 1.32e-12 m off at ε 1e-12), and 7 end-rule
arcs, every one the wall r = 300 against a circle of radius 9,000 m, all
refused by main's slack meter. **None lies inside the box**: 0 wrong in
8,857 whole-turn and 7,317 sub-arc certified answers there. I cannot
speak to the 34 quadric answers of the other battery beyond the body's
description (semi-axes 7e3 to 1.5e6 m); if that is accurate they are the
same case. The mechanism bounds it: on a 9 km circle adjacent `f64`
parameters are 4e-12 m apart, so no stored root can stand within 1e-12 m,
and inside the box the same step is at most 4.4e-13 m. The walk's
admission argument takes the box for granted (its floor is `32·u·D`),
and `conic_distance.rs` never says so. Either the walk's doc states the
box as its precondition and a row pins what happens past it, or the door
refuses a conic that reaches past the box, typed. Confidence: **sure** of
the facts, **likely** on the remedy.

**D5. The first-harmonic arm answers no meeting at an end standing on a
wall, on main and on the head alike.** 20 arcs on my battery: wall
r = 0.01 hugged by a circle (`Q[0.01] W hug`), ε 1e-8 and 1e-9, the arc
starting or stopping 1e-8 to 1e-5 m from the crossing; the run reads `On`
both ways, the end is 1e-13 to 1e-9 m from the wall, and both trees
answer `meetings: []`. This is not the unit's walk (`Form(FirstHarmonic)`,
the `conic_quadric_first_root_slack` window dropped off the span) and not
a regression. It is the measured pose that
`work/splice/a-closed-form-roots-slack-past-a-span-end-is-dropped-unread.md`
says nobody has built ("unprobed, a blind spot named"); the bits are in
Appendix B's battery (rows 15580 and its neighbours). Reported to Ev's
tracker by this note; not held against the PR. Confidence: **sure**.

**D6. The restated rows are weaker than the contract they state.**
`slack_end_rows.rs`: `a_root_beside_the_start_meets_there_or_refuses`
reads one end (D1) and closes on `met >= 20 && refused_at >= 1`, which a
door refusing every arc but twenty would pass;
`an_arc_starting_in_the_bands_gap_reads_its_start_as_main_does` likewise
reads the start only, and pins "no refusal" where the edge of the gap is
exactly where D2 lives. No row hands `place_past` a descending run, so
mutant N6 (the order fix above, either way) changes no row. Confidence:
**sure**.

**D7. One stale doc left.** `circle_torus.rs` l. 1898,
`a_thin_torus_is_answered_truly_or_not_at_all_inside_the_box`: "The jet
is read at the torus's offset, and charged ... With the jet's charge cut
to `0.07×` or less" describes a charge the walk no longer makes.
Confidence: **sure**.

### NOTE

**D8. The paths that still read an uncertified run as a decision, and
whose they are.** (a) `cross.rs` `place_past`, the located branch
(`let read = |x| span.place_root(.., |_, run| on(run) == RunReading::On, ..)`,
l. 2072): two-valued, reached only by a root a slack meter located; the
conic walk passes no meter, so the unit's doors cannot reach it (read
only). (b) `cross.rs` l. 1480: on every door but ConicTorus and
ConicQuadric an uncertified run reads `Off`, as main (disclosed). (c)
`curve_pair::meet`'s end merge: not touched by the unit, two-valued as on
main; safe as left in the sense that the PR changes nothing there, and
the same defect class by construction, so it wants its own issue if it
has none. (d) `topo/src/boolean/face_reading.rs` l. 188: `run_on`,
main's. (e) `pose.rs` `reaches`: three-valued through `place_by_runs` on
every arm; its `Unjoined(None)` becomes `PoseRefusal::Meter` with the new
row `curve_face_end_run_budget`. Confidence: **sure** for (b)–(e) by
reading, **likely** for (a)'s unreachability.

**D9. Mutant N1b survives and looks equivalent.** `run_within_reading`,
a piece's middle with no distance → `Uncertified(None)`; made `Off`, no
row moves. The arm is reached only on a surface whose distance fails at a
point, and `reach(surface)` has already said it has one. Confidence:
**likely**.

**D10. A fuzz row is red at a seed, on main too.**
`curve_pair::pose::window::oracle::each_window_reading_holds_on_a_dense_distance`
fails with `CAD_FUZZ_SEED=0xe23df1835f11f0ba CAD_FUZZ_EFFORT=1` on the
head and on the merge base (`ε 1e-12: 1 readings contradicted`). It drew
that seed once during my mutant run. Main's, not the unit's; it will
redden a hosted run at random. Confidence: **sure**.

## My first-read findings, checked in the code

| First read | Now | Checked by |
|---|---|---|
| F1 slack-end row pins a dropped meeting (MAJOR) | **fixed in part**: start fixed, stop not (D1); band-edge ends regress (D2) | Appendix A row, Appendix B battery |
| F2 bisection on the residual unpinned | **fixed** | M6 now red in geom-brep (`bracket_rows::a_bisected_roots_bracket_shows_the_residuals_sign_change`) |
| F3 the sum's pin | **fixed** | the three poses added, threshold 1e-1, worst stated 2.79e-2 (my probe: 2.78e-2) |
| F4 band-edge refusals | **fixed** (body states 18 + 3 with the trace) | body l. 74, 101 |
| F5 leftovers | **fixed**, bar `ConicTorusForm` (kept, production caller named in the body) | grep |
| F6 stale docs | **fixed**, bar D7 | grep of every site I cited |
| F7 `UnchargedJet` unpinned | **fixed** | N5 red (`a_read_jet_handed_to_a_metered_walk_is_a_fault`) |
| F8 no door row sees the bound | **fixed on the torus** (M1: 2 red, one a door row); **not on sphere/wall** (M3, M10: the unit row only), disclosed with what was searched | mutants |
| F9 weakened rows | **fixed** (far-frame row pins 24 and no refusal; near-gap judged by the exact oracle; `settled` fails an unplaced root) | read; my sub-arc judge now trips on it as it should |
| F10 out-of-box roots | not taken; see D4 | batteries |
| F11 division by ρ, g | **fixed** (MAJOR 1) | Appendix C probe |
| F12, F13 | not taken, recorded | body |
| F14 structure | **fixed in part** (one `hypot`, one spelling of δ, `Fourth` enum); the parallel `Surface` enum stays, recorded | read |

## What was asked

**1. My findings**: the table above.

**2. MAJOR 1's deviation.** The product-rule jet is right. I derived it:
with `P = X·X`, `A = P + z² + R² − r²`, `F = A² − 4R²P`, and
`G = A − 2Rρ`, so `F = G(G + 4Rρ)` and `A = (G + (G + 4Rρ))/2`; for a
conic `X‴ = −X′`, which is what `x3`, `z3` use. Against an independent
double-double Taylor series of `F` (Appendix C): on 2,268 conics through
or beside the axis and the core circle (offsets 0 to 1e-3 m, six tori,
two frames, sampled to within 1e-15 rad of the passage, least distance
from a spine sampled exactly 0), every order of the jet agrees to
1.1e-13 of the fourth-derivative bound and nothing is non-finite; on 600
random conics the worst is 7.2e-13 (it was 3.4e-12 with the dividing
jet). No division remains on the torus path of the walk: `step_jet`,
`step_factors`, `delta_of`, `step_per_metre` and `step_amplitudes`
multiply, add and take square roots; `rho_z` and `jet` still divide by ρ
and g and are read by the sphere/wall arm and by a test. "The torus has
no spine" is true of what the cell decides on: `F`, its three
derivatives, the everywhere bound and the per-metre ceiling are all
finite at ρ = 0 and at g = 0, and the ceiling's factor `G + 4Rρ` is
positive on a ring. At the doors: the whole-turn battery's verdicts and
counts are identical row for row to the first read's (18,774 rows, 0
differences), through-axis and through-core families included, 0 wrong.

**3. The head's wrong answers**: D4. They are answers about geometry
outside the box; the door does answer there; each fails the standard and
so is a wrong answer by the brief's definition; none I can find lies
inside the box. The in-box wrong answers I did find are D1 and D2, and
they are end-rule answers, not roots.

**4. MAJOR 2**: D1, D2, D6, D8. The gap row's admission is not exactly
main's reading: in the gap's interior it is (6,252 gap-end arcs answered
alike by both trees), and at its edge the head reads off 285 ends main
joined (D2).

**5. The lost answer and the Kε refusals.** `quadric|3182` is a row of
the other battery and I cannot identify it. My own: 18 whole turns and 3
sub-arcs, unchanged from the first read, each a graze at a stand-off of
exactly Kε with the walk's `least` at 1.0000e-7 against Kε = 1e-7. Sound
refusals: the door cannot decide a clearance that reads on the threshold.

**6. Defects the pass introduced**: D1 and D2 (both in code the pass
wrote), D3. No `f64` site holds a rounding bound in what the pass added
(the only `EPSILON` in added lines is inside the sum's pin, a test). No
file main deleted between the two bases is present at the head, and
`line_quadric.rs` is main's byte for byte (`About` is gone everywhere).
Restated rows: D6.

**7. Style**: below.

## Style

Questions of `docs/prompts/reviewer-style-lane.md` exercised on what the
pass added: **Q1** (duplication), **Q3** (names), **Q4** (types over
runtime checks), **Q5** (comments true at the head), **Q6** (test
quality), **Q7** (signatures), **Q8** (disclosure). Not exercised: Q2
beyond the F5 re-check.

- `cross.rs` `place_by_runs`: `says` encodes a place as `(u8, bool, bool)`
  with `1..4` standing for variants; a small enum or `PartialEq` on the
  place's shape would say it. **sure**.
- `cross.rs` `place_by_runs`: a `RefCell<Vec<_>>` collects what the
  closure saw, and only its first entry is used; the run it names is then
  the first uncertified run read, which need not be the run the two
  places differ on. **likely**.
- `cross.rs` `PlaceWhy::Unjoined(Option<Indeterminate>, (T, T))`: the
  pair's order is unstated and one reader assumes it (D1). A named struct
  with `from`/`to`, or a normalised pair, removes the trap. **sure**.
- `cross.rs` l. 1480: `matches!(door, Door::ConicTorus | Door::ConicQuadric)`
  is a second kind match deciding behaviour by door, beside
  `steps_the_quartic`; disclosed. **sure**.
- `carrier_distance.rs`: `run_on`, `run_within`, `run_reading`,
  `run_within_reading` are four entry points for two questions, the
  two-valued ones now thin wrappers kept for main's callers. **sure**.
- `carrier_distance.rs` `run_within_reading`: the comment claims main's
  behaviour for a reading main did not make (D2). **sure**.
- `pose.rs` `reaches`: `_ => PoseRefusal::Fault("the end rule placed a
  root by a reading it does not make")` is a runtime arm for variants
  `place_by_runs` cannot return; its return type could be narrower.
  **likely**.
- `conic_distance.rs` `step_amplitudes` returns a `Vec` of at most seven
  values on a path the rest of which allocates nothing. **unsure** it
  matters.
- `conic_distance.rs` `jet`'s torus arm is kept for one test and says so;
  honest, and still production code compiled for a test. **sure**.
- `slack_end_rows.rs`: the module doc still opens on "the walk's slack
  refusal is the pose's at this band", written for the meter. **likely**.

## Rubric

- **Idiom and structure: 4.** The jet rewrite is cleaner than what it
  replaces and the `Fourth` enum removes the placeholder; `place_by_runs`
  is the weak spot (tuple codes, an unordered pair with an ordered
  reader).
- **Test quality: 3.** The new rows on the bracket, the read jet, the
  axis and the core circle each kill their mutant; the end-rule rows read
  one end of two and pass with D1 in place.
- **Doc and comment honesty: 3.** The body now states its exceptions and
  deviations plainly; two sentences it leans on are true of half the
  case (the issue's "P0 half is closed", the gap arm's "as a two-valued
  reading always read it").

## Executed, and only read

Executed (own target directories; base worktree at `4e37c734`):
- **End-rule battery** (new; Appendix B): 182,160 arcs through `cross`,
  every fifth row of my battery, two true crossings each, both ends, the
  arc's end 1e-10 to 1 m either side of the crossing; judged by the exact
  distance. 19 rows whose carrier lies on the surface are set aside
  (1,520 arcs; the oracle's roots there are noise). Of the other 180,640:

  | base → head | arcs |
  |---|---|
  | right → right | 135,076 (287 with a different meeting: D2's 285, and 2 `End`/`Joined` swaps) |
  | right → refused | 72 (D3) |
  | refused → right | 23,724 |
  | refused → refused | 21,639 |
  | refused → flagged | 40 (33 D1 in the box, 7 D4 outside it) |
  | flagged → refused | 34 |
  | flagged → flagged | 55 (35 D1, 20 D5) |

  "Flagged" is an answer with no meeting at an end whose whole run from
  the crossing stays within ε/2, or with an unaccounted inside root. The
  judge's ε/2 is why D2's arcs read "right" in this table.
- **Whole-turn battery**, 18,774 rows, and **sub-arc battery**, 14,082
  arcs, on the new base and head: verdicts and root counts identical to
  the first read on both trees. Base CERT 7,067 / MISS 6,155 / ON 78 /
  refused 5,474; head CERT 8,859 / MISS 6,291 / ON 78 / refused 3,546; 0
  wrong in the box. Sub-arcs: head CERT 7,317 right + 2 out of the box,
  MISS 5,494, refused 1,206.
- **Jet probe** (Appendix C) and my first read's C2 probes re-run on the
  head: sphere/wall worst true/bound 0.99817 over 23,962 cells; torus
  0.9999993.
- **Mutants**, 21, each against 348 door rows of `geom-brep` with the slow
  set (unmutated 348/348): the twelve of the first read re-planted, all
  red (M1 2, M2 5, M3 1, M4 13, M5 60, M6 1, M7a 10, M7b 6, M8 6, M9 5,
  M10 1, M11 5); new: N1 budget-spent reads Off (1 red), N1b a
  distance-less middle reads Off (**0**, D9), N2 `place_by_runs` keeps
  the first place (1), N3 Leibniz third order (6), N4 `cross` never three
  ways (1), N5 read-jet guard off (1), N7 differing places not refused
  (1), N8 `A` read as `G + H` (12). N6, the window-order change, moved no
  row of the unit (D6); the one row red in its run is D10's seed.
- **D1's row** with and without the trial fix; **D10's seed** on head and
  base; sweep `germ_circle_torus` on head with the slow set, 11/11.
- **Hosted run on the frozen head**, read from its jobs when it finished:
  `test (kernel)` now runs the workspace, 15,292 tests, 15,291 passed and
  1 failed at each of the three ε, the failure
  `geom-core enclosure_mints::every_variant_of_held_is_a_named_mint`,
  main's standing red; `gate ok` fails on that alone; `slow set` 162
  passed; lint, mesh meter, closure tests, demos, python, tools, viewer,
  step export, corrupt input, interval backend green.

Read only: `conic_distance.rs`, `half_angle.rs`, `cross.rs`,
`carrier_distance.rs`, `pose.rs`, `slack_end_rows.rs` diffs from
`1700ec43fb`; `Span::place_root`; the issue file; the PR body. Not run:
the full `sweep` slow set, `topo`, the demos.

## Appendix A: the stop-end row (D1)

Appended to `crates/geom-brep/src/curve_face/slack_end_rows.rs`; it uses that module's own helpers.

```rust
/// Reviewer row (delta read): the lane's
/// `a_root_beside_the_start_meets_there_or_refuses`, at the other end.
/// Arcs *stopping* 1e-5 to 1e-2 m before a shallow crossing. Where the
/// stop stands inside the zero band by the exact oracle's distance, the
/// end rule owes it a meeting or a refusal, never an answer without one.
#[test]
fn zz_a_root_beside_the_stop_meets_there_or_refuses() {
    let cases = [
        ("the circle on R 100 / r 0.01", near_villarceau(100.0, 0.01, -1e-7), torus(100.0, 0.01)),
        ("the circle on R 1 / r 0.25", near_villarceau(1.0, 0.25, -1e-7), torus(1.0, 0.25)),
        ("the ellipse on R 100 / r 0.01", near_villarceau_ellipse(100.0, 0.01), torus(100.0, 0.01)),
    ];
    let (mut met, mut refused_at, mut short) = (0, 0, Vec::new());
    for (name, carrier, surface) in &cases {
        let exact = truth(carrier, surface);
        for &root in &exact.roots {
            for past in [1e-5, 1e-4, 2.5e-4, 2.9e-4, 3.16e-4, 5e-4, 1e-3, 1.2e-3, 3e-3, 1e-2] {
                for end in [SpanEnd::Start, SpanEnd::Stop] {
                    let params = arc_beside(carrier, root, end, past);
                    let at = if end == SpanEnd::Start { params.0 } else { params.1 };
                    let off = exact.distance_at(at).abs();
                    if off > band().zero() {
                        continue;
                    }
                    let (meetings, refused) = read(carrier, surface, params);
                    let at_end = meetings.iter().filter(|m| m.on_span.end() == Some(end)).count();
                    match (refused, at_end) {
                        (_, 1) => met += 1,
                        (true, 0) => refused_at += 1,
                        _ => short.push(format!(
                            "{name} at {root:.6}, {end:?} {past:e} m from the crossing, the end {off:.3e} m off the torus: answered, {} meetings, none at the end",
                            meetings.len()
                        )),
                    }
                }
            }
        }
    }
    for s in &short {
        eprintln!("SHORT {s}");
    }
    eprintln!("STOP-END ROW: {met} met, {refused_at} refused, {} answered short a meeting", short.len());
    assert!(short.is_empty(), "{} answers short the end's meeting", short.len());
}
```

## Appendix B: the end-rule battery (D1–D5)

Three files in `crates/geom-brep/src/curve_face/`, each a `#[cfg(test)] mod`, beside the battery generator `zz_probe.rs` of the first report's Appendix D (unchanged). `zz_ends.rs` builds on base and head; `zz_ends_judge.rs` needs the exact oracle and builds on head.

1. head: `REVIEW_ENDS_GEN=<list> cargo nextest run -p geom-brep zz_ends_gen`
2. each tree: `REVIEW_ENDS_IN=<list> REVIEW_ENDS_OUT=<out> cargo nextest run -p geom-brep zz_ends_read`
3. head: `REVIEW_ENDS_JUDGE_IN=<out> REVIEW_ENDS_JUDGE_OUT=<judged> cargo nextest run -p geom-brep zz_ends_judge`

A list line is `row, t0 bits, t1 bits, crossing bits, end (0 start, 1 stop), signed stand-off in metres (positive: the crossing lies outside the arc)`.

`zz_ends.rs`:

```rust
//! Reviewer's end-rule battery (PR 9591 delta): arcs beside true
//! crossings, read through `cross`. `REVIEW_ENDS_GEN=<file>` (head only,
//! needs the exact oracle) writes the arc list; `REVIEW_ENDS_IN=<list>`
//! with `REVIEW_ENDS_OUT=<file>` reads each arc (base and head).
#![allow(clippy::unwrap_used, clippy::panic, clippy::type_complexity)]

use super::cross::{OnSpan, Place};
use crate::curve_pair::{Span, SpanEnd};
use geom_core::Band;

#[test]
fn zz_ends_read() {
    use std::io::Write;
    let (Ok(list), Ok(out)) = (std::env::var("REVIEW_ENDS_IN"), std::env::var("REVIEW_ENDS_OUT")) else {
        return;
    };
    let rows = super::zz_probe::rows();
    let mut f = std::io::BufWriter::new(std::fs::File::create(out).unwrap());
    for line in std::fs::read_to_string(list).unwrap().lines() {
        let p: Vec<&str> = line.split('\t').collect();
        let i: usize = p[0].parse().unwrap();
        let bits = |s: &str| f64::from_bits(u64::from_str_radix(s, 16).unwrap());
        let (t0, t1) = (bits(p[1]), bits(p[2]));
        let row = &rows[i];
        let band = Band::new(row.eps, 10.0 * row.eps).unwrap();
        let got = std::panic::catch_unwind(|| super::cross(&Span::new(&row.carrier, (t0, t1)), &row.surface, band));
        let (meetings, refused) = match got {
            Ok(Ok(found)) => (found.meetings, "ans".to_string()),
            Ok(Err(refusal)) => (refusal.found, "ref".to_string()),
            Err(_) => (vec![], "panic".to_string()),
        };
        let ms: Vec<String> = meetings
            .iter()
            .map(|m| {
                let kind = match m.on_span {
                    OnSpan::Inside => "I",
                    OnSpan::End(SpanEnd::Start) => "E0",
                    OnSpan::End(SpanEnd::Stop) => "E1",
                    OnSpan::Joined { end: SpanEnd::Start, .. } => "J0",
                    OnSpan::Joined { end: SpanEnd::Stop, .. } => "J1",
                };
                let t = match &m.place {
                    Place::Solved { t, .. } => *t,
                    Place::Proposed(p) => p.candidate(),
                };
                format!("{kind}:{:016x}", t.to_bits())
            })
            .collect();
        writeln!(f, "{line}\t{refused}\t{}", ms.join(",")).unwrap();
    }
}

#[test]
fn zz_ends_debug() {
    let Ok(list) = std::env::var("REVIEW_ENDS_DEBUG") else {
        return;
    };
    let rows = super::zz_probe::rows();
    for line in std::fs::read_to_string(list).unwrap().lines() {
        let p: Vec<&str> = line.split('\t').collect();
        let i: usize = p[0].parse().unwrap();
        let bits = |s: &str| f64::from_bits(u64::from_str_radix(s, 16).unwrap());
        let (t0, t1, root) = (bits(p[1]), bits(p[2]), bits(p[3]));
        let row = &rows[i];
        let band = Band::new(row.eps, 10.0 * row.eps).unwrap();
        eprintln!("DBG row {i} {} eps {:e} arc ({t0}, {t1}) root {root} past {}", row.label, row.eps, p[5]);
        eprintln!("DBG carrier {:?}\nDBG surface {:?}", row.carrier, row.surface);
        let got = super::cross(&Span::new(&row.carrier, (t0, t1)), &row.surface, band);
        eprintln!("DBG got {got:#?}");
        for run in [(root, t1), (t1, root), (root, t0), (t0, root)] {
            eprintln!("DBG run {run:?} reads {:?}", super::carrier_distance::run_reading(&row.surface, &row.carrier, run, band));
        }
        for x in [root, t0, t1] {
            eprintln!("DBG distance at {x}: {:?}", super::carrier_distance::distance(&row.surface, row.carrier.eval(x)).map(|d| d.0));
        }
    }
}
```

`zz_ends_judge.rs`:

```rust
//! Reviewer's end-rule battery, head only: the arc list from the exact
//! oracle's roots (`REVIEW_ENDS_GEN`), and the judge of a read file
//! (`REVIEW_ENDS_JUDGE_IN` → `REVIEW_ENDS_JUDGE_OUT`).
#![allow(clippy::unwrap_used, clippy::panic, clippy::type_complexity)]

use super::conic_oracle::exact::truth;
use core::f64::consts::TAU;

const PASTS: [f64; 10] = [1e-10, 1e-8, 1e-6, 1e-5, 1e-4, 3.16e-4, 1e-3, 1e-2, 0.1, 1.0];

#[test]
fn zz_ends_gen() {
    use std::io::Write;
    let Ok(out) = std::env::var("REVIEW_ENDS_GEN") else {
        return;
    };
    let step: usize = std::env::var("REVIEW_ENDS_STEP").map_or(5, |s| s.parse().unwrap());
    let rows = super::zz_probe::rows();
    let mut f = std::io::BufWriter::new(std::fs::File::create(out).unwrap());
    for (i, row) in rows.iter().enumerate() {
        if i % step != 0 {
            continue;
        }
        let Ok(t) = std::panic::catch_unwind(|| truth(&row.carrier, &row.surface)) else {
            continue;
        };
        let speed = row.carrier.conic().unwrap().speed_hi();
        for &root in t.roots.iter().take(2) {
            for end in 0..2 {
                for past in PASTS {
                    for sign in [1.0, -1.0] {
                        // sign +: the root lies outside the arc, `past` metres beyond the end.
                        let along = sign * past / speed;
                        let (t0, t1) = if end == 0 {
                            (root + along, root + along + 2.0)
                        } else {
                            (root - along - 2.0, root - along)
                        };
                        writeln!(
                            f,
                            "{i}\t{:016x}\t{:016x}\t{:016x}\t{end}\t{:e}",
                            t0.to_bits(),
                            t1.to_bits(),
                            root.to_bits(),
                            sign * past
                        )
                        .unwrap();
                    }
                }
            }
        }
    }
}

#[test]
fn zz_ends_judge() {
    use std::io::Write;
    let (Ok(input), Ok(out)) = (std::env::var("REVIEW_ENDS_JUDGE_IN"), std::env::var("REVIEW_ENDS_JUDGE_OUT")) else {
        return;
    };
    let rows = super::zz_probe::rows();
    let mut f = std::io::BufWriter::new(std::fs::File::create(out).unwrap());
    let mut cache: Option<(usize, super::conic_oracle::exact::Truth)> = None;
    for line in std::fs::read_to_string(input).unwrap().lines() {
        let p: Vec<&str> = line.split('\t').collect();
        let i: usize = p[0].parse().unwrap();
        let bits = |s: &str| f64::from_bits(u64::from_str_radix(s, 16).unwrap());
        let (t0, t1) = (bits(p[1]), bits(p[2]));
        let row = &rows[i];
        let (eps, gap) = (row.eps, 10.0 * row.eps);
        if p[6] != "ans" {
            writeln!(f, "{line}\t{}", p[6].to_uppercase()).unwrap();
            continue;
        }
        if cache.as_ref().is_none_or(|c| c.0 != i) {
            cache = Some((i, truth(&row.carrier, &row.surface)));
        }
        let t = &cache.as_ref().unwrap().1;
        let d = |x: f64| t.distance_at(x).abs();
        let run_max = |a: f64, b: f64| (0..=64).map(|k| d(a + (b - a) * f64::from(k) / 64.0)).fold(0.0, f64::max);
        let mid = 0.5 * (t0 + t1);
        let near = |x: f64, at: f64| x - ((x - at) / TAU).round() * TAU;
        let meetings: Vec<(&str, f64)> = p
            .get(7)
            .map(|s| s.split(',').filter(|m| !m.is_empty()).map(|m| {
                let (k, b) = m.split_once(':').unwrap();
                (k, bits(b))
            }).collect())
            .unwrap_or_default();
        let ends = [t0, t1];
        let at_end = |e: usize| meetings.iter().any(|(k, _)| *k == ["E0", "E1"][e] || *k == ["J0", "J1"][e]);
        let mut why = Vec::new();
        // An end's meeting on an end decided off the surface.
        for e in 0..2 {
            if at_end(e) && d(ends[e]) > gap {
                why.push(format!("end{e}-meeting-off d={:.2e}", d(ends[e])));
            }
        }
        // An inside meeting whose point is off the surface.
        for (k, m) in &meetings {
            if *k == "I" && d(*m) > eps {
                why.push(format!("inside-meeting-off d={:.2e}", d(*m)));
            }
        }
        let mut inside_roots = 0usize;
        for &r in &t.roots {
            let r = near(r, mid);
            let inside = r > t0 && r < t1;
            if inside {
                inside_roots += 1;
                // Accounted by an inside meeting joined to it on the surface, or by an end it runs to.
                let by_inside = meetings.iter().any(|(k, m)| *k == "I" && run_max(near(*m, mid), r) <= eps);
                let by_end = (0..2).any(|e| at_end(e) && run_max(r, ends[e]) <= gap);
                if !by_inside && !by_end {
                    why.push(format!("inside-root-unmet r={r}"));
                }
            } else {
                // Outside: the nearer end, by the run that passes no other end.
                for e in 0..2 {
                    let rr = if e == 0 { near(r, t0) } else { near(r, t1) };
                    let outside = if e == 0 { rr <= t0 && rr > t1 - TAU } else { rr >= t1 && rr < t0 + TAU };
                    if !outside {
                        continue;
                    }
                    let m = run_max(rr, ends[e]);
                    if m <= 0.5 * eps && !at_end(e) {
                        why.push(format!("end{e}-unmet run_max={m:.2e} run={:.2e}rad", (rr - ends[e]).abs()));
                    }
                }
            }
        }
        let inside_meetings = meetings.iter().filter(|(k, _)| *k == "I").count();
        if inside_meetings > inside_roots {
            why.push(format!("inside-count {inside_meetings}>{inside_roots}"));
        }
        // What kind of arc: the ends' exact distances.
        let class = |x: f64| if x <= eps { "on" } else if x <= gap { "gap" } else { "off" };
        writeln!(
            f,
            "{line}\t{}\tends={},{}",
            if why.is_empty() { "OK".to_string() } else { format!("WRONG {}", why.join("; ")) },
            class(d(t0)),
            class(d(t1))
        )
        .unwrap();
    }
}

#[test]
fn zz_ends_exact() {
    let Ok(list) = std::env::var("REVIEW_ENDS_DEBUG") else {
        return;
    };
    let rows = super::zz_probe::rows();
    for line in std::fs::read_to_string(list).unwrap().lines() {
        let p: Vec<&str> = line.split('\t').collect();
        let i: usize = p[0].parse().unwrap();
        let bits = |s: &str| f64::from_bits(u64::from_str_radix(s, 16).unwrap());
        let (t0, t1, root) = (bits(p[1]), bits(p[2]), bits(p[3]));
        let row = &rows[i];
        let t = truth(&row.carrier, &row.surface);
        let end = if p[4] == "0" { t0 } else { t1 };
        let run: Vec<String> = (0..=8).map(|k| format!("{:.3e}", t.distance_at(root + (end - root) * f64::from(k) / 8.0))).collect();
        eprintln!("EXACT row {i} eps {:e}: d(root..end) = {}; d(t0) {:e} d(t1) {:e}; roots {:?}", row.eps, run.join(" "), t.distance_at(t0), t.distance_at(t1), t.roots);
    }
}
```

## Appendix C: the jet probe (MAJOR 1)

Appended inside `conic_distance.rs`'s `tests` module after the first report's Appendix C helpers (`step_series`, `circle`).

```rust
    /// Delta probe: the torus step's jet against the DD series, on conics
    /// through or beside the axis and the core circle.
    #[test]
    fn zz_d1_torus_jet_near_spine() {
        let mut worst = [0.0_f64; 4];
        let mut worst_at = [const { String::new() }; 4];
        let mut nan = 0usize;
        let mut cases = 0usize;
        let mut least = f64::INFINITY;
        for (big, r) in [(1.0, 0.25), (1.0, 0.9), (100.0, 0.01), (100.0, 99.9), (10.0, 9.9999), (300.0, 30.0)] {
            for o in [[0.0, 0.0, 0.0], [-150.0, 80.0, 40.0]] {
                for off in [0.0, 1e-15, 1e-12, 1e-9, 1e-7, 1e-5, 1e-3] {
                    for rad in [0.3 * big, big, 3.0 * big] {
                        for tilt in [0.0_f64, 0.3, 1.2] {
                            let n = [tilt.sin(), 0.0, tilt.cos()];
                            // through the axis: the circle passes `off` from the axis at theta = pi.
                            let axis_c = circle([o[0] + rad + off, o[1], o[2] + 0.1 * r], [0.0, n[0], n[2]], rad);
                            // through the core circle: passes `off` from the core point (big,0,0).
                            let core_c = circle([o[0] + big + off, o[1] + rad * n[2], o[2] - rad * n[0]], [1.0, 0.0, 0.0], rad);
                            let core_e = crate::curve_face::conic_oracle::ellipse(
                                [o[0] + big + off, o[1] + rad * n[2], o[2] - rad * n[0]],
                                [1.0, 0.0, 0.0],
                                [0.0, n[2], -n[0]],
                                rad,
                                0.7 * rad,
                            );
                            for (what, curve) in [("axis", axis_c), ("core", core_c), ("core-ell", core_e)] {
                                let conic = curve.conic().unwrap();
                                let surface = Surface::Torus(
                                    geom::Line { origin: Point3::from_array(o), dir: geom::stated_direction(Vec3::new(0.0, 0.0, 1.0)) },
                                    big,
                                    r,
                                );
                                let d = ConicDistance::new(&conic, surface);
                                let degree = if matches!(curve, geom::Curve3::Circle(_)) { 2 } else { 4 };
                                let bound = d.step_fourth(degree);
                                cases += 1;
                                // The parameter nearest the spine (the axis, or the core circle), refined.
                                let spine = |th: f64| {
                                    let p = conic.point_at(th);
                                    let rho = ((p.x - o[0]).powi(2) + (p.y - o[1]).powi(2)).sqrt();
                                    if what == "axis" { rho } else { ((rho - big).powi(2) + (p.z - o[2]).powi(2)).sqrt() }
                                };
                                let mut star = (0..20000).map(|k| core::f64::consts::TAU * f64::from(k) / 20000.0).fold(0.0, |b, th| if spine(th) < spine(b) { th } else { b });
                                let mut h = core::f64::consts::TAU / 20000.0;
                                for _ in 0..60 {
                                    h *= 0.6;
                                    for c in [star - h, star + h] {
                                        if spine(c) < spine(star) { star = c; }
                                    }
                                }
                                least = least.min(spine(star));
                                for i in 0..=400 {
                                    // dense about the spine passage and round the turn
                                    let th = if i <= 200 { star + (f64::from(i) - 100.0) * 10f64.powi(-(i % 14) - 2) } else { core::f64::consts::TAU * f64::from(i - 200) / 200.0 };
                                    for th in [th] {
                                        let series = step_series(&d, th);
                                        let jet = d.step_jet(th);
                                        for j in 0..4 {
                                            if !jet[j].is_finite() {
                                                nan += 1;
                                                continue;
                                            }
                                            let err = (jet[j] - series.derivative(j)).abs() / bound;
                                            if err > worst[j] {
                                                worst[j] = err;
                                                worst_at[j] = format!("{what} R={big} r={r} o={o:?} off={off:e} rad={rad} tilt={tilt} th={th}");
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        eprintln!("D1 jet near spine: {cases} conics, non-finite {nan}, least distance from a spine sampled {least:e}");
        for j in 0..4 {
            eprintln!("D1  order {j}: worst |jet - series| / M4 = {:e} at {}", worst[j], worst_at[j]);
        }
    }
```

## Appendix D: the new mutants

Added to the first report's runner (its Appendix E), same shape: file, anchor, replacement.

```python
 'N1-budget-spent-reads-off': ('curve_face/carrier_distance.rs', "        Err(_) => RunReading::Uncertified(None),", "        Err(_) => RunReading::Off,"),
 'N1b-piece-uncertified-reads-off': ('curve_face/carrier_distance.rs', "            return Step::Stop(RunReading::Uncertified(None));", "            return Step::Stop(RunReading::Off);"),
 'N2-place-by-runs-keeps-first': ('curve_face/cross.rs', "        _ => Err(PlaceWhy::Unjoined(diag, run)),", "        _ => { let _ = (diag, run); first.map_err(PlaceWhy::End) }"),
 'N3-leibniz-third-order': ('conic_distance.rs', "                u[3] * v[0] + three * (u[2] * v[1] + u[1] * v[2]) + u[0] * v[3],", "                u[3] * v[0] + two * (u[2] * v[1] + u[1] * v[2]) + u[0] * v[3],"),
 'N4-cross-never-three-ways': ('curve_face/cross.rs', "    let three_ways = matches!(door, Door::ConicTorus | Door::ConicQuadric);", "    let three_ways = matches!(door, Door::ConicTorus | Door::ConicQuadric) && false;"),
 'N5-uncharged-jet-guard-off': ('half_angle.rs', "            if slack.is_some() || touch.is_some() {\n                return Err(RootFault::UnchargedJet.into());", "            if false {\n                return Err(RootFault::UnchargedJet.into());"),
 'N6-window-run-ordered': ('curve_face/cross.rs', "(lo.min(r0 + by - reach), hi.max(r1 + by + reach))", "(lo.min(r0.min(r1) + by - reach), hi.max(r0.max(r1) + by + reach))"),
 'N7-pose-budget-reads-past': ('curve_face/cross.rs', "        (Some(a), Some(b)) if a == b => first.map_err(PlaceWhy::End),", "        (Some(_), Some(_)) => first.map_err(PlaceWhy::End),"),
 'N8-A-value-drops-half': ('conic_distance.rs', "        let a0 = (g0 + h0) * T::from_f64(0.5);", "        let a0 = g0 + h0;"),
```
