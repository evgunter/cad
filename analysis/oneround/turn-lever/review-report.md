# Review of PR 7262 (`oneround/turn-lever`), reviewer r1

The unit is read frozen at `0c48bcead962d9c4b9359a988d6e3c202b9dd84c`, against its
merge base `82e3e4aff63d863e02570bf32cb3c7dc9cf30c63`. The brief is
`analysis/oneround/turn-lever-review/review-brief.md` at `c882d8a83a`. Probes,
instruments and raw results are on `oneround/turn-lever-review-r1`, under
`analysis/oneround/turn-lever/review-r1/` and in two test files named
`review_turn_lever_r1_*`.

## Verdict

**APPROVE-WITH-FIXES.** No MAJOR, twelve MINOR, eight NOTE.

**The unit serves no verdict the merge base refused, and serves no definite
sign at a different length.** A definite sign is decided at the same number the
merge base decided it at (`reach_over`, unchanged). A Zero is served only where
the merge base's Zero is also a Zero at the covers' lever. So the unit can only
move a verdict toward refusing, and on everything I ran none moved:

- **Outcomes.** 10,085 tests common to head and merge base (geom-brep, topo and
  sweep, `ci` profile, ε = 1e-9), and 7,077 (geom-brep and topo) at 1e-12: no
  test changes outcome.
- **Decisions.** Over the 8,580 of those tests that decide anything at 1e-9,
  each of the nine decisions' Positive and Negative counts is the same in every
  test, bar one account below (the turn, C13). No straddle row is logged in any
  common test.

The strip is real on a body, on head and merge base alike (N1). It is a NOTE
for the row the brief names.

What needs fixing is what the PR says of itself and what its tests hold:

- **M1.** Nothing but two unit tests notices if the rule is taken out of every
  stored edge's reach.
- **M2.** Topo's recourse roster carries three violations only the head has,
  hidden behind main's red. "Identical lists" is false for it.
- **M3.** The PR body's "before" describes a state main never had.
- **M4.** A fold's curvature arm is not taken as the bound from above.
- **M5.** Two of the nine decisions refuse a straddle between two signs they
  act on identically.
- **M6.** One gate listed as passing only a definite sign acts on its Zero.
- **M7.** The committed mutant script does not apply to the head it documents.
- **M8.** A third and a fourth door of the stale-points shape have no row.
- **M9.** The `sym11` re-pin turns main's red green with its account still owed.
- **M10.** A cover that does not hold its face is a process-wide counter no
  production code reads.
- **M11.** The row filed for the unfinished doors asks for a test that cannot
  exist.
- **M12.** `minted_face_cover` returns a set that does not hold the face. The
  lever read off it is right all the same.

## The nine decisions

"Below" is `reach_over`: the distance from the carrier's point at the middle of
the span to the farthest of the edge's two ends and the faces' stored boundary
vertices. "Above" is the farthest point of the faces' covers and the edge's own
cover from that same point. Both are distances from a **point**. Neither is a
distance from the line a turn is about, nor a distance across the other carrier.

So, against PR 7948's text:

- **Above** times the tilt is a valid half-width for a claim about every point.
  A Zero served at it is sound.
- **Below** times the tilt is no known point's stand-off. A definite sign
  served at it is proved neither as "every point past the band" nor as "apart
  at a known point". That is the merge base's reading, unchanged (N1, N2).

For every row: no verdict is served that the merge base refused. What head
newly refuses is a Zero whose reading at above is definite (a straddle) or
whose bound from above is missing.

| # | Decision | Margin | Definite sign is acted on as | Zero is acted on as | Head against merge base |
|---|---|---|---|---|---|
| 1 | `dihedral_wedge` | `sin θ · min(reach, curvature arms)` | Transverse: a corner, an `Intersection`. Read as apart; proved at no known point. | Smooth: the tangent class, every point. | Definite: same number. Zero: also Zero at above, or refused. |
| 2 | `tangent_second_order` | `abs(κ_rel) · arm² / 2` | The bend is determinate. Apart at second order; no known point. | Under-determined (osculating), every point. | As 1. |
| 3 | `tangent_tube_margin` | `(κ_min − drift) · arm² / 2`, least arm over the stations | The bend is bounded off zero over the span. | Under-determined. | As 1. |
| 4 | `material_wedge_side` | `cos θ · arm`, at the arm the class was read on | Aligned or Opposed. | **Refused** (`Perpendicular`, which `pairing()` refuses). | Definite: same. The read at above changes only which refusal a Zero gets (S10). |
| 5 | `bool_rim_face_opposed` | `cos · reach([face, face])` | Negative: opposed. Positive: not opposed. | Not opposed, the same action as Positive. | Definite: same. A Zero/Positive straddle is newly refused, though both act alike (M5). |
| 6 | `bool_touch_sheets_part` | `into_x · into_y · max(reach_x, reach_y)` | Negative: the sheets part. Positive: they do not. | They do not part, the same action as Positive. | As 5. |
| 7 | `bool_rider_wall_side` | `into · floor · reach([wall, wall])` | Negative: inside. Positive: outside. | Goes on to the bend (8). | As 1. |
| 8 | `bool_rider_wall_bend_across` | `(κ_floor − κ_wall) · floor · arm² / 2` | Negative: outside. Positive: refused on a curved floor. | With Positive. | As 1. |
| 9 | `pcurve_singular_turn`, its mark | `(gap − mark) · min(reach_arrived, reach_leaving)` | The branch: which turn the face takes. | On the mark: a slit's whole turn where the rest of the loop winds, else `EdgesCoincide`. | Branch: same number. Mark: also on the mark at above, or refused. |

Row 9's two reaches are each measured from their own edge's middle, while the
datum is read at the joint. That is the open item PR 7619 and PR 7948 name, and
is not this unit's.

## What I executed, and what I only read

Executed. Every count below says what it is judged against.

- **Builds.** The `ci` nextest profile of geom-brep, topo, sweep and editor-core
  on head and on the merge base, each in its own target directory, plus a
  pristine worktree of the frozen head for the mutants and the lint steps.
- **C13, outcomes.** geom-brep and topo, `ci` profile, at 1e-9 and at 1e-12, on
  head and merge base, compared by test name (`cmp.py`). Judged against the
  merge base's outcome for the same test.
  - 1e-9: 7,077 common tests, none moved. One red on both
    (`solid_contain::partial_rows::a_trimmable_cones_generator_rung_is_levered_over_its_balls_run`).
  - 1e-12: 7,077 common, none moved, the same one red.
  - Head has nine tests the merge base lacks, the unit's own, all green.
