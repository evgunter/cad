# Review of `oneround/profile-far-arcs` (PR 11879)

Frozen head `5a4b03fb11c7217ef4a91f792f70b6d8ddac71f3`, against main at the
merge base `16df1621417`. Nothing later was read. "ε" is the run's tolerance,
and a crossing's depth is how far one segment stands past the other.

## VERDICT

**NOT-MERGEABLE-AS-IS.**

The new reading of whether an arc clears another circle loses ordinary
sketches: a slotted disc or a gear whose points are rounded to 0.1 µm
validates on main and is refused here, a quarter to two fifths of those drawn
(MAJOR 1). And the bound is not asked of an arc that a nearly round
`ellipse_to` leaves, so an arc 1,000 times past it validates, and a crossing
117ε deep reads clear beside it (MAJOR 2, on main too).

The rest of the change held up. Inside the session box and the bound, no
crossing read clear in about 20 million pairs.

## MAJOR

### 1. Arcs on nearly one circle are refused that main reads: ordinary slotted discs and gears

`crates/profile/src/seg.rs`, `arc_clear_of_circle` and `misses_nearest`.
Confidence: sure. DEMONSTRATED. This falsifies C8, and two sentences of the PR
body: "No everyday profile is known to change", and "right on main, wrong here:
0".

The rise at an end is divided by the other radius plus the arc's own reach, so
the margin is about `d · reach / (r + reach)`, with `d` the centres' distance.
Where two arcs were meant to be on one circle and their points were rounded,
`d` is some tens of ε, and the margin falls inside the band whatever the arcs
do. Main measured the miss along the arc, which is millimetres here. The pair
then goes to the carriers, whose internal clearance is in the band one time in
several, and the profile is refused. The arcs themselves are millimetres apart.

A disc of radius 28.3 mm with three slots, its points in metres to seven
decimals (0.1 µm). The three outer arcs' centres come out about 50 nm apart.
It is `x y bulge` per vertex, handed to `test_support::bulge_loop`:

    0.0283253 0 0.4891420044838825   -0.0069775 0.0274524 0   -0.0061134 0.0240527 0
    -0.0124087 0.0214926 0   -0.0141626 0.0245304 0.4891420044838825   -0.0202857 -0.0197689 0
    -0.0177735 -0.0173207 0   -0.0124087 -0.0214926 0   -0.0141626 -0.0245304 0.4891420044838825
    0.0272633 -0.0076835 0   0.023887 -0.006732 0   0.0248175 0 0

    main, ε = 1e-9: OK
    head, ε = 1e-9: between loop 0 segment 0 and loop 0 segment 8, whether two
      circles touch from inside is undecided: margin 4.18e-9 lies inside the
      ambiguity band (1e-9, 1e-8). Recourse: move the geometry, or, if this size
      is intended, tighten the tolerance below 4.181e-10 m — near-tangency: a
      path's "fillet corner" (`fillet`) computes and constructs an exact tangency

How often, over 3,000 random shapes of each kind at ε = 1e-9 and a size of
about 30 mm (`Profile::validate`, both trees, the same input):

| points rounded to | slotted disc: main reads / head reads | gear: main / head |
|---|---|---|
| 10 nm | 514 / 169 | 25 / 21 |
| 30 nm | 1,551 / 584 | 720 / 282 |
| 0.1 µm | 2,645 / 1,986 | 2,354 / 1,370 |
| 0.254 µm (1e-5 in) | 2,893 / 2,790 | 2,851 / 2,646 |
| 1 µm | 2,965 / 2,963 | 2,985 / 2,978 |
| 2.54 µm and up, or not rounded | no change | no change |

The loss goes with the rounding over ε, not with the size: at ε = 1e-6 and
points to 0.1 mm, 168 of 2,338 mixed shapes about 1 m across are lost, and at
1.37e-12 with points to 0.137 nm, 179 of 2,416. In every one of these runs the
change was one way: no such shape was read here that main refused. In pairs,
near-concentric draws lose 3,500 to 3,900 clear answers in 570,000 at each ε.

That disc is a body on main: extruded, revolved whole and in part about two
axes, and lofted, it built at all three ε, six of six.

