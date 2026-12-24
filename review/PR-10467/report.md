# PR 10467: review at `01667805c9d2a08984afb7d5fb13be99c5591f38`

**Verdict: APPROVE-WITH-FIXES.** 0 MAJOR, 4 MINOR, 6 NOTE, 11 style.

The circle is right wherever I got one, and an imported bend gives the same
volumes and the same built-or-refused result as a swept one. The fixes owed
are a tracker row for a class of our own bodies that still does not come
back (MINOR 1), a tolerance lever that cannot work (MINOR 2), the lean term
(MINOR 3), and the closed row's status (MINOR 4).

## Findings

### MINOR 1. Our own sweeps of two nearly equal rings finish, export, and refuse to re-import; the body does not say so, and no row holds it
`crates/geom-brep/src/section_circle.rs:136-143`, `:154-162`. DEMONSTRATED, sure.

`path_sweep` of tube 0.25: a quarter turn on ring 1, then 0.5 rad on ring
1+d to the same side, for d = 1e-9, 1e-8, … 1e-3.

| ε | d that finishes natively and refuses on import | the file's miss as read |
|---|---|---|
| 1e-9 | 1e-7 | 1.39e-9 m |
| 1e-12 | 1e-9, 1e-7, 1e-6, 1e-5, 1e-4 | 1.39e-7 down to 1.39e-12 m |
| 1e-6 | none of the seven | |

At 1e-9, d = 1e-6, 1e-4 and 1e-3 come back. At 1e-12, d = 1e-3 does. The
other d tried at those two ε are refused by the sweep itself.

The miss times d is 1.388e-16 in every row, so it is one rounding of a
centre, divided by the distance between the centres and carried out to the
ring. The function takes the circle's place along the spine from the line
of the two centres. When those nearly coincide, the circle slides along
both walls: it is still on both, but no longer where the edge is.

- It breaks `[tolerance.boundary]`, "a file the kernel exports from a
  finished body imports", whose *Not yet* list does not name it. At 1e-12 it
  reaches a ring difference of 0.1 mm in 1 m.
- The text says "the file's statements miss each other … re-export the
  file". The file is sound. `[tolerance.recourse]` calls that ending on a
  sound file a kernel bug to fix.
- The body's osculating paragraph names other poses (a turn of 1e-6 rad,
  rings 1 and 1.000001 at ε 1e-6, a 1 km ring at 1e-12), and not this one.

So yes to the dispatch's question 8: the nearly osculating joints need a
row, and the body needs this case. I do not hold the PR for a cure, since
every one of these files refused before it.

### MINOR 2. The refusal at three ε offers a tighter tolerance, and following it refuses for good
`crates/step-import/src/build.rs:1121-1130`, `:1157`; the ending is `BUILD_READING`, `crates/step-import/src/error.rs:66`. DEMONSTRATED, sure.

A wall 3e-9 m along its neighbour, at ε 1e-9: "if this distance is intended,
tighten the tolerance below 3e-10 m". At ε = ε_in = 1e-10 the same file
refuses "a tangency of its torus and its torus with no closed-form locus".
A straight wall 3e-9 m to one side does the same. `Circles` joins only at
Zero, and `[tolerance.recourse]` says the lever is never offered "where only
Zero passes". `BUILD_READING` is `SizedPass::AnySign`, which predates the PR
and is shared with other readings; the PR routes a Zero-only decision
through it. The other lever, moving the surfaces so they touch, is true.

### MINOR 3. The lean term is a true bound and a loose one: pairs whose circles agree within ε are decided apart, and no test holds the term
`section_circle.rs:74-76`, `:136-156`, `:175`. DEMONSTRATED, sure.

