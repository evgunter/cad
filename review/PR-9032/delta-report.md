# PR 9032, delta read after the fix pass

Head read: `7c8e9b575452b784db764b82772dc2dff555dd3f`, detached. Merge base
with `origin/main`: `69ded2eee4cb8dee1eb08a09ea00c45f76585ba3`. The first
read (`report.md`, beside this file) was of `130d7e84d1`.

## VERDICT: APPROVE-WITH-FIXES

Both MAJORs of the first read are fixed, and I could not break either
fix. No MAJOR is open. Two MINORs are worth a fix before or straight
after the merge; neither changes a side that is read.

| finding | severity | how known |
|---|---|---|
| D-1. A junction or loop premise *in band* still ends, at `locate` and at import, on the pole's lever ("move the face's boundary clear of that point") | MINOR | DEMONSTRATED |
| D-2. m1 is fixed for a premise in band only: the same premise read *Zero* still goes to the chart walk, so an edge 0.5·Kε long refuses and one 0.05·Kε long is walked and read | MINOR | DEMONSTRATED |
| D-3. Class 3 is wider than the body states: any in-band premise of the loop (closure, a circle's fit to the sphere), not only a short edge | NOTE | DEMONSTRATED |
| D-4. The re-stated polygon row admits the refusal on a wider set than the one that produces it, and never requires it | NOTE | BY-INSPECTION |
| D-5. The lane's tangent-junction measurement (Item 0) was taken on the head I first read, not on this one | NOTE | BY-INSPECTION |

## What I ran

All at the frozen head unless a base is named, in my own target
directories outside the worktree. The probes and the mutant patch are in
`probes/delta/` beside this file (`rvdelta.rs` uses the lane's own
fixtures: `sed 's/^fn /pub fn /'` of `sphere_loop_junctions.rs` as its
module `j`).

- **Hosted run 50397969154**, by job: `test (kernel)` is red on one
  test, `geom-core::all enclosure_mints::every_variant_of_held_is_a_named_mint`,
  at the three ε; 15,287 of 15,288 pass. Every other job that ran is
  green, the slow set of the diff's own tests included. `gate ok` is red
  on that job alone.
- **That red on a clean merge base**: I ran the test at `69ded2eee4`
  and it fails there (`enclosure_mints.rs:96`). The unit's diff from the
  merge base touches no file of `geom-core`. It is main's.
- **750 rows** (the first read's filter over geom-brep, topo and
  step-import, which now picks up the new suite): 750 green with no
  mutant.
- **Old head against new head**, the first read's families: 1,612
  lenses, 402 wedges, 435 horns and crescents, 192 band-closing loops,
  84 band-scale lenses.
- **Merge base against new head**, the same families and 4,000
  polygons, each newly refused reading explained by a dense oracle.
- **3,000 random band-scale lenses and crescents** (new family
  `tinyr`: chords 0.3 to 5·Kε, two radii drawn apart, arcs bulging to
  opposite sides or the same side).
- **1,500 lenses at `f64` and at `Interval`** through
  `boundary_material_sign` (1,000 band-scale, 500 ordinary).
- **The import door**: the first read's 306 wedges of a ball; 100
  wedges with both sphere edges 1e-13 to 1e-1 mm long; one wedge whose
  circle misses the sphere by 1e-13 to 1e-3 mm. Each on the merge base
  and on the head.
- **14 mutants**, each over the 750 rows.

## 1. Each item: fixed, in part, or not

| item | status | evidence |
|---|---|---|
| **M1** in-band tiny lenses read | **fixed** | below |
| **M2** premises unpinned | **fixed** | mutant table below |
| **m1** an in-band premise went to the walk | **fixed in part** | D-2 |
| **m2** a Zero cusp ended on the pole's words | **fixed** as raised; its in-band twin is D-1 | wording section |
| **m3** a Zero turn reported under the census number's name | **fixed** | `whatcusp` mutant red |
| **m4** `an_admitted_span_folds_every_pole` did not reach the fold | **fixed** | `nofold` mutant, table below |
| **m5** class 2 wider than the body's count | **fixed** in the body (644 of 1,740 is now stated) | body |
| **m6** rows pinned less | **fixed** | `thin_lens…` now splits exactly at Kε; the star fuzz holds `banded` under a sixth of what is read |
| the body | **fixed**, with two sentences I read as untrue (D-1, D-3) | |
| three green rows | **present** | the three `main-red-…-runs-out-of-cell-pairs.md` rows, for the three topo reds my first read found on base and head alike |
| the `Interval` path | **confirmed** | 1,500 lenses, `f64` and `Interval` agree on every one (624 read, 876 refused, the same premise each) |

### M1, checked in the code and by run

`require_cusps_free` now refuses where neither arc reaches past the
band from the other's ends (`props_sphere_loop_cusp_reach`, on the
larger of the two reaches), and reads the census number over the arcs
that do reach. The first read's non-monotone pair (one chord of
1.95·Kε, width 0.720 refused, width 0.326 read) both refuse.