- **C13, decisions.** A tally of every classified decision by predicate and
  outcome, per test (`tally_patch.py`, applied to both trees, uncommitted in
  the source). geom-brep, topo and sweep, `ci` profile, 1e-9: 10,085 common
  tests, none moved; 8,580 carry a tally. (The 10,085 include six of my own
  probes, the same file on both trees.) Judged against the merge base's tally
  for the same test. Result under C13.
- **C12.** A trace of every `Sym`-lane decision on the five measured documents,
  at the replays `sym11` and `m10_9_what_the_registry_buys` pin, on head and
  merge base (`review_turn_lever_r1_sym_probe.rs`, `sym-trace-*.txt`).
- **The strip, a curved edge, the cusp, the timings.**
  `crates/sweep/tests/review_turn_lever_r1_probes.rs`, the same file on both
  trees.
- **C14.** My own mutants (`mut.py`), each applied to a pristine worktree of
  the frozen head. Results under C14, with what did not run.
- **C16.**
  - The lint job's steps on the pristine head: `work.py lint`, the seven
    self-tests, ruff at the pinned 0.16.1, `run-gates.sh` with `GATE_BASE` the
    merge base, `payload-rung-sweep.py --check`, `cargo fmt --all --check` in
    the workspace and in `benches`. All green.
  - Both recourse rosters on head and merge base, violations compared as sets,
    and topo's again with main's first violation stepped over.
  - The change filter for this diff.
  - The slow-set tests the diff selects, on head and merge base.

Only read: the four mid-construction doors (C4, C5), the backstop (C6), the
minted face's cover (C7), the analysis directory (C8), the gate pins and rows
(C15), and every production caller in the diff.

**Not run, and why.**

- clippy and the doc gate: two more full builds on a box that ran out of
  memory twice with two builds at once.
- editor-core's `ci` set and its slow set, beyond the trace above.
- step-import, mesh, python, the viewer.
- Any ε = 1e-6 row.
- sweep at 1e-12.
- Hosted CI: the head has none.

**Helpers.** None. No subagent was used.

**The other reviewer.** I fetched, checked out and read nothing of any other
`oneround/turn-lever-review*` branch. I fetched `oneround/sector-departure`
and read the five names C10 asks about, nothing else.

**Two accidents on my side**, neither touching the unit's branch. The box ran
out of memory twice and out of disk once while I ran builds in parallel. One
mutant run was killed mid-patch each time, and I restored the worktree and
re-ran. No result below comes from a killed run.

## Findings

### MAJOR

None.

### MINOR

**M1. No test that drives a body notices the unit's rule.** DEMONSTRATED,
`sure`.

Mutant `r1_exact_from_below` makes `EdgeReach::bounds`
(`crates/topo/src/wedge_reach.rs:376`) return
`ReachBounds::exact(self.below)`. That is the merge base's single lever at
every stored edge, for all nine decisions.

- geom-brep and topo, `ci` profile, 7,086 tests: the only new failures are
  `wedge_reach::tests::a_pending_face_bounds_no_reach_from_above` and
  `wedge_reach::tests::a_cover_short_of_its_faces_points_bounds_nothing_and_is_counted`.
  Both call `bounds().above()` directly.
- sweep, `ci` profile: 3,004 of 3,004 pass. That includes the pole cap, the
  contact-edge corpus and `a_finished_body_reads_no_cover_short_of_its_points`.

The door's own rule is held by `reach.rs`'s six unit tests. That each of the
nine decisions is wired to both bounds is held by nothing. The opposite mutant
(no reach bounded from above) fails 14 sweep tests, so the suite does hold
that a Zero is served. It does not hold that one is ever refused. This is the other
face of "no verdict moves": no fixture reads a Zero at below and a definite
sign at above. Two smaller facts of the same kind:

- `bool_rim_face_opposed` is not decided once, on either tree, in the 10,085
  tests (decision tally).
- `bool_touch_sheets_part` reads a Zero in one test and `material_wedge_side`
  in one.

**M2. Topo's recourse roster has three violations only the head has.**
DEMONSTRATED, `sure`.

`recourse_roster::every_decided_name_has_its_door_and_every_site_is_read` is
red on both trees, and panics at main's first violation
(`edge_join_far_a_turn_on` has no door). The lists look identical because the
test stops there. With main's two doorless names stepped over
(`roster_past.sh`), the merge base shows 32 violations and the head 35. The
three only the head has:

```
a site names the const `NAME`, not declared a carrier: pcurves/decision.rs: NAME
an indirect site not listed: boolean/slit.rs: walls_inside: (RIDER_WALL_BEND_ACROSS, RIDER_WALL_BEND_ACROSS_STRADDLE)
an indirect site not listed: pcurves/decision.rs: turn_at_reach: (NAME, "pcurve_singular_turn_straddle")
```

The unit declared its new carriers in geom-brep's roster
(`crates/geom-brep/tests/recourse_roster.rs`, +4) and not in topo's. When
main's red is fixed, these red in its place. geom-brep's roster prints its
whole list, and that list is the same ten lines on both trees.

**M3. The PR body's "before" is not main.** DEMONSTRATED (`git log -S`),
`sure`.

