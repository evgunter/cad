(review of 10404)

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. Five MINORs: one test hole and four statements that are wrong or too narrow. Reviewed head `45af4ed592`, against merge base `d5dadc670a`.
The verdict does not rest on a gate run yet. `gate ok` is green on this head, but every test, lint, interval and demo job under it reads `skipped`, and the body's Verification section is empty. Read a real run before merging.

Reviewer rows are on `lathe/review-10404`, in `crates/sweep/tests/review_leaning_extrusion_probes.rs` (4 rows, 2 s, green on the head).

## The claims

| # | Result |
|---|---|
| 1 right solid | Holds at 1e-9 and 1e-6 on everything I ran. At 1e-12 the bodies hold too, but some do not come back from STEP (NOTE 1) |
| 2 refusals | Right and typed. Two sentences read badly (MINOR 5, NOTE 2) |
| 3 nothing else assumed the normal | No code reader found. Stale prose found (Style) |
| 4 the disclosed gap | Two gaps under one name, and the stated range is too narrow (MINOR 1, 2). No gate of extrude's own: I agree, for the first of the two |
| 5 straight extrusions unchanged | Results bit-identical at all five scalars. One decision is gone, as disclosed (NOTE 3) |
| 6 tests can go red | All but one property (MINOR 3) |
| 7 loft caps | The pins hold. The row overstates one and is misnamed (MINOR 4, NOTE 4) |

## MINOR

**1. The census gap is two different gaps, and only one is the restfront row's.** *Sure.*
The body and the row say the census refuses because the walls stand within the tolerance of each other. That is true of the square. It is not true of an L.
- Reproduction: `(0,0) (1,0) (1,.3) (.3,.3) (.3,1) (0,1)` on `xy` along `(100·cos .05, 100·sin .05, 0.0079432)`, at ε = 1e-9.
- The non-adjacent walls stand over 2e-5 m apart, more than 2000 `Kε`. The volume is right to rounding.
- `validate_pseudomanifold` still refuses with one finding, `CensusEscalated` at `CensusRead::EdgesParallel`, margin 2.2e-9. STEP import of its own export refuses `TierInvalid` for the same reason, and so does the census over its union or cut with a brick.
- Cause, traced: the census places a rim's crossing of a wall at a grazing angle, and that placement's own span (2.2e-9 long) is then read against the wall's struts (`span_clear_as`, under `sweep_edge_face`). That matches the open row `work/censusread/the-census-pierce-refuses-a-grazing-edge-within-its-placement-span-of-the-boundary.md`.
- Why it matters: this body is correct. If the restfront row lands as it proposes, with the census in the finish, `extrude` would start refusing correct bodies like this one. The 15 "escalation" witnesses need sorting between the two rows. I did not sort those 15.

**2. The range given for the refusals is too narrow.** *Sure.*
The body says all 22 run "at least ten times the profile's scale … at a height of at most 1000ε", and the row repeats it. It is true of that sample and reads as a bound. Outside it, each finished by `extrude` and refused by the census (ε = 1e-9):

| Profile | Run along the plane | Height |
|---|---|---|
| unit square, heading 0.6435 | 3 | 22ε |
| 1 × 0.01 rectangle, heading 0.3 | 0.3 | 88ε |
| 1 × 0.001 rectangle, heading 2.2 | 30 | 22 500ε |
| unit L (gap 2 above), heading 0.05 | 100 | 7.9e6ε (7.9 mm) |
| unit L, heading 0.05 | 900 | 0.71 m, a slope of 1 in 1260 |

The least extreme true near-contact I found is the 1 × 0.01 one. My grids were coarse, so these are witnesses and not limits.

**3. No row pins which vertex a closed corner is named by, and the hone row says one does.** *Sure.*
`a_lean_that_closes_a_corner_refuses_at_its_join` closes vertex 0, which the sweep visits first in both directions. I made `sweep_loop` report the swept index `j` in place of `canonical_vertex`: all of the PR's rows in the files I ran stayed green. The hone row says the lost row was "the CANONICAL INDEX in both extrusion directions" and offers this row as reaching it.
`a_closed_corner_past_the_first_is_named_canonically_on_both_sides` (mine) closes vertex 1 and goes red under that fault on the reversed side.

**4. The loft row claims more than its test covers.** *Sure.*
It says the caps are bit-identical "from any start vertex and in either sense … on an irregular pentagon over tilted stations too". The pentagon row writes corners 0, 1 and 3 in one sense only. The claim is true: my row runs all five corners in both senses on stations turned about two axes. Adopt it or narrow the sentence.

