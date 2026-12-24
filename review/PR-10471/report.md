# Review of PR 10471, "A turned part with a fillet beside a taper, or two arcs in a row, comes back from STEP", at `a0884d0cb`

**Verdict: NOT-MERGEABLE-AS-IS.** 3 MAJOR, 4 MINOR, 6 NOTE, 6 style.

What it newly builds is right: several hundred results at each ε that `main`
refused (580 to 860), each at its closed form and passing tier 3. But it stops
building some Booleans that `main` built (MAJOR 1), it places the circle of
two nested tori far off both of them (MAJOR 2), and two `editor-core` tests
fail because of it (MAJOR 3). It also conflicts with `main` now.

"Base" is the merge base, `fdb51ca24`. Each side was built in its own target
directory, and I checked that the base binaries lack this PR's symbols.

## MAJOR

**1. Faces well apart, whose whole carriers all but touch, built on `main`
and now refuse.** `crates/topo/src/boolean/glue.rs:485-494`,
`crates/topo/src/boolean/mod.rs:10737-10741`. DEMONSTRATED, sure.
The glue door now asks `coaxial_tangent` about the three new pairs wherever
their face boxes overlap. An undecided answer is the operation's refusal,
whether or not either face reaches the circle. Two examples:

- the lower part of a ball, ending at 0.9 of the circle's height, and a cone
  frustum starting at 1.2 of it;
- the lower half of one ring and the upper half of a ring above it.

With the carriers 3 or 9 ε from touching, or their axes 3 ε apart, all six
results (`A∪B`, `B∪A`, `A∩B`, `B∩A`, `A−B`, `B−A`) build at their closed
forms on the base and refuse `Escalated` here. That is 48 results of 408 in
one run, the same 48 at ε 1e-9, 1e-6 and 1e-12, and 42 of 408 in the run with
axes apart. At 0, 0.5, 11 and 1000 ε both sides build.

`main` already refuses sphere × torus this way, and `distinct`'s doc states
the rule, so the mechanism is not new. What is new is that it takes away
builds. The body says "On main, every pose below refused" and does not list
this pose, and no test here holds it.

**2. The circle given for two nested tori can lie far off both.**
`crates/geom-brep/src/pair_section/torus.rs`, `tori_tangent_parallel`.
DEMONSTRATED, sure. The contact is `CirclesAt::foot`, the radical foot, which
divides by the distance between the tube centres. For an inside touch that
distance is `|r₁ − r₂|`, so a miss of `m` moves the circle about
`m·r / |r₁ − r₂|` off both walls. With a tube of 0.5 and a miss of 0.5 ε,
which reads as touching:

| tubes differ by | circle off the walls |
|---|---|
| 0.1 | 2 to 2.5 ε |
| 0.01 | 25 ε |
| 1e-3 | 250 ε |
| 1e-6 | 250,000 ε (0.25 mm at ε 1e-9) |

So `coaxial_tangent`'s promise, that the two "meet on the circle", fails for a
pair a fraction of ε off. Sphere × torus uses the same foot but is well
conditioned, since there the distance is at least `R > r`.

Import shows it. I took the PR's "two arcs that turn one way" with radii 0.4
and 0.4 − g, and moved one tube radius in the exported text:

| radii | moved by | result |
|---|---|---|
| 0.4, 0.2 | 0.5 ε | refused for one torus, imported for the other |
| 0.4, 0.38 | 0.05 ε | refused for one torus, imported for the other |
| 0.4, 0.39 | 0.05 ε | refused, "miss each other by" 2 ε |
| 0.4, 0.398 | 0.05 ε | refused, 10 ε |
| 0.4, 0.398 | 0.2 ε | refused as past the band: "import with ε_in ≥ 3.98e-8" |

