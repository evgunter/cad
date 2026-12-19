# Review of PR 9580: the admission floor is a distance budget at the box diagonal

Frozen head `1050bbf5ad922e4410f1fdb8223999117832112e` (the checkout was at
it; merge base with main `eb7d6574d6c1`). Nothing later was read. No other
review of this PR was fetched, read or glimpsed.

## VERDICT

**NOT-MERGEABLE-AS-IS.**

The constant, `eps_min`, the reach formula and the two doors are built as the
README says, and the hosted kernel job is green but for main's own red. Four
things stand between that and a merge:

- the family rows do not read the sites' formulas, so the README's one
  promise about rounding is shown of copies (MAJOR 1);
- the reach door admits carriers on which the family rows' own criterion
  reads past the floor (MAJOR 2);
- the refusal advises loosening the tolerance, which ratified
  `[tolerance.recourse]` forbids, and no text was revised (MAJOR 3);
- the count sent to Ev understates what newly refuses at the default ε
  (MAJOR 4).

MAJOR 5 is the rows' hold on the door: four soundness mutants and one
order mutant survive.

## Findings

### MAJOR

**1. The family rows read hand copies, not the sites' formulas.**
`crates/geom-core/tests/admission_families.rs`, every family function
(`sphere_torus_gap` :213, `ruled_cylinders`, `cone_sphere`,
`cone_apex_torus` :259, `coaxial_tube`, `circle_torus_meridian`,
`segment_circle` :297, `plane_incidence` :316). DEMONSTRATED. sure.

- geom-core cannot see geom-brep, profile or topo, so each family is a
  function written in the test file. The file's header says so: "step for
  step as its site spells it". Claim C2 ("the site's OWN generic formula,
  not a copy") is false, and so is the README's "reading the same generic
  formula at `Interval`".
- A mutant of two sites leaves the rows green. Planted:
  `pair_section/torus.rs::sphere_gap`, the near reading `+ rho · 1e-9`;
  `pair_section/cone_torus.rs::apex_on_torus`, `off + |q| · 1e-9`. Each is
  about 1e7 unit roundoffs of the reading's length.
  ```
  cargo nextest run -p geom-core -p geom -p geom-brep -E 'test(/admission_families/)'
     Compiling geom-brep ...
          PASS admission_families::every_family_holds_its_reading_within_the_floor_at_the_diagonal
          PASS admission_families::composed_frames_hold_their_reading_within_the_floor_at_the_diagonal
       Summary 2 tests run: 2 passed
  ```
- The copies are not the sites' chains either:
  - **the square part.** The sites read `ρ` through
    `pair_section::square_part`, which is `a × (v × a)`
    (`pair_section.rs:155`; called at `torus.rs:568`,
    `cone_torus.rs:397`). The copies read `‖v − a·(v·a)‖`. On the row's own
    draws the site's spelling reads worse: sphere–torus 18.92 against
    16.55 u·D, apex–torus 20.10 against 17.74 (probe A below).
  - **`plane_incidence`.** The copy reads `|d·n| / |n|` with `d` "the point
    less the plane's origin", a diagonal long. The site
    (`topo/src/solid_contain.rs::reach_margin`, :4158) reads
    `d.get().dot(n).abs() / n.norm()` with `d` the ray's unit direction: a
    pure number. The lengths that site does carry (`rise`, `clearance`,
    `terms`) have no row.
  - **`segment_circle`.** The site (`profile/src/seg.rs:2175`) is handed
    `tc` from `chord_line.height(centre)` (:2071). The copy forms its own
    unit by dividing `ab` by its length.

**2. The reach door admits carriers on which the family criterion reads past
the floor.** `crates/geom-brep/src/session_box.rs::stored_past_reach` (:141)
with `crates/geom-core/tests/admission_families.rs::corners` (:107), `draw`
(:125), `ring` (:326). DEMONSTRATED (red probe; no wrong verdict shown).
likely.

- The door asks each stored length against the reach `R`, one at a time. A
  stored centre may stand `R` from the box's centre, so two carriers'
  centres may stand `2R` apart, and a radius may be `R` as well. A reading
  between them carries a length of `2R` or more, and the README's budget is
  "in proportion to the reading's longest length".
