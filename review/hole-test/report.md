# Review: the hole test reads the face's own plane (PR 12444)

Head `b7a2afcb2bd0073d2010c477463b158d51f44f12`, against main
`e88b00ca2873688321b5039840b74d3267d1b146`.

## VERDICT: APPROVE-WITH-FIXES

No MAJOR. In every body that I built, whatever main answers the branch
answers too, with the same value. It also answers bodies that main refuses,
in the shell and the split as well as in the draft. The fixes are one stale
message and one missing row; neither changes what the guard decides.

"Main" below is a run-time switch in my clone that puts back main's reading
(the plane through the loop's first corner, in `certify_plane` and in
`side_of_run`'s check). It is not a second build of main. ε is the band's zero.

## Findings

**MINOR 1. The shell and the split are cured too, and no row holds them.**
`crates/sweep/tests/a_draft_reads_a_hole_on_its_face.rs`; PR body, "Rows".
The PR speaks of drafts alone. On the author's own three plates main refuses
the shell through the top at all four height pairs, and the split at y = 0.1
likewise (`RingHoming(Escalated { decision: Plane })`); the branch builds both
to their closed-form volumes. So a later change that puts the old reading back
in `shell/outline.rs` or `chord_join.rs` alone leaves the new draft rows green.
The row under "A row worth keeping" is green on the branch and red on main's
reading at 1e-9, 1e-6 and 1.37e-12. Confidence: sure.

**MINOR 2. The refusal's message still says that only the normal counts.**
`crates/topo/src/containment.rs:508`, `impl Display for OffPlane`. It prints
"it is not planar, or the normal is not its plane's". After this change a
plane with the right normal and a wrong origin refuses the loop as well, and
that is the new way to meet the message. The doc of `OffPlaneCause::Loop` was
updated and its `Display` was not. Confidence: sure.

**NOTE 3. "A body's corners are on their faces to ε" is not shown for a body
in the middle of a boolean.** `chord_join.rs`, `side_of_run`; the table in the
PR body and in the closed row. `boolean/reduce.rs` (module docs, from line 49)
splits both operands' edges at one shared point. Such a point may be up to ε
off the second edge, whose own ends may be up to ε off the face, so by reading
a new corner could stand up to 2ε off. If a whole run stood between 1ε and 2ε
off on one side, main would answer and the branch refuse. I aimed two probes at
it (123 and 210 booleans of each kind asked) and the furthest that the guard
read anything off its plane was 0.991ε, so I have no case. The table's argument is thinner here than
it reads, and the cost would be a refusal and never a wrong answer.
Confidence: likely that the argument has the gap; unsure that a body reaches it.

**NOTE 4. The caller table is incomplete and one entry is misdescribed.**
The PR body and
`work/oneround/a-drafts-hole-test-adds-two-corners-stand-offs-and-refuses-a-body-within-eps.md`.
The draft's other use (`draft.rs:1888`) is not "its check of the result". It is
inside `turned_over`, which asks at a built point, on the faces before and
after, only to name a wall in a refusal. `nest` has three callers, and two are
not named: `record_islands` (`splitting/finish.rs:1151`) and `plane_section`
(`splitting/section.rs:407`). I read both, and each hands the split's own
plane, so the conclusion stands. Confidence: sure.

**NOTE 5. At the least ε a far origin costs up to 0.14ε on an edge's range.**
`certify_plane`, `cover.range_along(origin, normal)` (`containment.rs:1943`).
The corners and the query go through `geom::plane_offset`, which is
compensated. An edge's range is a plain difference and dot product. On main
that difference was short, since it began at the loop's own corner; now it is
as long as the distance to the plane's origin. Over 40,000 random planes in
the session's box, with the origin nearest the world's, the plain reading's
error is 0.138ε at worst and 0.019ε rms, against 0.0002ε from an origin beside
the loop. So an edge that stands more than about 0.86ε off can read in the
band and be refused. No body of the 120 that I split that way was lost.
Confidence: sure of the numbers; likely of the consequence.

**NOTE 6. `nest` takes any refusal of this guard for "not inside".**
`crates/topo/src/splitting/section_loops.rs`, `encloses` in `nest`. It matches
`Ok(In)`, so a refused read makes the hole unplaced, or, where outlines are
nested, can leave an outer one as the only encloser and place the hole there
without a word. This predates the PR, and the branch makes it rarer. It is
where a refusal of the guard could turn into an answer. Confidence: sure of
the reading; unsure that a body reaches the nested case.

## The claims

**C1, no production caller hands a plane off its loop: stands (executed on
what I built; the general argument read only, see NOTE 3).** I logged each f64
call of the guard, with the furthest datum off the plane in ε.

| caller | calls | furthest, this head | furthest, main's reading | past ε on main | past ε here |
|---|---|---|---|---|---|
| `ring_side` | 5,848 | 0.991 | 1.364 | 126 | 0 |
| the shell's outline | 2,702 | 0.991 | 1.650 | 143 | 0 |
| `rings_nest` | 4,062 | 0.990 | 1.650 | 114 | 0 |
| `nest_hole_sections` | 436 | 0.978 | 0 | 0 | 0 |

These are plates glued at random heights, booleans across their tops, grooves
that enter at an edge, and drafted walls. The suites add 425 calls by
production callers, none past ε here. `record_islands`, `plane_section`,
`nest_slit` and `turned_over` I checked by reading. The split's plane keeps its
origin and normal bit for bit from `SplitPlane`, and `classify_vertices` reads
an old corner by the same function at the same band, so an ON corner reads in
the guard exactly what it read there.

**C2, nothing that main answers is refused: stands (executed).** No case in
any family, and no case where both answer and the volumes differ.

| family, at ε 1e-9 | both answer | only this head answers | only main answers |
|---|---|---|---|
| glued plates, split across | 113 | 4 | 0 |
| glued plates, shelled | 106 | 11 | 0 |
| glued plates, drafted | 212 | 22 | 0 |
| glued plates with a tower, split within ε of the step | 72 | 0 | 0 |
| bars cut, joined, met across the seams | 226 | 2 | 0 |
| grooves from an edge | 567 | 3 | 0 |
| a leaned wall that holds the hole, drafted back | 148 | 9 | 0 |
| a tube split or sectioned within 1.05ε of its foot | see below | 0 | 0 |

The rest refuse alike on both, in other steps (`SliverVertex`, `SliverSector`,
`VertexOnFace`, a loop's boundary). Most tube cases end that way, so that
family tests little. Glued plates at 1e-6 and 1.37e-12 (26 unions each) agree:
none lost. A wall's stand-off grows by the ratio of the cosines when it is
drafted back; a result past ε is refused before the guard is asked, and alike
on both. Import I did not run or trace; its bodies are held to the same at-rest
check, by reading.

**C3, a far origin does not cost the answer: stands (executed), with NOTE 5's
margin.** 120 splits by oblique far planes at 1.37e-12: 92 build on both, 28
refuse alike on both, all in other steps.

**C4, the guard still guards: stands (executed).** The new row refuses 20ε off
either way, each by its own cause. Past the guard I asked 200 points per flat
loop on seven bodies with lines, circles, an ellipse and splines, on planes
tilted and moved within ε. No definite answer changed: In stayed In and Out
stayed Out, and one point that main left open near the band's edge now reads In. The one loss is at the boundary (so C2 is a claim about the verbs, and not
about every direct call). A point up to about 1.9ε across
from an edge now reads `Escalated { Boundary }` where main read `OnBoundary`,
because the boundary is read by distance in space. That is a refusal. By
reading, two data are still at most 2ε apart, as on main, and only the distance
from the query to the first corner widened, from ε to 2ε. I found no reading
after the guard that relies on the narrower one.

**C5, over a box: stands (executed).** A lamina with a hole at `Interval`, its
plane moved or raised by an interval 0 to 0.45ε wide, in three poses, 24 points
each (1,440 reads): the count answered is the same on both readings at every
width. Above 0.45ε the fixture itself is refused.

**C6, `side_of_run`'s check: stands (read only).** The check and the test now
take the same `plane`. The check fires where a point is definitely past the
band, as before, and now also runs where the run has no corner. Not weakened.

**C7, the rows can go red: stands (executed).**

| mutant | rows red |
|---|---|
| main's reading, loop and query | `a_loop_and_a_query_are_read_on_the_plane_that_is_handed`; both draft rows |
| origin ignored for the query alone | the same three |
| origin ignored for the loop alone | the same three |
| the loop's check dropped | the first of them; `a_plane_the_loop_or_the_point_is_not_in_refuses` |
| the query's check dropped | the same two; `each_walk_site_tags_its_decision` |

The tests that handed an axis through the world's origin did so because the
doc said that the plane was "read for its axis alone". I read each one changed,
and none asserts that the origin is ignored, so no intent was lost.

## Spec deviations

Against the closed row: none in the code. The cure and both "Done" rows are as
it says. SILENT: the wrong description and the missing callers of NOTE 4, and
the two cured verbs of MINOR 1.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q7, Q8. Q6 had nothing to read: no deviation is
disclosed. The two marked * matter most.

- **\* S1 (Q4).** `crates/topo/src/containment.rs:508` and `:2135`. Two texts
  keep the old premise. The `Display` is MINOR 2. The doc of the arc crossings
  rests on "the plane through the loop of normal `normal`", which
  `certify_plane` no longer certifies as such: the plane is the caller's, and
  the loop is within ε of it. The class is prose that names the plane by its
  normal alone. Confidence: sure for the first, likely for the second.
- **\* S2 (Q5, Q8).** The closed row's table. It reads as an exhaustive list of
  callers and is not one, and "the same" stands in for the argument in the one
  place where the argument is different, a body that is being built (NOTE 3). A
  later reader will take it for a proof. Confidence: sure.
- **S3 (Q7).** `containment.rs:1931`, `steps.first().ok_or_else(corrupt)?;`.
  The value was the origin and is now thrown away, so the line is an emptiness
  check written as a lookup. It does not say why an empty loop is corrupt here.
  Confidence: sure that it reads oddly.
- **S4 (Q1).** `chord_join.rs:8063`. The debug check and `point_in_loop`'s query
  read now ask one question of one plane, one line apart. In a debug build a
  point past the band panics, and in a release build it returns the typed
  refusal. The first was less redundant while the plane was rebuilt. Other
  users of `Held::in_band` just before a certified read are where I would look
  for the same. Confidence: likely.
- **S5 (Q2).** `crates/topo/tests/review_m3_pr3_pil.rs`, `n_z`, "The plane of
  every prism's top". That holds because each fixture here is 1.0 high, and
  nothing ties the two. A prism of another height fails as `OffPlane`, so it is
  loud. Confidence: sure, and small.
- **S6 (Q3).** `a_draft_reads_a_hole_on_its_face.rs:34`. The tilt of 0.4 passes
  on main as well. It is a control, and only the doc's "past a tilt of half an
  ε" hints so. Confidence: sure, and small.

## Rubric

- **Idiom and structure: 5.** The caller's plane goes in whole, and a rebuilt
  plane and an `Option` go out of `side_of_run`.
- **Test quality: 4.** Every mutant goes red on at least two rows and the
  volumes are closed forms; the shell and the split have no row.
- **Doc and comment honesty: 4.** The contract's docs are right and say why; one
  message is stale and the caller table overstates.

## What I ran, and what I only read

Ran, each after a `Compiling` line for its crate: 43 rows of `topo` and 4 of
`sweep` on this head, and again on each of five mutants; eight probe families;
the row below on both readings at three ε. Of 42 other `sweep` modules about
these verbs, each given 45 s: 68 rows passed, 21 modules were cut off by the
limit, and one row failed,
`a_box_with_a_round_standoff_along_z_splits_on_the_cutaway_plane`. It fails
with the same number on main's reading, by its quadrature's pads, and
`work/green/main-red-ten-sweep-slow-rows-red-at-0bc2bfd6e-on-an-optimized-dev-build.md`
already lists it. I did not repeat the author's fast rows or the gates; the PR
body says that their results are still to come.

Only read: C6, the callers named so under C1, import, and NOTE 6.

## A row worth keeping

For `crates/sweep/tests/a_draft_reads_a_hole_on_its_face.rs`.

```rust
/// **The same three plates, hollowed through their top and split beside the
/// hole.** The shell places the hole's offset in its outline and the split's
/// join homes the hole's ring, each on the merged top. Red where either is
/// read off the plane through another corner.
#[test]
fn plates_glued_at_heights_under_eps_apart_shell_and_split_round_the_hole() {
    let eps = tol().eps();
    let volume = |body: &topo::AtRestBody<f64>| {
        let resolution = topo::test_support::pinned_resolution(tol());
        topo::mass_properties(body, tol(), resolution)
            .unwrap()
            .enclosure
            .volume
    };
    let is =
        |got: f64, want: f64| assert!((got - want).abs() < 20.0 * eps + 1e-12, "{got} for {want}");
    for (up, down) in [(0.55, 0.5), (0.6, 0.6), (0.3, 0.8), (0.9, 0.9)] {
        let hole = [(0.3, 0.3), (0.3, 0.7), (0.7, 0.7), (0.7, 0.3)];
        let plate = |x: f64| rect((x, x + 1.0), (0.0, 1.0));
        let holed = at_rest::<f64>(slab(&[&plate(0.0), &hole], (0.0, 1.0 + up * eps)));
        let middle = at_rest::<f64>(slab(&[&plate(1.0)], (0.0, 1.0)));
        let third = at_rest::<f64>(slab(&[&plate(2.0)], (0.0, 1.0 - down * eps)));
        let glue = |a: &topo::AtRestBody<f64>, b: &topo::AtRestBody<f64>| {
            let out = topo::union(a, b, tol()).unwrap();
            out.body().unwrap().body.clone()
        };
        let all = glue(&glue(&middle, &holed), &third);

        let top = facing(&all, [0.0, 0.0, 1.0], [0.5, 0.1, 1.0]);
        let cup =
            crate::common::shell_flat(&all, 0.05, &[top], tol(), geom_core::WorkAllowance::ONE)
                .unwrap();
        // The plates less the hole, less the cavity round the hole's wall.
        is(volume(&cup.body), (3.0 - 0.16) - 0.95 * (2.9 * 0.9 - 0.25));

        let y = Point3::new(0.0, 0.1, 0.0);
        let at = topo::test_support::split_plane(y, geom_core::Vec3::unit_y(), tol());
        let halves = topo::splitting::split(&all, &at, tol()).unwrap();
        is(volume(halves.below.body().unwrap()), 0.3);
        is(volume(halves.above.body().unwrap()), 2.7 - 0.16);
    }
}
```