The recourse does not help such a person: nothing touches, and a fillet has
nothing to do with it. The doc comment says "where the circles are nearly
concentric it reads zero at both ends, nothing is shown, and the pair goes on
to its carriers", but not that the carriers then leave the pair undecided.
`validate::nearly_concentric_arcs_are_told_apart_by_a_few_eps` draws arcs of
5.9 radians only, which overlap in angle, so it cannot see this.

A row worth keeping (red here, green on main):

```rust
/// Three slots in a disc, its points rounded to 0.1 µm: the outer arcs stand
/// on circles some tens of ε apart, and millimetres from one another.
#[test]
fn a_slotted_disc_of_rounded_points_validates() {
    let b = 0.489_142_004_483_882_5;
    let pts = [
        (0.0283253, 0.0, b), (-0.0069775, 0.0274524, 0.0), (-0.0061134, 0.0240527, 0.0),
        (-0.0124087, 0.0214926, 0.0), (-0.0141626, 0.0245304, b), (-0.0202857, -0.0197689, 0.0),
        (-0.0177735, -0.0173207, 0.0), (-0.0124087, -0.0214926, 0.0), (-0.0141626, -0.0245304, b),
        (0.0272633, -0.0076835, 0.0), (0.023887, -0.006732, 0.0), (0.0248175, 0.0, 0.0),
    ];
    let lp = bulge_loop(pts.map(|(x, y, b)| (Point2::new(x, y), b)).to_vec());
    // At the default ε; scale the points with ε for the others.
    assert!(Profile::new(SketchPlane::xy(), vec![lp]).validate(tol()).is_ok());
}
```

### 2. A round `ellipse_to` arc is stored as a circle with its radius unasked, and a crossing 117ε deep reads clear beside it

`crates/profile/src/round_leg.rs`, `as_circle`, called from `validate.rs`
`round_legs` and from canonicalisation. Confidence: sure. DEMONSTRATED. Main
does the same, so this is no regression. It falsifies the claim that the
README, `seg::radius_within_reach` and `judge_pair` now make: the bound is
asked "wherever the loop came from and before anything reads its circle", and
such an arc "is refused before it comes here".

`as_circle` builds through `build_constructed_seg` (or `full_turn` with
`|_| Ok(())`), neither of which asks. It runs after classification, so nothing
asks later. That function's own comment says that "validation asks" the
radius: for this caller it does not.

A box whose right side is `ellipse_to(Stretched { factor: 1.0, .. })`, at
ε = 1e-9 (bound 731,293 m): VALID, with a `SegmentKind::Arc`, at 1.001, 2, 3.3,
10 and 1,000 times the bound. The same at 1.37e-12. The same side drawn by
bulge is refused `ArcPastRoundingReach` at 1.001.

Then a second loop with a notch whose tip stands 12 to 312ε inside that arc.
4,000 draws per row, the depth below the lower of the stored
circle and that circle moved onto its own end:

| radius over the bound | read VALID, main | read VALID, head | deepest |
|---|---|---|---|
| 0.9 to 100 | 0 | 0 | |
| 300 (ε = 1e-9) | 1 of 2,181 | 1 | 26ε |
| 1,000 (ε = 1e-9) | 10 of 2,208 | 11 | 117ε |
| 3,000 (ε = 1e-9) | 42 of 1,940 | 44 | 300ε |
| 1,000 (ε = 1.37e-12) | 20 of 2,165 | 20 | 166ε |
| 3,000 (ε = 1.37e-12) | 48 of 2,235 | 56 | 307ε |

One witness, ε = 1e-9: lens `(0,0) (1,0) (1, 24.924792559513712) (0, …)`,
centre `(-612973888.3546675, 12.462396279756856)`, radius `612973889.3546677`,
the notch's tip at `(0.9999999876488957, 8.232738617839804)`. In exact
arithmetic the tip is 117.0ε inside the stored circle, whose end is 7.5ε off it.

No body comes of it: on main, whose body doors this does not change, the same
side at 1.05 to 100 times the bound was refused by extrude, revolve and loft,
for its stored centre. What is wrong is the profile that says it is valid.

## MINOR

1. **The refusal names an ε that does not read the arc.** `ProfileError::
   ArcPastRoundingReach`, from `PastReach::admitted_from`. A unit chord with
   bulge 5e-8 at ε = 1e-9 is told "eps = 6.87e-9 would read it". At 6.88e-9
   and at 6.95e-9 it is refused as "whether a segment is straight or an arc is
   undecided". This holds for a 1 m chord of every radius from about 3,000 km
   up to where the arc is read as a line. The other two recourses do work.
   Sure, demonstrated.
