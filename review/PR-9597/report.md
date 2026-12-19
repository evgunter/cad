# Review of PR 9597: the Boolean's gathered cone takes the direction picture

Frozen head `c09532049ebe1bce0290902dbc3e879a1d3b424f` (the checkout was at
it), merge base `ce93c607bac7fc6022a15c1761b044fe1c77ea7a`. Nothing later
was read. No other review of this PR was fetched, read or glimpsed.

## VERDICT: NOT-MERGEABLE-AS-IS

I found no reach in the diff that is wrong against the consumed-extent
bullet. What blocks it as it stands:

1. the gate is red on the frozen head (`gate ok: failure`), on a row in a
   file this PR edits, and the PR body says the slow rows of the edited
   files pass;
2. the two arms of `Dir::of_bound` that carry the unit (a curved bound's
   reach, a divider's reach) are pinned by no test: putting the old lever
   back in either passes everything;
3. the differential behind "no verdict moves" could not have seen a move,
   and a class that moves from decided to refused exists and is not
   reported, where the unit's row sends such a class to Ev before landing.

## Findings

### MAJOR 1. `crates/topo/src/link/dir.rs`, `Dir::of_bound` (the `Conic` and `Bisector` arms): no test goes red when the cone is handed the old lever. DEMONSTRATED. Confidence: sure.

The unit's delivery for a curved bound and for a divider is one line each
in `of_bound`. Four mutants there survive topo's whole fast set (5358
tests) and the slow rows of the touched files (359 tests): the `Conic`
arm at `Exact(extent)` (the base's lever, so the unit undone for curved
bounds), the `Conic` arm at its bound from above alone, the `Bisector`
arm at `Exact(arm)` (the base's lever), the `Bisector` arm from above
alone. The rows the PR adds for M1 to M3 read the record on
`BoundSupport` (`Departure::support`, `Bound::support`); none reads what
`of_bound` makes of it, and only the chord arm has a row through
`of_bound` (`a_chords_bound_holds_its_far_vertex`). Five more mutants
of mine survive the same sets, all of the shape "a reach known between two
bounds is read at one": a refine cut's far side from below alone, an
edge's reach into `cut_reach` from below alone, and the bound from above
alone for `vtxfac`'s query edge, `recl`'s flanker and `recl`'s line. No
row at any of the four sites holds a reach that is not exact.

Command (each mutant switched by an environment variable in one
instrumented build, `review/PR-9597/instrument.patch`):
`RV_MUT=<m> cargo nextest run -p topo --profile ci`, then the same with
`--ignore-default-filter -E 'test(/^(boolean::(cone_fuzz|offer_rows|recl|sectors|vtxfac|refusal_routes)|bound_side|link::|star::)/)'`.
Output, fast set: `5358 tests run: 5357 passed, 1 failed` for a1, a2, a3,
a4, a8, a9, a10, a12, a14, the one failure in each being
`link::tests::the_link_decides_only_through_its_doors`, which scans the
source and trips on the instrument's own lines (it fails the same with no
mutant switched on). Slow rows: `359 tests run: 357 passed, 2 failed` for
none, a1, a2, a3, a8, a9: the doors row again and the main-red row of
MAJOR 2.

A row that kills the two `Conic` mutants is under "Rows the fix pass can
lift".

### MAJOR 2. `crates/topo/src/boolean/offer_rows.rs`, `boolean::refusal_routes::offer_rows::every_withdrawn_tolerance_stays_withdrawn`: the gate is red on the frozen head and the PR body says these rows pass. DEMONSTRATED (red CI row; not caused by this diff). Confidence: sure.

