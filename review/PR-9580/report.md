# Review of PR 9580: the admission floor is a distance budget at the box diagonal

Frozen head `1050bbf5ad922e4410f1fdb8223999117832112e`; merge base with main
`eb7d6574d6c1`. The checkout was that sha. Nothing later was read. No other
review of this PR was fetched, read or glimpsed.

## VERDICT

**NOT-MERGEABLE-AS-IS.**

The constant, `eps_min`, the reach formula and the reach door do what
BODY.md says, and the door's decision is on the right side. Three things
stand against merging as it is:

- rows keyed to 1e-12 were left behind and are red at the least ε (three
  demonstrated), so C5's "every row moved" is false and the nightly's
  least-ε legs go red on this head;
- the family rows are transcriptions of the sites' formulas, not the
  sites' formulas, so a site can change and its row stays green
  (demonstrated), which is the opposite of what the README sentence and
  BODY.md say the rows are;
- the reach door's tests leave most of the door unpinned: 11 of 23 planted
  mutants survive, among them the whole edge door (`certify` check 0's
  reach ask), the door order at both doors, and the door's boundary by a
  factor of 1.4.

One further finding is about the approved text, not the build, and may
need to go back to Ev (MAJOR 4): the door's criterion does not bound the
length a reading carries by the reach.

---

## Findings

### MAJOR

**M1. Rows keyed to ε = 1e-12 were left behind and are red at the least ε.**
DEMONSTRATED. sure.
`crates/geom-brep/src/curve_pair/ladder_rows.rs` (`REFUSING`, keyed by
`band.zero()`, 50 entries at `1e-12`);
`crates/sweep/tests/near_tangent_census_edge_face_lane.rs` (`POSES`, two
keyed `1e-12`); `crates/sweep/tests/shell_general_door.rs:143` (pinned-red
text `"eps 1e-12: the cap's fit stopped at"`, while the row prints
`{eps:e}`). None of the three is in the diff's fix, none is in BODY.md.
At the least ε the first reads every refusal as "refused, not listed", the
second builds no pose, and the third's pin can never match its own
message. All three are slow-set rows, so the per-PR gate (default ε only
for the slow set) does not run them at the least ε and the nightly does.

```
CAD_TOLERANCE_EPS=1.37e-12 cargo nextest run -p geom-brep -P ci --ignore-default-filter -E 'test(ladder_rows)'
  FAIL geom-brep curve_pair::ladder_rows::the_ladders_in_box_slice_reads_every_pose_rightly
  circle a 1e6 thin s -3 γ 30° shift 0ε at f64: refused, not listed: Some((1.37e-12, "circle", 1000000.0, ...
CAD_TOLERANCE_EPS=1.37e-12 cargo nextest run -p sweep -p topo -P ci --ignore-default-filter -E '... test(near_tangent_census_edge_face_lane) or test(shell_general_door::a_curved_spline_cap) ...'
  FAIL sweep::all near_tangent_census_edge_face_lane::the_edge_face_lane_escalates_no_proxy_on_the_near_tangent_poses   (no pose built at ε = 1.37e-12)
  FAIL sweep::all shell_general_door::a_curved_spline_cap_moves_with_its_sides_where_its_certificates_hold
  Summary: 43 tests run: 41 passed, 2 failed      (the same 43 at 1e-9: 43 passed)
```

The same class, read only (not run): `crates/sweep/tests/encl_curved_loft_shell.rs:1209`
(the same stale pinned text); `crates/profile/tests/common/mod.rs:1341`
(`LEAST_ROW_EPS = 1e-12` handed to a child as `CAD_TOLERANCE_EPS`; a
refused ε falls back silently to the default, so the child now reads its
census at 1e-9, the pncad-py child's defect that this PR did fix);
`demos/tour/tests/tolerance.rs` (`PINNED` keyed `1e-12`);
`a_ringed_wall_divided_by_a_carried_chord.rs:31` and
`verbs_cylsph_opening.rs:227` (pad guards keyed `(1e-12, width)`);
`wire_loft_end_profile_lift.rs:195` (`assert!(eps > 1e-12)` now lets the
tightest row stand down); `germ_sphere_torus_placements.rs:280` (ignored
sibling asserts `eps == 1e-12`); `nightly.yml:546` (the summary regex
`k-eps-[0-9e-]+\.csv` cannot match `k-eps-1.37e-12.csv`). This is a class:
the sweep that moved the rows matched the spellings it thought of, and a
table keyed by a float, a format string and a child's environment are
three it did not.

**M2. The family rows read a copy of each site's formula, not the site's
own.** DEMONSTRATED. sure.
`crates/geom-core/tests/admission_families.rs` (`sphere_torus_gap`,
`ruled_cylinders`, `cone_sphere`, `cone_apex_torus`, `coaxial_tube`,
`circle_torus_meridian`, `segment_circle`, `plane_incidence`). Each is a
function written in the test file and naming its site in a doc comment.
geom-core cannot see geom-brep, profile or topo, so it could not call the
sites if it wished to (`cargo tree -p geom-core -e normal,dev | grep -c
geom-brep` gives 0). The copies are also not step for step: the site
reads `square_part(q, axis)` and `Vec2::norm`, the row `norm(q − a·h)` and
`sqrt(x² + y²)`. The README's "its family's test shows it, today by
reading the same generic formula", the unit row's "reads the reading's own
generic formula" and BODY.md's "reads the site's own generic formula" all
say more than this. Nothing holds a copy to its site.

```
mutant: crates/geom-brep/src/pair_section/torus.rs, sphere_gap:
  of(Vec2::new(rho - ring.big_r(), h).norm())  ->  of(Vec2::new(rho - ring.big_r(), h * 1.000001).norm())
cargo nextest run -p geom-core -E 'test(admission_families::every_family)'
  PASS geom-core::all admission_families::every_family_holds_its_reading_within_the_floor_at_the_diagonal
  (nothing recompiled)
```

This is the trap the style lane names: the unit closes "a count kept by
hand at each reading" and mints eight formulas kept by hand beside the
sites.

**M3. The reach door is mostly unpinned: 11 of 23 mutants survive, four of
them on the soundness path.** DEMONSTRATED. sure.
`crates/geom-brep/src/session_box.rs` (`stored_past_reach`),
`crates/geom-brep/src/certify.rs` (`in_the_box`),
`crates/topo/src/session_box.rs` (`in_session_box`),
`crates/geom/src/stored_lengths.rs`. The rows ask every length at twice
and at half the reach, so anything inside that factor of four is free;
the kinds table has no row for a spindle's radii; no row puts a carrier
past the box and past the reach at once; and no row in geom-brep, topo or
sweep reaches `certify`'s reach ask with a carrier past the reach (the d2
rows' anchors all lie inside it, and the far-arc join row was re-posed
inside it). The table is under "What I executed"; the survivors that
matter:

- **O2**, `certify` check 0 never asks the reach: green on geom-brep's
  whole `ci` suite (3149 of 3149) and on topo's and sweep's reach rows at
  1e-9 and at the least ε (124 of 124 each). The edge door can be deleted
  and nothing in those suites notices. My probe D below shows the door is
  live (a far arc is refused there), so it is the pin that is missing.
- **D2**, the door decides against `1.4 · reach`: green on the same
  suites at both ε. The pinned N1 and N2 rows sit at 1.58× and 1.44× the
  reach.
- **S1**, a spindle lists no radius: green. A spindle's minor radius is
  its longest length (it exceeds the major), so this is not an equivalent
  mutant.
- **O1** and **T3**, the reach asked before the box, at `certify` and at
  topo: green at both ε. BODY.md's "a body past the box keeps the box's
  refusal" is held by nothing.

Also surviving, and not soundness: **D3** (a length in the band of the
reach refused too), **E3** (`eps_admitting_length` computing a wrong ε:
only `"admitted from eps = "` is matched, never the number), **S2**
(torus minor dropped; equivalent, a ring's minor is under its major),
**S3** (spiric radii dropped; the row's `|| g == Radius` arm also means a
dropped `Offset` would pass), **S4** (ellipse `semi_v` dropped). **T2**
(`in_session_box_at` never asks) is red only at the least ε, so the
default-ε gate does not hold the moved-body door.

**M4. A reading between carriers the door admits carries a length up to
two or three reaches, and the PR's instrument reads it past the floor.**
DEMONSTRATED on the instrument; the true `f64` error was not shown past
the floor. likely.
`crates/geom-core/README.md` ("Stored lengths"),
`crates/geom-brep/src/session_box.rs` (`stored_past_reach`),
`crates/geom-core/tests/admission_families.rs` (`corners`, `draw`). The
door asks each stored length alone against `R`, from the box's centre.
The readings the floor is about take differences of two stored points and
add radii: two centres each `0.99·R` from the origin on opposite sides
are `2R` apart, and `hypot(ρ + R_major, h)` can reach `3R`; even one
carrier's centre against an in-box point is `R + D/2`. The README says
`R` is "the longest length whose posed readings' rounding fits the
headroom", so those readings' budget is two to three headrooms. The
family rows draw only points at opposite box corners with lengths under
200 m, so they never see it. With the rows' own formulas and measure, and
both stored points inside the least ε's reach (`|p|, |q| ≤ 0.99·R`,
`R = 3470.6 m`), five of eight families pass 32:

```
REVIEW_MODE=16 CAD_FUZZ_EFFORT=20   (admission_families.rs with `draw` replaced; probe below)
[family] sphere_torus_gap: worst 35.47 u·D of 32
[family] cone_sphere: worst 33.11 u·D of 32
[family] cone_apex_torus: worst 37.84 u·D of 32
[family] circle_torus_meridian: worst 37.84 u·D of 32
[family] plane_incidence: worst 37.84 u·D of 32
(ruled_cylinders 18.92, coaxial_tube 26.01, segment_circle 16.55)
```

Against exact rationals the same chain's true `f64` error on random draws
is far smaller (sphere–torus distances: 3.3 u·D at the corners, 6.4 u·D
for centres `0.99·R` out on opposite sides, 9.2 u·D with radii up to the
reach; 20,000 draws each, `truth.py` below), so no wrong verdict is
shown, and the ten sites keep main's charge today. But the PR's standard
is that the promise is shown by the enclosure and "nothing in the README
promises more than that test checks": here the README promises, for
every admitted carrier, what the test checks only for carriers inside the
box. The fault is in the approved sentence (each length alone, from the
centre) as much as in the build, so it may be Ev's to hear.

### MINOR

**m1. A reading the PR's own row prints but does not hold passes 32.**
DEMONSTRATED. sure on the number, likely on what it means.
`crates/geom-core/tests/admission_families.rs`
(`composed_frames_hold_their_reading_within_the_floor_at_the_diagonal`).
The read-back through the two transposes is a posed reading by the
README's form (sums and products of lengths and of numbers no larger than
one). The row prints it "beside, not held" because it is "two such
chains". At `CAD_FUZZ_EFFORT=200` it reads 33.11 u·D; at effort 1 it read
28.38, 28.38 and 29.56 in three runs. The README has no sentence that
puts a reading of two chains outside the rule, and BODY.md's family table
does not list this row at all. The same row prints the frames' own term
at 91 to 99 u·D, three floors, which BODY.md also does not mention; it is
the deferred two-chain question, but a number that size belongs in the
account.