2. **Far from the origin, more crossings read clear than on main.** Nothing
   bounds the rounding of a small arc's circle once `circle_scale` is gone, and
   the answer to C1's question is that nothing does. Pairs about 700 km out at
   the least ε, whose stored arcs pass validation's own checks: crossings deeper
   than 10ε read clear went from 70 to 78 in 79,011, and from 40 to 66 in
   59,117. For arcs taken as constructed, from 5,483 to 9,590 in 967,626. One
   that main called a crossing: 12.2ε deep, an arc of 1.3 m at
   `(-205870, 913983)`. I could not carry one into a whole profile: 0 of 480,000
   two-loop profiles with a corner 12 to 60ε past a side validated on either
   tree. `geom-core`'s README promises nothing past the box, but `lib.rs` now
   says that such a sketch is accepted because "a sketch plane may bring them
   inside", and `profile/README.md` says without a condition that validation
   "never admits" a crossing past the band. Sure, demonstrated.
3. **`judge_pair`'s doc comment claims that the two orders agree, with a reason
   that does not cover it.** "Neither order … reads clear what the other reads a
   meeting: an arc whose carrier would round apart … is refused before it comes
   here". In the same far draws 7 pairs of 79,011 part that way (8 on main). A
   small arc far out is not refused, nor is MAJOR 2's. Sure, demonstrated.
4. **Two open tracker rows rest on the charge that this removes.**
   `work/profile/circle-side-reads-a-far-segment-ends-rim-uncharged.md`
   proposes to read a line's far end "through `end_clear_of_circle`'s charge",
   and says that PR 5552's sweep found the witness that made that charge.
   `work/profile/computed-points-read-uncharged-where-err-means-no-contact.md`
   is its sibling. Neither is touched, so the first now proposes a remedy that
   does not exist, and its open question has grown to cover the certificates as
   well. Sure, read.