**5. The in-band lean's refusal is ungrammatical.** *Sure.*
A square with a round hole along `(3ε, 0, 1)` prints: "whether the extrusion leans off the sketch plane's normal, which a profile that holds an arc does not take is undecided: margin …". The clause has no closing comma, and "does not take" has no clear object. The unit test pins the text.

## NOTE

1. **At ε = 1e-12, 8 of 393 random leaning prisms export and then refuse on import** (`MissInBand`, misses of 1.1e-12 to 2.5e-12). All lean at least 11 times their height, with coordinates of tens of metres or more. The bodies themselves validate. None did this at 1e-9 or 1e-6. *Sure* of the numbers. *Unsure* whether straight prisms of that size do it too; I did not run them.
2. **A very shallow lean can refuse with "faces are not merged".** The unit square along `(1, 0, 11ε)` gives `NotFinished`: "whether two faces either side of an edge are one face is undecided (margin 7.8e-9 …)". Typed, but nothing tells the user that the vector is nearly in the plane. *Sure.*
3. **Straight `Vector` extrusions of lines ask one decision fewer.** 72 of 384 `Probe` cases lose exactly the one `extrusion_obliquity` sample; every other count and all 384 results are identical. *Sure.* I did not check whether a k-lint baseline counts that sample.
4. **The loft row's question looks already answered.** The README says a cap is its station's frame, "that first axis" included, and the row itself calls the turned `u_ref` that rule and no rounding. Its title still says a Newell plane is summed from the start vertex, which the new text says no longer happens. *Likely* that it should close, or be re-titled and re-ranked.
5. **"`Sym<Interval>` builds over a boxed rise at a real lean" depends on the profile.** A holed five-sided profile on a plane turned about x and then y, along `(0.7, -0.4, [0.95, 1.05])`, refuses `SliverJoin` (rung `Sign`) at a corner that every member builds. On `xy` it builds. A unit square builds on all three planes I tried, from ±5% down. So the boxfinish row's "a profile of lines … builds" needs "where the widths still decide its corners". Loud, and no wrong answer. *Sure.*
6. **Nothing I ran pins the top cap's origin at a real lean.** Moving it straight up the normal instead of along the vector left every completed row green. The plane is the same set, but the README fixes that origin. *Likely*: my run of `a_sweep_keeps_the_frame_it_is_handed` stopped at a slow row, so its later rows did not run under this fault.

## What the programs showed

**Random prisms** (own program, release). 2 788 built at 1e-9, 393 at 1e-6 and 393 at 1e-12. Concave outlines, up to two holes, collinear stations, both windings, planes turned about three axes, both signs, lean/rise from 1e-9 to 100. Each was checked for:
- volume, surface area, every vertex, both cap planes, and every wall holding the vector;
- a watertight mesh with the right signed volume;
- tiers 2, 3 and 3′, and STEP out and in with volume.

Worst volume error 8e-13 of the body's scale. The only failures are NOTE 1's.

**Operations** on five leaning prisms (a square four ways, one downward and one leaning about 77°; an L):
- Every single strut and rim filleted and chamfered. On the four squares, all of them and all twelve edges together build. On the L, bottom and top rims 2 and 3 at the reflex corner refuse, and so do all edges together, each with a sentence that names a recourse. I did not compare with a straight L.
- Closed shells match the closed form to 3e-15 on the squares. Shells opened at a cap and at a wall build.
- Union, cut and meet with three other prisms each: the volume identities hold to 1.3e-15.
- Every result meshes, round-trips through STEP and passes the census.

**Scalars.** `Dual`: value bits equal `f64`'s, and tangents agree with centred differences to 4e-9 over all four inputs, a zero lean included. `Sym<Interval>`: where it builds, no member of 64 fell outside, in any stored datum read. Bare `Interval` refuses a macroscopic box, loudly, as it did.

**Merge base.** 384 straight cases per scalar (four profiles, three planes, both doors, both sides, depths down to 0.5ε, NaN, negative) at `f64`, `Probe`, `Dual`, `Interval` and `Sym<Interval>`: the same body or refusal, by a hash of its whole debug text.

**Walls inside the band.** The body's own `(60, 80, 3e-8)` square meshes, and booleans that miss it build. Booleans that cut it refuse typed. I found no wrong result from one.

**Scope.** For a Rust caller this does the job: any lean, no new knob, and the arc refusal says what to do instead. It does not reach the GUI or Python; the body says so and a P0 row is dispatched. That row already holds the one consumer I would have flagged, `swept_tangent` in `coincide.rs`.