- The rows draw both points inside the box and radii no longer than 200 m,
  so they never read such a pair. At the least ε, `R = D`. On carriers the
  door admits there (centres at 0.9 to 1.0 `R` on opposite sides), the rows'
  own measure reads (probe B, the budget is 32 u·D):

  | family | radii ≤ 200 m | radii at the reach |
  |---|---|---|
  | sphere–torus gap | 35.47 | 47.30 |
  | cone–sphere | 33.11 | 30.74 |
  | cone apex–torus | 33.11 | 31.93 |
  | circle–torus meridian | 33.11 | 30.74 |
  | coaxial tube | 23.65 | 26.01 |
  | ruled cylinders | 18.92 | 23.65 |

  The ratio does not depend on ε: `R` and the headroom scale together.
- The true error is smaller. Against 60-digit decimal arithmetic, 60,000
  random sphere–torus draws with centres and radii at the reach read at
  most 10.1 u·D from exact (3.5 inside the box). So I show no reading
  decided on the wrong side. What fails is the README's "its family's test
  shows it": on admitted inputs the test would be red.
- Radii at the reach with both points in the box stay inside the budget
  (23.65 at worst), so it is the stored centres that carry it.

**3. The refusal advises loosening the tolerance, against ratified
`[tolerance.recourse]`.**
`crates/geom-brep/src/session_box.rs::STORED_REACH_RECOURSE` (:38) and
`PastReach`'s `Display` (:109, "admitted from eps = …");
`geom_core::tolerance::eps_admitting_length`. BY-INSPECTION (the text is in
every probe output below). likely. SILENT.

- DESIGN `[tolerance.recourse]` (docs/DESIGN.md:668–675): "No refusal
  advises loosening ε, except one that would otherwise name no recourse at
  all (a kernel approximation limit), which names it as a last resort and
  says the refusal may indicate a kernel bug."
- This refusal names a recourse of its own (move the carrier's points
  nearer, shorten its radii), stands as invalid input (`Err(Aborts)`,
  `certify.rs:1376`), and then adds "or loosen the tolerance, which
  lengthens the reach", with the looser ε quoted:
  `admitted from eps = 1.32e-9` on a run at 1e-9.
- The diff does not touch `docs/DESIGN.md`. The text Ev approved says only
  "refuses, typed as past the run's reach". The PR body's top (written
  after the approval) and BODY.md present the named ε as a feature; neither
  names the clause. The orchestrator's own note on PR 8299 (2026-12-12)
  cites the clause for the opposite choice: "It will not advise a looser
  tolerance: `[tolerance.recourse]` says no refusal does."
- Under CLAUDE.md this is a change to what a ratified clause decides, so it
  waits for Ev or comes out.

**4. The count's statement to Ev understates what newly refuses at the
default ε (class N1).** PR body, "The count, in short", first bullet;
BODY.md "What newly refuses", N1. DEMONSTRATED. sure of the bodies; unsure
whether Ev reads them as natural.

- The body says the refusal "needs a revolve wall 10 to 200 nm off
  parallel", which "sketches never reach". That figure holds for a wall
  about half a metre off its axis. The apex stands `r / tan(lean)` out, so
  the refused lean grows with the radius: under `r / 2.53e6` rad.
- At the default ε, revolved through the public door
  (`sweep::test_support::try_revolved_about_y_at`, full turn):

  | frustum | head | reach door off |
  |---|---|---|
  | r = 100 m, 0.3 mm taper over 10 m | refused, apex | builds, gate ok |
  | r = 10 m, 30 µm taper over 10 m | refused, apex | builds, gate ok |
  | r = 500 m, 5 cm taper over 500 m | refused, apex | builds, gate ok |
  | r = 0.5 m, 0.1 µm taper over 1 m | refused, apex | builds, gate ok |
  | r = 100 m, 1 mm taper over 10 m | builds | builds |
  | r = 20 m, 1 mm taper over 100 m | builds | builds |

  "Reach door off" is the head with `stored_past_reach` returning `None`,
  standing in for main (I built no base worktree).