The body says each reading "was decided at one length ... `wedge_reach`'s
single `Lever`, a fold of the faces' points and their covers", and that the
unfinished doors' definite signs are decided "as main decided them at its
fold". On the merge base `wedge_reach` reads points alone
(`crates/topo/src/wedge_reach.rs` there; its doc says "the reach is not yet
read off the faces' covers"). `git log -S'face_cover'` on that file finds the
covers first in the unit's own commit `5aa4c79b7`.

It follows that "the two classes that refused only for a missing bound from
above" (the pole cap's 7 turns, the corpus's 24) were never refused on main.
They were refused on an earlier head of this branch. Against main the pole
cap's mark was served from below alone, and the unit adds a second read to it.
A reader of the body takes the unit to restore two served classes. It adds a
refusal path to them.

**M4. A fold's curvature arm is not taken as the bound from above.**
DEMONSTRATED (`a_folds_arm_does_not_bound_a_reach_with_no_cover`), `sure` of
the code, `unsure` how often it bites.

`ReachBounds::above` (`crates/geom-brep/src/reach.rs:175-183`) returns `None`
where the cover is missing or its read gives none, before it looks at `cap`.
A reach folded with a curvature arm is at most that arm, whatever the faces'
extent. The probe:

```
ReachBounds::below_only(5).folded(1):  below = 1, above = None
a Zero at the folded arm:  refused (gate rejection, `dihedral_wedge`)
```

Two consequences.

- A Zero on a folded reading is refused where an arm bounds it: beside a
  pending face, behind an inversion, at an unfinished door.
- Where the arm is already at or below the bound from below, the cover is read
  to learn nothing. The unit's own `attribution.md` (§2) measured that a
  curvature arm sets the fold on 96 to 97% of must-carry and `joinable` calls.
  On the filleted blocks of C9, every tangent edge's fold is set by the
  fillet's radius (0.3, under the points' reach), so each cover read there
  returns the arm it already had (`likely`: read from the geometry, not
  counted). Those reads are, I think, most of the 10 to 19% that C9 measures.

**M5. `stands_on` and `sheets_part` refuse a straddle between two signs they
act on alike.** BY-INSPECTION, `sure` of the code, `likely` reachable.

Both end `== Sign::Negative` (`crates/topo/src/boolean/join.rs:1243`,
`crates/topo/src/boolean/reduce.rs:4517`). Zero and Positive are one action.
Through the door a Zero at below with a Positive at above is now a straddle,
refused as `BooleanError::coincidence`, where the merge base answered `false`
and either reading alone answers `false`. Only a Zero over a Negative is two
actions. The window is a cosine between `ε / above` and `Kε / below` with
above at least K times below. It is narrow, and I built no body in it.

**M6. `splitting::rules::edge_wedge` acts on the Zero of a gate the body lists
as definite-only.** BY-INSPECTION, `sure`.

`crates/topo/src/splitting/rules.rs:573-582` reads `enters_material` at
`.below()`. Its `Ok(EntersMaterial::Tangent)` arm returns `Ok(None)`, "it
reads as smooth", the same as the tangent class. The body's sentence "a Zero
is refused whichever bound reads it" is false for this gate. The merge base
does the same, and the comment there says only rounding lands on that arm.

**M7. `analysis/oneround/turn-lever/mutants.py` does not apply to the frozen
head.** DEMONSTRATED, `sure`.

Three of its fourteen patches target text the head no longer has:

- `door_pending_slot` and `placeholder_attribution` patch
  `self.reader.unfinished || self.faces.into_iter().any(pending)`, a check the
  unit removed.
- `pole_cap_turn` patches `pcurves/decision.rs` for a line that moved to
  `cover.rs`.

Each hits the script's own `assert s.count(old) == 1`. The script also
changes directory to `/home/user/cad` and writes to `/home/user/tl-logs`. The
body's table is not reproducible from the committed instrument. Nor are the
five `*.patch` instruments beside it: `git apply --check` refuses each on head
and on the merge base.

**M8. A third and a fourth door read their bound from below off points the
finished face does not hold, and neither has a row.** BY-INSPECTION, `likely`.

The row `two-doors-read-a-bound-from-below-off-a-boundary-that-is-not-yet-on-its-face`
names two doors. It says of the other two, the rebased run and
`certify_edge_spec`, that "the bound from below is good". The unit did not
touch that row.

- The PR body says the rebased run's moving vertex "is the same shape at a
  third door".
- Its table says `certify_edge_spec` reads "an operand's untrimmed faces in a
  Boolean". A trimmed face does not hold its untrimmed face's far vertices.
  That is the same shape at a fourth door.

Both are disclosed and neither is scheduled.

I could not build an over-levered sign at the rebased run, and I think none of
size exists there. A run of one edge moves its vertex along that edge's own
carrier, and the old point stays a vertex of both faces (the new edge's other
end). A run of two or more edges has to pass through the new point on every
carrier, so the vertex moves by about the band. Head and merge base read the
same number at all four doors.

**M9. The `sym11` re-pin turns main's red green with its account still owed.**
DEMONSTRATED (trace), `sure`.

`work/green/main-red-sym11s-link-freezes-669-forms-against-a-ceiling-of-656.md`
owes "find the commit ... account for the 13 newly frozen forms ... and re-pin,
or undo the move". The unit re-pins the link's ceiling from 656 to 987, which
is main's 669 plus its own 318. The row's reproduction then passes with its 13
unexplained. The pin's doc points at the row. The row is not told its red is
gone, and nothing reds for it any more. A pin at 974 would carry the unit's own
318 and leave main's 13 red.

**M10. A cover that does not hold its face is a counter nobody reads.**
BY-INSPECTION, `sure`.

`checked_above` (`crates/geom-brep/src/reach.rs:191`) drops a bound from above
that is definitely short of the points and bumps `INVERTED`, a process-wide
`AtomicU64`. Its only readers are three tests.

- **What the decision does** is safe. A definite sign is untouched, and a Zero
  is refused under the decision's own row.
- **What it does not do** is say what happened. On a finished body a cover
  short of its own face's vertices is a defect at that cover's source. The
  design contract is fail-loud. Here the refusal names the wedge and the
  defect increments a number.
- **Whether a row can go red on it.** Only
  `a_finished_body_reads_no_cover_short_of_its_points` and the two
  `wedge_reach` tests, by comparing the counter before and after. That is
  three sweep bodies, and it holds only while each test is its own process.

Two smaller points, `likely`:

- It asks a one-sided question through a two-sided `decide`. A cover *longer*
  than the points by between ε and Kε is "undecided" and logged as well. The
  filed row reads all 19 as "a cover short of its faces' points by no more than
  the band can tell".
- It is decided once per edge that asks: 52 times in one `validate` of an
  18-face body.

**M11. The row for the unfinished doors asks for a test that cannot exist.**
BY-INSPECTION, `likely`.

`work/oneround/the-unfinished-reach-doors-and-a-stored-turns-bound-from-above-have-no-behavioural-case.md`
wants, per door, "a case where the reading there is a Zero at the bound from
below, and the stale cover would read a Zero at the bound from above and serve
it. The test asserts that the door refuses."