## Planted faults

| Fault | PR rows that went red |
|---|---|
| tilt dropped, or its sign flipped | prism, band, closing corner, post, and several vector-slab rows |
| lean divided by the signed normal component | prism, closing corner, two vector-slab rows |
| obliquity always asked | the same as the first, less one or two slab rows |
| kinds read from the outer loop only | `an_arc_in_any_loop…` alone |
| kinds never read | band, arc, `the_direction_gates_refuse…` |
| strut length taken as the rise | prism, closing corner, post, five slab rows |
| **swept index in place of canonical** | **none** (MINOR 3) |
| top cap's origin not carried sideways | none (NOTE 6) |
| loft's top cap at its ring's mean | the new pentagon row; also `a_lofts_caps_over_a_section_box…`, so "only the new pentagon row fails" is true of its file and not of the suite |

The STEP row and `UNCANCELLED`/`FAR` as constants were not mutated.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8. The two that matter most are first.

1. **(Q4, class) Prose that still says the gates bound every extrusion's tilt by `1/K`.** *Sure.* The PR fixed the header of `fillet_h6_cap_rim.rs` and left its siblings:
   - `fillet_h6_cap_rim.rs:305`, on a square: "the WORST tilt any admitted extrusion can give the walls is 1/K". The far-lean rows just below it contradict it. Also the doc of `print_the_arm_at_a_small_k`.
   - `review_fillet_h6_r2_probes.rs:4`, `:56` and the doc of `the_cap_rim_smooth_arm_is_reachable_at_small_k`: "worst admitted", on line legs.
   - `review_blend_k_rk_probes.rs:26`: the gate refuses a vector one ulp past ε, on a rectangle.
   - `extrude.rs:442` (`SliverRim`): two suites "pin the worst admitted tilt".
   - `bitdump.rs:528`: names `Obliquity` as the `Vector` door, over a square.

   The body's sweep searched "1/K" and "oblique", so it should have met most of these. I would look next at any row with "admitted" in its name.
2. **(Q4) Lily wall 3's comment** (`demos/tour/src/lily.rs:2286`) says an extrusion along anything but the normal "is deferred past M2". That is now true only of arcs, and Ev has decided the arc case. The body mentions the probe and not its comment. *Sure.*
3. **(Q3) `a_vector_slabs_walls_hold_the_vector…` got weaker.** `u_ref` must now run along *one of the loop's* segments, where the wall knows its own (`SideWall::segments`). A wall charted along a neighbour's edge would pass this line; other lines probably catch it. *Likely.*
4. **(Q3) `FAR = 0.26` and `UNCANCELLED = 1.9` sit 4% above the measured 0.249 and 1.82.** Nothing derives them, so an unrelated rounding change can turn the row red with no fault behind it. *Unsure* whether that is wanted here.
5. **(Q2) The door's doc now carries a defect report.** `Extrusion::Vector` explains the lean, two refusals, a *Not yet* and a tracker path in one paragraph. The rule that a reader needs, which profiles lean, comes second. *Likely.*
6. **(Q1) "Lines lean, arcs do not" is stated in full in five places:** the module header, `Extrusion::Vector`, `ObliqueExtrusion`, `lib.rs` and the README table. The arc build has to edit them all, and item 1 shows how that goes. *Likely.*
7. **(Q7) `sweeps_planes_alone` is a list of kinds at the gate.** Ev's PR 10337 decision removes it, so it is short-lived. Its name says what is swept, and the caller asks whether the lean matters. *Taste.*
8. **(Q5) `hollow_bodies_round_trip.rs` now holds a body with no cavity**, and its shared helper had to learn `voids > 0`. The header admits it. It would sit better in `roundtrip.rs`. *Taste.*
9. **(Q2) Unwrapped lines left by the edit** in `fillet_h6_cap_rim.rs`: the header ("all-line profile leans as far…") and the doc of `the_direction_gates_refuse_before_the_arm`. *Sure, trivial.*
10. **(Q6) Each disclosed deviation has a row.** The missing one is MINOR 1's: the correct bodies the census refuses need a line on the `censusread` row. *Sure.*

## Not done

No existing suite was run whole. The planted-fault runs covered `a_profile_of_lines…`, `fillet_h6_cap_rim`, `loft_v_is…`, `extrude_acceptance`, `review_m2_pr4` and `run_walls_built` in full, and part of `a_sweep_keeps_the_frame…`. Demos, Python and the viewer were read and not run. The operations ran at 1e-9 alone.