- These are in N1, not a new class. They are double-precision profiles a
  sketch states, at tank and tower sizes, with tapers of tenths of a
  millimetre to centimetres. Ev's rule on PR 8299 is that a refusal comes
  back only if it "would refuse geometry someone is likely to write
  naturally", and the PR body answers that with a figure true at one size.
  Said plainly, as the brief asks: a slightly tapered wall of large radius
  is refused at the default ε.
- N3 at the default ε: an arc of the Earth's radius (6,371 km, chord 800 m,
  sagitta 12.6 mm) is refused at the reach on the head. With the door off
  it refuses too, on its edge's certificate, so it is not newly refused.
  The same holds for chord 10 m with sagitta 4 µm and chord 100 m with
  sagitta 0.4 mm. BODY.md's "no live row refuses" for N3 stands.

**5. The rows do not pin the reach door: four soundness mutants and one
order mutant survive.**
`crates/geom-brep/src/session_box.rs::tests::every_carrier_kinds_stored_lengths_are_asked_against_the_reach`
(:497); `crates/topo/src/session_box.rs::in_session_box_at` (:590) and its
rows. DEMONSTRATED. sure.

| mutant | where | result |
|---|---|---|
| the door's reach × 1.5 | `stored_past_reach` | survives geom-brep's 195 rows |
| the door's reach × 1.4 | `stored_past_reach` | survives topo's 20 rows, default and least ε |
| under a motion, the stored surface is asked, not its image | `in_session_box_at` | survives topo's 20 rows, default and least ε |
| four kinds unread: spindle minor radius, torus minor radius, spiric offset, ellipse second semi-axis | `Surface/Curve3/Ellipse::stored_lengths` | survives the kinds row |
| the reach asked before the box, edge door | `certify::in_the_box` | survives geom-brep's 195 rows |

- The kinds row brackets each length at half and twice the reach, so a
  reach wrong by a factor under two passes. Only fixtures' accidents sit
  inside the bracket: the kink's apex at 1.58 reaches, the slabs' 5 km at
  1.44 reaches at the least ε.
- A spindle's minor radius is its longest (`|major| < minor`), and the row
  has no case that reaches it. The spiric offset case accepts `Radius` as
  its answer (:674), so `Offset` is never the refusal named.
- No row moves a body so that a stored point crosses the reach. The topo
  row's motion is the identity translation.

Mutants of mine that went red: `eps_min` without the coordinate floor
(`no_eps_is_finer_than_a_coordinate_at_the_box_edge`); `rounding_reach` with
`k` for `k − 1` (`the_rounding_reach_is_the_box_exactly_…`); an arc-held
ellipse's anchor unread (the held row); the reach asked before the box in
topo (`review_m4_pr2_transform::an_extreme_scale_image_is_the_session_boxs_to_refuse`);
the door refusing nothing (the sweep frustum and kink rows).

### MINOR

**6. An edge's carrier is not asked where a motion places it, nor at rest.**
`crates/topo/src/session_box.rs::faces_past_reach` (:626). By inspection.
likely. The function asks faces only; its doc says an edge "is asked at its
certification". `topo/src/transform.rs` carries every certificate under an
isometry and re-derives none, so a moved body's edge carriers are never
asked again, and a validated body's never at the gate. A circle of radius
3 km on an in-box arc stores its centre 1.3 to 4.7 km from the origin
depending on where the arc stands, and the least ε's reach is 3.47 km.

**7. The door reads the reach of the band it is handed, not the run's.**
`stored_past_reach` (:145). Read. likely. BODY.md discloses it. The effect
is that a caller's band sets what is admitted: the `d2` rows certify under
a band whose zero is 1e-9 at every ε, so at the least ε they admit a line
origin to 2.5e6 m. Nothing holds a library caller to the run's band, and a
band below the floor (the 83 filed `Band::new` sites) gets a reach under
the diagonal.

