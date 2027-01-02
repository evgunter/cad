# Review of PR 12459, "A spheroid builds against a plane wherever a sphere does"

Frozen head `d4309f4aaa3016be8722768d45c7b91887296a44`, change
`git diff dd113ab36e..d4309f4aaa` (23 files, +1076 −381). Review only:
nothing here is fixed. Probes, the mutant patch and their outputs are on
this branch (`ovoid/review-branch`), listed at the end.

## Verdict

**APPROVE-WITH-FIXES.**

Nothing I ran found a wrong body, a panic, or a decided answer of main's
that changed. The two readings that every body now goes through
(`ConicBend::of` and `conic_bend_side`) held against sampled edges on
120,000 drawn conics, and main against this branch differ only in
refusals that became answers. The fixes asked for are about what the
tests and the prose can hold, not about the code's answers:

- the rows cannot go red on several mutants of the new code, one of which
  builds wrong bodies (MINOR 1, 2, 3);
- the title and one row's doc claim more than is built or tested: a
  spheroid still refuses shallow caps that a ball takes (MINOR 4);
- one new route ends in a refusal that names a kernel invariant and not
  the geometry (MINOR 5);
- docs that still describe the old witness (MINOR 6).

One thing to weigh that is main's and not this change's: bodies that the
boolean returns and the whole at-rest door then refuses to certify (NOTE
3). Eight of the rod answers that are new at ε = 1e-6 are among them.

**Counts: MAJOR 0, MINOR 6, NOTE 6.** Style findings are counted apart,
in `## Style`.

## Findings

### MAJOR

None.

### MINOR