- **The first read's 84 band-scale lenses**: the 27 that were read in
  band now refuse. The 6 still read are 1.06 and 1.25·Kε wide.
- **3,000 random band-scale lenses and crescents**: 398 read, every one
  at least 1.0001·Kε wide by the dense oracle; 2,602 refuse, the widest
  0.998·Kε. No lens narrower than the escalation is read, and none
  wider is refused. No side is read at `locate` that props refuses.
- **Zero is not over-read either**: of the 353 the head decides Zero,
  none is wider than the zero band.
- **Against the merge base**, 6,725 bodies (1,612 lenses, 402 wedges,
  435 horns and crescents, 4,000 polygons, 192 band-closing loops, 84
  band-scale lenses): no side changed, nothing refused became decided, and
  every decided reading that now refuses is explained (gap, width, turn
  or shortest edge at most Kε), bar the polygons of D-3.

I tried to reach a wrong read through the new arms and did not find
one. An arc shorter than Kε is held by its span premise before the
junction is read. An arc whose reach from the other's ends is in band
gives no reading (`reads`), which is the right answer for it: every one
of its samples is inside the neighbourhood the census does not read.
The `(false, _)` arm cannot be reached with neither arc reading, because
the reach premise has just decided the larger of the two reaches
Positive.

### M2, by mutant

Each mutant is an environment switch in the head's own code
(`probes/delta/mutants.diff`), run over the 750 rows.

| mutant | what it does | result |
|---|---|---|
| `oldgate` | the first read's gate: no reach premise, the number skipped unless both arcs reach | **red**: `a_lens_inside_the_escalation_of_its_own_ends_refuses_however_narrow` |
| `first` | the number is the first arc's reading | **red**: `a_spur_along_a_long_arc_is_refused_on_the_lesser_reading`, and step-import's `a_meridian_landing_beside_a_rim_vertex` |
| `max` | the greater of the two readings | **red**: the spur row |
| `swaparm` | where one arc reads, the other's reading is taken | **red**: `a_meridian_landing_beside_a_rim_vertex` |
| `firstreach` | the turn levered at the arriving arc's reach | **red**: `a_near_tangent_horn_is_refused_on_its_turn_at_the_shorter_reach` |
| `noturn` | no turn premise | **red**: the near-tangent horn row and `a_ball_with_two_touching_flats_ends_on_reshaping_its_corner` |
| `premwalk` | an in-band loop premise back to the walk (m1) | **red**: `a_horn_whose_closing_edge_the_band_holds_is_refused_not_walked` and `a_small_face_far_from_the_poles_reads_them_outside_where_the_band_clears_it` |
| `kindswap` | a Zero turn called a sliver (m2) | **red**: the two-flats row |
| `whatcusp` | a Zero premise reported as `props_sphere_loop_cusp` (m3) | **red**: the two-flats row |
| `nofold` | `span_membership` answers outside past a turn (m4) | **red**: 7 rows, `an_admitted_span_folds_every_pole` and `the_span_decide_holds_at_the_interval_scalar` among them |
| `shared` | the `beside` exclusion removed | survives, section 5 |
| `onclear`, `escclear`, `escwalk` | `pole_against_arc`'s `On` and escalation arms read as clear, or sent to the walk | survive |