5. **The gates' own descriptions still tell of the charge and of the apex.**
   `validate.rs:168` (`CircleEndClear`: "past its rounding"), `validate.rs:169`
   (`CircleExtremePastArc`: "chordal defect from the apex … plus its rounding |
   ×1/cos(θ/4) near full arcs"), and `gate.rs:141` and `gate.rs:143`
   ("charged"). The table is the crate's list of what each margin is, and two
   rows of it now describe other margins. Sure, read.
6. **`ArcBelowSceneResolution` still explains itself by the old rule**, to the
   user too. `validate.rs:674-679` gives the headroom as `K·ε/(n·2⁻⁵²)` "for
   the check's stated rounding bound of n ulps", and the message says "the
   largest magnitude at which the check's f64 rounding stays inside the
   tolerance band". It is now the run's rounding reach, one number for every
   check. Sure, read.

## NOTE

1. `misses_nearest`'s doc comment calls each rise "a number no greater than
   one: metres risen for a metre along". For `arc_clear_of_circle` it is
   neither: `(p − c)/(r' + reach)` can be longer than one (a short arc of a
   large circle beside a small far one), and near a common centre it is almost
   nothing, which is MAJOR 1. The margin is a sine times two lengths over a
   third, and only its sign means what the comment says. Sure.
2. The sentence that an end on the wrong side is harmless holds, by reading: a
   distance changes by at most `δ` over `δ`, and the ends themselves are read.
   Its figure `δ²/r` is not the figure for a centre near the arc, where it is
   `δ²` over the distance to that centre. Likely.
3. The two rules of `misses_nearest` are right, and at a half turn they agree.
   Over a box whose sweep straddles a half turn, `select_le_zero` hulls both
   arms, so it is definite only where both rules are. Read only.
4. Over `Interval`, a radius that straddles the bound is refused outright, not
   escalated, as in the body's door: "its carrier stores a radius reaching
   [-7.2405e3, 2.2617e4] m past the 7.3129e5 m". Some members of that box
   validate, and the sentence reads badly. Sure, demonstrated.
5. With the stored carrier's magnitude left out of `check_carrier`'s scale, all
   1,072 fast rows stay green. Only the far-origin half of that rule has a row.
   Sure, demonstrated.
6. The slow row's own margin is wide: with the bound asked nowhere, it passes
   at 3 times the bound and fails at 30. So it does not show that the bound is
   where it has to be. The PR body says 300. Sure, demonstrated.
7. An ellipse arc's semi-axes are not asked against the bound, though a body
   keeps that carrier too. The README speaks of a radius only, and no row says
   that the other half is left. Read only, likely.
8. `lib.rs` said that a size check "is a kernel-wide boundary, … not a per-crate
   ad-hoc test, and lands as its own design item". The PR replaces that
   paragraph with a per-crate check, and its body does not mention the sentence.
   Likely.
9. The body's plain sizes undersell the refusal. At ε = 1e-9 a 10 m chord is
   refused below a bow of 17 µm, a 100 m one below 1.7 mm. By `L²/8r`.

## Claims

| claim | result |
|---|---|
| C1 no crossing reads clear | **stands (executed)** within the bound and the box, for pairs. Falsified past the bound by one door (MAJOR 2, whole profiles) and far outside the box (MINOR 2, pairs) |
| C2 `misses_nearest` is right | **stands (executed and read)** as to what it certifies. What its margin means is misstated (NOTE 1), and its scale loses profiles (MAJOR 1) |
| C3 the ends | **stands (executed)** inside the box, with ends beside the nearest and farthest points and a table's end up to ε off its circle. Falsified far out (MINOR 2) |
| C4 no body lost | **stands (executed)** for arcs past the bound: on main, a box with one bowed side, drawn in, out and by `ellipse_to`, at 1.05, 3 and 100 times the bound and three ε, by extrude, four revolves and loft, built nothing. **Falsified** by MAJOR 1's disc, which built by all six. Sweep along a path, `pncad`, Python and the viewer: read only |
| C5 who else reads a far circle | **falsified** (MAJOR 2). A path's fillet and open path read arcs whose radius is not asked, and validation asks those later: read only |
| C6 the refusals | **falsified in part** (MINOR 1). The text, the bound and the order against a flat arc: executed. The order against `NearFullArc`: read only. An arc past the bound whose ends also miss its circle is refused for its radius: executed |
| C7 over a box | **stands (executed in part)**: 4,000 table boxes near a half turn, none admitted with a refused member, but none was admitted at all, since a table's own start check is undecided over a box. The hull at a half turn: read only |
| C8 nothing lost on ordinary sketches | **falsified** (MAJOR 1). Rounded rectangles, slots, cams, C-rings, D-shapes, crescents, curved slots and tangent lobes: no change in 24,000 at 0.1 µm. Shapes not rounded: no change, near and 900 m out |
| C9 rows can go red | **stands (executed)**, with NOTES 5 and 6; the table is below |
| C10 sentences nobody changed | **falsified** (MINORS 3 to 6, and Style) |

**C9, mutants.** Each was switched at run time in one build of the head, over
the 1,072 fast rows and the slow row, at ε = 1e-9.

| planted | fast rows red | slow row |
|---|---|---|
| radius asked nowhere | 6: `a_constructed_full_turn…`, `a_full_turn…`, `a_tables_arc…`, `each_verbs_arc…`, `a_far_arc_is_stored…`, `the_rows_three_radii…` | green |
| not on a table's arc | 2: `a_tables_arc…`, `a_far_arc_is_stored…` | green |
| not on a constructed arc | 2: `each_verbs_arc…`, `the_rows_three_radii…` | green |
| not on a table's full turn | 2: `a_full_turn…`, `a_constructed_full_turn…` | green |
| not on a constructed full turn | 1: `a_constructed_full_turn…` | green |
| the two rules swapped | 7, among them `a_cap_beside_a_near_full_arcs_gap…` and `seg_reach_fuzz` | red |
| the lesser rule for both (the `min`) | 5, `a_cap_beside…` among them | red |
| the other for both (the `max`: only refuses more) | 2: `an_arc_reads_clear_from_the_bands_edge_on`, `a_filleted_rectangle…over_a_box` | green |
| the rise's sign for the farthest point | 14, `an_arc_read_clear_of_a_circle…` among them | red |
| the rises over the centres' distance | 1: `an_arc_reads_clear_from_the_bands_edge_on` | green |
| the rises over the other radius alone | 2: that row and `an_arc_read_clear_of_a_circle…` | green |
| `end_clear_of_circle` turned | 27 | red |
| the read-back's scale left out | 5 | green |
| `check_carrier`'s carrier scale left out | **0** | green |
| the slow row's bound by 3, and asked | — | red: the arcs are refused, and its floor on slivers fails |
| the slow row's bound by 3, asked nowhere | — | **green**; by 30, red |

## Spec deviations

The spec is `work/oneround/a-profile-arc-is-read-from-its-far-centre-and-charges-the-rounding.md`.

- **It asks for readings "posed so that they lose nothing at a large radius"**,
  from a point of the arc. The unit refuses the radius instead. Reported, in
  the PR body and in the row's closing section.
- **"The rule" it names, conics held about their vertex, is not met by
  `Arc2`.** Reported ("no vertex form was needed").
- **It lists six charging sites, the ellipse's checks among them.** All six
  charges are gone. The ellipse's carrier has no bound in their place: SILENT
  (NOTE 7).
- **The row's own finding was edited as it was closed**, adding "though not
  each of them by a wrong answer". SILENT in the body, and harmless.
- **What the miss is measured in changed from metres along the arc to a scaled
  sine.** The body tells of the new reading and not of what it loses: SILENT
  (MAJOR 1).

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 on `seg.rs`, `validate.rs`
and `session_box.rs` alone. **The ones that matter most are 1, 2 and 5.**

1. **Three ways to build an arc's segment, and only one asks its radius** (Q1,
   Q7). `seg.rs:586` `build_constructed_seg`, `seg.rs:379-394` `build_seg`, and
   `seg::full_turn` with a closure that each caller writes. Whether the bound
   was asked is held by a sentence in a doc comment, and MAJOR 2 is the caller
   that the sentence got wrong. `path.rs:5729` and `path/open.rs:426` are two
   more callers to look at. Nothing in a `Seg`'s type says which it is. Sure.