**8. What the door admits without asking.** `stored_past_reach` (:147,
:166). Read. unsure. A length that is not finite is filtered out; the doc
says "the datum checks refuse it by name", which I did not trace. Any
verdict other than a definite Negative admits, so at `Interval` a wide
enclosure of a length admits.

**9. `Surface::Approx` and splines list nothing.**
`crates/geom/src/stored_lengths.rs` (:113, module doc). Read. unsure. An
`ApproxSurface` holds a `description` beside its fit
(`surfaces/approx.rs:192`); the offset's base and distance are not listed.
The module doc's reason for splines is "its control net … is its cover's
hull, so the box itself bounds it". A piece's cover is read over its span
(the row `a_splines_cover_alone_past_the_box_…` covers a span of 0 to 0.9),
so control points outside the span may stand anywhere.

**10. The kink row cannot tell the two refusals apart at the edge door.**
`crates/sweep/tests/revolve_axis_gaps.rs::a_kink_in_a_pocket_has_the_outer_loops_reading`
(:707). Executed. sure of the text; the row is honest today. At the least ε
both kinks stop on the filed defect, and I read its words: "edge 2v1's
description does not certify: the unified conventional residual at sample 0
definitely exceeds the tolerance band". It is not a hidden reach refusal.
But the arm matches any text holding "description does not certify", and
the edge door's reach refusal reads "the minted edge's description does not
certify: the edge cannot be read: its carrier stores a centre …". Such a
refusal would be logged as the filed defect.

**11. At the least ε ordinary frusta stop as a "kernel defect" before any
door.** Probe, least ε. Executed. unsure whose. `r = 1 m, 1 mm taper over
10 m`, `r = 50 mm, 0.5 µm over 100 mm`, and the tank and tube frusta above
refuse with "the unified conventional residual … There is no way through:
this is a kernel defect; report it". I did not run main, so I do not
attribute it. It bears on C4's "47 door hits … and nothing else moves" only
as a body the suites do not hold.

### NOTE