The four mutants the first read found alive in `require_cusps_free`
(`first`, `max`, `firstreach`, `noturn`) are each red on the row the
lane names for it. The three that survive in `sphere_pole_left` are the
arms the body calls unreachable from `locate` (the first read's N-2):
`locate` answers a pole within the band of an arc as a boundary reading
before the side is asked. I have no body that reaches them either.

## 2. m1's third class

**Does any public operation that builds a body now refuse because of
it? No.**

- `chart_singularity::locate` has one caller in the workspace,
  `step-import`'s `normalize/singularity.rs`. `sphere_pole_left` has one
  caller, `locate`.
- Props did not move for this class. Against the merge base, every
  polygon, lens, wedge and horn that props newly refuses does so on a
  cusp premise (`…cusp_reach`, `…cusp`, `…turn`); none on a span, a
  closure or a fit. Props refused these bodies on base already.
- **At the import door**, on the merge base and on the head:
  - 100 wedges with both sphere edges 1e-13 to 1e-1 mm long: the same
    4 import and pass tier 3 on both, the same 96 refuse on both.
  - 306 wedges of the first read: the same 102 import on both; 204
    refuse on both.
  - A wedge whose circle misses the sphere by δ: imports and passes
    tier 3 up to 3e-10 m on both; refuses from 1e-9 m on both (the
    head run to 1e-8 m, the base to 1e-6 m). At
    3e-9 m and 1e-8 m the reason moves, from the file's own
    `step_edge_on_description` to the pole's side.
  So the class moves `locate`'s readings and import's stated reason,
  and no body that was built is refused.

**Is it geometry someone writes naturally? Not that I can find.** The
short-edge bodies have an edge between ε and Kε long, or a face smaller
than Kε across (the 2 µm cap). A body like that is refused by props on
base. The wider class (D-3) is a loop that closes, or a circle that
lies on its sphere, only to within the band; a file that states that is
refused by import's own check first.

**Is the re-stated polygon row's admission exactly the refusal it
names?** It names the right predicate and admits no wrong side: a read
is still held against the edge planes. It is wider than the refusal in
two ways (D-4), neither of which lets a wrong answer through.

### D-2 (MINOR, DEMONSTRATED): a premise read Zero still goes to the walk

`sphere_pole_left` now returns `Banded` for a premise of
`sphere_loop_uncusped` in band, and `NoClosedForm`, which is handed to
the chart walk, for every other refusal. A span premise read *Zero* is
one of those others. So the stricter failure is the one that is read:

- In the polygon family at the head, 249 pole readings on polygons whose
  shortest edge is between 0.1 and 1·Kε are `Banded` on
  `props_sphere_arc_span_forward`. 57 on polygons whose shortest edge is
  under 0.1·Kε (the zero band) are read by the walk, `Outside` 56 and
  `Interior` 1, with props refusing `SphereLoop { what:
  "props_sphere_arc_span_forward" }`.
- The lane's horn with its closing edge at 0.01 to 0.09·Kε is not read
  (the walk straddles), so the horn row's family holds below the band
  too. The polygons are where it shows.

The sides the walk reads there are right against the edge planes, the
merge base read the same, and the body says "a refusal past the band …
is the only arm still handed to the walk". So this is no wrong answer
and no regression. It is that the README's sentence, "a premise … the
band holds leaves the side unread, a refusal that is never handed to
the chart walk", is true of an edge 0.5·Kε long and not of one 0.05·Kε
long, and no row says which is meant. Not gating.

### D-3 (NOTE, DEMONSTRATED): the class is any in-band premise

The body's Class 3 says "Each body is census-invalid: an edge whose
extent is in band." In my polygon family, 108 pole readings on 54
polygons that the merge base read now return `Banded` on
`props_loop_closed` (58) or `props_sphere_circle_fit` (50), with no
edge under Kε and no sliver (for instance
`poly/R1e2o1e3/e9/t1/c146`: shortest edge 124·Kε, gap 51·Kε). They are
polygons on a 100 m sphere a kilometre from the origin whose circles my
probe built in `f64`, so they close and fit only to within the band.
Props refuses each on base and on head, so no door moves; the body's
sentence is narrower than the code.

### D-4 (NOTE, BY-INSPECTION): the polygon row's arm

`convex_spherical_polygons_against_the_edge_planes` admits
`Banded(props_sphere_arc_span_forward)` for a polygon with any edge
whose chord is under Kε. That includes an edge under the zero band,
which the code does not refuse that way (D-2), and the arm does not
require the refusal for an edge in band. With the in-band premise sent
back to the walk (`premwalk`) the row would stay green; the horn row
and the 2 µm cap are what catch that mutant.

## 3. The decisions' wording

Read through `Undecided::recourse` on the lane's fixtures.

| case | ending | true and actionable? |
|---|---|---|
| exact tangency, Zero (two touching flats) | "reshape the corner so its edges are clearly not in line, or move a face off the line they are tangent along; no tolerance a run admits decides this distance" | yes |
| near tangency, Zero (turn lever 0.03·Kε) | the same levers, "or, if this distance is intended, tighten the tolerance below 2.999e-11 m" | yes |
| sliver, Zero, width 0 (one curve run twice) | "widen the sliver the two edges bound there past the tolerance, or remove it; no tolerance a run admits decides this distance" | yes |
| sliver, Zero, width 0.05·Kε | the same levers, "or … tighten the tolerance below 5e-11 m" | yes |
| **near tangency, in band** (turn lever 0.5·Kε) | "move the face's boundary clear of that point, or widen the face where its boundary passes it, or … tighten the tolerance below 4.999e-10 m" | **no**, D-1 |
| **sliver, in band** (width 0.5·Kε) | the same | **in part**, D-1 |

`CuspKind` reaches the right ending: with the kind forced to `Sliver`
the two-flats row goes red.

### D-1 (MINOR, DEMONSTRATED): in band, the ending still reads the pole

m2 as I raised it named the Zero ending, and that is fixed. The same
junction a hair wider, in band, is `SideUnread::Banded(cause)`, which
ends on `LOOP_SIDE`. "That point" is the pole or apex, which for these
refusals is nowhere near the junction: the near-tangent horn's poles
are both far from its boundary, and moving the boundary clear of them
reads nothing. For a sliver, "widen the face where its boundary passes
it" is the right act named for the wrong place. The tolerance clause is
true in both.

- The band is nine times as wide as the zero band, so this is the
  common case: in the lens family, of the pole readings the merge base
  read under one sense, the head's `locate` returns `Banded` on the
  cusp premise for 1,116 and `Cusp(Sliver)` for 398.
- At the import door, 31 of the 204 refused wedges get it: "… is
  undecided: margin 1.0000000008614229e-9 lies inside the ambiguity
  band (1e-9, 1e-8). Recourse: move the face's boundary clear of that
  point …".
- It also covers the loop premises that D-2's fix now returns as
  `Banded`: a short edge, a closure.

The body's table states this ending for "a premise of the loop, or a
cusp, in band", and says `LOOP_SIDE` keeps those words "for `Straddle`
and `Banded`, where they read the case". They read the case where the
cause is the pole's distance to an arc; they do not where the cause is
a junction's or the loop's premise. It was so on the head I first read
and I named only the Zero ending then. Not gating: the refusal is right
and the tolerance it names does read the body.

## 4. The style items not taken

All fifteen of the first read's style items were non-gating there and
none gates here. Status on this head:

| # | item | stands? |
|---|---|---|
| 1 | `span_gap_from_below` re-derives a sample's distance to a span beside `Curve3::distance_within` | stands |
| 2 | the `passes` closure beside `recourse::Refused::of` | stands; the closure now also carries the premise's name |
| 3 | props and the census each read the number | stands, held by the TOPO row |
| 4 | the `beside` exclusion changes no decision | stands, see 5 below |
| 5 | `decide(..) == Ok(Positive)` drops an escalation | stands in a new place, `reads`; there, dropping it is the right reading (an arc in band of the other's ends has no sample the census reads), so it is a matter of how it is written only |
| 6 | catch-all `Err(_) => NoClosedForm` arms | stands, now three; the first is D-2 |
| 7, 8, 9 | taken | the `LOOP_SIDE` and `Straddle` docs and the predicate audit say what the code does |
| 10 | `SphereArc` clones its carrier | stands |
| 11 | `GAP_PIECES = 16` unexplained | stands |
| 12 | a `pub` export for one caller | stands (`span_gap_from_below`, `SpanGap`) |
| 13 | the body's measurements are unguarded | stands, and grew (the 50-body `Interval` run, the 20-of-28 count) |
| 14 | a 240-character `cover-reader` comment line | stands |
| 15 | string-matched "refusal counts as admit" helpers in two crates | stands |

## 5. The surviving `beside` mutant

**"Changes no decision while the reach premise stands" is true for
every read against every refusal, and I could not make it change
anything.**

- By argument: with the exclusion removed, a direction's number is the
  larger of what it was and the distances of the samples that were left
  out, and each of those is under `beside`, which is the escalation. So
  the number never falls, and it never rises past the escalation unless
  it was past it already. A read stays a read and a refusal stays a
  refusal. The one move left open is a refusal read Zero becoming one
  in band.
- By run: 5,131 bodies (84 and 3,000 band-scale lenses, 1,612 lenses,
  435 horns and crescents) give the same props and `locate` readings
  with and without the exclusion, refusal kinds included.
- By construction: I built the case that should move Zero to in band,
  an arc run back along its own circle and stopping 0.05, 0.3 and
  0.5·Kε short, so that the longer arc's only far sample is inside the
  excluded neighbourhood. It does not move, because the shorter arc's
  reading is zero and the lesser of the two is taken.
- The 750 rows are all green with the exclusion removed.

So the exclusion is, as far as I can find, dead for every decision the
code makes. That is style item 4 unchanged: the doc gives it a reason
from `[topology.census]`, and the code would decide the same without
it.

## 6. Defects the pass introduced

The pass is `617256b4a1`, `7947ab23c2` and `8b1e9762c8`, with two
merges of main.

- **A rounding bound at `f64`: none.** The pass adds 165 source lines
  across `chart_singularity.rs`, `props/curved.rs`, step-import's
  `error.rs` and topo's `validate.rs`. None holds a numeric literal, a
  charge or an ulp; the three premises are distances decided at the
  band.
- **Anything main deleted coming back: none.** The unit's diff from the
  merge base is 26 files, every one the unit's own. Main changed three
  of them since the first read's base (`extent.rs`, `lib.rs`,
  `validate.rs`); against the merge base those three show only the
  unit's lines (70, 5 and 16).
- **Old head against new head** on the first read's families: no
  reading that was refused is now decided, and no side changed. What
  became refused is M1's 27 lenses and m1's horns (54 pole readings a
  sense, read `Outside`/`Interior` by the walk before). The rest is
  refusal kinds: `Straddle` to `Banded` on a loop premise, `…cusp` to
  `…turn` on 258 horns and crescents (m3), `…turn` to `…cusp_reach` on
  band-scale lenses.
- **One thing the pass leaves untrue**: the body's sentence in D-1.

## 7. Style lane on what the pass added

Questions exercised: Q1 (near-parallel roles), Q2 (a comment doing the
code's work), Q3 (can this test fail), Q4 (an invalidated premise), Q5
(promises not kept), Q6 (disclosed deviations), Q7, Q8 (the whole of
`sphere_loop_junctions.rs`, `require_cusps_free`, `sphere_pole_left`,
the two new `Sized` decisions). None gates.

1. **Q1, Q7, sure.** `CuspRefused::kind` picks `Sliver` or `Tangent`
   by comparing the premise's name to the string
   `"props_sphere_loop_turn"`. The three names are literals at three
   `passes(…)` calls a screen below. A renamed premise becomes a sliver
   in silence. The two-flats row would catch the turn's rename; nothing
   would catch a fourth premise falling into the `else`.
2. **Q2, likely.** `(false, _) => ba.gap` is right only because the
   reach premise two statements up has decided the larger reach
   Positive. A comment says so; the match does not.
3. **Q5, sure.** D-1: the body and `LOOP_SIDE`'s use say the pole's
   words read every `Banded`.
4. **Q5, Q4, sure.** D-2: the README's "a premise … the band holds …
   is never handed to the chart walk" against a Zero premise.
5. **Q3, likely.** D-4: the polygon row's new arm cannot fail on the
   refusal going away.
6. **Q3, unsure.** The star fuzz's new ceiling, `banded * 6 < right`,
   sits at 16.7% over a measured 14.8% (608 of 4,108). It would pass a
   premise that refused about 75 more stars. Whether that is tight
   enough depends on what the row is for; the lens rows are what pin
   the split.
7. **Q1, likely.** `sphere_loop_junctions.rs` carries its own `Lcg`,
   `rot`, `edge`, `normal` and `unit_sphere`, a fifth copy of a
   generator four suites of this crate already hold.
8. **Q2, likely.** The suite's module doc names its bodies' origin as
   files on a review branch (`probes/rvhead.rs` on
   `oneround/review-sphere-cusp-…`). That branch is not main and need
   not outlive the PR; the bodies are stated in full in the rows, so
   the pointer is the part that can go stale.
9. **Q5, unsure.** `TANGENT_JUNCTION` and `SLIVER_JUNCTION` both size
   their margin as a "distance". For the turn it is a chord between
   unit tangents times a reach, a length, so the word holds; a reader
   of "no tolerance a run admits decides this distance" at a tangency
   may still look for a distance between two things.
10. **Q6, sure, and an improvement.** The reach premise as its own
    predicate, the kind on the Zero cusp, and the one-arc fold row are
    each better than what I asked for.

D-5: `analysis/oneround/a-tangent-junction-ball/README.md` and the
body both say the Boolean and import probes were run on `71ff35a37c`
and `130d7e84d1`. The turn premise and its lever are unchanged by the
pass, and my wedge imports agree base to head on this head, so I have
no reason to doubt the result carries; it was not re-measured.