**m2. The door reads its reach from whatever band it is handed, through
the free formula, not the `Tolerance` door.** BY-INSPECTION. sure on the
code, unsure on a live path.
`crates/geom-brep/src/session_box.rs:145`
(`rounding_reach(band.zero(), band.k())`). The README says "`R` is read
through one `Tolerance` door, never a site's own constant", and
`rounding_reach`'s own doc says a decision reads it through
`Tolerance::rounding_reach`. BODY.md discloses the choice and its reason
(106 `certify` callers carry no `Tol`). What follows from it is not
disclosed: the reach is `D·(escalate − zero)/FLOOR`, so a caller
certifying under a band that is not the run's gets another run's reach.
The d2 rows already do (their band's zero is 1e-9 at every run ε, hence
the `366ef26eb` fix). Under `Band::least()`, `enclosure_sign()`,
`rounding()` or `a_step_finer()` the reach is near zero and every carrier
with a non-zero stored length would refuse. I found no library caller
that hands such a band to `certify` or `in_session_box` (grep only). The
deviation is disclosed but has no follow-up filed (style Q6).

**m3. Two doc comments say the reach is asked before the box; the code
and BODY.md say after.** sure.
`crates/geom-brep/src/certify.rs` (`CertifyError::PastRoundingReach`:
"Asked first ([`crate::session_box::edge_in_box`])") and
`crates/topo/src/validate.rs` (`ValidationError::PastRoundingReach`:
"Asked where the session box is asked of the body, before its region is
read"). `in_the_box` and `in_session_box` ask the box first. With O1 and
T3 surviving, the order is stated two ways and tested neither way.

**m4. BODY.md's "Main's reach was 6.9× longer" is wrong: it was 2×.**
sure.
`analysis/oneround/admission-floor/BODY.md` §1. Main:
`box·(K−1)ε/(16·u·box) = (K−1)ε/(16u)`; head: `(K−1)ε/(32u)`. The floor
grew 6.93×, the reach halved (5.07e6 m to 2.53e6 m at 1e-9; topo's old
comment had "5 km at ε = 1e-12"). The pre-existing readers of the reach
(`one_foot`'s `steep`, `certify`'s `settle_foot`, the least turn's pole in
`rigid_motion.rs` and `mate/value.rs`) therefore refuse at half main's
lever. BODY.md's differential reports only `least_turn_conditioning`
moving, which I did not re-measure.

**m5. BODY.md contradicts the tree on the kink row.** sure.
BODY.md "What newly refuses", N1: "both kinks at the least ε" are pinned
to the refusal. `crates/sweep/tests/revolve_axis_gaps.rs` has
`("least", &[])`, and its doc says both kinks stop first on the filed
attachment defect. §4 still says "the kink row stays red (it is the one
red at the default ε that is not on main)"; on this head it is pinned and
green at 1e-9 (run). On the brief's question: the least-ε `[]` is honest
as written, and it does mean the reach is never asked there. The
attachment refusal is taken inside the revolve, before the finished-body
gate where faces are asked, so at the least ε this row says nothing
about the door, and (`built` being asserted only for `eps >= 1e-9`)
nearly nothing at all.

**m6. Rows stand down or loosen at the least ε without a line in
BODY.md.** BY-INSPECTION (read, not run). sure on the sites.
- `crates/sweep/tests/tilted_sphere_pair.rs`
  (`the_section_nearest_a_pole_splits_at_the_poles_joint`): a new early
  return at the least ε in a row whose doc says it was split out "so it
  stands at every ε row".
- `crates/mesh/src/chords.rs`
  (`the_schedule_is_the_same_whichever_side_asks_first`): `.expect("builds
  at every ε row")` became `let Some(body) = … else { return; }`, a bare
  return with no `vacuity::stood_down`.
- `crates/topo/src/validate.rs` ("in the spiric's band") and
  `crates/topo/src/share_nothing_rows.rs`: an `||` arm admitting a second
  answer at the least ε.
- `crates/sweep/tests/verbs_germarms2_interval.rs`: a new admitted escape
  (`CertifyError::Incidence`).
- `crates/topo/src/census.rs` (two least-ε pins changed),
  `crates/profile/src/seg.rs:4014` (an answer became a refusal),
  `crates/topo/src/rim_wedge.rs` (three `EdgeKindUnread` then `continue`).
- `crates/geom-brep/src/pcurve_cache/analytic_image_rows.rs:1051`:
  `if zero <= 1e-12 { assert!(levers > 0) }` became `assert_eq!(levers,
  0)` at every ε, so the lever half of that row reads nothing at any
  admitted ε.
- `the_offer_stands_down` is used on 21 rows; BODY.md gives the class in
  one line. Several are not offer rows (`props_sphere_cap_door`, the three
  `dihedral.rs` rows, `each_walk_site_tags_its_decision`), and their other
  assertions go with the offer at the least ε.
- `crates/editor-core/tests/asm4_split_inline.rs:1409`: `host.epsilon() *
  0.5` became `* 2.0`, at every ε.

**m7. `arc_held_rows`' "61 least poses refusing" are duplicates.** likely
(read: the table parsed by script, not run).
`crates/geom-brep/src/curve_pair/arc_held_rows.rs` (`REFUSING`). The table
went from 96 entries at 1e-12 to 157 at the least ε, of which 96 are
distinct; the 61 added are exact repeats. Nothing is loosened by it, but
BODY.md's sentence describes something the table does not do, and 1,300
lines of the diff are that table.