Run 50440653741, job "slow set (the tests this diff adds or edits)":
`19 tests run: 18 passed, 1 failed`, and the check `gate ok` concluded
`failure`. The panic: `transverse_frame_reach_past_tangency: at
4.949999999999999e-10 the withdrawn offer meets MarchRefuses("limb 3
(uniqueness tube) is undecided"): Pass`. I ran the row on the frozen head
and on the merge base `ce93c607b`: red on both, same message, so the diff
did not cause it. It is filed and open on main
(`work/green/main-red-a-withdrawn-offer-meets-a-march-refusal-at-the-transverse-frames-reach-past-tangency.md`).
The PR adds one fixture line to `offer_rows.rs`, which is what selects the
row. The PR body's "Slow rows of the edited files ... passes 328/328" used
the filter `^(boolean::(cone_fuzz|offer_rows|recl|sectors|vtxfac)|...)`,
which cannot match `boolean::refusal_routes::offer_rows::`, so the red row
was never selected locally and the body does not mention it.

### MAJOR 3. PR body, "Every verdict that moved": the differential could not see a move, and a decided-to-refused class exists that is not reported. DEMONSTRATED at the site with sectors stated by hand; that a body built through the public API reaches it: likely.

What the meter could see. I logged every `Conic` and `Bisector` bound
handed to `Dir::of_bound`, with the base's lever (`extent`, `arm`) beside
the new reach. Topo's fast set: 4634 such bounds; 4606 carry a reach equal
to the old lever bit for bit, 16 differ from it by a few ulps
(`0.19999999999999996` against `0.20000000000000007`), 12 are `Interval`
enclosures of the same length a little wider; only 2 of the 4634 are
`Conic`. Slow rows of the touched files: 54,009 more, every one equal
(33,145 of them `Conic`; the fuzzers' and rows' fixtures state `reach`
as `Exact(extent)`; my own probe's 12 bounds are left out of the count). So across both sets no curved bound, no corner divider
and no refine cut reached the cone at a length different from the base's.
Equal verdicts are then what any implementation of the reach would give,
including a wrong one; MAJOR 1 is the same fact seen from the tests. I did
not instrument `sweep`, `verbs` or `pncad`.

A class that moves. With the numbers of the unit's own departure row (a
curved bound of extent from below 20 whose reach from the vertex is
between √101 and 11), as one edge of a partner's octant corner, and a
100 m line edge leaving `t` rad off it, at ε 1e-9 (zero 1e-9, escalate
1e-8):

| `t` | head | old lever put back (`Exact(extent)`) | from above alone |
|---|---|---|---|
| 5e-10 | in band (`link_wedge`) | in band, or `On` inside the face | in band |
| 6e-10 to 9e-10 | in band (`link_wedge`) | `Out` beside the face, `On` inside it | in band |
| 9.5e-10 | in band (`link_wedge`) | `Out`, `On` | `Out`, `On` |
| 1e-9 | `Out`, `On` | `Out`, `On` | `Out`, `On` |

So for a tilt whose reading at the old lever clears the escalation and at
the reach does not (a factor `extent / reach` wide, 2 here), the base
decided `Out` or the published `On` and the head refuses in band. The
head's reading is the one the bullet asks for (the base read the bound
past where the edge runs); the direction is toward a refusal. The unit's
row says a class of valid bodies that newly refuses goes to Ev on the PR
before it lands, and the PR body reports "none". The class is narrow in
the same way PR 8333's was. I built it at `cone_classes` with sectors
stated by hand, not as two bodies through `boolean`.

### MINOR 4. `crates/topo/src/star/walk.rs`, `Divider::reach` and `Star::cut_reach`; `vtxfac::cone_classes`, `recl::resolve_edge_edge`: the loud refusal is not only the apex's, and none of its five arms has a row. BY-INSPECTION. Confidence: likely.

