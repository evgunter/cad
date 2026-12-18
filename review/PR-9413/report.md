# Review of PR 9413 — an edge with no locus of its own has no carrier

Frozen head `7f5f15e5a2770e64da0042a9b065d7aef884c2f9`, merge base with main
`71ff35a37cf5cd4475ffa1e11152184a0bd1e5fd`. One full review. Nothing later
than the frozen head was read.

## VERDICT: APPROVE-WITH-FIXES

No MAJOR. The change does what it says: on 8,685 base-against-head rows of
my own bodies nothing that the base decides is refused by the head, every
body the head newly builds is tier-3 valid, and the distance read is sound
on every float step I put across the band. The fixes are rows: six of
eleven planted mutants survive the whole `ci` set of topo and sweep, among
them three of the five the dispatch names, and one doc sentence on `fuse`
is false as demonstrated.

## Findings

### MINOR

**M1. `crates/topo/src/fuse.rs`, `fuse` / `Construct::fuse` — a refusal of
the joint comes after the move has written.** DEMONSTRATED. `fuse` calls
`join_vertices_onto` and only then mints the joint, so (a) a `keep` that is
neither end of the joint returns `Err(JointAcrossPoints)` with the dead
vertex already rebound onto `keep`'s key, and (b) `Joint::Loops` on one
loop returns `Err(SameLoop)` with the move written. The door's doc says "A
refusal before the joint is minted leaves the body untouched"; it does not.
The body left behind is consistent (a move is a legal state) and the
production callers discard a body under construction on `Err`, so nothing
ships wrong; but C3 ("every refusal precedes every write") is false for
this door, and `keep` is not checked to be an end. Confidence: sure.

**M2. `crates/topo/src/euler.rs`, `join_vertices_onto` — the rows pin that
*an* edge is certified again, not that *every* edge is.** DEMONSTRATED by
three surviving mutants, each over 8,375 rows: re-certifying only the first
half-edge of each moved fan (mutant 10); skipping every self-loop at a moved
vertex (11); re-certifying only the first moved vertex's fan (12). The one
row that goes red without any re-certification,
`fuse::tests::a_move_refuses_an_edge_its_moved_end_would_leave`, moves one
vertex with one strut. The code itself is right on all three (my probes: a
certified self-loop 0.6 ε off, moved 0.6 ε, refuses `RebasedCarrier` and
leaves the body untouched), so this is C11, not C2. Confidence: sure.