All four doors feed certification and nothing else (`certify_rebased_run`,
`certify_edge_spec`, `set_face_surfaces_certifying`, the graft's `door`).
`run_checks` refuses a Zero whichever way it arrives:

- typed unfinished, a Zero is `Escalated { check: Transversality }`;
- read finished, a Zero at both bounds is `NotTransverse`.

Both are refusals, and `chord_join::reads_tangent` (`chord_join.rs:738`) reads
the two alike. So "the door refuses" holds under the mutant too. The typed
state changes three things: which refusal a Zero gets, that no cover is read,
and that a stale cover is not counted as an inversion. It changes no outcome.
That answers C4's "build the case where a stale bound from above would have
served a Zero that is false": none exists at these doors.

The second half of the row has a case, against its "no turn on the mark in
the corpus reads a stored edge's reach". See C13.

**M12. `minted_face_cover` does not cover the face it is named for.**
BY-INSPECTION, `sure`.

`crates/topo/src/cover.rs` (`minted_face_cover`) builds a plane, cylinder or
cone face's cover as `a.hull(b)` over its boundary arcs' covers. `Cover::hull`
is "what lies in either": a union (`crates/geom/src/cover.rs:947`). The
operation that holds a ruled face is `Cover::convex`, whose doc says so in as
many words: "A face of a ruled carrier lies in its boundary's [convex hull],
which `Cover::hull` of the boundary's pieces does not hold." `face_cover`
itself applies it (`boundary_cover(body, f).map(Cover::convex)`, `cover.rs:381`
and on). The minted cover does not. A square face's centre is in none of its
four edges' covers.

The unit's one reader is not wrong by it. It reads the cover's far distance
from a point, and the farthest point of a convex hull from anywhere is a point
of the set hulled, so the union reads the same lever. But the function's doc
("the hull of its boundary holds it"), its name, and its line in
`cover-kind-match.readers` all present a set that holds the face. The next
reader that asks it anything but a far distance gets a wrong answer.

### NOTE

**N1. The strip, on a body: a definite corner where every point is within half
the zero band.** DEMONSTRATED, `sure`. Head and merge base alike. Row:
`work/oneround/a-definite-sign-over-a-face-is-levered-past-its-displacement-arm.md`.

A prism 100 long whose profile turns by θ = ε/2 at the origin between two
sides one metre wide, at ε = 1e-9 and K = 10. Three public doors:

| Door | Head | Merge base | True |
|---|---|---|---|
| `sweep::test_support::prism` (the sketch door) | merges the turn: 5 faces, no hinge | the same | the sides are one plane to within ε/2 |
| `topo::subtract` (a block less a box turned θ) | refuses: `bool_chord_side`, a decided Zero | the same | the same |
| `topo::test_support::prism` (`mvfs`/`mev`/`mef`, then `certify_edge_spec`) | builds; hinge stored `Intersection`; `edge_wedge` = `Crease`, margin 2.5005e-8; `validate_geometric` = `Ok` | the same, to the digit | no point of either strip stands more than 5e-10 off the other's plane |

The lever is 50.0099990002 on both trees. On head the bound from above is the
same number: a plane face's cover is its vertices' hull.

- At θ = ε/4 both build the same way, reading 1.25e-8.
- At θ = ε/10 both refuse (`dihedral_wedge` in band, 5.0e-9).
- At θ = 20ε the boolean builds the strip on both and reads 1.0002e-6, where
  the far edge stands 2e-8 off. That corner is true, read fifty times large.

So the sketch door and the boolean guard this pose. The Euler operators with
certification do not, and that is the door this unit's `certify_edge_spec`
serves. Unchanged by the unit.

**N2. One curved edge.** DEMONSTRATED, `sure`. Head and merge base alike. Row:
`work/oneround/a-curved-edges-definite-sign-is-levered-at-a-chord-off-the-tangent-ray.md`.

`sweep::test_support::dome(1.0)`, the equator: a closed circle of radius 1
between the flat annulus (half a metre wide) and the sphere zone.

- Both trees read `Crease`, margin 1.0. The lever from below is 2.0, the
  circle's diameter, from the point opposite the seam vertex to that vertex.
  It is folded with the sphere's arm of 1.
- No point of the annulus stands more than 0.5 from the sphere, and none of
  the zone more than 0.7071 from the plane.
- The corner is true (a right angle). The reading is 1.4 times any point's
  stand-off.

The same body's meridian seam reads below 0.39, above 2.0 on head. That
spread is the bulge the vertices miss.

I could not build a band-flat curved pose through a public door. The revolve
door reads an arc within the band of its chord as a line and merges it
(`a_shallow_zone_on_a_flat_ring`: no sphere face is made).

**N3. The census's line wedge is a tenth reading of the same wedge, at another
lever.** BY-INSPECTION, `sure`. `crates/topo/src/census.rs:2872` (`wedge`,
`let arm = e.len`) levers the wedge between an edge's two faces at the
**edge's own length**. `wedge_reach.rs`'s module doc says a dihedral is
"never" levered there. It does not read the reach, the unit does not touch it,
and it is not in C1's list. It is the same question at a different length.
The other two readers C11 names:

- `one_record::dihedral_across` goes through the door (`edge_wedge_read`).
- `reduce::gate_maximal_faces` reads a `ConsumedExtent` ball of the edge's
  cover, has its own row, and is untouched.

**N4. Cost.** DEMONSTRATED. Under C9.

**N5. A lifted cover runs its face's lift again.** DEMONSTRATED. Under C13.

**N6. A sphere's or a torus's minted face is covered by its whole surface.**
BY-INSPECTION, `sure`. Sound, and loose by one over the sine of the cap's
angular radius. Under C7.

**N7. The two doors.** Under C10.

**N8. Premises in the brief.**

- C8 speaks of "the class that the row says 'refused only for a missing bound
  from above'". The row does not say that; the PR body does, of an earlier
  head (M3).
- C16 lists both rosters as red "with identical lists". That is true of what
  they print and false of topo's (M2).
- C16's `offer_rows` and `square_search` are slow-set tests. They are not in
  the `ci` profile's default set, which is why my `ci` runs show one red.

## The claims

**C1, one door.** Holds for every reading taken off `wedge_reach`,
`edge_wedge_reach`, `WedgeReach::{reach, edge}` and `edge_reach`. `sure`, by
reading every `.bounds()`, `.below()`, `.above()` and `.into()` in the diff's
non-test sources.

- **No fold across the bounds.** `Farther` takes max of belows and max of
  aboves. `Nearer` takes min of belows and min of aboves, and one side's above
  where the other is missing, which bounds a minimum. `least` and `folded` cap
  both bounds with one arm.
- **Callers that pick a bound.** Every production `.below()` is a gate whose
  Zero is refused, with one exception (M6). The body's list of them is short
  by three (S11).
- **Exact reaches.** Every production `ReachBounds::exact` or `.into()` is a
  test, a fixture or a lever that is not a wedge's reach (`edge_extent_sup` in
  `contact_verify.rs`). One is neither: `certify.rs:4436` takes
  `reach.below()` and hands it back in as `extent.into()`. That is harmless
  only because its sole use is `.below()` again (S4).