The file is 0.05 to 0.2 ε out, and the refusal blames it for 40 to 200 times
that. The controls (the taper's fillet, and arcs turning against each other)
import at every offset up to 0.9 ε. I found no wrong body from it: nested tori
with one ending on the circle either build at the closed form or refuse.

**3. Two `editor-core` tests fail because this PR builds what they pin as
refused.** Hosted closure run 51559633973, sure (I read the run and did not
repeat it):

- `coincidence_door::the_curved_stage6_scenes_refuse_at_their_unions`
  (`crates/editor-core/tests/coincidence_door.rs:3359`);
- `intent_s6_c_trace::a_cone_drawn_on_a_sphere_runs_tangent_to_it_along_its_rim`
  (`crates/editor-core/tests/intent_s6_c_trace.rs:745`).

Both assert that a cone tangent to a sphere refuses its union. It now builds.
The first test's own doc says what is owed: "Red once a union passes: that
scene then joins the registry and its rows are pinned like the others." The
body does not mention either test, and `closure` is outside `gate ok`.

## MINOR

**1. A tracker row now says something false.**
`work/germ/coaxial-unions-with-a-torus-or-a-sphere-and-a-tangent-cone-refuse.md`,
last section, dated 2026-12-24. BY-INSPECTION, sure. It says that the cone
tangent to a sphere "still refuses `CurvedPierceUnsupported`". This PR builds
that union at `f64`, and neither the row nor the body says so.

**2. "The other nappe is clear of it" is false within ε for a small ball in a
nearly flat cone.** `crates/geom-brep/src/pair_section.rs`, the promise on
`coaxial_tangent`. DEMONSTRATED, sure. The gap to the other nappe is
`c(1 − sin α)`. At ε 1e-6 a cone of half-angle 87.5° and a ball centred about
8 mm from its apex answer a circle while the other nappe stands 7.5 ε away or
less. The torus arm decides its second nappe, and this arm does not. No body I
built is wrong for it (about 380 results at each ε in cones 3e-4 to 0.1 rad from flat, all at
their closed form or refused), since a face stands on one nappe.

**3. Two tori can answer differently by operand order.**
`pair_section/torus.rs`, `coaxial_tubes`. DEMONSTRATED, sure. In about 0.3% of
my torus pairs, one order gives the circle and the other escalates (43 poses
at ε 1e-9). They sit at the edge of the band. The file's own rule for the
other pairs is one kind of answer in both orders.

**4. A cone × torus circle is lost where the torus is in band of the other
nappe.** `pair_section/cone_torus.rs`, `coaxial_touches`. DEMONSTRATED at the
function, likely in import. `coaxial_tangent_circles` claims nothing about the
rest of the section, but it escalates on the other nappe's reading, so an edge
whose own circle is decided would refuse to import.

## NOTE

1. **The two routes agree.** Over 40,000 poses at 1e-9 and 1e-6 the section on
   the value and the tangency reading never gave opposite answers. They call
   the same section reader with a lever twice as long on one side, so within
   about 1e-8 of a flat or needle cone one escalates and the other answers.
2. **`cone_torus::coaxial_touches` passes on `RoutesToGeneralRung`**, where the
   cone × sphere arm turns it into "no circle". At the glue door that would be
   `TangencyUnsupported`. I could not produce it in 60,000 poses.
3. **`face_run` on a cone is right** where I could reach it, by its unit test
   and by a mutant without the stretch, which that test catches. It reads the
   face's farthest support, as the cylinder arm does. I tried a cone face cut
   on a slant near the circle, and base and head both refuse earlier.
4. **The parting radius is right**, inside and outside, against closed forms,
   and its only readers are the glue door's guards. The old formula turns the
   geometry test red.
5. **Import picks the right circle of two.** The gap check after it can refuse
   a wrong pick but cannot accept one.
6. **A few typed refusals changed kind** (`CurvedPierceEscalated` to
   `Escalated`, `CurvedPairUnsupported` to `Escalated`, or to `Join` for a
   nested ring ending on the circle). All were refusals on the base.

## The hosted run and the gate

`gate ok` is red on this head, and `closure` too.

- **`closure`**: MAJOR 3, and a cost bar in `editor-core` that I did not trace.
- **Slow set**: 217 of 218 pass. The failure,
  `offer_rows::every_withdrawn_tolerance_stays_withdrawn`, has the same message
  as a red already filed on `main` (`work/green/`). Not this PR's.
- **Kernel tests**: every test passes at all three ε. The job is red on two
  cost bars, `blend::build::tests::a_try_builds_exactly_where_the_door_does`
  (3.2 s against 1.0) and
  `crossing_review_a::a_spline_barely_dipping_through_a_cylinder…` (0.264 s
  against 0.25). Neither looks related; I did not time them on the base.

GitHub reports the branch as conflicting with `main`, so the gate has to run
again after a merge.

## Claims, one by one

| Claim | Result |
|---|---|
| 1. `coaxial_tangent`'s promise | Fails for nested tori (MAJOR 2) and within ε for flat cones (MINOR 2). Holds in 60,000 other poses at each ε |
| 2. No Boolean `main` built changes; new ones are right | First half fails (MAJOR 1). Second half holds |
| 3. `face_run` | Holds as far as I could reach (NOTE 3) |
| 4. `coaxial_tangent_circles`, read by import alone | Only import reads it, and the pick is safe. The circles are not always on the surfaces (MAJOR 2) |
| 5. Refusals that stay are refusals on `main`, typed and true | Typed and on `main`: yes. True: not import's distance for nested tori |
| 6. Built on the section classifiers | Reasonable. One private reading serves both functions, so they cannot drift |
| 7. "Done when" met, rest filed | Met. MAJOR 1 is not filed, and a `germ` row is stale |
| 8. The value route agrees | Holds (NOTE 1) |
| 9. The 1e-6 and 1e-12 runs still hold | Yes: 21 kiss tests, the import tests and the geometry tests pass at all three ε on this head |

## Deviations from what the body says

- Silent: MAJOR 1, MAJOR 3, and the `germ` row.
- Reported: rings on or in cones still refuse, and
  `a-swept-pipes-bend-refuses-to-re-import-where-it-leaves-tangent.md` keeps
  the old function name.

## Style

The class is mostly Q4 and Q5: sentences that this change made untrue, or that
promise more than the code decides. **1 and 2 matter most.**

1. **Q5, sure.** `pair_section.rs`, `coaxial_tangent`'s "**The promise.**"
   states exact geometry as fact, while the function answers on in-band
   readings. MAJOR 2 and MINOR 2 are both places where the sentence holds only
   at zero miss.
2. **Q3, sure.** `a_coaxial_kiss_along_a_circle.rs`:
   `a_hair_off_the_circle_answers_one_kind_in_both_orders` covers a ball in a
   bore only. The new pairs have near-touch rows at the geometry level and none
   through a Boolean, which is where MAJOR 1 is.
3. **Q3, likely.** Dropping `meet_elsewhere` turns one geometry test red and
   none of the 21 kiss tests. `a_coaxial_cone_and_torus_refuse_typed` says that
   its third pose refuses because "the pose reading certifies no circle", but
   it passes without that reading: the straight-edge guard refuses it anyway.
4. **Q1, likely.** `cone_sphere_touch` and `cone_torus::coaxial_touches` do one
   job in two shapes: one fold of margins and one zip, one maps
   `RoutesToGeneralRung` and one passes it on, one in the parent module and one
   in the child.
5. **Q2, unsure.** `parting` finds its axis by looking for whichever surface is
   a torus and gives `None` for two curved profiles without one. Only the
   callers' choice of pairs keeps that case away, and nothing says so there.
6. **Q4, sure.** `intersect_table.rs:3201` names a local closure
   `coaxial_tangent_circle`, the function this PR removes, so a search for the
   old name still finds six calls to it.

## What I executed

- **Booleans, base against head**, at ε 1e-9, 1e-6 and 1e-12, at rest and
  turned, six results per pose, against closed-form volumes and tier 3: about
  3,700 rows per side and ε. No wrong volume, no tier 3 failure and no panic on
  either side.
- **`coaxial_tangent`** against exact distances in the meridian half-plane:
  60,000 random poses at each ε, up to about 1,000 m from the origin, both
  orders.
- **The value route against the tangency reading**: 40,000 poses, ε 1e-9 and
  1e-6.
- **Import** of parts with one radius moved: 72 files, ε 1e-9.
- **Three mutants**: the old `parting` (caught by the geometry test; I stopped
  that run before the Boolean and import tests), `meet_elsewhere` dropped
  (caught by the geometry test), no stretch in `of_ruling_support` (caught by
  its unit test). The 21 kiss tests and the import tests catch neither of the
  last two. A fourth, on two circles, did not finish.
- **`sweep`, in a release build on this head**: 235 rows whose names mention
  kisses, coaxial pairs, countersinks, nesting, or cones with balls and tori:
  232 pass, 3 are marked ignored. A first, wider selection was cut short; in
  it `a_cone_apex_meets_a_vertex::an_hourglass_touches_at_the_apex_alone`
  failed, and it fails the same way on the base in my build.
- **Not run**: the rest of `sweep`'s slow set, and the dependent crates.

Probes, as patches on `a0884d0cb`: `boolean-probes.patch` (`cargo test -p sweep
--test r71`; `R71_N` sets the poses per kind, `R71_OFF=1` moves the axes apart),
`tangency-probes.patch`, `import-probes.patch`.

## Addendum: the corpus's cone on a sphere

At `a0884d0cb`, from the document's numbers and not through `editor-core`: at
rest and turned, the cone's seam spun 0 and 0.9 rad, both orders of union and
intersection, both differences, at ε 1e-9, 1e-6 and 1e-12. 72 of 72 build, at
their closed forms within 7.7e-15 (the unions within 2.1e-16), and pass tier 3.
The union has one cone and one sphere face and no contact. The re-pin is right.
Probe: `cone-on-sphere.patch`. DEMONSTRATED.