**MINOR 1. A mutant that builds wrong bodies passes the touch row.**
DEMONSTRATED.
`crates/sweep/tests/a_spheroid_meets_a_plane_wherever_a_sphere_does.rs:182`
reads planes at `0, ±0.5ε, +40ε` off the wall and none past it. Mutant
`neg_touch` (`crates/topo/src/boolean/point_touch.rs`, the door's `gap.sign
!= Sign::Zero` made `gap.sign == Positive`: a plane decidedly *past* the
wall is taken for a touch) leaves
`a_plane_that_touches_the_wall_meets_it_at_one_point` green (33 s). The
same mutant under my probe (`touches`, radii 1:1.5 and 10:1) gives 30
wrong bodies: planes 12ε to 10⁵ε past the wall whose ∩ is empty and whose
∖ leaves the cap on. The row's doc (`:169-170`) says "one decidedly past
it takes a cap off"; no line of the row asks it. Topo's lib rows for
`point_touch` may hold this mutant: I could not build them (limits,
below), so this is a statement about the sweep row only.

**MINOR 2. Nothing in geom-brep holds which side `conic_bend_side`
returns for a conic, nor that `Tangent` is charged at `reach`.**
DEMONSTRATED.
`crates/geom-brep/src/conic_bend.rs:352` (`mod rows`): the new row
`a_conics_rise_is_its_farthest_points` (`:415`) checks the three bounds of
`ConicBend::of` and never calls `conic_bend_side` on them. Three mutants
of `conic_bend_side` pass all 177 geom-brep lib tests matching `conic` or
`bend`, and the five rows of
`a_plane_holding_a_conic_tangent_at_a_vertex` as noted:

| Mutant | geom-brep lib (177) | sweep tangent suite (5) |
|---|---|---|
| `flip`: the two sides exchanged | green | red, by the row `a_tilted_plane_through_a_cap_vertex_cuts_by_the_arcs_bend`, which main already had |
| `tangent_along`: `Tangent` asked at `along`, not `reach` (unsound past a quarter turn: the edge between is not read) | green | green |
| `along_reach`: the side's residue charged at `reach` (refuses more) | green | green |

`tangent_along` is the one that matters: it says `Tangent` of an edge
that stands out of the band between its ends, and no test of the tree
that I could run sees it. My population probe does, on 6,000 draws:
`flip` leaves 7,870 sides with no point of the edge on them,
`tangent_along` reads 234 edges `Tangent` that stand out of the band, and
`along_zero` leaves 152 sides unwitnessed. `along_reach` is close to an
equivalent mutant (it refuses the same 194 of those draws), so its
survival says little. Topo's lib rows (`sectors.rs`, `offer_rows.rs`,
`sector_overlap_rows.rs`) build `BendBounds::Planar` by hand and were not
run.

**MINOR 3. The new sweep rows do not see the side at all.** DEMONSTRATED.
`crates/sweep/tests/a_plane_holding_a_conic_tangent_at_a_vertex.rs:316`
(`a_long_rim_is_read_at_its_tip_and_on_its_flat_side`) passes under
`flip`. On a third of my rod family (888 answers) `flip` changed no built
body: 608 answered the same, 20 went to a refusal
(`Coincidence(VertexOnSection, Moot)`), none went wrong. So a reversed
side is caught elsewhere in the boolean as a refusal, and the row's two
volume identities (`left + taken = whole`, `both = block + left`) hold
under it. That is good news about the kernel and means the row is a row
about *deciding*, as its stated mutant says, and not about *which side*.
The PR body's "All 206 measure what integrating the rod without the
kernel gives" is not in the row: it checks only the two identities
(`:370-377`).

**MINOR 4. A spheroid does not build against a plane "wherever a sphere
does": shallow caps.** DEMONSTRATED.
Probe `touches` at ε = 1e-9, a half space whose face is `d` past the wall
(a cap `d` deep), under ∪, both ∖ and ∩:

| Depth | Ball 1:1 (control) | Spheroids, ten radii 1:100 to 100:1 |
|---|---|---|
| 12ε | builds, 24 of 24 | refused 105 of 240 |
| 20ε | 24 of 24 | refused 80 of 240 |
| 40ε | 24 of 24 | refused 24 of 240 |
| 100ε | 24 of 24 | refused 16 of 240 |
| 1000ε | 24 of 24 | refused 4 of 240 (radii 1:0.01, toward (1.9, 0)) |

The refusals are typed and honest (`Escalated(AskedReading { decision:
Sphere(AgainstPlane), diag: Indeterminate … })`), they are main's too
(none of these rows changed), and they are mild shapes as well as
extreme ones: radii (1, 1.5) toward (1.9, 1.2) and (2.5, 1.5607) refuse at
12ε. The same for a nicking edge: a ball builds every nick 20ε, 30ε and
100ε deep (48 of 48), the spheroids refuse 106 of 192, 93 of 132 and 72 of
204. The PR's "What is still refused" lists the seam, a second cut and a
curved partner, and not this; the title and the first sentence of the
body say parity. Nothing is wrong in the code here: the claim is wider
than what is built. (The refusal's name says `Sphere` of a spheroid.)

**MINOR 5. One route that main refused as undecided now ends in
`ClassificationInvariant`.** DEMONSTRATED.
Probe `touches`, spheroid radii (0.01, 1.0), touch direction azimuth 0.001
latitude 0.3 (just off the seam), the brick's face 5ε past the wall, ε =
1e-9, all four operations: `ClassificationInvariant { what: "an edge was
split where it touches a face, and no piece of it was read against…" }`.
Main gives `Escalated(AskedReading { decision: Coincidence(SectorSide,
Moot) … })` for the same four. It is a typed refusal and no body is
built, but it reports the kernel's own invariant and not a geometric
reason, 5ε inside the band next to the seam. One case of the 1,260 that
ran.

**MINOR 6. Docs that still describe the witness the PR removes.**
BY-INSPECTION.
`crates/geom-brep/src/conic_bend.rs:94` ("which `conic_bend_side`'s
witness needs"), `crates/geom-brep/src/extent.rs:730` ("along the edge
lies on it (`conic_bend_side`'s witness)"), and
`crates/topo/src/bound_side.rs:103-105` ("no longer than its arc, so a
point at that arc length lies on the edge") each justify the extent from
below by the old rule, which levered a point at that arc length. The new
rule reads no point at the extent: `conic_bend_side` uses `extent` only
to quote it in the refusal of a spline or a spiric section. The three
sentences now explain a need that is gone. See Style 1 and 2.

### NOTE

**NOTE 1. What the answer means.** BY-INSPECTION, with a measurement.
A side from `conic_bend_side` says that some point of the edge stands
past the band on that side and that the edge comes no further than the
band's zero on the other; it does not say the edge is on that side at the
vertex. Under the only caller's premise (`Tie::read_down`, reached when
`slope × extent` read `Zero`) the probe measured the most an edge with a
decided side stands on the other side: 0.045ε, 0.063ε and 0.087ε at the
three tolerances. Outside that premise the function answers too, and then
the answer can be the minority side of the edge (162 of 12,838 untied
draws at 1e-9): nothing reaches it that way today, and nothing in the
function's doc states the premise.

**NOTE 2. Refusals the new rule still makes on clear cases.** DEMONSTRATED.
Of 19,955 tied draws at 1e-9, 1,411 are refused, and 139 of those are
edges wholly within half the band or wholly past twice the escalation on
one side (main: 6,336). Incompleteness that is left, not a defect.

**NOTE 3. Results that the whole at-rest door cannot re-certify, on main
as on this branch.** DEMONSTRATED.
`topo::validate_pseudomanifold(&union.body, union.contacts(), tol)`, the
call the PR's touch row makes
(`a_spheroid_meets_a_plane_wherever_a_sphere_does.rs:210`), refuses
`CensusUndecidable … "a curved face of one is within reach of the other"`
on unions that the boolean returns as built, whose containment and volume
my probe finds right:

- a spheroid and a half space 12ε or 20ε clear of it: 40 of 60 unions at
  each distance (all but the pole and the equator's point opposite the
  seam). The PR's row samples 40ε, where all 60 pass.
- a spheroid and a brick whose edge stands 20ε or 1000ε clear of the
  wall: 39 of 48 and 39 of 51.

Main gives the same on every one that I compared (40 and 78), so this is
not of this change. A ball has it at 12ε only (6 of 6 unions) and not for the
edge. The same class shows on head at 1e-6 and at 1.37e-12 (24 touches and 16
nicks at each; not compared with main there), on
other kinds (a lentil, a waisted body, a boss: 27 answers; the 9 of them
that I compared are main's too),
and at 1e-6 on rods as `CensusUnsupported { CellOfPair … }`: 9 answers on
both trees and **8 of the 154 rod answers that are new at that ε**. Those
8 are right by containment and volume; the whole door does not certify
them. It is file-worthy on its own, and the PR's row sits just outside
it.

**NOTE 4. Ten rod answers moved from an undecided reading to an invalid
result.** DEMONSTRATED.
Rods with rims 25 and 80 times as long as wide, the brick's face tilted
so that the tangent leaves it by ±0.4ε across the rim, `brick ∖ rod`: main `Escalated(… SectorSide …)`,
head `ResultInvalid { NotFinished { BoundaryCrossesItselfUndecided … } }`.
The same rows at rim 2 give that on main already (39 answers in the
family are `ResultInvalid` on both trees). Still a refusal; the PR body's
"Otherwise different: 0" counts classes, and by class it holds.

**NOTE 5. `Bend::length`'s module sentence.** BY-INSPECTION.
`crates/topo/src/boolean/point_touch.rs:39` calls the bound "twice the
disc's own bound `√(2rm) + m`"; the code is `2√(2rm) + m + 2·lean·m`
(`:256-257`), which is not twice that. The code's bound covers the cap by
my derivation; the sentence is loose, and predates the lean.

**NOTE 6. The body's counts and mine.** The body reports 206 of 576 rod
answers refused on main and built here, for rims 25, 40 and 80. My family
is a different draw (rims 1.25 to 80, six tilts and eight offsets on
three of them): at 1e-9, 322 of 2,664 went from refused to decided (258
built, 64 empty), every one at rim 25 or 80, none at rims up to 5.6, none
otherwise different. At 1e-6 a quarter of the family gives 154 of 664
(20 of them at rim 5.6), at 1.37e-12 11 of 664. The two agree in kind.

## The claims

"Ran" names what was executed against the real code; "read" means
by inspection only.

| # | Claim | Result | What I did |
|---|---|---|---|
| 1 | The exact rise is right, and readers ask only what it says | **held** | Ran `conic_bend_population` (40,000 drawn circles and ellipses per ε, ratios to 1:1000, spans 10⁻⁴ to a turn, 6,001+6,001 samples per edge) at 1e-9, 1e-6, 1.37e-12: of 13,568 / 10,524 / 15,569 tied sides, none lacks a sampled point past K·ε on its side, none stands more than 0.09ε on the other; of 4,976 / 8,004 / 3,398 `Tangent`, none has a sampled point out of the band (at 1.37e-12 after allowing the sampler its own rounding of absolute positions: the first run there flagged four edges 0.5% to 1.6% over ε, inside an ulp of a centre 500 from the origin). Derived `P(φ₀+φ) − P(φ₀) = d′ sin φ + d″ (1 − cos φ)` and the three bounds by hand. The reader (`Tie::read_down`) read only: NOTE 1. |
| 2 | No decided answer of main's changed, for any kind | **held** on what ran | Both trees built. The function: 120,000 draws, every difference is refused → decided (12,756 / 14,322 / 10,862), plain and boxed. Booleans: the table under "What I executed": 9,800 answers compared at 1e-9 and 1,328 at the other two tolerances, 1,239 refused → decided, none otherwise changed in class. Volumes of bodies built on both trees agree to the last printed digit. |
| 3 | The 206 new bodies are right | **held** for my 322 at 1e-9; at 1e-6, 8 of 154 do not pass the whole at-rest door (NOTE 3) | Each new answer: the result's containment at drawn points (near the vertex from 10⁻⁵ r outward and through the box) against the analytic solids; its volume against a midpoint integral of the rod without the kernel (tolerance 3·10⁻⁴ of the rod, so a coarse check); `validate_pseudomanifold`; the four operations' volumes summing. Includes the vertex at five places round the rim, the plane at eleven leans about the tangent, planes offset ±1 to ±20ε (12 new answers) and tilted ±0.4 to ±30ε across the rim (70). 0 wrong at 1e-9 and at 1.37e-12. |
| 4 | The tangent gap is exact; `Toward::cap` claims no more than is clear | gap **held**; cap **not settled by running** | Derived the support function, the touch point and the cap `(max(a, ac/h)²/h, e/h)`: read. Ran `touches`: 520 answers main refused now decide within ±0.9ε; every plane ≥ 12ε clear shares nothing and every built cut ≥ 12ε deep shares something; mutants `support_swap` and `sphere_at` go red on the PR's row. Mutants `cap_small` (the lesser semi-axis) and `nolean` (no lean) pass the PR's sweep row and change nothing in my probe (496 answers each): whether topo's lib row for the cap holds them I could not run. |
| 5 | `charged_radius` is under every radius the charge reads | **held** | Ran `charged_radius_is_under_every_radius_it_reads`: 30,000 drawn (radii, point, slope, reach), ratios to 100:1 and 0.05:2, the least principal radius sampled over the read stretch: 0 over. Mutants `own`, `oneside`, `step_small` go red on the PR's unit row. |
| 6 | `side_at`: an edge that comes back within the band is never read as off | **held** on what ran | Ran `side_at_beside_a_spheroid`: 32,000 points, sign never wrong, size never under the true distance (most over: 1.0007×). Ran `nicks`: 2,932 answers, edges from 1000ε clear to a millimetre deep, at three turns about the normal: 0 wrong in containment. `departure` itself read: its soundness rests on `cross()` finding every meeting, which the nicks exercise and do not prove. |
| 7 | No wrong body among spheroids | **held** on what ran | touches 3,006 built, nicks 1,467, cuts 912 (of those, 64 answers on a second cut), at 1e-9: containment and volume, 0 wrong. The only reds are NOTE 3's, which are the validator's and main's. |
| 8 | Every refusal typed and true, none panics | **held, with MINOR 5** | About 19,000 answers through the public door on head, every call under `catch_unwind`: 0 panics. Refusal kinds tallied per family; the ones that are not a reading's `Escalated`: `FallbackExtentUnsupported`, `CurvedBooleanUnsupported` (only on the seam, as the body says), `ResultInvalid` (NOTE 4), `ClassificationInvariant` (MINOR 5). |
| 9 | Boxes hold at every member | `Interval` **held**; `Dual` **not run** | Ran `conic_bend_boxes`: 20,000 boxes of ellipses per ε, each decided box (16,689 / 13,517 / 18,263) against six members: 0 bad. In the population the boxed answer never differs from the plain one where both decide. The PR's `…_builds_at_interval` rows pass. No `Dual` probe. |
| 10 | Nothing charges or pads float rounding | **held**, read only | Grep of every added source line for literals, `EPSILON`, `ulp`, `next_up`: none outside tests. (`1.12` in `charged_radius` is a geometric step, the arc over its chord, not a rounding pad.) |
| 11 | The tests can go red | **partly** | 17 mutants, table below. |

### Mutants

All are in `review/probe-spheroid-planes/mutants.patch`, switched at run time
by `REVIEW_MUT`, so one build holds them all and an unset variable is the
PR's code. "unit" is the two geom-brep rows the PR adds; "sweep" the PR's
suite named.

| Mutant | What it breaks | Result |
|---|---|---|
| `noslid_along` | `along` without the slide of an ellipse's centre of bend | red (unit) |
| `along_zero` | `along = 0` | red (unit); sweep tangent suite green |
| `turn_nomin` | the span not capped at a half turn | red (unit) |
| `flip` | sides exchanged | **green in geom-brep (177)** and on the new long-rim row; red on one sweep row that main had (MINOR 2, 3) |
| `tangent_along` | `Tangent` read at `along` | **green** everywhere I ran (MINOR 2) |
| `along_reach` | side charged at `reach` | **green** everywhere I ran; near-equivalent (MINOR 2) |
| `own` | the wall's radius at the point alone | red (unit); nick rows green |
| `oneside` | only the inner end of the read stretch | red (unit); nick rows green |
| `step_small` | the stretch 0.5× and not 1.12× | red (unit); nick rows green |
| `charged_plain` | the charge reads the any-slope radius | red (`a_brick_whose_edge_nicks_the_wall_builds`) |
| `no_sph_departure` | no departure off a spheroid | red (same row) |
| `nick_both` | the two above together | red (both nick rows) |
| `support_swap` | `a` and `c` exchanged in the support function | red (touch row) |
| `sphere_at` | the touch point along the normal from the centre | red (touch row) |
| `cap_small` | the cap from the lesser semi-axis | **green** (touch row; my probe unchanged) |
| `nolean` | the cap without its lean | **green** (touch row; my probe unchanged) |
| `neg_touch` | a plane past the wall taken for a touch | **green** on the touch row; wrong bodies (MINOR 1) |

## Spec deviations

Reported by the PR:

- A plane touching on the seam, a second cut of several pieces of one
  spheroid, a curved partner: still refused. Confirmed where I met them
  (`CurvedBooleanUnsupported { kind: Spheroid }` only for the touch
  direction on the seam; my second cuts of a body of one piece build).
- Reds at 1e-6 that main has: see below, one checked on head only.

Not reported by the PR:

- Shallow caps and shallow nicks that a ball builds and a spheroid
  refuses (MINOR 4), against the title.
- `conic_bend_side` keeps an `extent` parameter it no longer reads for a
  conic (Style 2), where `DESIGN-FORK-LOG` records the function "without
  `extent`" as agreed.
- `[loud-failure]` asks a refusal to name its cause: `ClassificationInvariant`
  on a new route (MINOR 5) and `Sphere(AgainstPlane)` said of a spheroid
  (MINOR 4) name something else.

## Rubric

| | Score | Evidence |
|---|---|---|
| Idiom and structure | 4 | The rise is one closed form in one constructor (`ConicBend::of`), read in one place; the spheroid's charge is one type (`BesideSpheroid`). Against: two parallel lever enums each with a `Spheroid` arm, a parameter left dead, tuples with an `Option` for the lean (Style 2, 4, 6, 7). |
| Test quality | 3 | Rows at three tolerances, ratios 1:100 to 100:1, volumes against closed forms, and the unit rows kill six of my mutants. Against: five mutants green, one of them building wrong bodies; the side is held nowhere in geom-brep; the touch row reads no plane past the wall (MINOR 1, 2, 3). |
| Honesty of docs and comments | 3 | The body opens with what changes for every body and measures it; my two-tree runs reproduce it in kind. Against: the title's parity is not true of shallow caps, a row's doc promises a case it does not ask, three docs still argue from the removed witness (MINOR 4, 6; Style 1, 8). |

## Style

Questions of `docs/prompts/reviewer-style-lane.md` exercised: **Q1**
(one thing said twice), **Q2** (types that say what they hold), **Q3**
(tests that state what they hold), **Q4** (docs true of the code), **Q5**
(a test at the layer of the rule), **Q6** (claims with a register), **Q7**
(dead or misused parts), **Q8** (names). The ones that matter most are
marked ★. Each is the class, with the instances I saw.

1. ★ **Q4. Docs that argue from the old witness.**
   `crates/geom-brep/src/conic_bend.rs:94`,
   `crates/geom-brep/src/extent.rs:730`,
   `crates/topo/src/bound_side.rs:103`. Each says the extent is taken from
   below because a point at that arc length must lie on the edge, which
   was the old rule's lever. The new rule reads the edge's farthest point
   in closed form and no point at the extent. The reason a reader is
   given for "from below" is therefore no longer a reason in this
   function. Confidence: sure.

2. ★ **Q7. A parameter the function no longer reads for its main case.**
   `crates/geom-brep/src/conic_bend.rs:293-299`: `conic_bend_side` takes
   `extent: T` and, for `BendBounds::Planar`, never uses it; it is quoted
   only in the margin of a spline's or a spiric section's refusal. The
   caller (`crates/topo/src/bound_side.rs:1292`) still computes and
   passes it. The fork log records the function "without `extent`" as the
   agreed shape. Confidence: sure.

3. ★ **Q5. The rule's test is not at the rule's layer.**
   `crates/geom-brep/src/conic_bend.rs:415`: the only new geom-brep row
   tests `ConicBend::of`'s bounds; the decision `conic_bend_side` makes
   from them (which side, when `Tangent`, what it charges where) is held
   only from sweep and, unverified by me, topo's lib. Three mutants of
   the decision pass every geom-brep test (MINOR 2). Confidence: sure.

4. **Q1. Two enums carry the same spheroid lever.**
   `crates/topo/src/bound_side.rs:524-534` (`ChargeLever::Spheroid`) and
   `crates/topo/src/boolean/sectors.rs:1294-1298`
   (`PierceLever::Spheroid`), with `:1328` mapping one to the other arm by
   arm. The PR adds the same variant to both and a third match on it at
   `bound_side.rs:1329`. A kind added next is added in three places.
   Confidence: likely.

5. **Q1. The sphere-or-spheroid match is written twice.**
   `crates/topo/src/census/point.rs:232` (`Surface::toward`) and the
   `on_plane` closure at `crates/topo/src/boolean/point_touch.rs:148`
   both take a surface apart into a ball's centre, radius and lean. The
   image sphere's radius is also spelled two ways in one file:
   `radii.least()` at `point.rs:349` and `ToSphere::of(frame,
   radii).sphere()` at `:224`. Confidence: likely.

6. **Q2. A pair with an optional lean, and a tuple with two meanings.**
   `crates/topo/src/census/point.rs:364`: `Toward::cap` returns `(T,
   Option<T>)`, a radius and a lean that is `None` for a sphere;
   `crates/topo/src/boolean/point_touch.rs:174` and `:199` then build
   `Bend::Ball((center, radius, lean), arm)`, where the middle field is a
   sphere's radius at one site and a cap's bound `max(a, ac/h)²/h` at the
   other. A reader of `Bend::Ball` cannot tell which from the type.
   Confidence: sure.

7. **Q7. A helper about a radius is handed a ratio.**
   `crates/topo/src/boolean/point_touch.rs:256`: `above(center, lean)`
   reuses the closure of `crates/topo/src/boolean/mod.rs:9541`, which
   bounds a sphere's *radius* over the session box and whose comment
   speaks of a radius. The lean is dimensionless. The arithmetic is the
   same upper bound of a boxed scalar, so nothing is wrong today; the
   name and comment say something else. Confidence: likely.

8. ★ **Q3. A row's doc promises cases that the row does not ask.**
   `crates/sweep/tests/a_spheroid_meets_a_plane_wherever_a_sphere_does.rs:166-170`
   against `:182`: "one decidedly past it takes a cap off" has no offset
   past the wall, and "decidedly short … stands clear" has only 40ε, which
   steps over the 12ε to 20ε where the very assertion at `:210-211` fails
   on main and here (NOTE 3). Confidence: sure.

9. **Q3. An absolute slack in a row about an exact bound.**
   `crates/geom-brep/src/conic_bend.rs:446`: `there <= along + 2e-3` on
   radii from millimetres up: at a radius of 1 mm the slack is twice the
   radius and the assertion holds nothing. The neighbouring assertions
   are relative. Confidence: likely.

10. **Q3. A sampling that got thinner without a word.**
    `crates/geom-brep/src/curvature_arm.rs:505-506`: the latitudes the
    spheroid radius row walks went from 6,000 at every 37th to 1,500 at
    every 15th in this change. The row still kills my three mutants of
    `charged_radius`. Confidence: likely (on the diff as I read it).

11. **Q3/Q6. The row for the long rim holds less than the body says of
    it.** `crates/sweep/tests/a_plane_holding_a_conic_tangent_at_a_vertex.rs:370-377`:
    two identities between the kernel's own volumes. The body's "measure
    what integrating the rod without the kernel gives" was a one-off
    measurement with no register in the tree. Confidence: sure.

12. **Q6. The body's old-against-new table has no register.** The "What
    changes, on drawn edges" table compares a function this PR deletes:
    nothing in the tree can reproduce it. (My two-tree dump under
    `review/probe-spheroid-planes/` is one reproduction.) Confidence: sure.

13. **Q1. `BendBounds::Planar` literals written by hand in tests.**
    `crates/topo/src/boolean/sector_overlap_rows.rs:39`,
    `crates/topo/src/boolean/offer_rows.rs:569`,
    `crates/topo/src/boolean/sectors.rs:5295` and `:6886` each fill
    `reach`, `rise`, `along` themselves where `ConicBend::of` is the one
    place that knows how they relate. A literal that is not a conic's
    bounds tests a reading of something no edge has. Confidence: likely
    (I read them; I could not run them).

14. **Q8. A decision named for a sphere, said of a spheroid.** The
    refusals of MINOR 4 read `Sphere(AgainstPlane)`. Confidence: sure.

15. **Q4. Module and type docs of `conic_bend.rs` still speak of a
    bound along the carrier.** `crates/geom-brep/src/conic_bend.rs:45-62`
    and `:134`: the header of `BendBounds` and "no curvature bound of
    its…" read as if `Planar` were still a bound on curvature; it is now
    three lengths of the edge itself. `:271-273` does say why the least
    curvature would not do. Confidence: unsure (partly a matter of
    reading).

## What I executed, and what I did not

Executed, all against real code built from the two trees (head with the
mutant switches compiled in and unset; base `dd113ab36e` in its own
worktree and target directory):

- geom-brep probe (`crates/geom-brep/tests/review_probe.rs`):
  `conic_bend_population` and `conic_bend_boxes` at 1e-9, 1e-6, 1.37e-12 on
  head; the population on base at all three, and the per-draw answers
  compared; `charged_radius_is_under_every_radius_it_reads` and
  `side_at_beside_a_spheroid` on head at 1e-9.
- sweep probe (`crates/sweep/tests/review_probe.rs`), through `topo::union`,
  `subtract`, `intersect` only: the table below; a ball as control for
  `touches` and `nicks` on head.
- The PR's own rows (`crates/sweep/tests/review_probe_rows.rs` includes the
  three suites): all 25 pass on head at 1e-9 (5 tangent rows; 20 spheroid
  rows in 11 min). The two geom-brep unit rows pass at all three
  tolerances; the 177 geom-brep lib tests matching `conic` or `bend` pass
  at 1e-9.
- 17 mutants as tabled, and the population probe under four of them.
- `no_certified_miss_on_a_graze` (geom-brep) on head: green at 1e-9, red
  at 1e-6 at `crates/geom/src/surfaces/radius.rs:249`, as the body says.
  Not run on main: the files it goes through are not in the diff.

Answers through the public boolean (one answer is one operation on one
case; "compared" is on both trees; a fraction is the share of the family
that ran):

| Family | ε | Head | Compared with main | Refused → decided | Otherwise changed |
|---|---|---|---|---|---|
| `rods`: a rod cut aslant, rims 1.25 to 80, against a brick's face through the rim's tangent | 1e-9 | 2,664 (all) | 2,664 | 322 | 0 |
| | 1e-6 | 664 (¼) | 664 | 154 | 0 |
| | 1.37e-12 | 664 (¼) | 664 | 11 | 0 |
| `touches`: a spheroid, ten radii, a half space from 10⁵ε clear to 10⁵ε past, twelve directions | 1e-9 | 5,040 (½) | 2,520 | 520, all within ±0.9ε | 0 |
| | 1e-6, 1.37e-12 | 1,008 each (⅙) | not compared | | |
| `nicks`: a brick's edge from 1000ε clear to a millimetre deep, three turns | 1e-9 | 2,932 (⅓) | 2,932 | 232 | 0 |
| | 1e-6, 1.37e-12 | 584 each (⅑) | not compared | | |
| `cuts`: half spaces and a second cut across a spheroid, at rest and moved | 1e-9 | 912 (⅓) | 912 | 0 | 0 |
| `kinds_of_body`: every conic edge's vertex of cylinders, cones, rings, balls, lentils and others, a brick's face through its tangent at eleven leans | 1e-9 | 2,316 (11 of 21 kinds) | 772 | 0 | 0 |

"Otherwise changed" is by class (built, empty, refused, failed a check);
among refusals the kind changed in 30 rod answers at 1e-9 (NOTE 4 and
its like) and 12 touches (MINOR 5 and the seam's
`CurvedBooleanUnsupported`). Twelve `cuts` cases could not be placed by
my probe (its own move of the body was refused) on both trees.


Not executed:

- **Topo's lib tests, at all** (the build is past my disk limit). So: the
  three topo reds at 1e-6 that the body names were not checked on either
  tree; the topo rows for `sectors.rs`, `point.rs`'s cap, `point_touch`
  and `bound_side` were neither run nor mutated. Every "green" in the
  mutant table is green on geom-brep's lib and the sweep suites only.
- The PR's sweep rows at 1e-6 and 1.37e-12, and the fast sets, clippy,
  fmt and the doc gate: the body's word is taken.
- `Dual` (claim 9).
- Claim 10 and the derivations of claim 4 were read and not run.
- The whole of `kinds_of_body` on head (stopped after 11 kinds), and
  the shares of each family that the table does not list.

Cut short by limits: the shared build slot (width 1) cost between ten
minutes and three hours per build, so I built five times on head and
twice on base and put every mutant behind one run-time switch.
That is why the families are thinned, why `kinds_of_body` stopped at 11
kinds on head, and why only `rods` was compared with main at the two
other tolerances.

## On this branch

- `crates/geom-brep/tests/review_probe.rs`, `crates/sweep/tests/review_probe.rs`,
  `crates/sweep/tests/review_probe_rows.rs`, and a `[[test]]` entry for each
  in the two `Cargo.toml` files (the aggregated `all` target's
  `every_suite_file_is_aggregated` guard would object to them: they are
  probes, not suite files).
- `review/probe-spheroid-planes/mutants.patch`: the mutants, as a patch over
  the PR's head. The source files themselves are as the PR has them.
- `review/probe-spheroid-planes/`: the outputs (`*.tsv.gz`: one line per
  answer, `case, operation, class, detail`; `B` built, `E` empty, `R`
  refused, `W` failed a check, `U` the probe could not place the case),
  the tallies and the logs of the mutant runs.