**M3. `crates/topo/src/boolean/zip.rs`, `share_points` — no row sees
whether the zip goes through the move.** DEMONSTRATED: replacing the move
by a bare `share_point` (the base's behaviour) passes all 8,375 rows. The
classes arrive already decided Zero by `ops::record_classes`, so the
distance read there is a second read of a decided fact; what the move adds
in the zip is the re-certification of the moved fans, and no row holds an
edge in a zip that would leave its end. The PR body's "now rebinds through
the move door, for both its classes" is unpinned. Confidence: sure.

**M4. `crates/topo/src/euler.rs`, `mev` / `mev_copy` (`NewVertexAt::Copy`)
— "the copy sits on its original's key" is unpinned.** DEMONSTRATED:
minting a fresh `PointKey` at the same point in both Copy arms passes all
8,375 rows (the later fusion's move then reads distance 0 and joins, so
every outcome is the same). The PR body's reason for routing the revolve
through `fuse` ("its move decides nothing and moves nothing") is therefore
a statement no row can turn red. A direct row on the key is the fix.
Confidence: sure.

**M5. `crates/topo/src/euler.rs`, `gate_new_edge` — the joint's refusal is
pinned only for two points that differ.** DEMONSTRATED: admitting a joint
across two keys whenever the two stored points are bit-equal (mutant 3)
passes all 8,375 rows; `a_null_joint_is_refused_across_two_stored_points`
uses points apart. The rule in the code is identity of key, not equality of
point, and that is the half the row does not hold. Confidence: sure.

**M6. `crates/topo/src/validate.rs`,
`check_9_reads_a_whole_turn_disc_ring_against_another_ring` — the row's
name is not what turns it red.** Its nested case passes by the disc's one
vertex alone and its beside case asserts no finding, so a check 9 that
skipped the disc's circle would pass it. The head does read the circle (my
probe: a triangle inside a disc ring reads `RingInsideRing` in both orders,
a triangle across the circle reads `RingMeetsRing`); the row below pins it.
The restated geometry is valid (centre (2.6, 2.0), radius 0.8, is 1.715 from
the triangle's nearest edge line). Confidence: sure.

**M7. `crates/topo/tests/review_m2_pr3.rs`,
`fixed_interval_lane_certifies_self_loop_scaffolding` — hollow since this
change.** It builds its self-loop with `mef_chord` at one vertex and its
comment says "the sugar's scaffolding circle now certifies at Interval";
the sugar at one vertex now mints an edge with no carrier, so nothing is
certified at Interval and the row passes for no reason. The PR body's "rows
that read a point on the circle state a real circle" sweep missed it; the
class is every row that reaches a one-vertex site through `mef_chord` and
then speaks of its circle (the `review_m1_*` chord-sugar rows are worth the
same read). Confidence: sure for this row, likely for the class.

**M8. PR body — the newly building class is wider than stated.**
DEMONSTRATED. The body says "Newly building: a full revolve or blend whose
joined vertex lies within 2 m of the box's +x face or 1 m of a ±y face".
Boolean chains of plain bricks with a corner at (997, 996, 995) also newly
build: the base refused them `OutsideSessionBox` at the zip's placeholder
(margins −0.5 to −2.0), the head builds them (4, 4 and 5 chain rows at the
three ε; one head row then reaches an in-band containment refusal the base
never got to). All are tier-3 valid, so the direction is right; the
statement is short. The body also still describes `TAG_INVENTORY` and
`SHARED_TAG_WORDS` edits; main removed both lists and the merge dropped
those hunks. Confidence: sure.

### NOTE

**N1. `crates/sweep/tests/session_box_reach.rs`,
`a_full_revolved_cone_with_its_rim_on_the_boxs_face_builds`** asserts
`is_ok()` only. The box-face chamfer row beside it
(`band_chamfer_frustum::a_one_edge_rim_on_the_session_boxs_face_chamfers`)
does assert tier 3; this one could at no cost. My probe: the r = 1000 cone
is tier-3 valid at 1e-9 and 1e-6. Confidence: sure.

**N2. `crates/topo/src/boolean/zip.rs`, `share_points`** is not atomic
across classes: a refusal on the second class leaves the first joined. The
caller discards the body, so nothing follows from it. Confidence: sure.

**N3. Site rows across a move (C8).** The move re-certifies carriers and
does not re-read the stored site rows of the moved fans; a Zero move is
under ε, and every one of my probe bodies passes tier 3's pcurve pass, so I
found no row gone stale. I did not instrument the 1,713 halves.
Confidence: unsure.

**N4. `fuse` under the kill skipped (mutant 5)** turns 100+ rows red; the
bit-comparison mutant 24 rows; the fixed absolute threshold 1 row; "no
re-certification" 1 row; "joint across keys always" 1 row. Those five are
killed.

## Per claim

| claim | result |
|---|---|
| C1 the move decides soundly | stands (executed): 96 distance reads at bases 0, 1, 999.999, 1000 across both band edges at three ε, each the classification of the stored-float distance; mutants 2 and 8 killed |
| C2 every edge at the moved vertex is certified again | stands (executed) for struts, certified self-loops, carrier-less self-loops and null struts; its rows are thin (M2) |
| C3 every refusal precedes every write | **falsified** for `fuse` (M1); stands (executed) for `join_vertices_onto` and `gate_new_edge` (snapshots equal after each refusal); stands (read only) for `mev_copy`; `share_points` atomic per class only (N2) |
| C4 no reader reads a carrier-less edge as geometry | stands (executed) for tier 1, tier 2 (`NoCarrierAtRest`), tier 3, `finish`, `transform_rigid` (`TransformError::NoCarrier`), `set_edge_curve`, none panicking; stands (read only) for mesh, mass properties and STEP export, which take finished bodies |
| C5 the revolve and the blend's one-foot trim | stands (executed): revolves at r up to 1000 tier-3 valid; `lone_host_trim` is reached by 111 rows (a reach mutant), the box-face row among them; the key claim is unpinned (M4) |
| C6 the names | stands (read only); no old error name left in `crates/`; see Style S1 for the words the renamed errors still print |
| C7 nothing newly refuses; what newly builds should | stands (executed): 8,685 rows, 0 base-decided-head-refused, 0 panics, every newly built body tier-3 valid; 120 member-order rows equal on both sides; body's class short (M8) |
| C8 site rows | stands (read only), unsure (N3) |
| C9 8277's text | stands (read only): `null.rs`'s module doc against the code, sentence by sentence |
| C10 the funnel row and the box row | stands (hosted run read): both pass on the frozen head's run; not re-run locally; N1 |
| C11 rows and mutants | **falsified in part**: the lane's three are killed as the body says; of my eight, two are killed and six survive (M2–M5) |
| C12 the merge of main | stands (executed and read): branch-side hunks equal the merge result's in `surgery.rs`, `containment.rs`, `star/departure.rs`; the three markers read true; the slow set's one red reproduced at the merge base with the identical message |
| S1 no rounding bound at f64 added | stands (read only): no ε-of-the-machine, ulp or charge in the added lines |
| S2 no class newly refuses unstated / none newly builds that should refuse | stands (executed), as C7 |
| S3 each added row can go red for its name's reason | **falsified** for the check 9 row (M6); the five `fuse::tests` rows each went red under some mutant |
| S4 the hit list's gap, second sweep | gap found: M7 and Style S2 |
| S5 hosted run on the frozen head | read step by step (run 50354851620): kernel 11,368 pass at default ε, 8,220 at 1e-6 and at 1e-12; slow set 133 run, 132 pass, 1 fail, `boolean::refusal_routes::offer_rows::every_withdrawn_tolerance_stays_withdrawn`, which is main's (reproduced at `71ff35a`; GREEN holds its row); "gate ok" red only by that; `interval` skipped |

## Spec deviations

- Reported by the PR: `along_spec` and `closed_edge_spec` never recognised
  the placeholder; `share_point` had one production caller; both checked,
  both true.
- SILENT: `fuse` writes before the joint's refusals while its doc says
  otherwise (M1).
- SILENT: the body's `TAG_INVENTORY` / `SHARED_TAG_WORDS` paragraph
  describes hunks the merge dropped (M8).

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q8 (whole files: `fuse.rs`,
`null.rs`; `euler.rs` was read at the touched doors only, so Q8 is not
exercised there). Q6 and Q7 gave nothing to report.

- S1 (Q1, Q5) `crates/topo/src/euler.rs`: the renamed errors
  `RebasedNoCarrier` and `NoCarrierCurve` still print and document "null
  edge" / "null-edge scaffolding", though they now fire for a joint and a
  self-loop too.
- S2 (Q4) "scaffolding circle" survives as prose where no circle is minted
  any more: `crates/topo/src/tier3_tests.rs:1204`,
  `crates/topo/src/split.rs:690`,
  `crates/topo/tests/euler_site_pcurve_rows.rs:864`,
  `crates/topo/tests/review_m2_pr3.rs:1223`,
  `crates/geom-brep/tests/review_m2_pr3_certify.rs:1203`.
- S3 (Q4) `crates/topo/src/boolean/slit.rs:130` says "zero-length joint"
  beside a type that now has a name for it.
- S4 (Q1) `null::is_placeholder` is now `has_no_carrier` under an older
  name; two predicates, one fact.
- S5 (Q3) M6 and M7 above; and the session-box row (N1).
- S6 (Q2) `Construct::fuse`'s doc carries the atomicity the code does not
  (M1); `fuse`'s "`keep` is one of the joint's two ends" is a comment where
  a check would be one line.
- S7 (Q3) `crates/topo/src/splitting/reassembly.rs`: a test aligns two
  point lists by the equality of their `Debug` strings.
- S8 (Q5) `share_points`' doc speaks of the classes as joined together;
  it joins them one at a time and stops at the first refusal (N2).
- S9 (Q1) `mev`'s two Copy arms (fan and lone) each spell the same
  three-line choice of key.

## Rubric

- **Idiom and structure: 4.** One gate (`gate_new_edge`) for six doors, one
  join door, the placeholder and its special readers deleted rather than
  renamed. Marked down for `fuse`'s order of writes (M1) and the doubled
  predicate (S4).
- **Test quality: 3.** The five `fuse::tests` rows are sharp and each dies
  to a mutant, but six of eleven mutants live through 8,375 rows (M2–M5),
  one restated row cannot fail for its name (M6) and one old row went
  hollow unnoticed (M7).
- **Doc and comment honesty: 4.** `null.rs`'s module doc matches the code
  throughout. Marked down for the false sentence on `fuse` (M1), the
  residue (S1–S3) and the body's short class and stale paragraph (M8).

## Executed and read

Executed:

- Baseline, frozen head, `cargo nextest run --profile ci -p topo -p sweep`
  under CI's settings: 8,375 run, 8,375 pass.
- Eleven behaviour mutants, each over the same 8,375 rows: killed 1 (no
  re-certification; 1 row), 8 (bit comparison; 24 rows), 9 (joint across
  keys always; 1 lane row), 2 (fixed absolute band; 1 row), 5 (`fuse` skips
  the kill; 100+ rows); survived 3, 4, 6, 10, 11, 12. One reach mutant
  (`lone_host_trim`): 111 rows reach it.
- Base against head, my own bodies (bricks, seven revolve profiles at radii
  up to the box's face, revolved Booleans), 2,895 rows at each of three ε:
  8,685 rows on each side.
- Member-order probe: 60 rows at 1e-9 and 60 at 1e-12, on each side.
- Seven unit probes on the head (the two `fuse` orders, self-loops at a
  moved vertex in four offsets, carrier-less edges at a moved vertex, 96
  distance reads, the readers of a carrier-less self-loop, check 9 against
  a disc).
- The slow set's red row on the merge base's own binary: fails with the
  head's message.
- The merge: three-way hunks compared for the three named files and the
  three files whose branch hunks were dropped.

Only read: the hosted run's logs; the C10 rows; `null.rs` against the code;
the revolve and blend sources; mesh, mass-properties and STEP readers;
the site-row argument (N3).

## Useful rows

These are written against `fuse::tests`' own fixture (`three_struts`,
`deep_snapshot`, `key`, `eps`) and `validate::tests`' (`small`, `Planted`,
`both_orders`); the expected values are what the frozen head returned.