- **Beside the door.** The census (N3).

**C2, the margin grows with its lever.** Holds for all nine. `sure`, by
reading. Each is `x · l` or `x · l² / 2` with `x` fixed before the lever
enters. The folded forms are `x · min(l, arm)`, non-decreasing. The tube's `x`
(`κ_min − drift`) is read off the stations and the span, not the reach. I
found no reading definite at below and anything else between the bounds.

Nothing enforces it (S3). The merge base's door reads both bounds always and
does not need the premise. Mutant `r1_sign_served_above_only` and its
siblings: see C14.

**C3, gates that pass only a definite sign.** Holds for the arm gate, the seam
face reading, `Corner::convexity`, `gap_orientation`, `coplanar_wall_inside`
(`decide_nonzero`), `arm_of` (`definite_as`), `half_turn_off` and
`material_cusp_side`. Each refuses a Zero, and each uses its sign for a side.
Fails at `splitting::rules` (M6).

**C4, the typed missing bound.** M11 for the three unfinished doors.

For `certify_edge_spec`, the removed check is redundant on the path that door
takes. `wedge_reach` builds a lifted reader, `face_cover` refuses a pending
slot, `EdgeReach::above` returns `None` on any face's `Err`, and
`a_pending_face_bounds_no_reach_from_above` holds it. The unlifted lane goes
through the same `face_cover_in`. I read it and did not test it.

Whether the type earns its place: it moves no outcome. Its one real effect is
keeping stale covers out of the inversion count. That is a reason to have it
only while the count is what stands for "this must not happen" (M10).

**C5, the stale points.** M8. The third door is not on the row. I built no
over-levered sign.

For `set_face_surfaces_certifying` the row has the size: the boundary stands
the offset distance (0.02 to 0.05 in the suites) off the new surface. Read,
not run: the lever moves by at most that distance, and head and merge base
read the same number.

**C6, the backstop.** M10. What a dropped bound does is right for the
decision. Where the fact goes is wrong for the defect.

**C7, the pole cap.**

- **The set does not hold the face; its far distance bounds the face's.**
  `sure`, by reading. A compact face on a plane, a cylinder or a cone is a
  union of ruling segments that leave it through its boundary, or end at a
  cone's apex. So the face lies in the **convex hull** of its boundary and the
  apex. The code builds their **union** (M12). The union's far distance from a
  point is the convex hull's, so the bound from above is still a bound from
  above. `every_half()` walks every loop of the minted face
  (`pcurves/site.rs:923`), so a holed plane face and a cylinder face between
  two rims are both bounded.
- **Cones.** A turn is asked only at a joint on the singular set, which on a
  cone is the apex, so the face asked about does reach it.
- **Spheres and tori.** The whole surface: sound, and the far distance is the
  diameter whatever the cap. A cap of angular radius α reads 1/sin α long.
- **The test.** `the_turn_at_the_pole_is_served_on_the_mark_at_both_bounds`
  can go red on a bound from above that is missing, or one long enough to
  lever `gap − mark` (about 1e-16 there) past the band. It cannot go red on a
  cover that is too short, nor on one that is loose. It holds "a bound is
  read", not "the bound holds the face".

**C8, the contact-edge corpus.** The correction stands, on the tally. Over the
whole sweep `ci` set, `dihedral_wedge` and `tangent_second_order` Zeros are
re-read at above and no straddle row and no gate rejection is logged for them,
so those faces' covers read. Mutant `r1_every_reach_unbounded` agrees: 13
of the corpus's tests fail without a bound from above.

`attribution.md` §4 still says 12 must-carry reads on that corpus are "a
placeholder NURBS face, uncovered". The PR body contradicts its own committed
analysis without amending it.

**C9, `EdgeReach`.**

- **"Covers on first ask" is false for turns.** `TurnReach::of`
  (`pcurves/decision.rs:233`) calls `bounds.above()` for every stored reach a
  singular joint asks for. `edge_reach` (`:363`) builds the minted cover and
  decides `reach_inversion` for every half asked. The four registered reader
  lines say "read only where the bound from below reads a Zero" (S7).
- **"Tier 3, attach and `validate` share one reader".** Each has one.
  `validate` builds `WedgeReach::new` once (`validate.rs:7819`). Tier 3's
  pcurve pass builds `WedgeReach::unlifted` **per face**
  (`pcurves/tier3.rs:423`, inside `for face in body.face_views()`).
  `pcurves/complete.rs:170` builds a third. A face is read once per reader;
  one at-rest gate has several readers and two kinds of cover.

Measured, the least of seven runs, with another job running on the box both
times. Treat the times as indicative.

| Body (`validate_geometric`) | Merge base | Head | `dihedral_wedge` Zero, base → head | `reach_inversion` |
|---|---|---|---|---|
| dome, spool, bowl, lantern, waisted (4 faces) | 9.0 to 11.0 ms | 9.7 to 12.1 ms | none | 0 |
| swept elbow (6 NURBS faces) | 964 ms | 942 ms | none | 0 |
| block, 4 edges filleted (10 faces) | 18.0 ms | 19.8 ms | 56 → 112 | 8 |
| block, 8 edges filleted (18 faces) | 55.6 ms | 66.1 ms | 196 → 392 | 52 |

A body with tangent seams between distinct surfaces pays 10 to 19%. A body
with none pays nothing. A Zero at below is every station of every tangent
edge.

Across the 8,580 tallied tests, head decides 154,597,051 times against the
merge base's 153,950,005. That is 0.42% more, judged against the merge base's
count over the same tests.

On the `Sym` lane the price is in frozen forms: link 669 → 987, bracket
374 → 687, pad 59 → 75 (C12).

**C10, two doors, two bound types, two `EdgeReach`es.** `sure`.

