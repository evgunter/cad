# Review of PR 10416 (head 904d09e76, merge base 8dc1c6c98)

## Verdict

**The change is correct as far as I could break it. No MAJOR, four MINOR.** No verdict, enclosure
bit, recorded decision or order of findings moved in anything I compared. The sharing is real and
the gain is real. What is weak is the guard: the tests hold the count of assemblies and miss the
larger half of the saving, the finish doors, and a wrong sense in the new topo wiring.

**The gate has not run on this head.** The PR is a draft: `gate ok` is green with every test, lint
and interval job skipped, and the `probe` run was cancelled. The body's Verification section is
still "(to come)". This verdict is conditional on that run, which nobody can quote yet.

## What I ran

A probe linked against each tree, printing per body and door the full result (`Debug`, so enclosures
to the bit) and a hash of the whole decision log (verdicts, escalations, marks). Doors:
`validate_geometric_certificate`, `contact_marks`, and on sound bodies `geometric` and
`validate_geometric_structural`. Release, opt-level 1, debug assertions on.

Corruptions, per curved face: sense flipped with and without its pcurves re-minted, ring swapped
with outer loop, surface moved and radius changed by 1e-10, 1e-7, 1e-3 and 0.2, a pcurve dropped,
two pcurves swapped. Per body: every sense flipped, body moved off the origin.

| bodies | scalar | ε | lines | main vs head |
|---|---|---|---|---|
| cut cylinders (one and two cuts), two shells, a cavity, a pole cap and its rest | f64 | 1e-6, 1e-9, 1e-12 | 591 each | identical |
| ball cut by a tilted block (all three operations) | f64 | 1e-6 | 125 | identical |
| torus cut by a plane along its axis, both parts | f64 | 1e-6 | 167 | identical |
| the same torus parts | f64 | 1e-9 | 171 | identical |
| rod end hollowed by a ball (sphere AGAINST its normal, spline trim) | f64 | 1e-6 | 113 | identical |
| the same | f64 | 1e-9 | first 71, then my time limit | identical |
| the same with the sphere's chart turned to put a pole at each trim vertex | f64 | 1e-6 | 325 | identical |
| ball and rod | f64 | 1e-6 | first 197, then my time limit | identical |
| cut cylinder, sound and flipped | Interval | 1e-6, 1e-9 | 30 each | identical |
| cut cylinder, sound and flipped | Sym | 1e-6 | 22 | logs and values identical |

Not covered: Interval and Sym on spheres and tori (the splitter refuses them and I built none
another way); Interval at 1e-12; the ball and rod past its first 197 lines; the transversal bodies,
which I timed and did not corrupt. Sym node ids differ between two runs of main itself, so I left
them out. In the first rows and the tilted-block row the sphere faces are read by the closed form
and never reach the lane (0 assemblies). The hollowed-rod rows are the ones that test spheres in the
lane.

## The claims

1. **Nothing moves: held** (sure, for the table above).
2. **Assembly reads neither sense nor centre: held** (sure). By reading, the terms that depend on
  them are the chart's `outward`, `closed` and `lever`. Rationals and spirics are taken about the
  chart origin, `ribbon` is env times length, and `chart_term_pad` reads the lever at read time, so
  the roundoff is the same and not only the value. The AGAINST sphere and the moved bodies agree to
  the bit.
3. **Another body, face, tolerance or resolution: partly by type** (sure).
   - Body: by type for the reader, which takes the body from `EnteredFaces`. `keep` does not know
   the body its argument came from.
   - Face: by habit. `keep(face, entered)` accepts any pair.
   - Tolerance: entries hold nothing read at the band, so none is needed.
   - Resolution: passed at reading; entries hold none. Round 0's integrand is checked by the
   `assert!` in `projected_at`.
4. **A pole on a loop: held** (sure). On two bodies with a pole at a trim vertex the head sides 2
  faces where 3 are assembled otherwise, so the sphere is skipped. Dropping a pcurve, which makes
  the assembly refuse, changes no finding and no decision against main. Those bodies have other
  findings, so check 7 never runs on them: a body whose only finding is that refusal I could not
  build, since a spline trim through a pole does not finish (`NoGeneralLane`, on both trees).