*A true bound.* In 60,000 fuzzed poses (20,000 at each of three ε, both
orders) every circle returned lay on both walls within ε (at 1e-12, within
1.05 ε, which is my own evaluation's rounding 900 m out).

*Loose.* `along` is square to one torus's axis. If that is the small ring's,
its tilt is charged to the large ring at the large ring's radius. Against a
direct search over both walls' own circles, a decided `None` came back at a
true miss of 0.40 ε (rings 7.5 and 0.46 m), 0.61 ε (2.3 and 0.066) and 0.86 ε
(30 and 0.44), among others at ε 1e-9. At 1e-12 it also happens between
nearly equal rings, likely for MINOR 1's reason. At 1e-6 it happens where two
spines are one within the band, which `SectionPlane` answers by design.

*Through the importer*, a small ring of 0.3 m with its axis tipped by a
fraction of ε over that ring:

| large ring | tip | answer |
|---|---|---|
| 5 m | 0.1 ε | undecided, margin 1.67e-9 |
| 5 m | 0.9 ε | refused, "no closed-form locus" |
| 20 m | 0.3 ε | the same |
| 100 m | 0.1 ε | the same |

The first two products compared at `:136-143` are nearly equal there, so rounding
picks between them, and operand order can change the answer: 281 of 20,000
pairs disagreed at ε 1e-9, two of them circle against none.

*Untested.* With `lean` taken out of the sum, or the second torus's lean
dropped, all three unit tests pass. With it out of the sum, all six import
tests pass too. The test `a_near_miss_escalates_the_circles_reading` says it
holds "every way two section circles part" and has no leaned row.

### MINOR 4. The closed row is not closed
`work/importgate/a-swept-pipes-bend-refuses-to-re-import-where-it-leaves-tangent.md:5`. DEMONSTRATED, sure.

The head commit adds "## Closed by PR 10467", but the front matter still
says `status: dispatched` and has no `closed:` date. It is the only row under
`work/importgate` and `work/ssiedge` with a "Closed" heading of that shape
and another status. Merged as it is, the board keeps a finished P0 live.
`scripts/work.py lint` does not catch it.

### NOTE 1. `AxisSquare` decides nothing that `Circles` does not, and turns clear misses into undecided ones
`section_circle.rs:120-127`. DEMONSTRATED, sure. The lean it reads is in the
sum. Making its definite arm fall through leaves every unit and import test
green. In band it returns early: 355 fuzzed cylinder pairs with a true miss
past 11 ε (up to 219 ε) came back undecided. I did not reach it through an
import; my leaned files refused earlier, on other readings.

### NOTE 2. The third product is needed in principle and held by no test
`section_circle.rs:139`. DEMONSTRATED (mutants), likely on the need. Without
it all nine tests pass. By my arithmetic it matters for one ring turned by a
small angle x, where the first two products are about R·x²/2. The smallest
turn tested is 0.02 rad. Keeping only the first product also passes the
unit tests.

### NOTE 3. A pair that misses the circle is told its tangency has no closed form
`build.rs:1146-1152`. DEMONSTRATED, sure. For these kinds there is one now.
At ε 1e-10 and 30 ε off, the truth is that the walls share no circle, and
the message sends the reader to a construction that exists.

### NOTE 4. The message at the file's band is true, but its row does not list this relation
`build.rs:1137-1145`. DEMONSTRATED. With ε_in 1e-6 m and a miss of 3e-8 or
3e-7 m it appears as written, and it offers no lever. The row it names lists
the relations outside the snap catalogue one by one, and two tubes sharing a
section circle is not among them. The "straight wide" file took 6 s and 18 s
to reach it in a debug build.

### NOTE 5. Unions of an imported pipe with itself refuse with another error than the native pipe's
DEMONSTRATED; cause not checked. Native with native is `TangencyUnsupported`.
With the imported pipe as first operand it is mostly `Escalated {
Coincidence(Contact, Moot) }`, and in one pose `RimOverlapArmUnbuilt`. Both
sides refuse in every case, and no volume differs.

### NOTE 6. The merge with `importgate/coaxial-blends` conflicts, and the PR's unit test will not compile after it
DEMONSTRATED at `a1fa9302`. Both change the same closure in `tangent`, and
that branch renames `coaxial_tangent_circle`, which
`section_circle.rs:253` calls. With the coaxial reader asked first, all 14
import tests of the two branches pass, and the unit tests pass once the call
is renamed. Whoever lands second owes this.

## The claims

1. **Holds, except as in MINOR 1 and 3.** All 2,862 exactly touching pairs
   were joined at each of ε 1e-9, 1e-12 and 1e-6, in both orders, 900 m from
   the origin too: rings up to a hundred times the tube, turned near 0 and
   near π, in one plane from inside and outside, and against a cylinder.
   Uniqueness holds: two circles touching at two points lie in one plane,
   because each tangent line lies in both planes and so would be their
   common line, which would then meet the circle twice; and in one plane
   they are one circle. A tie at a zero miss needs the spines to be one,
   which `SectionPlane` answers first.
2. **Bound true; "no `None` within the band" false** (MINOR 3).
3. **Holds.** On the merged tree, 40,000 pairs of tori near one axis gave
   7,974 coaxial tangencies and none answered by both. None of those was a
   section circle, so the evidence for the other side is the PR's own unit
   pairs, which pass there.
4. **Holds.** 63 Booleans of three pipes with seven boxes across the joint:
   native and imported both built (33) or both refused (30), with volumes
   equal to 1e-9. Six tools standing on the pipe's own walls: same split,
   same volumes. Mesh point counts and `check_mesh` agree. The imported body
   exports to a fixed point.
5. **Holds.** 160 stated files, all right: a full circle, halves, a sliver
   and the rest, 288° and 72°, three arcs; four phases of the circle's own x;
   its axis either way; its edges either way; a bend and a straight.
6. **Holds by inspection.** The new reader is asked only on `Ok(None)` from
   the coaxial one, which refused before. The hosted kernel suite agrees.
7. **False in part** (MINOR 2, NOTE 3, and the text in MINOR 1).
8. **"Done when" is met.** The status is not set (MINOR 4), and the
   osculating joints owe a row (MINOR 1).

## The gate

The hosted run 51541662928 on this head is green: `gate ok`, `test (kernel)`,
the slow set for the added tests, lint (rustfmt, clippy, rustdoc, gates) and
the mesh meter. Its kernel job ran the default ε, and 1e-6 and 1e-12 on the
eps-sensitive crates and files that the diff touches. `closure tests (outside
the gate)` was still running when I last looked. With the body's local runs,
the gate is covered. I did not rerun the listed suites.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. **The three that matter
most are S1, S2 and S5.**

- **S1 (Q7).** `section_circle.rs:136-184`. The circle's place on the spine is
  computed from the difference of two centres, while the caller holds an
  edge that says where it is. That difference is worst exactly where the
  tubes are most alike. The selector does not give the circle, since
  `analytic_shared_row` needs a carrier, but each torus's own chart row does
  place one. *Likely.*
- **S2 (Q3).** `section_circle.rs:358-388`. The doc says every way of parting
  is held, and the lean is not (MINOR 3). Another place to look for the
  class: a margin that is a sum, with a test for some of its terms. *Sure.*
- **S3 (Q7).** `section_circle.rs:114-174`. Two branches each fill a
  four-part tuple, allocate a `Vec` for two or four sites, and end in a
  `reduce` with an `unreachable!`. A list of fixed size known to be non-empty
  should not need two panics to say so. *Sure.*
- **S4 (Q1).** `section_circle.rs:43-77`. "The spine point of a torus" is
  written out by hand in `topo/src/boxes.rs:1806` and `:2201`,
  `topo/src/face_normal.rs:672`, `topo/src/injective.rs:22608` and
  `geom-brep/src/pcurve_cache.rs:7957`; `Bend` is one more, private. I found
  no shared home for it. *Likely.*
- **S5 (Q1, Q7).** `section_circle.rs:29-41`. Three named decisions, one of
  which (`AxisSquare`) is contained in another (NOTE 1). A reader takes the
  enum for three independent facts. *Sure.*
- **S6 (Q7).** `section_circle.rs:106-110`. It returns `Curve3` and can only
  be a circle, so its own test has to match and panic. `coaxial_tangent`'s
  circle has the same shape. *Sure.*
- **S7 (Q1).** The fact that these walls part to opposite sides is told in the
  module header, in `tangency_certifies_side`'s doc
  (`topo/src/boolean/mod.rs:2664`) and in the closed row. The first two do
  not point at each other. *Likely.*
- **S8 (Q7).** `build.rs:1121-1130`. The closure's error is
  `Result<SectionError, Indeterminate>`, so `Err(Err(source))` and
  `Err(Ok(e))` carry the meaning. It predates the PR, which adds a
  `.map_err(Err)` to it. *Sure.*
- **S9 (Q3).** `a_bent_pipe_round_trips.rs:516-528`. The clear-miss half takes
  either of two error kinds for any row, so a wall refused for an unrelated
  reason passes. The leaned row is where I would look first. *Likely.*
- **S10 (Q7).** `a_bent_pipe_round_trips.rs:147`, `:172`, `:436-456`. `Off::leg` is
  set to 1 in the constants and again in `moved`, which ignores theirs.
  `written` is about 120 lines of STEP geometry private to one test; a second
  file about pipes will copy it. *Likely.*
- **S11 (Q5).** `adopt.rs:417-428`. A circle that is no row of both charts is
  reported as the file's `Topology`, though the kernel built the circle. In
  60 files with misses summing to 0.9 ε it never fired, so it may be a state
  only a kernel bug reaches. *Unsure.*

## Spec deviations

- **Reported:** the ball-ended bend, the taper, the polygon section and the
  slow march, all with a row or a note; the hose's edges described otherwise
  than the sweep's; two osculating limits, without a row.
- **Silent:** MINOR 1's class, MINOR 3's `None` within ε, and the row's status.

## What I executed

Debug builds, in this container.

- `section-circle-fuzz.patch`: 20,000 poses at each of ε 1e-9, 1e-12 and 1e-6.
- `import-probes.patch`: Booleans, arcs, mesh and re-export, refusal texts at
  several ε and ε_in, tipped axes, sub-ε misses, nearly osculating sweeps at
  three ε. They print; most assert nothing, so they are probes and not tests.
- Five mutants of `section_circle.rs` against its unit tests, three of them
  against the import tests too. All survived.
- A trial merge with `importgate/coaxial-blends` at `a1fa9302`, not pushed.
- `scripts/work.py lint`: ok.