- **Where they decide differently.** For a margin monotone in its lever,
  nowhere. Both serve a definite sign that holds at below, serve a Zero only
  at both bounds, and refuse the rest as a straddle. For a margin that is
  **not** monotone, main's `decide_agreed` refuses, because the two readings
  differ, and `decide_at_reach` serves the sign it read at below. Main's door
  is the safe one where the premise fails.
- **Is one the other with a lazy second read.** Yes, plus a `Missing` state
  and a `cap`. `LeverBounds` is `Exact | Between`. `ReachBounds` is
  `Exact | Read | Lazy | Missing`, with the fold's arm carried beside it.
- **Who uses which on this head.** `boolean/fate.rs:675` and
  `validate.rs:9413` use main's door over `LeverBounds`, as does
  `offset_axial`'s `ScopeRegion`. The nine use the new one. The row said of
  `ScopeRegion`: "look there before writing a second". A second was written.
- **Once both units land.** `geom_brep` exports `decide_at_lever` and
  `decide_at_reach`, two doors for one rule, differing in whether the second
  read is lazy and in what they do with a non-monotone margin. It exports
  `LeverBounds` and `ReachBounds`. `geom_brep::EdgeReach<T>` (a reach from a
  vertex, holding its pivot) and `topo::wedge_reach::EdgeReach` (an edge's
  reach with its lazy covers) carry one name for two things in adjacent
  crates.

**C11.** N3.

**C12, the counts.** Traced, and the author's account is right in every
number. `sure`.

The five documents, at `sym11`'s replay and at `m10_9`'s two, decide the same
classes on head and merge base but for two:

| Document | `dihedral_wedge` Zero, proven | `reach_inversion` Zero, numeric |
|---|---|---|
| plate, annulus | unchanged | none |
| link | 28 → 56 | +4 |
| bracket | 14 → 28 | +2 |
| pad | 56 → 112 | +8 |

No definite decision is new, gone or moved. Every added reading is a
`dihedral_wedge` Zero asked again, or a backstop reading. The backstop
readings are Zeros: on these bodies the cover equals the points.

`m10_9` on the bracket:

| Replay | Merge base (symbolic / numeric) | Head (symbolic / numeric) |
|---|---|---|
| shipped | 1304 / 1565 | 1318 / 1567 |
| door shut | 1255 / 1614 | 1262 / 1623 |
| the door buys | 49 | 56 |

Shut, the bracket's 14 wedge Zeros split 7 proven and 7 not on the merge
base, and 14 and 14 on head. The door discharges seven of the fourteen
re-reads, the same seven Zeros it discharged once before. 49 + 7 = 56.

The re-pin: M9.

**C13, the acceptance sample.** No outcome moved (above). Per decision, over
the 8,580 common tests with a tally at 1e-9, merge base → head:

| Predicate | Positive | Negative | Zero | Undecided |
|---|---|---|---|---|
| `dihedral_wedge` | 7,911,254, same in every test | none | 287,912 → 571,267 | 73, same |
| `tangent_second_order` | 494,981, same | none | 4,636 → 9,245 | 308, same |
| `tangent_tube_margin` | 69,579, same | 667, same | 4, same | none |
| `material_wedge_side` | 174,124, same | 3,144, same | 3 → 5 (one test) | 9, same |
| `bool_rim_face_opposed` | never decided | | | |
| `bool_touch_sheets_part` | 17, same | 2, same | 2 → 4 (one test) | none |
| `bool_rider_wall_side` | 48, same | 54, same | 38 → 76 | none |
| `bool_rider_wall_bend_across` | 11, same | 26, same | none | none |
| `pcurve_singular_turn` | 15,961 → 18,143 | 17,594 → 19,777 | 310 → 932 | 0 → 1 logged escalation |
| `reach_inversion` | 0 → 21,528 | none | 0 → 56,121 | 0 → 19 (five tests) |

- The gates (`dihedral_arm`, `dihedral_sign`, `material_cusp_side`,
  `gradient_alignment_lever`, `tangent_gap_orientation`) are identical in
  every test.
- No `*_straddle` row of the nine is logged in any common test.
- No `reach_inversion` is Negative: no inversion on a finished body. The 19
  undecided are the author's 19.

**The turn is the one decision that moved, and it moved inside a cover.**
`likely` for the cause, `sure` of the counts.

- The mark's Zeros triple (310 → 932). On the mark, the walk decides it at
  below, `decide_at_reach` decides it at below again, then at above (S8).
- The definite turns rise by 2,182 and 2,183 in 86 and 87 tests, with twice
  that in `pcurve_singular_sheet`. These are whole `singular_turn` calls that
  the merge base does not make. I read them as the face's lift run again
  inside its lifted cover (`face_cover` → `sphere_window`), on this evidence:
  the tests are the ones whose sphere and cone predicates rise together, and
  the cusp body below.
- **One turn is refused on head that the merge base never asks.** In
  `a_swept_cusp_is_legal_at_rest::a_revolve_wire_case_cusp_is_legal_on_its_one_rim`
  the revolve door on head decides `pcurve_singular_turn` Negative, Zero, Zero
  and then logs an escalation under it. The merge base decides no singular
  turn in that door (`a_cusp_bodys_validate_logs_a_turn_refusal`: 504
  verdicts against 552). The escalation is on no frame the door keeps, and
  the body builds, validates and marks the same on both. So it is a turn on
  the mark between stored edges, refused for want of a bound from above,
  inside a cover read, where the cover then falls back to its looser form.
  No outcome moves.

This contradicts the body's "no turn on the mark in the corpus reads a stored
edge's reach". It is also why that mutant survived: what it changes is thrown
away.

The other classes that differ are of two kinds. Neither is a verdict of the
nine.

- The sphere, cone and chart predicates a lifted cover decides
  (`pcurve_sphere_chart_*`, `props_sphere_*`, `bool_sphere_trim_*`,
  `cover_sphere_*`, `chart_singularity_at_vertex`), in about 200 tests, all
  rising.
- Tests whose names say they draw at random or run to a budget (`*_fuzz`,
  `order_rows`, `random_*`, `in_band_sweep`), whose counts fall as well as
  rise. I did not run one tree twice to confirm they differ from themselves.

The full table is `decision-tally-head-vs-base.txt`.

**C14, mutants.** Under its own heading below.

**C15, pins and rows.**

- **`lever-fixtures` 522 → 538.** `reach.rs` has 12 `fixture_lever(` calls,
  and the gate is green against the merge base. I did not find the other four.