```rust
/// M1: a joint the door refuses leaves the body as it found it.
#[test]
fn a_fusion_whose_joint_is_refused_leaves_the_body_untouched() {
    let tol = Tol::witness();
    let from = |body: &Body<f64>, v: VertexKey| body.get_vertex(v).unwrap().emanating.unwrap();
    // `keep` is neither end.
    let (mut body, [_, b, c, d], _) = three_struts(0.0, 0.3 * eps());
    let (hb, hd) = (from(&body, b), from(&body, d));
    let before = deep_snapshot(&body);
    assert!(body.fuse(super::Joint::Chord { he1: hb, he2: hd }, c, tol).is_err());
    assert_eq!(deep_snapshot(&body), before); // red on the frozen head
    // The joint's own refusal: `mekr` on one loop.
    let (mut body, [_, b, c, _], _) = three_struts(0.0, 0.3 * eps());
    let (hb, hc) = (from(&body, b), from(&body, c));
    let before = deep_snapshot(&body);
    assert!(body.fuse(super::Joint::Loops { target: hc, ring: hb }, c, tol).is_err());
    assert_eq!(deep_snapshot(&body), before); // red on the frozen head
}

/// M2 (mutant 11): a certified self-loop at the moved vertex is
/// certified again with both ends at the new point.
#[test]
fn a_move_refuses_a_self_loop_its_moved_vertex_would_leave() {
    let tol = Tol::witness();
    let (mut body, [_, b, c, _], from_b) = three_struts(0.0, 0.6 * eps());
    let at = Point3::new(1.0 - 0.6 * eps(), 0.0, 0.0);
    body.mef(
        MefSite::Chords { he1: from_b, he2: from_b },
        crate::test_support_fixtures::unit_circle_from(at),
        FaceSurface::Inherit,
        tol,
    )
    .unwrap();
    let before = deep_snapshot(&body);
    let got = body.join_vertices_onto(&[b], c, tol);
    assert!(matches!(got, Err(EulerOpError::RebasedCarrier { .. })), "{got:?}");
    assert_eq!(deep_snapshot(&body), before);
}

/// M6: check 9 reads a whole-turn disc ring as its circle.
#[test]
fn check_9_reads_a_polygon_against_a_whole_turn_discs_circle() {
    let tol = Tol::witness();
    let tri = small(0.0, 0.0);
    for (disc, want) in [
        (Planted::Disc(Point3::new(0.0, 0.0, 0.0), 3.0), "RingInsideRing"),
        (Planted::Disc(Point3::new(1.2, 0.0, 0.0), 1.0), "RingMeetsRing"),
    ] {
        for (_, _, _, words) in both_orders([Planted::Polygon(&tri), disc], tol) {
            assert!(words.iter().any(|w| w.contains(want)), "{want}: {words:?}");
        }
    }
}
```

Rows still to be written, by shape (I planted the mutant and did not write
the row): a move of two vertices where only the second one's strut would
leave its end (mutant 12); a moved vertex with two struts where only the
second would leave (mutant 10); a zip class one of whose members holds an
edge 0.6 ε short, joined 0.6 ε further (mutant 6); after `mev_copy`, the
copy's `PointKey` equals its original's (mutant 4); a `NewCurve::Joint`
across two keys whose stored points are bit-equal, refused
`JointAcrossPoints` (mutant 3).