5. **The dropped case: coverage lost** (sure). See MINOR 3.
6. **The counting test: red for the doors it names, blind elsewhere** (sure). See MINOR 1.
7. **The gain is real, and the transversal is not the exception** (likely). See the next section.

## Time and memory

Median of 3, two alternated runs each, nothing else running. The machine is still noisy (up to 1.6x
between runs), so read the direction. Seconds, one `validate_geometric`, ε 1e-9:

| body | main | head |
|---|---|---|
| ball ∪ rod | 3.29, 3.53 | 2.22, 2.99 |
| ball ∖ rod | 3.88, 3.14 | 2.76, 2.90 |
| transversal ∪ | 5.11, 4.82 | 2.50, 3.97 |
| transversal ∩ | 4.57, 4.95 | 2.93, 2.65 |

**The body's "transversal bodies gain least" did not reproduce**: ∩ falls by about 40 % here against
the body's 17.8 → 17.0. The body's figures are single runs on a shared box. I therefore give no
reason for a small gain, because I did not see one. I did not profile the transversal, nor time it
at 1e-12.

Peak memory over one validation, reset before it, at 1e-6: the rise is under 0.3 MB on both trees,
on transversal ∪ and ball ∪ rod. It is a weak reading, since pages freed by the build are reused,
but it shows no growth.

## MINOR

**1. The saving's larger half and the finish doors have no witness** (sure).
`crates/topo/src/props.rs` `assemblies`, `rotational.rs` `EnteredFaceQ::rounds`. Planted faults, run
against the PR's two sweep rows (the ball and rod row without its unrelated locus counts) and its
geom-brep row:

| fault | sweep rows | geom-brep row |
|---|---|---|
| check 7 ignores what was entered | red | not run |
| only the composed door loses it | red | not run |
| only the one-pass door loses it | red | not run |
| both finish doors lose it (`validate.rs` 12804, 12913) | **green** | not run |
| `rounds` enters every edge again | **green** | **green** |

By the tracker row's own profile the edge entries are 55 % and the assembly 27 %, so the count
guards the smaller part. The finish doors are the ones the boolean's result gate uses. The counter
keys on the body's address and a finish moves the body, so it cannot see them as written. A count of
entries (`face_entries`) would see the fourth and fifth faults if it is not keyed by address.

**2. Check 6 now enters torus faces, which it did not before** (sure). `quad_lane.rs`
`material_sign`. `lane_side` is called for any curved face whose closed form refuses, a trimmed
torus included. Main refused a torus before entering an edge. The head runs `for_side` first and
refuses after. Then `validate_geometric` reuses the entries, but `geometric` pays for nothing: 34.7
→ 47.3 × 10⁶ instructions (+36 %, callgrind, ε 1e-9) on a torus cut along its axis. So "It enters
what it entered before" is false for this kind, and the code comment saying a torus refuses "at the
side's own reading" describes the cost without naming it.

**3. The dropped test case lost its coverage** (sure). The rule moved from
`rotational_material_sign` to `quad_lane::material_sign`, and no row in the PR tests it there. The
only guard now is that a body with a pole on a trim does not finish. I have no small sound fixture
to offer; my probe reached it by moving a surface with `with_surface_moved_for_tests`.

**4. A wrong sense in `entered_face_rounds` passes every row the PR adds** (sure). Planted `outward:
true` always: its rows stay green, because its sweep row uses cylinders, which read no sense. The
review branch has a row that goes red. Also, `placed` keeping the entered `closed` passes both the
geom-brep row and the sweep row: the sweep comparison goes through `placed` on both sides, and the
sphere row's closed part appears to be zero (likely). Older closed-form volume rows may catch it; I
did not run them.

## NOTE

- `entered_rounds` skips the ring-torus guard of `rotational_cut_face_rounds`, and entered tori now
  take that path. Unreachable today: `RingTorus` decides `R − r > 0` at its mint (likely).