`Divider::reach`'s own doc gives two sources of `None`: an apex ruling,
and "a cut whose far side has no extent" (`cut_reach` returns `None` where
a weight's sign is not decided, where a neighbouring bound has no reach,
or where `Spread::far_side` has none). Both arrive as the same
`ClassificationInvariant` ("a partner's divider has no extent", "a line
cone's ray has no extent"), and the PR body names only the apex. By
reading, the apex cannot reach either site: `cone_classes` sends every
partner set holding an apex sector to `nappe_classes` before `fans` is
called, and `resolve_edge_edge` refuses an apex sector by name
(`BoolSector::plane`, `VertexPairAtConeApex`) before `line_fans`. "A
vertex's edge reads as a divider" cannot fire either: `bounds` is filtered
by `end_edge()`. I found no body for the second source (the weights are
the two readings that decided the cut inside). So the five new refusals
are unreachable as far as I could read, and no row asserts any of them.

### MINOR 5. `crates/topo/src/boolean/vtxfac.rs`, `two_cubes_an_edge_off_a_long_edge_is_read_beside_a_short_one`: every partner face is given the arm 1e-6. Confidence: sure.

`arm: fixture_lever(1e-6_f64.min(start.norm().min(end.norm())))` is 1e-6
for all three faces, the `y`–`z` face of two unit edges included. I ran
the row with `start.norm().min(end.norm())` instead: it passes on the
head and still fails under the least-of-cone mutant, so the row's kill
does not rest on it. The fixture says something it does not mean.

### MINOR 6. `crates/topo/src/star/walk.rs`, `a_reflex_corners_bisector_reads_its_shorter_edges_reach` and `a_refine_cut_reaches_the_chord_between_its_bounds_far_points`: the two rows hold exact reaches only. Confidence: sure.

Both fixtures are prisms of line edges. A corner divider "at the lesser of
its two edges' far distances, each read from below and from above" and a
cut's far side "each read from below and from above" are stated for
bounds known between two lengths, and nothing rows that half: mutants a8
and a12 (MAJOR 1) survive. A corner of a curved edge and a line edge is
the fixture that is missing.

### NOTE 7. `crates/topo/src/star/walk.rs`, the M2 row's doc. Confidence: sure.

"the bisector, which runs past half a turn from each edge": a reflex
corner's bisector stands between a quarter and half a turn from each edge
(135° in the row's L). It is the corner that is past half a turn. The
comment in `Orbit::corner` and the PR body say it the right way round.

### NOTE 8. `boolean::vtxfac::cone_classes`: a curved query edge's given sides are still read at its extent from below. Confidence: sure (read only).

`given_side(dir, reach, …)` and `touched_side` read the bound-side reading
at `BoundSupport::lever()` (20 in the ellipse row) and hand the cone a
decided side; the cone's own reading of the same edge is now at its reach
(√101 to 11). The row leaves this to part B and says so; I record it
because after this unit one edge is read at two lengths inside one
`reads_tied` call.

### NOTE 9. The tie. Confidence: unsure (not tested).

The unit's row says the claim that twice the tie over-charges without the
two tie acts "is a claim this unit's review tests". The brief did not list
it and I did not test it. A partner's rays keep their reach as read from
the partner's own point; nothing widens it by the tie
(`EdgeReach::placed_at` is not called on this path), as the row defers.

## The claims

- **C1. No verdict moves.** Stands on the suites as far as I can tell
  (I did not re-take the differential), and falsified as evidence: the
  meter could not have seen a move, and a class does move (MAJOR 3).
  Executed.
- **C2. Each reach is the extent the rule names.** Stands. Chord: exact,
  far vertex held (row, executed). Curved bound: `reach.outside_the_arm()`
  at both bounds (row, executed). Corner divider: `LeverBounds::min`, the
  lesser at each bound (row on exact reaches; my mutant a6 killed by it).
  Refine cut: the weights are `(ŝ × d)·n` and `(d × ê)·n`, both a positive
  multiple of the true ones, into `Spread::far_side` (row recomputes the
  chord crossing on its own; my mutant a7, weights swapped, killed by it).
  Opposite: reversed unit, same extent (row). Read only for the bounds
  known between two lengths (MINOR 6). I built no body where a reach
  handed to the cone exceeds the extent the verdict is used over; the two
  filed open points (a reflex corner's turned rays, the far points'
  segment on a face not convex at the corner) are where I would look.
- **C3. Lesser, not least of the cone.** Stands (executed). The bullet's
  *Two directions* names the lesser of the two extents the verdict
  compares, and nothing in it speaks of the other rays of a cone. I
  planted least-of-cone myself in `cone_classes` (every ray and the query
  edge carried to the least extent): the two-cubes row goes red, `Err(EdgeInBand
  { face: Some(FaceKey(110v1)), predicate: None })`, and is green without
  it. A real kill.
- **C4. The apex divider refuses loudly, and only there.** "Only there" is
  falsified by reading (a second source, MINOR 4). Reachable from the
  public API: no, by reading, at either site; so I have no body, and the
  refusals are dead arms. Read only.
- **C5. What stays on the point picture.** Stands (read only). The only
  production `BoundSupport::point` readers are `fan::face_side_code` and
  the nappe path of `cone_classes`; `Extent` and both bisector
  constructors are `cfg(test)`; the only production callers of `fans` and
  `line_fans` are the two sites. A partner is read either through the
  nappe path or through the gathered cone, never both, so no nappe verdict
  and cone verdict answer for one edge.
- **C6. Mutants.** M2, M3 and the far-vertex row pin a value worked
  independently of the door (2 from the L, the chord crossing, 1, 2, 3
  from the box). M1's addition compares `support()`'s reach with the
  departure's, which the row has just held to √101 and its cover: a
  contract. M4's row is the door on a stated ray: a contract for
  `opposite`, nothing for where `line_fans` uses it (my a5, the unit not
  reversed, reddens 92 rows, so that wiring is held elsewhere). What they
  do not pin is `of_bound` for curved bounds and dividers, and any reach
  between two bounds (MAJOR 1). Executed: 13 mutants of mine, 9 survive.
- **C7. Standing rules.** Stands (read only). The diff touches no file of
  `geom` or `geom_core`; in `geom-brep` it adds two value-channel maps.
  Every new reach comes from a departure's reach, `LeverBounds::min` of
  two, or `Spread::far_side`; no production line states a length. No
  literal tolerance in production lines of the diff. No SILENT deviation
  found beyond MAJOR 2's.
- **C8. The run.** Read from the run record. `change filter`, `lint`
  (work lint, self-tests, ruff, actionlint, gates, rustfmt, clippy,
  rustdoc), `test (kernel)` (default ε with the 0.25 s bar on added rows,
  ε 1e-6 and 1e-12 for the ε-sensitive crates, doc-tests), `mesh budget`,
  `corrupt input`, closure 50440653698: success. `slow set`: failure
  (MAJOR 2), so `gate ok`: failure. Skipped by the filter: `interval`,
  `demos` (both), `python suite`, `tools`, `viewer`, `sym instrument`,
  `step export`. `test (kernel)` did not run the slow set (step 16
  skipped). Locally: topo's slow rows of the touched files, 359 run, green
  but for the main-red row. Sweep's slow rows: not completed (see "What I
  executed").

## Spec deviations

- Reported in the PR body: `far_side` lives on `Spread`; what a divider is
  read at; `Reading.own`; the nappe readings (filed).
- SILENT: the red slow-set row in an edited file (MAJOR 2).
- SILENT: the row asks that a class that newly refuses go to Ev; the body
  reports none without saying that no body in the measured suites carries
  a reach different from its old lever (MAJOR 3).
- SILENT, small: the acceptance's two-cubes body "is a row under both
  lever functions"; it is a row under the lesser, with the least-of-cone
  result described in its doc and the PR body, not rowed.

## Rows the fix pass can lift

The probe as I ran it (in `boolean/vtxfac.rs`'s test module, beside the
two-cubes row; `RV_T` and the mutant switch are the instrument's). The
table of MAJOR 3 is its output. As a row it would assert, at length 100:
at `t = 9.5e-10` the edge refuses in band (`Ok(Err(EdgeInBand { .. }))`),
which is red with the `Conic` arm at `Exact(extent)` and with it from
above alone (both read `Out`); at `t = 1e-9` it reads `Out`. I ran the
probe, not that row with its assertions.

```rust
#[test]
fn a_curved_partner_bound_is_read_at_its_reach_from_the_vertex_at_both_bounds() {
    use super::super::sectors::BoundSupport;
    let band = Band::linear_at(Tol::witness(), 1e-9).unwrap();
    let key = |n: u64| slotmap::KeyData::from_ffi((1 << 32) | n);
    let o = Point3::new(0.0, 0.0, 0.0);
    let lever = geom_core::test_support::fixture_lever::<f64>;
    // Extent from below 20; reach from the vertex between √101 and 11.
    let conic = || BoundSupport::Conic {
        extent: lever(20.0),
        reach: geom_brep::LeverBounds::Between {
            below: lever(101_f64.sqrt()),
            above: lever(11.0),
        },
        bend: geom_brep::ConicBend {
            curvature: Vec3::new(0.0, 0.0, 0.0),
            bounds: geom_brep::BendBounds::Unbounded,
        },
        arc: None,
    };
    let chord = |v: Vec3<f64>| BoundSupport::Chord { base: o, far: o + v };
    let x = Vec3::new(-1.0, 0.0, 0.0);
    let y = Vec3::new(0.0, -1.0, 0.0);
    let z = Vec3::new(0.0, 0.0, -1.0);
    let face = |n: u64, start: Vec3<f64>, sr, end: Vec3<f64>, er| BoolSector {
        carried: None,
        he: HalfEdgeKey::from(key(n)),
        start,
        end,
        start_reach: sr,
        end_reach: er,
        face: crate::entity::FaceKey::from(key(100 + n)),
        at_vertex: crate::star::StarFace::Tangent(OutwardNormal::from_chart(
            start.cross(end),
            geom_brep::FaceSense::ALONG,
        )),
        arm: lever(1.0),
        bend: crate::bound_side::FaceBend::Plane,
    };
    // The negative octant, its edge along -y curved.
    let partner = || Partner {
        vertex: VertexKey::from(key(50)),
        at: o,
        sectors: vec![
            face(10, y, conic(), z, chord(z)),
            face(11, z, chord(z), x, chord(x)),
            face(12, x, chord(x), y, conic()),
        ],
    };
    let read = |t: f64| {
        let d = Vec3::new(t, -1.0, 0.0) * 100.0;
        let own = [BoolSector {
            carried: None,
            he: HalfEdgeKey::from(key(1)),
            start: Vec3::new(1.0, 0.0, 0.0),
            end: d.normalize(),
            start_reach: chord(Vec3::new(1.0, 0.0, 0.0)),
            end_reach: chord(d),
            face: crate::entity::FaceKey::from(key(900)),
            at_vertex: crate::star::StarFace::Tangent(OutwardNormal::from_chart(
                Vec3::new(0.0, 0.0, -1.0),
                geom_brep::FaceSense::ALONG,
            )),
            arm: lever(1.0),
            bend: crate::bound_side::FaceBend::Plane,
        }];
        cone_classes(o, &own, &[own[0].he], (Operand::B, &[partner()]), None, band).unwrap()
    };
    assert!(read(9.5e-10).is_err(), "in band at the reach from below");
    assert_eq!(read(1e-9).map(|v| v[0].1), Ok(Out), "clear at both bounds");
}
```

## Style

Questions exercised: Q1 (prose sweep and a data sweep over the touched
files, and a read for parallel spellings), Q2, Q3, Q4, Q5, Q6, Q7. Q8 in
part: I read `link/dir.rs` end to end and about two thirds of
`star/walk.rs`; I did not read `link.rs` (7979 lines) whole, only its
diff, its module doc and the doors row.

- **Q1.** `crates/topo/src/star/walk.rs:319-333` (`Orbit::corner`). One
  function now spells the corner's lesser reach three ways: `arm`
  (`CornerArm::of`), `seam` (the lesser of the two `support().lever()`),
  `turned` (the lesser of the two `reach().outside_the_arm()`). `seam` and
  `turned` are the same length for two line edges and came out a few ulps
  apart in 16 logged bounds, because a chord's length is taken through two
  doors (`ExtentBall::point(far).lever_from(base)` and the cover's
  departure reach). Confidence: sure that there are three; likely that it
  drifts.
- **Q1.** `crates/topo/src/link/dir.rs`, `Dir::of_bound` beside
  `Dir::of_departure`. Two constructors turn one edge's departure into a
  `Dir`: one from the record, one from the seam the record was flattened
  into, and they compute a line edge's unit and length separately. The
  walk's `Bound::reach` uses the first's source and `fans` the second's,
  so within one cone an edge and the cut drawn beside it carry lengths
  from different doors. This is the shape the style brief warns of: a unit
  that closes "a bound read at one lever" by adding a second reader of the
  same bound. Confidence: likely.
- **Q1.** `crates/topo/src/bound_side.rs`, `BoundSupport::Conic { extent,
  reach }` and `Bisector { arm, reach }`. Each variant now holds two
  lengths for one bound, read by different readers, with nothing but docs
  saying which reader takes which. Stated as temporary until part B.
  Confidence: sure.
- **Q1.** `crates/topo/src/link/dir.rs`, `Dir::opposite`. A sixth name
  over `Dir::one` (`on_face`, `ruling`, `carried_to`, `at`, the arms of
  `of_bound`). PR 8333's fix pass declined to fold four. Confidence: sure.
- **Q2.** `crates/geom-brep/src/extent.rs`, `EdgeReach::outside_the_arm`.
  Its doc is a census of its readers kept by hand, and this diff adds a
  line to it. It also says the bounds leave the reach here "for a reading
  that builds no corner's arm", and `turned` is the lesser of a corner's
  two reaches built through it. Confidence: likely.
- **Q2 / Q7.** `Divider::reach: Option<LeverBounds>`. `None` means two
  unrelated things (an apex ruling; a cut with no far side), and the
  reader that meets it cannot say which. Confidence: sure.
- **Q3.** Covered above: the rows can fail, and what they cannot see is
  MAJOR 1 and MINOR 6. `cone_fuzz`'s `Conic` fixture always states
  `reach` as `Exact(extent)` and its oracle's `fixed` reads `extent`, so
  the fuzzers agree with the cone only because the two fields are equal in
  every drawn case. Confidence: sure.
- **Q4.** `crates/topo/src/boolean/cone_fuzz.rs:706-708`, `:1475-1476`,
  `:1505-1508`. Three docs still say the cone reads an edge's point at its
  reach through `BoundSupport::point` ("as its cone reads the edge's point
  at its reach", "its departure tangent at its extent is its ray", "the
  reader's `BoundSupport::point`"). The doc rotted; the code is right.
  Confidence: sure.
- **Q4.** `crates/topo/src/link.rs:7141-7143`, the doors row's doc, still
  lists `bound_side::BoundSupport::point` as part of "the boolean's side
  of the gathered cone". The row does scan `link/dir.rs` (it tripped on my
  instrument there). Confidence: sure for the doc; I did not check which
  item of `bound_side.rs` the row reads.
- **Q5.** `crates/topo/src/link.rs`, `Cone::gathered`'s doc: "every
  reading of the cone is levered at the lesser of the extents of the two
  things it compares". A plane side is read at the direction's own extent,
  as the PR body says two paragraphs on. Confidence: sure.
- **Q6.** The deviation on `BoundSupport::point` is filed
  (`a-fan-nappe-reading-takes-a-bound-at-its-extent-from-below`). The
  measurement claim ("head equals base at every ε") has no guard and no
  written reason at any claim site that it can have none; the instrument
  is not in the tree. Confidence: sure.
- **Q7.** `fans` and `line_fans` return `Option`, and each of five callers
  writes its own invariant string for the same `None`. A `Result` naming
  the bound would be how I would have done it. Confidence: taste.
- **Q7.** `Dir::of_bound(dir, support)` ignores `dir` for a chord (it
  takes the unit from `far − base`) and uses it for every other variant.
  Confidence: sure it does; taste that it is odd.
- **Q7.** `vtxfac.rs`'s new row builds `BoolSector`s by hand in forty
  lines that repeat the fixture shape used elsewhere in the module. Where
  else I would look: `sectors.rs`'s `hand_sector`. Confidence: taste.

## Rubric

- **Idiom and structure: 3.** The change is small and goes through one
  constructor, but it adds a second length to two variants and a third
  spelling of a corner's lesser reach, all marked temporary.
- **Test quality: 2.** The record rows are good and independent; nothing
  holds what the cone is handed for a curved bound or a divider, and 9 of
  13 mutants survive.
- **Doc and comment honesty: 3.** The new docs are accurate where I
  checked them but for NOTE 7 and the `gathered` sentence; four older
  docs were left describing the point picture; the PR body's "slow rows
  pass" is not true of one edited file.

## What I executed, and what I only read

Executed, all in my own target directory, a `Compiling topo` line seen
before each first run:

- Topo fast set on the frozen head: `5358 tests run: 5358 passed, 565
  skipped`.
- Topo slow rows of the touched files on the head: 359 run, 357 green,
  the main-red row and my instrument's doors row red.
- The main-red row on the merge base (second worktree, own target
  directory): red, same message.
- The reach logger: 4634 bounds in the fast set, 54,009 in the slow rows.
- 13 mutants on the fast set, 5 of the survivors again on the slow rows:

  | mutant | result |
  |---|---|
  | a1 `of_bound` `Conic` at `Exact(extent)` | survives both sets |
  | a2 `of_bound` `Conic` from above alone | survives both sets |
  | a3 `of_bound` `Bisector` at `Exact(arm)` | survives both sets |
  | a4 `of_bound` `Bisector` from above alone | survives the fast set |
  | a5 `opposite` with the unit not reversed | killed, 92 rows |
  | a6 a corner divider at its own edge's reach, no lesser | killed by the M2 row alone |
  | a7 `cut_reach` with the two weights swapped | killed by the M3 row alone |
  | a8 `cut_reach` from below alone | survives both sets |
  | a9 `vtxfac`'s query edge from above alone | survives both sets |
  | a10 `recl`'s flanker from above alone | survives the fast set |
  | a12 an edge's reach into `cut_reach` from below alone | survives the fast set |
  | a14 `recl`'s line from above alone | survives the fast set |
  | b0 least extent of the whole cone, in `cone_classes` | killed by the two-cubes row |

- The two-cubes row under b0, under a corrected `arm`, and under both.
- The curved-bound probe: 2 lengths, 7 tilts, 3 placements, under no
  mutant, a1 and a2.
- The CI record of runs 50440653741 and 50440653698, job by job and step
  by step, and the failed job's log.
- Sweep: attempted and not completed. `cargo nextest run -p sweep --profile ci
  --ignore-default-filter` in an unoptimized build passed 6 of 4514 rows
  (none red) in about twenty minutes before I stopped it; I did not select
  the rows that reach the four sites, so sweep's slow rows are not covered
  by this review.

Read only: C4's reachability, C5, C7, the rule's text against each
constructor, PR 8333's body, the two unit rows. Not done: a differential
against the base of my own; `sweep`, `verbs` and `pncad` under the
logger; a body built through the public Boolean; the tie.