2. **A margin in metres that is no length** (Q7, Q5). `seg.rs:2866`: a sine,
   times a length, over a sum of lengths, times a length, read against a band
   in metres. It took four sentences to say what it means and one of them is
   wrong (NOTE 1). The gate that it feeds is the same gate as before, whose old
   margin was a length along the arc, so a reader who knows the gate misreads
   it. Sure.
3. **A radius wears a point's clothes** (Q1, Q7). `geom/src/cover/stored.rs:43`
   adds `Radius`, "No point, but a circle's radius", to an enum called
   `StoredPoint`. `seg.rs:753` then asks it about `Point3::origin()`, in a 2D
   crate, to say "nowhere in particular". `PastReach::recourse` needs an arm of
   its own for it. Probably the class is any length that the reach is asked of
   alone. Sure.
4. **Two bounds that differ by 2√3 and share a name** (Q1). The radius is held
   to `stored_extent_width` (731 km at 1e-9), and the read-backs to
   `rounding_reach` (2,533 km). The variant is `ArcPastRoundingReach`, its
   function is `radius_within_reach`, and the README says "inside the run's
   rounding reach" of the other one, four lines above. Likely.
5. **A premise removed, and cited elsewhere** (Q4). Beyond MINORS 4 to 6:
   `seg.rs:1797-1799` and `seg.rs:2143` still say that a reading "resolves only
   to about `scale·2^-52`" and that a caller "can then say how finely", which no
   caller says now; `path.rs:1770-1773` keeps the same figure in the doc
   comment of an error whose field for it was deleted. The class is every
   sentence with `2⁻⁵²` or "ulps" in `crates/profile`. Sure.