- **`lever-doors`.** The site is gone.
- **The four `refuses` lines.** The direction is right: a looser cover turns
  a Zero into a straddle. Their sentence "read only where the bound from
  below reads a Zero" is false for two of the four (S7).
- **`from-f64`.** `f64::from(lower)` is a branch index, as the row says.
- **Rows.** The unfinished-doors row: M11. The inversion row: its 19 are not
  all "short" (M10). The `m10_9` account matches my trace exactly.
- **Disclosed with no row.** The third and fourth doors (M8). The redundant
  second read of the mark (S8) is not disclosed.

**C16, what ran.** As listed above. Results:

- **Lint steps.** Green on the pristine head. clippy and the doc gate not run.
- **Rosters.** M2.
- **Change filter.** `TIER=all`, the whole workspace at every ε row, because
  the diff touches `analysis/**/*.patch`, a workspace-level path.
- **Slow set.** The diff selects 213 slow-set tests. No outcome is the unit's.
  Detail at the end of this report.

## C14: mutants

Mine, each applied to a pristine worktree of the frozen head, then reverted
(`review-r1/mut.py`). "Known red" is the `solid_contain` test, red on both
trees.

| Mutant | Change | Run against | Result |
|---|---|---|---|
| `r1_exact_from_below` | every stored edge's reach is exact at its bound from below (the merge base's lever) | geom-brep and topo `ci` (7,086); sweep `ci` (3,004) | **Killed by two unit tests only**, both of which call `bounds().above()`. Sweep: 3,004 of 3,004 pass. (M1) |
| `r1_doors_finished_needle_in_comment` | the three unfinished doors read finished; the old call left in a comment | geom-brep and topo `ci`; sweep `ci` | **Survived**, the source check included. (S5, M11) |
| `r1_turn_on_mark_below_only` | a turn on the mark is served whatever the bound from above reads | topo `ci`; sweep subset (20) | **Survived.** |
| `r1_nearer_takes_the_farther_above` | `Nearer`'s bound from above is the farther of the two | topo `ci`; sweep subset | **Survived.** |
| `r1_farther_takes_the_nearer` | `Farther` takes the nearer reach at both bounds | topo `ci`; sweep subset | **Survived.** This one shortens the lever the definite signs of `sheets_part`, the rim routing and `joinable` are read at. The merge base's `max` there is as unpinned in these sets. |
| `r1_minted_cover_first_arc_only` | a minted plane, cylinder or cone face is covered by its first boundary arc alone | topo `ci`; sweep subset | **Survived.** Nothing in these sets reads what that cover holds. (M12) |
| `r1_every_reach_unbounded` | no edge's reach is bounded from above | `wedge_reach` tests; sweep subset | Killed: one unit test and 14 sweep tests (13 of the contact corpus, and the strut's fillet battery). The author's "placeholder attribution", re-planted, since the committed patch no longer applies. |
| `r1_bounds_swapped` | decide at above first | `reach` tests | Killed (2). |
| `r1_zero_served_below_only` | a Zero with no bound from above is served | `reach` tests | Killed (1). |
| `r1_sign_served_above_only` | a straddle is served | `reach` tests | Killed (1). |

The sweep subset is the `ci`-profile tests of `a_plane_through_a_pole_cuts_a_cap`,
`contact_edge_must_carry` and its two review suites,
`a_finished_body_reads_no_cover_short_of_its_points`, the short shallow strut
and the tiny lune: 20 tests. A mutant that survived it was not run against
the whole of sweep, bar the first two rows.

**What the table says.** The tests hold that a Zero **is** served (take the
bound from above away and 14 fail). None holds that a Zero is **refused**
where the bounds disagree, nor that any bound from above is the right one:
serve every Zero from below, widen `Nearer`, narrow `Farther`, or shrink a
minted face's cover, and nothing moves.

**Not run**, for time: `r1_cone_cover_without_apex`, and three that re-plant
the author's (`r1_pole_cap_no_cover`, `r1_fold_put_back`,
`r1_backstop_never_drops`). I planted no mutant on C5's stale points: both
trees read the same number there, and no test reaches those doors with a
Zero (M11).

On C2 I have no mutant that is not already in the table. The four
`reach.rs` rows are the door's whole rule, and the margins' monotonicity is
a property of nine closures that no mutant of the door can test.

## Style

Questions exercised: Q1 (prose sweep and a data sweep over `reach.rs`,
`wedge_reach.rs`, `pcurves/decision.rs`, `cover.rs`, `dihedral.rs`, and across
to the sibling's names), Q2, Q3, Q4, Q5, Q6, Q7. Q8 on `reach.rs` and
`wedge_reach.rs`, both read end to end. `dihedral.rs` (about 5,000 lines) I
read only where the diff touches it.

Whether the fix mints the defect it closes: yes, twice (S1, S2).

- **S1. A second bound vocabulary and a second door** (Q1, `sure`).
  `crates/geom-brep/src/reach.rs:40` beside
  `crates/geom-brep/src/extent.rs:870`; `reach.rs:216` beside
  `crates/topo/src/validate.rs:529,567`. See C10. The row asked for the
  existing vocabulary. Where else: `offset_axial::ScopeRegion::reach_from`,
  `cover::piece_reach_bounds`, `edge_reach_bounds`, all `LeverBounds`.
- **S2. Two spellings of the fold** (Q1, Q4, `sure`).
  `crates/geom-brep/src/dihedral.rs:1240` `fold_arms` now has one caller
  (`:976`), and `folded_lever_arm` (`:1225`) folds through
  `ReachBounds::folded`. `fold_arms`'s doc still says "`folded_lever_arm`
  folds two analytic arms here", and the module doc (`:122`) still says the
  arms "are folded in one place for both doors". The doc rotted; the code is
  consistent today. The sentence "one home for the fold, because three sites
  must lever against the SAME arm" is the invariant now held by two functions.
- **S3. The door's precondition is a sentence** (Q2, `sure`).
  `crates/geom-brep/src/reach.rs:210`: "`margin` grows with the length it is
  levered at." It takes any `Fn(Lever) -> Margin`. The door it stands beside
  was written so as not to need the sentence.
- **S4. `From<Lever>` makes "exact" the silent default** (Q7, `likely`).
  `crates/geom-brep/src/reach.rs:70`. About 330 added `.into()` lines, nearly all
  in tests. In production it lets a bound from below come back in as an exact
  reach (`crates/geom-brep/src/certify.rs:4436`). `ReachBounds::exact` exists
  and says what it means.
- **S5. The unfinished doors' test is a substring search** (Q3, `sure`,
  demonstrated by `r1_doors_finished_needle_in_comment`).
  `crates/topo/src/wedge_reach.rs:563`. It finds a function by `"fn name"`
  and ends its body at the next `"\nfn "` or `"\n    pub(crate) fn "`, so a
  needle in a comment satisfies it, and so would one in a later function.