**12. BODY.md: "Main's reach was 6.9× longer."** §1. sure. It was twice as
long: main's `box·(K−1)·ε/(16·u·box)` is 5.07e6 m at the default ε against
2.53e6 m here (main's own doc said 5 km at 1e-12). 6.9 is the ratio of the
floors.

**13. Readers of the reach got half of it.**
`geom-core/src/linalg/rigid_motion.rs:2313` (the least turn),
`editor-core/src/mate/value.rs:355`, `topo/src/replace_face.rs:4206, 5374`
(a spline foot). Read. likely. BODY.md names the least turn and
`slope_lever`; the mate value's and the spline foot's readings are not
named. I did not re-measure "moves no verdict on the suites".

**14. Twenty-two offer rows stand down at the least ε.**
`test_utils::the_offer_stands_down`. Read. sure. Disclosed in one line. The
tight row no longer exercises any tolerance offer; those rows now assert at
the default ε and 1e-6 only.

**15. `tier_gate`'s `eps_in` rows still read `("1e-12", Some(1e-12))`.**
`crates/step-import/tests/tier_gate.rs:130`. Read. unsure. An import ε_in
below ε_min passes with its old pins. Whether the import door should refuse
a stated ε_in under the floor is not this unit's question, but the row is a
1e-12 left behind.

## Per claim

- **C1, the constant and its readers: stands (executed for the constant,
  read for the readers).** `ADMISSION_FLOOR`, `EPS_MIN`, `eps_min`,
  `COORDINATE_FLOOR` and `rounding_reach` match the README; two mutants on
  them go red. Stale prose remains (Style). `slope_lever`'s "no verdict
  moves" is read only.
- **C2, the family tests: falsified** (MAJOR 1, MAJOR 2). The rows pass on
  their own draws: 16.55 u·D at worst at the default fuzz scale, where
  BODY.md's table says 18.92 at 200 draws.
- **C3, the reach refusal: stands in part.**
  - `StoredLengths`: the analytic kinds are complete (the matches are
    exhaustive, no wildcard). `Approx` and splines are unsure (9).
  - Doors: faces at every gate and under a motion; edges at certification
    only (6).
  - The decision `Margin::of(-length).less(-reach)`: right side and scalar
    (read; the door-off and anchor mutants go red).
  - Held about a point: honoured for the arc-held ellipse alone, which is
    the only carrier so held (executed).
  - `eps_admitting_length`: read by the refusal's text and one test sample
    only (read, by grep).
  - The box before the reach: yes in both doors (read). Pinned in topo, not
    at the edge door (5).
- **C4, what newly refuses: falsified as stated to Ev** (MAJOR 4). Nothing
  I built refuses outside N1 to N3. Nothing was admitted past the reach.
- **C5, the least ε in CI: stands (read, and the hosted run).** No workflow
  job reads 1e-12; `ci.yml`, `nightly.yml`, `probe.yml` and
  `k_probe_sweep.sh` read `.config/least-eps`. `sliver_shell_role`'s wedge
  keeps its twenty bands (`2d/ε`). The far-arc join row's last pose moved
  from 4 km to 3 km (disclosed). I sampled the 188 files; I did not read
  all of them. The 83 `Band::new` sites: the ones I grepped under `src`
  are in test modules, but for `topo/src/held.rs:185`, which builds a
  band at K next to one and is not a sub-floor ε.
- **C6, the pins and mutants: stands for the pins (executed), falsified
  for the hold** (MAJOR 5). The kink's least-ε `[]` is honest (10).
- **C7, the standing rules: stands (read).**
  - The reach is the admission rule read as a length, a threshold the run
    decides against. It is not an estimate of one computation's rounding.
    It does ride `Margin::less`, whose doc calls its argument "a rounding
    pad, a supremum" (Style).
  - No deciding door is added to `geom`; `stored_lengths` reads and decides
    nothing. `running.rs` changes five lines of prose.
  - The reach is built from the band and the carrier consumed.
- **C8, the run: stands for what has finished.** See "The hosted run".

## Spec deviations

- **SILENT:** the refusal advises loosening ε and quotes the looser value
  (MAJOR 3).
- **SILENT:** the family rows read copies (MAJOR 1). The file's header says
  it; the PR body and BODY.md say the opposite.
- **SILENT:** the mate value's and the spline foot's reach halved (13).
- Reported: the door reads a band, not `Tol` (BODY §3). The ray×torus
  quartic has no family (filed). 83 sub-floor `Band::new` sites (filed).
  `decide_6_read_cost_interval` panics at the least ε (BODY §5; `#[ignore]`,
  no row filed that I found). The far-arc lenses pinned red (filed). Offer
  rows stand down (BODY §5).

## Style

Questions exercised: Q1 (prose sweep and constants sweep over the diff), Q2,
Q3, Q4 (grep for the old floor's and reach's figures and for 1e-12), Q5, Q6,
Q7, Q8 (read end to end: `admission_families.rs`, `stored_lengths.rs`,
`least_eps.rs`, and `geom-brep/src/session_box.rs` outside its older tests).

- **Q1. The fix mints the hand-kept copy it retires.**
  `crates/geom-core/tests/admission_families.rs:6`. PR 9580's own body
  rejects "a count kept by hand at each reading". The family functions are
  eight formulas kept by hand beside their sites, with nothing reading both.
  sure.
- **Q1. `band_row()` re-enumerates `eps_row`.**
  `crates/geom-brep/src/curve_pair/arc_held_rows.rs` (`band_row`). A second
  list of the row names, mapping any other to `"unlisted"`. `tier_gate`'s
  `PINNED_AMBIENT` is a third. likely.
- **Q1. The least ε has three spellings.** `.config/least-eps`,
  `geom_core::tolerance::EPS_MIN`, `test_utils::offer::FLOOR_EPS`
  (`offer.rs:67`, "restated here"). Two are pinned equal and the file is
  held within 0.2%. geom-core's `test_support::at_the_frame_cost_band` reads
  the file a second way (disclosed). likely fine; named because the class
  recurs.
- **Q2. A sentence does the enumeration's work.**
  `crates/geom/src/stored_lengths.rs:9–11`. "A spline stores its control
  net, which is its cover's hull, so the box itself bounds it" is asserted,
  and no row asks a spline with a far control point. unsure.
- **Q2. "The datum checks refuse it by name, so it is not asked here."**
  `session_box.rs:139`. An invariant in a doc, with no row beside it.
  unsure.
- **Q3. The kinds row cannot go red on a reach wrong by under two.**
  `session_box.rs:497`. See MAJOR 5. sure.
- **Q3. `past_reach_alone` accepts either outcome by the same number it
  tests.** `crates/topo/src/session_box.rs:1191`. `Ok` passes where the
  reach is at least 1e4 and `Err` where it is less, both read off
  `tol.rounding_reach()`, so a wrong reach moves both sides together.
  `far_anchor_past_reach` (`tier3_tests.rs:3518`) and `d2_past_the_reach`
  (`certify.rs:8312`) have the same shape. likely.
- **Q3. `d2_past_the_reach` asks at half the reach.** `certify.rs:8316`,
  `anchor > 0.5 * reach`, then asserts a refusal. An anchor between half
  the reach and the reach would be asserted refused. No anchor in the
  tables stands there, and nothing says why half. unsure.
- **Q3. The composed-frames row holds three of its six readings.**
  `admission_families.rs`, `composed_frames_hold_…`. The read-back through
  the transposes is printed, not held: 28.97 u·D against 32, and the
  frames' own term 91 u·D. The row's name reads as if the chain were held.
  likely.
- **Q3. The kink row's defect arm is a substring.** See 10. sure.
- **Q4. Stale sentences about the 1e-12 row.**
  `crates/geom-core/src/tolerance.rs:266` (`DEFAULT_K`'s doc: "at
  ε ∈ {1e-6, 1e-9, 1e-12}", in the unit's own core file);
  `tools/k-lint/src/lib.rs:52, 144, 250`;
  `tools/k-lint/tests/threshold_provenance.rs:110` (`ROWS` names a
  `1e-12` file); `scripts/ci-filter.py:197–207, 2669`;
  `.config/nextest.toml` comments. The doc rotted; the code is right. sure.
  Class: any prose naming "the 1e-12 row"; I would sweep
  `rg '1e-12 (row|leg)'` over `scripts`, `.config`, `tools` and `docs`.
- **Q4. A test doc still derives the old reach.**
  `crates/topo/src/census.rs:22810`:
  "`(K − 1)·ε / (SHORT_CHAIN_ULPS·u) ≈ 5·10³` m … at `ε = 10⁻¹²`". It is
  `span_charge`'s own figure, which this unit leaves, but it is main's
  reach formula spelled at a site, at an ε no run admits. unsure.
- **Q5. The README promises a test of "the same generic formula".**
  `crates/geom-core/README.md`, "Float rounding". See MAJOR 1. sure.
- **Q5. "Every length its carrier stores".** The README lists a radius and
  a stored point's distance. The code adds semi-axes and a stand-off and
  leaves out an approximating surface's description. unsure.
- **Q6. A claim resting on a measurement with no guard at the site.**
  BODY.md §1: `spline_composite_posed` "reads 10018 Positive and 624
  Negative on both trees". Nothing re-takes it, and `slope_lever`'s doc
  does not say the lever doubled. likely.
- **Q6. `decide_6_read_cost_interval` is left panicking at the least ε.**
  Disclosed, `#[ignore]`, and I found no row scheduling it. likely.
- **Q6. The offer rows' stand-down is disclosed and unscheduled.** No row
  says where a tight-ε offer is exercised again. likely.
- **Q7. `StoredLengths::of` drops a fifth length silently.**
  `stored_lengths.rs:66`. `zip` against four slots; a carrier with five
  would lose one with no error. The spiric already fills all four. A
  fail-loud kernel would refuse to build it. likely.
- **Q7. `StoredLength::Radius` names five different lengths.** The refusal
  says "a radius" for a torus's major and minor, a spindle's two, a
  cylinder's, a sphere's and a circle's, so the user is not told which.
  unsure.
- **Q7. The refusal prints metres to sixteen digits.** "stores a centre
  3838181.080994143 m past the run's rounding reach of 2.533e6 m". The
  excess is named, not the length, which the orchestrator already found
  confusing once (the kink's message). likely.
- **Q7. The reach rides the allowance door.** `Margin::less` documents its
  argument as "a rounding pad, a supremum". A threshold compared against is
  neither, and a reader of DL5.2 will take the reach for a pad. unsure.
- **Q7. The recourse is one constant for nine kinds.** "its carrier's
  points nearer the origin and its radii shorter" is said to a plane's
  origin and a cone's apex alike. For a cone the lever is the taper, and
  for a plane it is where the file names the origin. unsure.
- **Q8. `admission_families.rs` read whole.** `ring`'s radii stop at 200 m
  and `one(1e-3, 2e2)` likewise, so no family draws a stored length near
  the diagonal, let alone the reach. sure. (MAJOR 2.)

## Rubric

- **Idiom and structure: 4.** One formula, one decision, one refusal type,
  exhaustive matches over the carrier kinds, the box asked before the
  reach. Marked down for the band-keyed reach and the silent truncation.
- **Test quality: 2.** The family rows cannot see a site change; the kinds
  row brackets the reach by a factor of four; five of ten mutants on the
  door and the constants survive.
- **Doc and comment honesty: 3.** The README and the code agree on the
  constant and the reach. "The same generic formula" is not true of the
  rows, BODY.md's 6.9× is wrong, and the summary to Ev gives N1's width at
  one size.

## The hosted run

Run 50499233117 on the frozen head, read from the run record.

- **Green:** lint (fmt, clippy, gates); tools; python suite; mesh budget
  meter; corrupt input; interval backend crate; step export fixtures;
  viewer app feature; closure tests; change filter; demos (tour walk at the
  least eps); demos (tour + wild); test (app); sym instrument. For the last
  three I read the check-run list's conclusion, not their steps.
- **test (kernel): red, on main's row alone.** Steps 1 to 12 and 17 to 19
  green. Step 13 (default ε) and step 15 (1e-6 and 1.37e-12) each ran
  15,337 tests with one failure,
  `geom-core::all enclosure_mints::every_variant_of_held_is_a_named_mint`,
  at all three ε. The kink row passes at the default ε now. Its scope
  leaves out verbs, editor-core, pncad, pncad-py, viewer and mesh, which
  other jobs take. Step 16 (the slow set, all-tier) was skipped.
- **slow set (the tests this diff adds or edits): still in flight** at my
  last read (step 12 running). I report nothing for it.
- Skipped by the workflow: the interval oracle job, the cache primers,
  "closure red reported on the PR".

## What I executed, and what I only read

Executed (target dir `/home/user/review-target`, outside the worktree; a
`Compiling <crate>` line confirmed before each run was trusted):

- The family rows and the tolerance rows at the default ε: green.
- **Probes, 4 tests:**
  - probe A, the sites' square part on the rows' draws (2 families);
  - probe B, six families on carriers at the reach, two radius regimes, and
    three families with in-box points and radii at the reach;
  - the natural frusta (9) and arcs (8), at the default ε, at the least ε,
    and at the default ε with the door off.
- **An exact check** in 60-digit decimal: 180,000 sphere–torus draws over
  three regimes.
- **Mutants, 12 planted in 5 builds:** on the door and the constants, 5 red
  and 5 surviving (MAJOR 5); and the two site mutants of MAJOR 1, under
  which the family rows stay green.
- **Rows at the least ε:** the kink row, the frustum row, the far-stored
  rod rows (4 rows, green); topo's 20 session-box and slab rows at both ε
  under the topo mutants.
- From the slow set, geom-brep's `thin_far_rows` (2 rows) and
  `far_walls_of_many_arcs` (3 rows), with the session-box rows, at the
  default ε: 20 run, 20 green.

Read only: the 188-file diff by sampling (the core files whole); the readers
of the floor and the reach; `[tolerance.recourse]`; PR 9580's body and
comments; PR 8299's comments; BODY.md; the unit row. Not run: a base
worktree of main; editor-core's `revalue_corpus`; the batteries and the
per-decision meter; step-import.

One slip of mine: during the topo mutant build I ran `git stash` and
`git stash pop` to read line numbers. The default-ε result it could have
touched shows the mutant's own reach (3,546,584.7 m, 1.4 times the run's),
so the mutants were compiled in.

## Rows the fix pass can lift

Probe A and B, as a module beside `admission_families.rs` (it reuses that
file's `At`, `Draw`, `family`, `both!`, `unit`, `spread`, `budget`, `ring`):

```rust
fn cross<T: Real>(a: V<T>, b: V<T>) -> V<T> {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// `pair_section::square_part` as the site spells it: `a × (v × a)`.
fn square_part<T: Real>(v: V<T>, a: V<T>) -> T {
    norm(cross(a, cross(v, a)))
}

fn sphere_torus_gap_site<T: Real>(x: &At<T>) -> Vec<T> {
    let q = sub(x.q, x.p);
    let h = dot(q, x.a);
    let rho = square_part(q, x.a);
    let (big, small, radius) = (x.l[0], x.l[1], x.l[2]);
    let levels = [small + radius, (small - radius).abs()];
    let of = |d: T| (d - levels[0]).abs().min((d - levels[1]).abs());
    let near = of(hypot(rho - big, h));
    let far = of(hypot(rho + big, h));
    vec![near.min(far), near, far]
}

/// Carriers the reach door admits at the least ε (reach = D): stored
/// centres up to D from the box's centre, on opposite sides.
fn at_the_reach(rng: &mut Rng, lengths: [f64; 3]) -> Draw {
    let reach = SESSION_BOX_DIAGONAL;
    let u = unit(rng);
    let phi = rng.range(0.0, core::f64::consts::TAU);
    let (f, g) = (rng.range(0.9, 1.0), rng.range(0.9, 1.0));
    Draw {
        p: u.map(|x| x * reach * f),
        q: u.map(|x| -x * reach * g),
        a: unit(rng),
        b: unit(rng),
        lengths,
        cs: (phi.cos(), phi.sin()),
    }
}

/// Red on the head: 35.47 u·D of 32 with `ring`'s radii.
#[test]
fn carriers_at_the_reach_hold_the_floor() {
    let mut rng = fuzz::start("at_the_reach");
    for _ in 0..fuzz::scaled(4_000) {
        let l = ring(&mut rng);
        let d = at_the_reach(&mut rng, l);
        let (values, enclosures) = both!(&d, sphere_torus_gap);
        for (v, e) in values.iter().zip(&enclosures) {
            assert!(spread(*v, *e) <= budget(), "{d:?}");
        }
    }
}
```

The natural frusta, in sweep's tests (red on the head at the default ε for
the first three; whether they should build is Ev's call):

```rust
fn frustum(r: f64, h: f64, delta: f64) -> Result<topo::Body<f64>, sweep::RevolveError> {
    sweep::test_support::try_revolved_about_y_at(
        vec![
            (Point2::new(0.0, 0.0), 0.0),
            (Point2::new(r, 0.0), 0.0),
            (Point2::new(r + delta, h), 0.0),
            (Point2::new(0.0, h), 0.0),
        ],
        Revolution::Full,
        Tol::witness(),
    )
}

#[test]
fn a_slightly_tapered_wall_of_large_radius_builds() {
    for (r, h, delta) in [(100.0, 10.0, 3e-4), (10.0, 10.0, 3e-5), (500.0, 500.0, 0.05)] {
        frustum(r, h, delta)
            .unwrap_or_else(|e| panic!("r {r} h {h} taper {delta}: {e:?}"));
    }
}
```

A kinds case that reaches a spindle's minor radius, for the table in
`every_carrier_kinds_stored_lengths_are_asked_against_the_reach`:

```rust
(
    "spindle minor radius",
    Radius,
    Box::new(move |d| {
        geom::Surface::Spindle {
            frame: at(0.0),
            sheet: geom::SpindleSheet::fixture(1.0, d, tol),
        }
        .stored_lengths()
    }),
),
```

and the bracket tightened from `(2.0, 0.5)` to `(1.01, 0.99)` times the
reach, which is what turns the × 1.4 mutant red.