- `placed` clones the whole face and its entries for every reading. Not visible in the memory
  figures.
- The body measures against main `eac34807b4`; the merge base is `8dc1c6c98`.

## Tests on `lathe/review-10416`

`crates/sweep/tests/a_face_entered_for_its_side_measures_as_the_body_alone.rs`:
- `a_hollowed_ends_sphere_face_measures_as_the_body_alone`: red on a wrong sense and on a wrong
  centre.
- `a_spiric_torus_wall_measures_as_the_body_alone`: red on a wrong centre.

Green at 1e-6 (2 s) and 1e-9 (11 s, box loaded), in my own harness and not in the sweep binary. At
1e-12 they ran past my 45 s limit and were stopped, so the first needs a cheaper body or a skip there. Not
linted.

## Style

Exercised: Q1 to Q8. Q6 found nothing beyond the undone sections of the body. The two that matter
most are marked **(most)**.

- **(most)** **Q1, two enums for one choice.** `validate.rs:7801` `StructuralPhase` and `:8650`
  `PlusVCheck` now map one to one: `NoLane` to `Through(None)`, `BeforeCertifiedCheck7(e)` to
  `Next(e)`, `WithoutCheck7` to `NotMade`. The PR adds an arm to each. The first is a renaming of
  the second, and its doc still says "which of the two callers" over three arms. Sure.
- **(most)** **Q1/Q7, the composed pair is written out three times.** `validate.rs:7565`, `:12804`,
  `:12913` each make an empty `EnteredFaces`, thread it into `structural_via`, then into
  `validate_geometric_certified`. Forgetting it in one costs only time, which is the fault nothing
  sees (MINOR 1). Sure.
- **Q1, is there one home for entering a face?** Nearly. `face_entries` is the one home of the
  edges, and `entered_rounds` of the rounds. But `EnteredFaceQ::for_side` and
  `rotational_cut_face_rounds` each choose the round-0 reading and enter by their own route, and the
  second builds a loose `(face, entries)` pair where the first builds the type. Sure.
- **Q2, "`entries` are `face`'s own"** on `entered_rounds` is an invariant in prose, though
  `EnteredFaceQ` exists to hold exactly that pair. Sure.
- **Q7, an unplaced face looks like a placed one.** `rotational_face` returns a `RotationalFaceQ`
  with a sense and centre nobody asked for. Forgetting `placed` compiles and gives a plausible flux
  about the world origin. `placed` also takes `closed` and `lever` apart, though they must come from
  one centre (`rotational.rs:816`). Sure.
- **Q7, `poles` is passed twice**, to `for_side` and to `rotational_material_sign`, and the two must
  agree. The entered face could hold it. Sure.
- **Q7, an arm that cannot be reached.** `quad_lane.rs:2279` returns `unread` for a sphere with no
  poles after assembling it, but a sphere always has two singular points and an unclear one has
  returned at 2268. Likely.
- **Q7, `(Result<MaterialSign>, Option<EnteredFace>)`** is spelled out in `quad_lane::material_sign`
  beside the alias `SideRead` that names it. The tuple also allows states with no meaning. Likely.
- **Q5, `read_points`** says it records which point a face was read about. It now also counts
  assemblies, with a second static and a second key, and its doc does not say so. Sure.
- **Q5, `rotational_material_sign`'s doc** says of its poles that the "caller enters none", which
  only `quad_lane` arranges. The function takes any `[bool; 2]` and cannot tell. Sure.
- **Q3, the ball and rod row's count** says `both == sides`: it would hold if both doubled. The
  other row pins absolute counts, so it is covered. Sure.
- **Q4, the check 6 comment block** (`validate.rs`, "on a torus, which the lane does not read for a
  side") stays true and now hides that the lane enters one (MINOR 2). Sure.
- **Q8, two doc lines run past the wrap** of their paragraphs (`rotational.rs:2220`,
  `swap_rows/sphere.rs:604`). Sure.
- **Q1 sweep by data and prose**: I searched the touched area for the brief's copy phrases and for
  every caller of the sharing. I found no further copy.