- **S6. The pole test holds "a bound was read"** (Q3, `sure`).
  `crates/sweep/tests/a_plane_through_a_pole_cuts_a_cap.rs`. See C7.
- **S7. Four reader lines and a module doc promise a laziness two readers do
  not have** (Q5, `sure`). `scripts/gates/cover-kind-match.readers` (the four
  added lines); `crates/topo/src/wedge_reach.rs:32`; against
  `crates/topo/src/pcurves/decision.rs:233,363`.
- **S8. The mark is decided at the bound from below twice** (Q7, `sure`).
  `crates/topo/src/pcurves/decision.rs:396,410`: `Period::decide` reads the
  mark's Zero, then `decide_at_reach` reads the same margin at the same lever
  before it reads above. It triples the Zero count where two readings carry
  the information. On the `Sym` lane a decision is a walk.
- **S9. A typed state no behaviour reads** (Q7, `unsure`).
  `WedgeReach::unfinished`, `wedge_reach_unfinished`. See M11 and C4. I would
  not have typed it before I had a consumer that acts on a Zero at one of
  those doors.
- **S10. Material pairing is among the nine and is a definite-only gate**
  (Q5, `likely`). `crates/geom-brep/src/dihedral.rs:2454-2476`: a Zero goes
  to `Perpendicular`, which `pairing()` refuses. By the body's own rule it
  reads below alone. The read at above buys a different refusal row.
- **S11. The body's list of definite-only gates is short** (Q5, `sure`). It
  omits `material_cusp_side` (`crates/geom-brep/src/edge_wedge.rs:558`),
  `pcurve_singular_sheet` (`pcurves/decision.rs:1432`) and
  `gradient_alignment_lever` (`dihedral.rs:2468`). The code comments name the
  second.
- **S12. Seven lifetimes** (Q7, `unsure`).
  `crates/topo/src/wedge_reach.rs:421`:
  `Farther<'e, 'w, 'a, 'c, 'x, 'b, 'd, T>` over
  `EdgeReach<'w, 'a, 'c, T>`. It works. It is the price of a lazy reader that
  borrows its body, its cache and its carrier, and it will be paid again at
  each new combinator (`Nearer` avoids it by reading eagerly).
- **S13. `ReachBounds::below`'s doc carries an argument that is not always
  true** (Q2, `likely`). `crates/geom-brep/src/reach.rs:161-166`: "a Zero is
  refused whichever bound reads it, so for such a gate the bound from above
  changes no outcome". True of a gate. The accessor is public and M6 is a
  caller of whom it is false.
- **S14. The older row was left saying the opposite** (Q4, `likely`).
  `work/oneround/two-doors-read-a-bound-from-below-off-a-boundary-that-is-not-yet-on-its-face.md`
  says the rebased run's and `certify_edge_spec`'s bound from below "is
  good". The PR body says not. I think the body is right and the row rotted.
  See M8.
- **S15. The analysis directory holds three eras** (Q8, `likely`).
  `decisions.md` describes doors that "return `LeverBounds`" with every
  caller taking `.below()`. `attribution.md` asserts the placeholder class
  the body retracts. `mutants.py` patches a check that is gone. 11,460 lines
  were added, of which 2,208 are code.
- **S16. A reported margin moved** (Q4, `unsure`).
  `crates/geom-brep/src/reach.rs:248`: a Zero served at both bounds returns
  the reading at **above**. `WedgeVerdict::Seam { margin }` and its siblings
  carried the reading at below on the merge base. I found no consumer that
  computes with it.

## Ratings

- **Idiom and structure: 3/5.** The door is small and clear, and every caller
  conversion is mechanical. But it is a second door and a second bound type
  beside the ones the row pointed at (S1), and the fold now has two homes
  (S2).
- **Test quality: 2/5.** The rule can be removed from every stored edge with
  3,004 of 3,004 sweep tests and all but two unit tests green (M1), and three
  doors can be reverted with their own test green (S5).
- **Doc and comment honesty: 3/5.** The code comments say plainly what the
  bound from below is and is not, and the body says plainly that the
  acceptance is unmeasured. The body's "before" (M3), its mutant table (M7),
  "identical lists" (M2) and "no corpus case" (C13) do not survive a check.

## The slow set this diff selects

`slow_set.py` selects 213 slow-set tests for this diff: 83 spelled on an added
line, 130 more in a file the diff edits. 212 of them are in geom-brep, topo
and sweep, and I ran those on head and merge base at 1e-9. The 213th is
`sym11`, traced under C12. Judged against the merge base's outcome for the
same test.

- **Red on both, the same:** geom-brep's roster,
  `offer_rows::every_offered_tolerance_passes_just_below_it`,
  `face_normal::tests::no_source_file_folds_the_bit_by_hand`,
  `live::tests::the_public_surface_door_is_read_only_outside_the_crate`. The
  author's list, confirmed. (`every_suite_file_is_aggregated` was red on both
  from my own probe file as it then stood. It is green with the file as
  committed.)
- **`square_search::the_square_wall_arm_agrees_with_the_traced_section`:
  head red, merge base green, and not the unit's.** It draws a fresh seed each
  run. Head's run drew `CAD_FUZZ_SEED=0x417b906ec13db60e` and found two
  mismatches (`Tangent("section_torus_square_wall_fold_half")` at a strip
  crossing a tube circle's top). Replayed with that seed and
  `CAD_FUZZ_EFFORT=1`, the merge base fails with the same two. The seed is
  here for whoever owns that red.
- **`cone_pair_search::the_general_pose_cone_rows_agree_with_the_traced_section`:
  no comparison.** It passed on head after 856 s. On the merge base I stopped
  it at 1,020 s, with other jobs loading the box both times. This is the test
  the author saw hang. I cannot say it hung here.
- The other 207: green on both.