**m8. The README's list of stored lengths is narrower than the code's.**
sure.
`crates/geom-core/README.md` ("a radius; a stored point's distance from
the box's centre, whether a centre, an apex or a point of an axis").
`StoredLength` also asks a plane's origin, a line's origin, an ellipse's
semi-axes, a spiric's stand-off and an arc-held ellipse's anchor. A
plane's origin is one of the three classes that newly refuse (N2) and is
none of the README's named kinds. "Every length its carrier stores"
covers it in spirit; the parenthesis does not.

### NOTE

**n1. What newly refuses, said plainly (C4).** Executed on the head only;
main was not built, and by the diff main has no reach refusal. sure.
- **N1 scales with the wall.** The PR body's "10 to 200 nm off parallel"
  is the half-metre wall. The class is a slope under `r/R`. At the default
  ε my probes refuse a frustum of `r = L = 10 m` tapering 19.7 µm,
  `r = L = 100 m` tapering 1.97 mm, and `r = L = 500 m` tapering 49 mm
  (slope 1e-4 rad). Each builds at four times the taper. These are still
  not tapers anyone designs, but a kilometre-scale model reaches the class
  at millimetres, not nanometres, and the body should say so.
- **N3 at the default ε includes the Earth.** An arc of radius 6,371 km
  (chord 2 m or 200 m) is refused at ε = 1e-9, naming its centre; the
  reach is 2,533 km. A long structure drawn with the Earth's curvature is
  the one case I can think of where someone writes this naturally. Under
  Ev's word on PR 8299 I would put this example in front of Ev rather than
  decide it is not natural.
- At the least ε the 5 km arc refuses as the body says, and a frustum of
  `r = L = 100 m` refuses at a taper of 1.44 m (0.8°), which is a natural
  draft. That is the least ε, which only rows run.
- Outside N1–N3 I found no new refusal: two bricks united at tilts of
  1e-3, 1e-5 and 1e-7 rad build at both ε.
- **Not classed:** an arc at half the reach (radius 1,267 km at 1e-9;
  1,735 m at the least ε; chord 2 m and 200 m) refuses, not at the reach,
  but `AnalyticRung3(KernelLimit { operand: Cylinder, bound ≈ 5.9e-9 })`
  (7e-12 at the least ε). I did not build main to see whether that is
  main's. unsure. If it is new, it is a refusal outside N1–N3 on an arc of
  radius 1.7 km.

**n2. A moved body's edge carriers are not asked.** BY-INSPECTION. likely.
`crates/topo/src/session_box.rs` (`in_session_box_at`, `faces_past_reach`:
"An edge's carrier is asked at its certification"). A move carries
certificates and asks only the faces again. A stored point moves by at
most a box diagonal with its piece, so an edge's centre can stand up to
`R + D` out after a move with no door asking, which at the least ε is
`2R`. My probes did not reach it (the arcs that would show it refuse
first, n1's last bullet).

**n3. "A spline lists nothing because the box bounds its control net" is
not shown.** BY-INSPECTION. unsure.
`crates/geom/src/stored_lengths.rs` (module doc). The box is asked of the
carrier over the edge's stated span. A single-span spline used over a
short part of its range has control points the span's cover need not
hold, and every one of them enters each evaluation. I did not build the
case.

**n4. Families with no row.** sure on absence.
The ray×torus quartic is filed. The eleventh site named on the ten-site
issue (`curve_pair::pose::window::Window::along_b`'s skew term) has no
row and no filing in this PR. The family rows draw lengths under 200 m
only; with lengths up to 1.7 km and the points kept in the box
(`REVIEW_MODE=9,11,13,15`) the worst I read was 28.38 u·D, inside 32 but
with 3.6 of room, not the 13 the table suggests.

**n5. `rigid_motion.rs`'s new sentence is true of one motion about the
box's centre only.** likely.
`crates/geom-core/src/linalg/rigid_motion.rs` (`check_rigid` doc: "by at
most `16u·D`, half the floor"). A frame with an origin levers about that
origin, up to `D`, and the PR's own composed-frames row prints the
frames' own term at 91 to 99 u·D.

**n6. Internal decisions run before the door.** read.
A revolve's own decisions read the cone, far apex and all, before the
finished-body gate asks the face (m5: the attachment refusal at the least
ε comes first). "Where the session box is asked of a piece" is the
approved wording, so this is as designed; it does mean the door is not
the first reader.

---

## Per claim

- **C1, the constant and its readers: stands (executed) for the values,
  falsified in the account.** Six mutants on `tolerance.rs`; the reach and
  `eps_min` ones are red. K ≈ 112 checks (110.85 + 1). The reach is half
  main's, not a 6.9th (m4). `slope_lever`'s doubling: read only, not
  re-measured. README against code: m8, m2.
- **C2, the family tests: falsified (executed).** The rows are copies
  (M2). Other geometry a diagonal apart stays inside 32 (n4); geometry the
  door admits does not, on the instrument (M4); a printed reading passes
  32 (m1). The site mutant leaves the row green.
- **C3, the reach refusal: partly falsified (executed).** The decision's
  side and scalar are right (D1 red, 154 rows; D4 red). No rounding bound
  is combined at `f64`. `eps_admitting_length` is read only for text
  (grep), and its value is unpinned (E3). The exemption is keyed on
  `Held::Arc` and asks the anchor (X1, X2 red). Completeness of the
  enumeration: spindle unpinned (S1); splines by argument only (n3).
  Completeness of the doors: moved edges (n2). Box before reach: true in
  the code, unpinned (O1, T3), and contradicted by two doc comments (m3).
- **C4, what newly refuses: stands (executed, head only) for N1–N3**, with
  the scale of N1 and the Earth-radius arc said plainly (n1) and one
  refusal I could not class.
- **C5, the least ε in CI: falsified (executed).** M1, three rows red at
  the least ε; m6 and m7 read only. No `Band::new` below the floor is in
  library code (read: all 83 are under `#[cfg(test)]` or `tests/`).
- **C6, the pins and mutants: falsified (executed).** 23 of my own
  planted, 11 survive (M3). The kink row's least-ε `[]` is honest and
  empty (m5). BODY.md's four mutants were not re-run.
- **C7, the standing rules: stands (read only), with one reading.** The
  reach enters as `Margin::of(-length).less(-reach)`, an `f64` allowance.
  I read it as a geometric bound derived once from the one rounding
  statement, not a rounding bound held at a site: it is a length to decide
  against, it is not added to anything, and no `T` is made of it. The
  f64 `reach` is, however, computed at the site from the free formula
  (m2). No door was added to `geom_core::running` (doc change only);
  `geom::stored_lengths` decides nothing. The reach is built from the band
  alone.
- **C8, the run: see below.**

## Spec deviations

- The door holds a band, not the run's `Tol`: disclosed in BODY.md §3; no
  follow-up filed.
- geom-core reads `.config/least-eps` itself, a second reader: disclosed.
- Four fast-set rows moved to the slow set: disclosed.
- The family rows are copies of the sites' formulas: **SILENT** (BODY.md
  says the opposite).
- The composed-frames row, its unheld read-back and the frames' own term:
  **SILENT** in BODY.md (the row's doc comment is candid).
- Rows left at 1e-12 (M1) and the undisclosed stand-downs and loosened
  pins (m6): **SILENT**.
- The reach halving for its pre-existing readers, stated as 6.9×:
  disclosed wrongly.
- A plane's and a line's origin asked, beyond the README's named kinds:
  in the PR body's summary, not in the README text.
- The eleventh site has no family and no filing: **SILENT**.

## The run (C8)

Hosted run 50499233117, on the frozen head, read from the run record and
the jobs' logs. It was still in progress when this report was written.

- **Green:** lint, tools, python, test (app), demos (tour + wild), demos
  (tour walk at the least ε), mesh meter, corrupt input, sym instrument,
  viewer, step fixtures, interval backend crate, closure tests.
- **Skipped:** `interval / interval oracle (certify vs inari+MPFR)`; the
  kernel job's step 16 ("the slow set did not run").
- **test (kernel): failure**, steps 1–12 and 17–19 green.
  - Step 13 (default ε): 15337 run, 15336 passed, 1 failed, 2946
    skipped. The one red is geom-core
    `enclosure_mints::every_variant_of_held_is_a_named_mint`, main's.
  - Step 15 (1e-6 and the least ε): 15337 run, 15336 passed, 1 failed at
    each; the same row.
  - The family rows, `session_box_reach`'s frustum row and the kink row
    passed at all three ε. The kink row is green: it is pinned, not red as
    BODY.md §4 still says.
  - The log also holds three small green summaries (66 rows, and 3 rows
    twice); I take them for step 8 and the fast-set re-timing, and did not
    match them to steps.
- **slow set (the tests this diff adds or edits): in progress** at step
  12. It runs at the default ε only, and only the slow rows the diff
  spells or whose file it edits.

What the gate did not run that this diff can move: every slow-set row at
the least ε, and every slow-set row the diff does not edit at any ε. M1's
three reds are exactly there: slow-set rows the diff left alone, red only
at the least ε, so no step of this run could show them and the nightly's
least-ε legs will.

Locally, on the frozen head (target dir `/home/user/review-target`, each
build confirmed by its `Compiling` line):

- geom-core `ci` profile: run only under the six `tolerance.rs` mutants
  (1418 rows with my two probe rows present). Under each, main's
  `enclosure_mints::every_variant_of_held_is_a_named_mint` is red beside
  whatever the mutant turned red; the unmutated crate was run only for
  the family rows.
- geom-brep `ci` profile at 1e-9: 3149 of 3149.
- The family rows at effort 1 (three seeds) and effort 200: green; worst
  18.92 u·D, matching BODY.md's table.
- The reach rows (topo `session_box::tests`, `tier3_tests`, `finish::`;
  sweep `session_box_reach`, `revolve_axis_gaps::a_kink…`,
  `a_boxed_motion…`): 124 of 124 at 1e-9 and at the least ε.
- At the least ε, slow rows: M1's three reds.
- A further least-ε batch of slow rows the diff edits (`thin_far_rows`,
  `arc_held_rows`, `encl_curved_loft_shell`, `tilted_sphere_pair`,
  `touch_spread_rows`, `germ_sphere_torus_placements`,
  `a_ringed_wall_divided_by_a_carried_chord`) was cut off at my 560 s cap
  with no result recorded. They are not run.
- A second reader I set on the run record was stopped before it reported;
  the account above is my own reading of the record and the logs.

---

## Style

Questions exercised: **Q1** (parallel roles: grepped the family file
against the sites, the two `least_eps` readers, the reach's spellings),
**Q2** (comments doing the code's work), **Q3** (can the row go red: the
mutant table is this question run), **Q4** (premises the change
invalidated, in prose), **Q5** (module docs against contents), **Q6**
(deviations and their schedules), **Q7**, and **Q8** (read whole:
`crates/geom-brep/src/session_box.rs`, `crates/geom/src/stored_lengths.rs`,
`crates/geom-core/tests/admission_families.rs`,
`crates/geom-core/src/tolerance.rs`'s changed half). Not exercised on the
150 moved test files beyond what M1 and m6 report.

1. **Q1.** `crates/geom-core/tests/admission_families.rs`: eight site
   formulas written a second time, each "(`pair_section::torus::sphere_gap`,
   …)" in prose only. This is M2 as a duplication. The dependency runs the
   wrong way for a shared home: the formulas would have to live below
   geom-brep, or the rows above it. sure.
2. **Q1.** `crates/geom-core/src/test_support.rs` (`least_eps`) and
   `crates/test-utils/src/least_eps.rs`: two parsers of one file, disclosed
   with its reason. A third and fourth are the workflows and
   `ci-filter.py`. sure.
3. **Q1.** The reach is spelled three ways: `Tol::rounding_reach()`,
   `Tolerance::rounding_reach()` and the free
   `rounding_reach(band.zero(), band.k())` at
   `crates/geom-brep/src/session_box.rs:145`,
   `crates/geom-brep/src/certify.rs:8315` and
   `crates/topo/src/test_support_samples.rs:2688`. sure.
4. **Q4.** `crates/topo/src/session_box.rs:1-5` still opens "one predicate
   over the region a body occupies, never a carrier's stored terms", and
   `crates/sweep/tests/session_box_reach.rs:1-2` "reads a body's own
   points, never its carriers' stored terms". The same doors now read
   exactly the carriers' stored terms, and the second file holds the row
   that shows it. The sentence was a design intent (the slab rows in
   `tier3_tests.rs` existed to show a far anchor is harmless: "each face
   is read at the face"); the code moved away from it on purpose, so the
   sentences rotted, but a reader of either header is told the opposite of
   what the module does. sure.
5. **Q4.** `crates/geom-core/src/tolerance.rs`: the row
   `the_rounding_reach_is_the_box_exactly_where_the_headroom_covers_the_floor`
   now asserts the diagonal under a name that says the box. sure.
6. **Q3.** `crates/geom-brep/src/session_box.rs`
   (`every_carrier_kinds_stored_lengths_are_asked_against_the_reach`): the
   arm `|| (*what == "spiric offset" && g == Radius)` lets the row pass
   whichever of two lengths refuses, so it cannot see `Offset` dropped.
   The table is also a hand-written list of kinds beside an exhaustive
   `match`, with no spindle radius, torus minor, ellipse `semi_v` or
   spiric radius in it. sure.
7. **Q3.** `crates/geom-brep/src/certify.rs` (`d2_past_the_reach`):
   `past = anchor > 0.5 * reach`, then asserts the refusal. An anchor
   between half the reach and the reach would be asserted refused and is
   not. Inert today (the largest anchor is 1e6 against a threshold of
   1.27e6), and the filter it feeds silently drops pinned rows if the
   reach ever shrinks. likely.
8. **Q3.** `crates/sweep/tests/revolve_axis_gaps.rs`
   (`a_kink_in_a_pocket_has_the_outer_loops_reading`): the refusal is
   recognised by two substrings of rendered text, where the typed
   `PastRoundingReach { past.what == Apex }` is available, as the topo
   rows use. unsure.
9. **Q3.** Every reach row probes at `2·reach` and `0.5·reach`. A row at
   the boundary (just past `reach + K·ε`, just inside) is what D2 and D3
   need. sure.
10. **Q2.** `crates/geom-brep/src/session_box.rs` (`stored_past_reach`
    doc): eleven lines explaining that the band's reach "is the run's
    reach at the run's band" and that "the door receives the run's
    tolerance through its band and mints none". The length of the defence
    is the cost of m2; a `Tol` in the signature would need none of it.
    likely.
11. **Q2.** `crates/geom-core/tests/admission_families.rs`
    (`composed_frames…` doc): the argument for why the read-back "is two
    such chains, so … printed beside it, not held" is the row excusing its
    own reading from the rule it tests (m1). likely.
12. **Q5.** `crates/geom/src/stored_lengths.rs`: `StoredLengths<T>` is
    "at most four", and `of` fills by `zip`, so a fifth length is dropped
    without a word. The spiric already uses all four. sure.
13. **Q5.** `PastReach`'s doc lists three fields ("what it is, the reach
    less it, and the run's reach"); it has four. `CertifyError`'s and
    `ValidationError`'s field docs repeat the three. sure.
14. **Q6.** `ROUNDING_BUDGET_UNITS = 32` rests on a measurement ("with
    room over what the families' interval tests read"). The guard is the
    family row, which is red only past 32; nothing goes red when the room
    shrinks (n4: 28.38 with other draws). Acceptable as a budget, but the
    claim "7–19 of 32" in BODY.md is a measurement with no register.
    likely.
15. **Q6.** BODY.md's "at 200 draws" for the table; the row runs
    `fuzz::scaled(4_000)`. The table's figures reproduce at effort 200,
    not at 200 draws. unsure.
16. **Q7.** `admitting()` in `crates/geom-brep/src/session_box.rs`
    recovers the length as `reach − margin's far end` from the decided
    margin, through `diagnostic_f64_for_error_text`, when the door held
    the length a line earlier. unsure.
17. **Q7.** The door returns the first length past the reach
    (`find_map`), so a carrier past it twice names one; topo collects
    every face. Fine, but the two doors differ in what "the refusal names"
    means. unsure.
18. **Q7.** `filter(is_finite_length)` skips a non-finite length on the
    word that "the datum checks refuse it by name". That is an invariant
    held elsewhere and asserted here in a comment. unsure.
19. **Q7.** `.config/least-eps` holds `1.37e-12`, a hand-rounded
    `EPS_MIN` (1.3674e-12), held to it by a 0.2% assertion. A next change
    of floor moves the constant and this file, two places, though BODY.md
    says one. likely.
20. **Q7.** `walk.rs`'s `slope_lever` now spells
    `ADMISSION_FLOOR / SESSION_BOX_DIAGONAL * SESSION_BOX_EXTENT` to get
    `32·u·box`: a site deriving its own constant from the floor, where the
    doc beside it has to explain the division. unsure.
21. **Q8.** `crates/geom-brep/src/session_box.rs` read whole: the module
    header still describes the box alone; the reach's constants, type,
    helper and door sit between the box's pieces with no header line
    saying the module now asks two things. sure.
22. **Q4, class.** M1 is the class "a row keyed to an ε by a literal in a
    table, a format string or a child's environment". I would look next at
    every `(f64, …)` table whose first field is an ε
    (`rg -n '^\s*\(?1e-12,' crates --include=*.rs`), every pinned-red
    `says` string holding `1e-12`, and every `.env("CAD_TOLERANCE_EPS"`.
    A fix that moves only the three demonstrated rows is a half-fix. sure.

## Rubric

- **Idiom and structure: 4.** The door is one small generic function, the
  decision goes through the reporting door as its neighbours do, the error
  is typed end to end (tags, recourse, standing, concision). Marked down
  for the band-as-tolerance signature (m2) and the truncating
  `StoredLengths::of`.
- **Test quality: 2.** The family rows do not read the sites (M2), the
  reach rows leave half the door free (M3, 11 of 23 mutants), and the move
  of the 1e-12 rows left reds and silent stand-downs (M1, m6). The
  constant's own rows are good: every mutant on `eps_min` and the reach
  formula is red.
- **Doc and comment honesty: 3.** The README text and `tolerance.rs` are
  careful and state means as means. Against that: BODY.md says the rows
  read the sites' own formulas, misstates the reach's change (6.9× for
  2×), contradicts the tree on the kink row twice, and describes 61
  duplicate table entries as refusing poses; two doc comments state the
  door order backwards; two module headers still say the box never reads
  stored terms.

## What I executed, and what I only read

**Executed**

- Family rows: as written, 4 runs (3 seeds at effort 1, one at effort
  200); with `draw` replaced, 14 modes at effort 20 (directions along and
  across the diagonal, no inset, lengths to 1.7 km, and stored points at
  `0.99·R` on opposite sides).
- `truth.py`: the sphere–torus chain at `f64` against exact rationals,
  3 × 20,000 draws.
- 1 site mutant (M2) and 23 door mutants:

| mutant | where | suite | result |
|---|---|---|---|
| R1 reach on the box, not the diagonal | `tolerance.rs` | geom-core `ci` | red |
| R2 reach doubled | `tolerance.rs` | geom-core `ci` | red |
| R3 reach × 1.4 | `tolerance.rs` | geom-core `ci` | red |
| E1 `eps_min` without the coordinate floor | `tolerance.rs` | geom-core `ci` | red |
| E2 `eps_min` over K | `tolerance.rs` | geom-core `ci` | red (6 rows) |
| E3 `eps_admitting_length` wrong | `tolerance.rs` | geom-core, geom-brep `ci` | **survives** |
| D1 decision's side flipped | `session_box.rs` | geom-brep `ci` | red (154 rows) |
| D2 door decides against 1.4·reach | `session_box.rs` | geom-brep `ci`; topo+sweep reach rows, both ε | **survives** |
| D3 in-band lengths refused too | `session_box.rs` | geom-brep `ci` | **survives** |
| D4 reach from the band's escalate | `session_box.rs` | geom-brep `ci` | red |
| O1 `certify`: reach before box | `certify.rs` | geom-brep `ci`; topo+sweep, both ε | **survives** |
| O2 `certify` never asks the reach | `certify.rs` | geom-brep `ci`; topo+sweep, both ε | **survives** |
| S1 spindle lists no radius | `stored_lengths.rs` | geom-brep `ci` | **survives** |
| S2 torus minor dropped | `stored_lengths.rs` | geom-brep `ci` | **survives** (equivalent) |
| S3 spiric radii dropped | `stored_lengths.rs` | geom-brep `ci` | **survives** |
| S4 ellipse `semi_v` dropped | `conic.rs` | geom-brep `ci` | **survives** |
| S5 sphere centre dropped | `stored_lengths.rs` | geom-brep `ci` | red |
| X1 arc-held ellipse lists nothing | `conic.rs` | geom-brep `ci` | red |
| X2 circle's centre exempt | `conic.rs` | geom-brep `ci` | red |
| T1 topo `in_session_box` never asks | topo `session_box.rs` | topo+sweep reach rows, both ε | red (2 at 1e-9, 5 at least) |
| T2 topo `in_session_box_at` never asks | topo `session_box.rs` | same | red at the least ε only |
| T3 topo: reach before box | topo `session_box.rs` | same | **survives** |

  "topo+sweep reach rows" is the filter `test(/session_box(::|_reach)/) or
  test(a_kink_in_a_pocket) or test(tier3_tests) or test(a_boxed_motion) or
  (package(topo) and test(/^finish::/))`, 124 rows, not the whole suites:
  a survivor there may be killed by a row elsewhere in topo, sweep,
  editor-core or step-import that I did not run. geom-brep's is the whole
  `ci` profile.
- Bodies: 10 frusta, 8 arc prisms with 4 moves, 4 tilted-brick unions, at
  1e-9 and at the least ε (probe below).
- Suites and rows as listed under "The run".

**Read only**

- The 150 moved test files (M1's read-only list, m6, m7), by a delegated
  read of the diff that ran nothing; I re-read and ran the three in M1 and
  re-read `profile/tests/common/mod.rs`, `chords.rs`, `validate.rs`,
  `seg.rs` myself.
- `walk.rs`'s lever, `mate/value.rs`, `one_foot`'s reach reader, the
  per-decision differential, BODY.md's four mutants, the STEP import path,
  pncad-py.
- Main was not built: every base-against-head statement here rests on the
  diff, not on a second tree.

## Probes the fix pass can lift

**The family draw that reaches the admitted domain (M4).** In
`admission_families.rs`, a second draw whose two stored points lie inside
the reach and not inside the box:

```rust
/// Two stored points each inside the rounding reach at the least ε, on
/// opposite sides of the box's centre: carriers the door admits.
fn within_the_reach(rng: &mut Rng) -> (V<f64>, V<f64>) {
    let r = geom_core::tolerance::rounding_reach(test_utils::least_eps(), 10.0);
    let d = unit(rng);
    let (cp, cq) = (0.99 * r * rng.range(0.9, 1.0), 0.99 * r * rng.range(0.9, 1.0));
    (d.map(|x| x * cp), d.map(|x| -x * cq))
}
```

Held to `budget()` it is red on five families (35 to 38 u·D).

**The door's boundary, its order and its edge half (M3).** In
`crates/geom-brep/src/session_box.rs`'s tests:

```rust
#[test]
fn the_reach_is_read_at_its_edge_and_in_its_band() {
    let (r, b) = (reach(), band());
    let circle = |radius: f64| {
        Curve3::Circle(geom::Circle::new(frame(Point3::origin()), size(radius))).stored_lengths()
    };
    assert_eq!(past(circle(r - 2.0 * b.escalate())), None, "just inside");
    assert_eq!(past(circle(r + 0.5 * b.escalate())), None, "in the band of the reach");
    assert_eq!(past(circle(r + 2.0 * b.escalate())), Some(geom::StoredLength::Radius), "just past");
}

#[test]
fn a_spindles_radii_are_asked() {
    let tol = Tol::witness();
    let far = 2.0 * reach();
    let spindle = geom::Surface::Spindle {
        frame: frame(Point3::origin()),
        sheet: geom::SpindleSheet::fixture(1.0, far, tol),
    };
    assert_eq!(past(spindle.stored_lengths()), Some(geom::StoredLength::Radius));
}
```

and, through `every_door` as the box's rows do, an edge on a circle of
radius `2·reach` whose ends are in the box (each minting door answers
`CertifyError::PastRoundingReach`), and the same edge with an end past the
box (each answers `OutsideSessionBox`, not the reach). At `r` near 2.5e6 m
the band is far below a unit in the last place of `r`, so the first row
wants a run or a band where `K·ε` is representable at the reach, or the
least ε.

**The bodies (n1).** `crates/sweep/tests`, registered in `all.rs`:

```rust
use geom_core::{Point2, Tol};
use sweep::Revolution;
use sweep::test_support::{prism, try_revolved_about_y_at};

/// A frustum of radius and height `r` whose apex stands `scale` reaches out.
fn frustum(r: f64, scale: f64, tol: Tol) -> Result<topo::Body<f64>, sweep::RevolveError> {
    let delta = r * r / (scale * tol.rounding_reach());
    try_revolved_about_y_at(
        vec![
            (Point2::new(0.0, 0.0), 0.0),
            (Point2::new(r, 0.0), 0.0),
            (Point2::new(r + delta, r), 0.0),
            (Point2::new(0.0, r), 0.0),
        ],
        Revolution::Full,
        tol,
    )
}

#[test]
fn the_reach_refuses_a_near_cylinder_at_every_size_and_an_earth_radius_arc() {
    let tol = Tol::witness();
    for r in [10.0, 100.0, 500.0] {
        // At 1e-9: tapers of 19.7 µm, 1.97 mm and 49 mm are refused.
        assert!(frustum(r, 2.0, tol).is_err(), "r = {r}");
    }
    // An arc of the Earth's radius over a 2 m chord, at the default ε:
    // refused naming its centre, `DescriptionUncertified { PastRoundingReach { what: Centre } }`.
    let (chord, radius) = (2.0_f64, 6.371e6_f64);
    let bulge = ((chord / (2.0 * radius)).asin() / 2.0).tan();
    let built = std::panic::catch_unwind(|| {
        prism::<f64>(
            vec![
                (Point2::new(-1.0, 0.0), bulge),
                (Point2::new(1.0, 0.0), 0.0),
                (Point2::new(1.0, 1.0), 0.0),
                (Point2::new(-1.0, 1.0), 0.0),
            ],
            1.0,
            tol,
        )
    });
    assert!(built.is_err() == (tol.rounding_reach() < radius));
}
```

What the probe printed at ε = 1e-9 (reach 2.533e6 m):

```
A frustum r=1   L=1   taper=1.974e-7 m apex at 2 reach:   REFUSED ... a cone's apex 2533274.79 m past the run's rounding reach of 2.533e6 m
A frustum r=10  L=10  taper=1.974e-5 m apex at 2 reach:   REFUSED (the same)
A frustum r=100 L=100 taper=1.974e-3 m apex at 2 reach:   REFUSED (the same)
A frustum r=500 L=500 taper=4.934e-2 m apex at 2 reach:   REFUSED (the same)
   (each FINISHED at 0.5 reach; r=0.05 at 2 reach FINISHED, its taper under the band and the wall a cylinder)
D prism arc side chord 2 m,   radius 6.371e6: DescriptionUncertified { PastRoundingReach { what: Centre, margin -3837725.2 ... } }
D prism arc side chord 200 m, radius 6.371e6: the same
D prism arc side chord 200 m, radius 0.5 reach (1.267e6): AnalyticRung3(KernelLimit { operand: Cylinder, bound: 5.88e-9 })
D prism arc side radius 5 km: FINISHED; moved ±600 m: OK
B brick union, tilted 1e-3, 1e-5, 1e-7 rad: BUILT
```

**`truth.py` (M4's exact check)**, in outline: the chain
`q = c − centre; h = q·a; ρ = ‖q − a·h‖; √((ρ ∓ R)² + h²)` at Python
floats against `fractions.Fraction` with a 40-digit integer square root,
on points `0.98–1.0` of a chosen distance out along a random or diagonal
direction. Output:

```
in-box corners (|c| = D/2), big<=200        : worst true |f64-exact| = 3.33 u*D
centres at 0.99*reach, opposite, big<=200    : worst true |f64-exact| = 6.37 u*D
centres at 0.99*reach, opposite, big<=reach  : worst true |f64-exact| = 9.22 u*D
```
