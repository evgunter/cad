# Review of PR 11739: which closed-form curve two walls share

Head reviewed: `f9075ce0394`, against its merge base `91434c7c6`. The
branch has since merged main (`57eef6f3c3f`). The change's own lines in
`build.rs` and `topo/src/boolean/mod.rs` are the same there, and the
diffstat is the same 29 files, so the review carries over. Lines cited
are `f9075ce0394`'s.

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. No glue reads a curve that it
did not read before, no wrong edge was found, and nothing that imported
on main is lost or moved. The fixes are MINOR 1 (a refusal that states a
false miss) and MINOR 2 (the PR's account of what now imports). They
need no second full review.

**No gate has run on this change.** On `57eef6f3c3f`, `gate ok` is green
with every test, lint and build job skipped, as the PR is a draft. A
full gate is still owed before merge.

## Findings

### MINOR 1. A print clear of a cone's far circle is refused for missing it by a metre

`crates/step-import/src/build.rs:1457`, `SharedBeside::tangent`.
Demonstrated on both trees, for one edge between two walls. Sure of the
behaviour; I did not find a whole file that reaches it.

`tangent` asks `first(self.tangencies())`, which runs over the curves
the edge lies on **and then over those it does not**. When the edge's own
circle is read apart, `first` goes on to the circle on the cone's other
nappe, and the refusal is about that one.

The pose: a cone of half-angle 0.7 and a ring of tube `1.5 cos 0.7`, at
1e-9. The edge is printed on the nearer nappe's circle, `g1` ε off
touching; the other nappe is `g2` ε off (`other_nappe` in the patch).

| g1, g2, file | main | here |
|---|---|---|
| 100, 0, 1000 ε | "read tangent at the file's band and not at the run's" | "the file's statements miss each other by at least 1.4751180471705412 m … re-export the file" |
| 40, 0, 1 ε | "a tangency … with no closed-form locus" | the same 1.475 m miss |
| 100, ±3, 1000 ε | as the first row | "undecided: margin ∓3.0e-9", which is the other nappe's margin |

The 1.475 m is the distance between the two circles. The file states no
such miss: the print is on its own circle to within 100 ε, in a file good
to 1000 ε. It also breaks what `SharedBeside`'s doc promises, that "a pair
in the band refuses no edge that runs elsewhere".

The class: any pair with two parallels or two rulings, one read apart and
the other read or undecided.

### MINOR 2. The PR's list of what now imports leaves out most of it

PR body, "What import answers differently". Demonstrated. Sure.

The body gives one group that newly imports, two bends of nearly equal
rings, and says each group is listed. In my draw 1,221 answers newly
import and 54 of them are those bends. The rest:

- **Walls whose pose the file's own band leaves undecided** ("the length
  … lies in the band the file is read at") and that the run reads tangent,
  or crossing about one axis, on the printed curve. Seen for two
  cylinders, two coaxial tori, a cone and a ball, a cone and a ring, and
  two cones.
- **Two cylinders or tori the file reads as one, stated twice**, when
  their sizes differ by less than ε_in and the run reads them touching.
- **Two cones that the file reads on one axis and the run reads apart**
  (about 40 answers). These build a *marched* intersection.
  The body lists this pose only as a refusal ("the circle … is theirs at
  the file's band and not at the run's"). Here it is a refusal or an
  import, depending on whether the march finishes.

I checked these edges and they are right: each lies on both walls (1e-12 m
for the marched ones) and within the file's band of the print. Whole
bodies come back with their volume, among them a bar bent round two
tangent arcs whose radii differ by 1e-6 m in a file good to 1e-6 m, which
main refuses as undecided between one surface and two (`near_arcs`).

So this looks like a gain. But `[import]` says "Data ambiguous at ε_in's
scale fails typed rather than guessing", and that a relation the file
reads and no construction makes exact refuses. The body should name these
groups and say why they are not that case. In the whole files that I made
of two leaned cones, the snap catalogue refuses first on both trees.

### MINOR 3. "Tangent at the file's precision" is said where the file reads no tangency

`crates/step-import/src/error.rs:105` (`TANGENCY_SUBJECT`), reached from
`build.rs:1435`. Demonstrated; how much it matters is a judgement.
Likely.

`unread` asks the file's band first for a ruling and a parallel, and not
for a `Leg` or a `ConeRuling`. With the file as exact as the run, a ball
at a bend's end 3.2 ε off is told "whether an edge's surfaces, tangent at
the file's precision, touch along it is undecided", though the file's band
is the same band and leaves it undecided too. Main asked whether they
"meet along the circle that the edge is an arc of", which is true.

For two records of one torus facing opposite ways and 5 ε apart, the
advice is worse than main's: "move the edge's surfaces so they touch along
it". Doing that gives a wall of no thickness. Main said that the file
states one torus twice.

### NOTE 1. An edge inside one torus stated twice is now built, and the gate refuses the body

`build.rs:1172`. Demonstrated (`folds.py`, `read_step`). Sure.

Two records of one torus, 0 to 0.3 ε apart, whose faces face opposite
ways are not joined by `one_record`. Main refuses the edge between them.
Here they share a `Leg` circle, so the edge is built as a shared row. I
made two such files, a rod with a tube folded back on itself and a sleeve
of no thickness. **Neither imports**: the at-rest gate refuses both, with
"two faces lie flat against each other from opposite sides at an edge",
which says more than main did. So this is safe because of the gate and not
because of the tag. `ONE_LOCUS_LANE`'s row
(`an-edge-between-two-records-of-one-surface-…`) still says that such a
pair ends at that arm.

### NOTE 2. "No curve of another tag can reach a glue" is not quite so

PR body. Read. Sure.

A shared rim is a third way to a glue (`rim_wedge::shared_rim`, by
`verify_distinct` in `topo/src/boolean`), and a `Leg` circle, tagged
`Touching`, is one that it takes. It reads its own wedge, so nothing is
wrong. The code comment ("Off a rim …") has it right and the body does not.

### NOTE 3. Off-target, on main as well: two debug assertions fire on leaned cylinders

`crates/geom-brep/src/pair_section/cylinders.rs:462`, "the common
perpendicular is square to the picked axis". Demonstrated on both trees,
in the same answers, about 520 of them. I traced three and take the rest to
be alike. Likely. Two cylinders whose axes lean 6 ε and more out
of parallel trip it from import (182 of 3,000 internal touches at
1.37e-12, 8 at 1e-9). It is a panic in a debug build. I found no tracker
row for it.

The other is the march's coverage check (`ssi.rs:3824` for a cylinder and
a ball, `:4428` for two cylinders), five answers in all. The first looks
like the open row
`work/ssi/a-debug-check-of-a-cylinder-and-spheres-section-finds-a-meeting-in-no-branch.md`.

## The six questions

**1. Can the Boolean glue on, or decide by, a curve it should not? No
case found.**

- *The doors.* `TangentLocus::Line` and `CoaxialTangent` are
  `#[non_exhaustive]`, so no other crate can construct one. Their fields
  are still `pub`, so another crate can alter one that it was given. None
  does. NOTE 2 is the third door.
- *What the Boolean reads.* I compared `tangent_locus`, `coaxial_tangent`,
  `coaxial_touch_sites` and the predicates by kind over 100,000 poses at
  each of the three ε, on both trees. Every answer is bit for bit main's.
- *The tags.* I sampled whole walls, not only the part beside the curve:
  40,000 poses at each ε with one error at a time, and again with a shift,
  a tilt and a change of size of up to 2 ε at once. No `Sided` wall strays
  past the other by more than 1.03 ε with one error, or 1.93 ε with
  several, which is what a sum of readings within ε allows. A spindle or
  horn torus has no row, and a cone is never `Sided`.

**2. Can import build a wrong edge? None found.** 17,493 closed-form
answers at 1e-9 and 1e-6 were measured against the walls. Each edge lies
on both to 1.15 ε, within the file's band of the print. No tangency was
built where the walls cross. With the print on a real crossing beside a
tangency, down to a crossing angle of 6e-5, import builds the crossing.
A print midway, short arcs and both wall orders were in the draw. A few
answers turn on the walls' order at the edge of a band. Main's do too,
and the 43 more here are all in files that claim 0.1 m.

**3. Is the list complete? Yes, as far as I drew.** Of 89,052 answers on
both trees, 26 pairs of walls at the three ε, **none is lost and none
moves**. 1,221 import that did not, and 5,673 are refused in other words.
I also built 640 whole bodies (pipes, bars, turned bodies, and a ball,
flare or taper united with a bend), and read back those that export, each
at three uncertainties: 1,748 lines, no loss, two gains at 1e-6, and one other
message. The unions among them agree on both trees.

**4. The refusals that say something else.** I judged them by group on my
own draw, not by the author's list.

- *"Not at the run's" for "apart at the run's"*, and leaned walls told
  that instead of "only for parallel axes": true, and better for the
  leaned ones.
- *The tangency's question in place of the section's*: true, except as in
  MINOR 3.
- *A margin in place of a spent budget*: better. The old text said to
  loosen the tolerance and that it might be a kernel bug.
- *The miss of the print in place of an undecided pose*: true in all that
  I checked, except MINOR 1.
- *One surface stated twice, now an undecided touch*: true, and less
  useful when the file does state one surface twice (MINOR 3).
- *The file's band, with a smaller ε_in as the remedy*: true, and more
  useful.
- *The circle of two cones, theirs in the file alone*: true and clearer
  than main's. MINOR 2 has the imports beside it.

**5. Is `SidedBeside` owed? Yes.** A ring can touch one nappe of a cone
and cross the other. `Sided` would be false there, and `Touching` would
make import build a shared row where main builds a tangency. It has one
reader, import, which treats it as `Sided`, and that is right for an edge.
The Boolean never sees it.

**6. Is it simpler? Yes, on the import side.** One ordered list replaces
five functions asked in an order kept by hand. The missing wildcard in
`curve_kinds` is worth having. "One home" is not quite reached:
`topo/src/boolean/glue.rs:558` (`ruled`) is still a hand-written copy of
the `Ruling` row. `topo/src/boolean/mod.rs:3049`
(`tangency_certifies_side`) is a second table by kind of when a tangency
says which side a whole wall is on, which is what `Meeting::Sided` means.
Both were there before, and the body mentions neither. `section_near`
staying as the fallback is reasonable: it answers another question and may
march. Of the public names, `curve_kinds` and `CoaxialArm` have no reader
outside `geom-brep` but tests.

## Style

Questions exercised: Q1, Q2, Q4, Q5, Q6, Q7. Q3 only for the tests in
`build.rs`, by reading them. Q8: I read the ratified clauses that the
change cites, and not the histories of their rows.

- **Two tables of one fact remain** (Q1, sure; matters most). `ruled` and
  `tangency_certifies_side`, as under question 6. The compiler catches a
  kind missing from `curve_kinds` and neither of these.
- **`tangent` works against its own type** (Q5, sure; matters).
  `SharedBeside` keeps `on` and `off` apart so that a pair refuses no edge
  that runs elsewhere, and `tangencies()` chains them together again. The
  doc of `tangent` calls the result "the nearest that they are tangent
  along", but it is the first that reads, which can be the farthest.
- **A public name that is taken many times over** (Q7, likely).
  `geom_brep::Meeting` joins private enums called `Meeting` in
  `topo/src/census.rs`, `topo/src/boolean/fan.rs`,
  `geom-brep/src/curve_face/composite/walk.rs` and two files of `profile`.
  It says neither "shared curve" nor "tag".
- **A row cites a name that went private** (Q4, likely).
  `work/importgate/a-bar-bent-on-nearly-equal-rings-…` points at
  `section_circle_at`, now `pub(crate)`.
- **Lines not re-wrapped** (Q2, sure; slight).
  `pair_section/coaxial.rs:80` runs two sentences together, and
  `shared_ruling.rs:15` is over-long.

## What was run, and what was not

- **ε 1e-9, 1e-6 and 1.37e-12, both trees**: the edge draw, the doors'
  comparison and the whole bodies. At 1e-9 alone: near-twin surfaces
  (16,195 answers, none lost), folded files, leaned cones, near-equal
  arcs.
- **The edge draw is uneven.** Each pair had a time cap, so a pair that
  marches has few cases: a taper, ball or flare on a bend has 0 to 80 for
  each ε, a straight leg into a bend 1 to 47, and a fast pair up to 3,000.
- **A probe's fault, fixed.** The first draw measured how far an edge
  stands off by the printed parameter, which is wrong for a curve built on
  its own. The figures under question 2 are from a second draw, with that
  fixed, at 1e-9 and 1e-6 on this branch only.
- **Not run**: the repo's own suites, clippy and the gates; the author's
  mutants; Booleans whose operands were imported. Unions of native bodies
  were run, and the bit comparison covers what a glue reads.

`probes.patch` applies to `f9075ce0394`. For main, leave `sided.rs` and its
`mod` out. Each test's variables are read at its head, for example:

    CAD_TOLERANCE_EPS=1e-9 PROBE_KIND=9 PROBE_N=500 PROBE_OUT=out.txt \
      cargo test -p step-import --lib build::edge_draw::draw