6. **Tests that still tell of n ulps** (Q4). `tests/
   table_arcs_inside_scene_resolution.rs:4-6` ("at each check's stated rounding
   bound") and the doc comment of its first row ("a fiftieth of the one-ulp
   resolution scale"); `tests/arc_read_back_sweep.rs:314` keeps a
   `LANDING_ULPS = 16` of its own after the crate's was deleted, in the row that
   says it checks the crate's rule. Sure.
7. **A test-only gate that names the wrong decision** (Q5). `seg.rs:238` maps
   `PastRoundingReach` to `Gate::ArcCarrierResolution`. The decision that
   refuses is `SessionBoxRead::StoredReach`, as the ε audit's golden records.
   It is `#[cfg(test)]`, so it can mislead only a test. Sure.
8. **The same file is told of one arc and lists six** (Q4). `pncad/src/
   prelude.rs:241-244` counts "six arms besides" that carry a `SegmentRef` and
   names four of them. `ArcPastRoundingReach` is one more, and the two ellipse
   arms were already missing. Sure.
9. **A claim that rests on a measurement with no register** (Q6). "Nothing
   builds from one past it" (`README.md`, `lib.rs`, the closed row) rests on a
   run that was not kept. If a body's door later reads a far arc, nothing goes
   red, and the profile refuses what would build. Likely.
10. **The near-concentric row cannot see near-concentric arcs that are apart**
    (Q3). `validate.rs`, `nearly_concentric_arcs_are_told_apart_by_a_few_eps`:
    both arcs turn 5.9 radians, so its "clear" is nested circles alone, and its
    title promises more. Sure.
11. **The half-turn boxes have no fast row that is about them** (Q3). The two
    rows that go red when `max` is used for both are about where a reading
    starts and about a filleted rectangle over a box. Both catch it by the way.
    Unsure.
12. **Messages lost a number and gained nothing** (Q7). `path.rs:3049`: "a
    tangency the scene cannot resolve at lengths of about {scale}". The figure
    that said how coarse was the part a person could compare with ε. Likely.
13. **"This refusal may indicate a kernel bug worth reporting" ends a refusal
    that is by design** (Q5). It comes with the shared ending, and here the arc
    is simply too flat. Likely.
14. **Small text.** `seg.rs`, the doc comment of
    `an_arc_read_clear_of_a_circle_is_clear_of_it`, has a line left unwrapped,
    and so has `m4_pr6_eps_diff.rs:154`. `gate.rs:145` said "charged" of the
    foot before this PR and still does. Sure.
15. **`stored_past_reach` skips a radius that is no finite number** (Q2). Its
    comment says that the checks which name such a datum come later, and lists
    a body's checks. In a profile it is the arc's own checks that do it, which
    nothing says. Unsure.

## Rubric

- **Idiom and structure: 3.** One predicate for the bound, shared with the
  body's door; but whether it was asked depends on which builder a caller took
  (MAJOR 2).
- **Test quality: 3.** Thirteen of the fourteen mutants of the code are caught
  by a fast row; but nothing reads two rounded arcs of one circle, the plainest
  shape that the changed line serves (MAJOR 1).
- **Doc and comment honesty: 2.** "Wherever the loop came from", "no everyday
  profile is known to change", and the gates' table are each false as written.

## What was executed

At ε = 1e-9, 1.37e-12 and 1e-6 unless it says otherwise.

- **Pairs of segments**, a generator and a `__float128` judge of my own, each
  pair read by both trees in eight orders: 10.8 million near the origin (six
  kinds of draw: through one place, near-concentric, an end beside the nearest
  or farthest point of an arc by a line or an arc, arcs about a half turn, and
  general); 10 million about 700 m out, at two ε; and about 13 million from
  1 km to 1,000 km out. In the first two sets no crossing of any depth read
  clear, and no pair read clear one way and a meeting another, on either tree.
- **Whole profiles**: about 300,000 drawn as a person would, both trees; 64,000
  with MAJOR 2's arc; 480,000 two-loop crossings far out.
- **The refusals' texts and recourses** on nine tables, both trees.
- **Boxes**: 4,000 at two ε, 20 members each, head only.
- **`profile`'s suite at the head**, with an inert probe module added: 1,105
  passed at 1e-9, slow rows included. Its 1,072 fast rows passed at the
  other two ε as well.
- **Fourteen mutants of the code and three of the slow row**, as above. The slow
  row alone three more times: green.
- `scripts/work.py lint`: 0 problems.
- **Bodies**: 16 profiles at three ε on main, by extrude, four revolves and a
  loft. The same example was not run at the head, whose refusals of these
  sketches come before any body.

**Only read:** the callers in `path.rs` and `path/open.rs`, `Interval` at a half
turn, `editor-core`, `viewer` and `pncad` (whose tag and exhaustive lists have
the new variant), the diffs of the re-cut rows, and the tracker. **Not done:**
clippy, the dependent crates' suites, a viewer or Python session.
