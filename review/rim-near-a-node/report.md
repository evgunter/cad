# Review: a rim near a node (`oneround/rim-near-a-node`)

Head read: `fb049978c58232927c4df8338d15f3016d12a2ea`. Diff base:
`458085c7a75943dba258f8c3dab2592f5be7a23c`. Nothing later was read.

## VERDICT: APPROVE-WITH-FIXES

One MAJOR, which is to be settled before the merge. The re-basing gate's
change is sound by reading and by every probe here, and the numbers in the
PR body hold. What is wrong is one arm of `carried_chord_refusal`: a kernel
miss, which was reported as a kernel fault, is now worded as the user's.

Counts: 1 MAJOR, 6 MINOR, 7 NOTE, 8 style findings.

## Findings

### MAJOR 1. A carried chord's end pin in band is the kernel's own miss, and is now blamed on the input

`crates/topo/src/chord_join.rs`, `carried_chord_refusal`, the
`EndpointStart | EndpointEnd` arm. **DEMONSTRATED**, confidence: sure.

The arm turns `DescriptionUncertified { Escalated { EndpointStart/End } }`
into `JoinError::Escalated`, which stands as `Refusal::Margin` and says
"move the geometry, or, if this size is intended, tighten the tolerance
below …". In two poses the miss is not a size of the input, moving away
from it is not what it asks for, and the advice does not answer it.

*Pose 1, the unit's own row* (`rim_pose`, rod `10⁻³` inside the cone's base
rim), all three operations in each order, the same body at each ε:

| ε | cone first | cone second |
|---|---|---|
| 1e-9 | fault, `EndpointEnd` 1.5361e-8 | margin 1.0877e-9, "tighten the tolerance below 1.087e-10 m" |
| 1e-10 (the advice followed) | fault, `EndpointStart` 1.4596e-9 | **fault, `EndpointEnd` 1.9790e-9** |

The user who does as told gets a kernel fault, and the miss has grown. I
also worked the pose from its stated input in 50-digit arithmetic. The
kernel's vertex is right to 8e-14. The carried chord's end is off the true
point by exactly the two misses above (1.5361e-8 and 1.0877e-9), and it lies
within 2e-10 of both the cone and the rod. (Corrected in the fix-pass read
below: it is off ACROSS the curve, not along it.) So the
input is well placed and the chord's end is not. This settles the question
that the PR body leaves open.

*Pose 2* (the same cone, the rod `2·10⁻³` **outside** the base rim, its seam
away from the contact). The offset is five orders past the band. I did not
work this one in 50-digit arithmetic; the table is the evidence:

| ε | cone first | cone second |
|---|---|---|
| 1e-9 | 7.522e-9, "below 7.522e-10" | 7.217e-9, "below 7.216e-10" |
| 7e-10 (followed) | 4.163e-9, "below 4.162e-10" | 4.141e-9, "below 4.14e-10" |
| 5e-10 | **fault**, `EndpointEnd` 5.655e-9 | **fault**, `EndpointEnd` 5.716e-9 |
| 1e-10 | 4.212e-10, "below 4.211e-11" | 5.750e-10, "below 5.749e-11" |

The miss wanders with ε, over one unchanged pair of bodies. At the base all
six runs of this pose at 1e-9 are kernel faults; here all six are margins.
Its seam-near variant moves the same way (12 cells in all).

It also departs from the ratified rule. `crates/geom-core/README.md`
("Which ending a refusal offers") gives *tighten* "never on a decision that
passes only at Zero, whose margin is a miss and not a size", and an end pin
passes only at Zero. The sibling for section conics, `section_pin_refusal`
in the same file, does separate the input's miss from the carrier's own
rounding (`SectionUnresolved`). The carried arm has no such reading.

The arm is right for the rim row's own cells: at one zero off, the pin reads
1.0000001837e-9 because the cap stands there. So the arm covers two different
causes, and tells the story of one.

### MINOR 1. One decision has two stories and two recourses: the arc's angle

`chord_join.rs`, `JoinError::SectionArcTangent` and `SectionArcEscalated`,
and their Display arms. DEMONSTRATED, confidence: sure of the behaviour,
likely of the reading of the rule.

`[tolerance.recourse]` asks one message and one recourse per decision, shared
by the exact arm and the in-band arm. Here Zero says "move or turn the parts
so their faces cross more steeply" and in band says "tighten the tolerance".
In my rod probes 333, 366 and 342 cells (1e-9, 1e-6, 1e-12) went from the
first text to the second. The second is false in part of its range: the pose
"rim's vertex" at `d = 4e-8` refuses at 1e-9 with "tighten the tolerance
below 7.071e-10", and at 7e-10, 1e-10 and 1e-12 the same bodies refuse
`SectionArcTangent`, a limit.

### MINOR 2. The number in the arc's advice does not decide it

`JoinError::SectionArcEscalated`'s doc ("a tighter band decides it") and its
Display. DEMONSTRATED, confidence: sure.

The margin shrinks with ε, so the number moves as the user follows it. The
"rim's vertex" at `d = 8e-5`: 1e-9 says "below 5.599e-10"; 3e-10 says "below
2.399e-10"; 2e-10 refuses with margin 1.6e-9 and 1e-10 with 8.0e-10, each
in band. It builds at 5e-11, 3e-11, 1e-11 and 1e-12. So tightening does work
here, at about a tenth of the printed value.

### MINOR 3. The reason given for asking less at the three edges is not true

`crates/sweep/tests/bisector_nodes.rs`, the rim row's doc ("There the two
orders decide two true sizes … `d²/2` apart, which stand on either side of
the edge"), and the closed item under `work/oneround/` in the same words.
DEMONSTRATED by the item's own figures, confidence: sure.

The two true distances from the node are `d` and `d(1 + d²/8)`. At
`d = 1e-6` they part by 1.25e-13 relative, and neither is below the edge. The
item reads `0.999999999696ζ` and `1.000000000389ζ`, which part by 6.9e-10
relative: 6.9e-16 in length, that is `f64` rounding of coordinates near 1. At
`√(2Kε)` both true widths are likewise at or above `Kε`. The lune's own row
calls it "a reading at rounding", and the `work/splice/` row on the bisector
arm calls the same pose "two f64 readings of one distance". Asking less there
is still fair. But a reader told of two true sizes will not look for one
reading that both orders could share, which is what the lune's row wants.

### MINOR 4. The gate's rows hold the wedge and the start pin, and nothing else of the new table

`crates/topo/src/euler.rs`,
`the_gate_refuses_a_moved_end_and_not_a_wedge_the_move_leaves_alone`.
DEMONSTRATED by mutants, confidence: sure.

The row moves only the START and tries only the wedge. Its doc says that it
"holds the order of the certification's checks". Four mutants pass every `topo`
test with "gate" in its name at 1e-9, and five `sweep` rows at 1e-9 and 1e-6: the
wedge read between the start pin and the end pin; the surface residuals read
before both pins; only the wedge excused; and every pre-pin check excused.
All four are reachable at the gate's own door on small bodies. Three rows
that go red for them are at the end of this report.

### MINOR 5. The `tang` page still describes the behaviour that this change removes

`work/tang/pinch-carrying-machinery-valence-4.md:232`, `:241-249`. Read,
confidence: sure.

It still says that the arc's refusal is `SectionArcTangent` alone; that two
poses are "listed apart there, by operand order"; that past the band "each
builds in four cells and refuses in two, the two where the finish moves an
end of the short arc"; and that the two-caps pose is "stopped at the band
there". The row now lists none apart so, those cells build in all six, and
the two-caps pose runs at every offset.

### MINOR 6. "Everywhere else, all six answer alike" is more than the row asks

`bisector_nodes.rs`, the row's doc and the PR body. Read, confidence: sure.

`Owes::InBand` accepts six different decisions as long as each is a margin,
over `k` in 1..10.5 for three poses and one more near `√2`. `Owes::Unmeasured`
lets `B ∖ A` alone refuse. The doc does name `Owes`, but its bold sentence
("At every offset but three") is what the body and the item repeat, and the
item has no exception. With `Owes::InBand` a new split between two margins
inside the band stays green.

### NOTE 1. A new off-edge split, away from the row's angle

Oblique rods at 126°, "both caps, B past the station", `1.43·√(Kε)` (1.01 ×
the lune's edge), at each ε: `B ∩ A` now builds with the right volume, and
`A ∩ B` refuses by its margin. At the base all six refused. The same split at
63° and 126° with B short of the station is at the base too. So "one part in
a hundred to either side they agree" holds at 90°, the only angle that the
row runs. It is no wrong body. DEMONSTRATED.

### NOTE 2. The question at the present ends decides nothing for a post-pin failure

A post-pin failure already says that the new ends passed. So the second
certification can differ only where the PRESENT ends fail a pin, that is,
where the move mends a stale end. There the gate refuses: on the pillow with
its start 1 off the carrier and the run moving it back, it answers
`RebasedCarrier { Escalated { Transversality } }`. That is against its own
heading, "a move is refused only for what the move makes false". With the
question dropped it answers `Ok`. No verb is known to reach it. DEMONSTRATED.

### NOTE 3. An end pin in band is refused though the move changed nothing

`is_endpoint_residual` takes `ResidualExceeded` alone, so an edge whose end
reads in band before and after the move is refused. The doc says so in its
last sentence, and its heading says otherwise. Read, confidence: sure.

### NOTE 4. The gate's repair is held in `sweep` at 1e-6 only

With the base's gate, or with a gate that carries nothing, the rim row and
its four neighbours pass at 1e-9. The rim row is red for both at 1e-6. The
`topo` row does hold it at the default ε. DEMONSTRATED.

### NOTE 5. The arm's words name the wrong decision

Where it is `TransversalityArm` that is in band ("one cap", ten zeros off,
turned), the faces cross squarely and the piece is short, and the text asks
"whether two faces cross along a piece of the curve they meet in". Read and
seen, confidence: likely.

### NOTE 6. Two more stale lines in the tracker

`work/splice/the-bisector-line-arm-and-the-planar-tangency-window-read-an-end-by-their-own-instruments.md:42`
cites the ten-zeros item at its old path under `work/embedcorner/`, and says
that "the row excludes the cell", which it no longer does.
`work/sectarms/an-edge-within-root-band-of-a-tangency-node-has-its-transversality-escalate.md`
retires `SectionArcTangent` when done, and is silent on `SectionArcEscalated`,
which then loses its raiser too. Read, confidence: sure, likely.

### NOTE 7. "Fails the same way" is equality of floating-point values

A failure that carries a NaN would never equal itself, and is refused. That
is the safe side, and I found no route to it. Read, confidence: unsure.

## Claims

- **C1. Stands (read, and probed).** The gate carries only an edge that
  already fails so, and tier 3 re-certifies every edge at finish
  (`validate.rs`, check 2) with the finished reach. The Boolean and the split
  both finish. A body from the Euler doors that never finishes is no at-rest
  body. No probe found a wrong body.
- **C2. Stands (read).** No check after the pins reads an end, and the reach
  is read once, before the move, for both calls. NOTES 2, 3 and 7 are its
  edges. The stale start that hides a moved end is filed.
- **C3. Stands for the table (read), falsified for the row.** The table
  matches `minted`, `run_checks` and what they call. The row goes red when
  the wedge moves before both pins, and for no other change of order
  (MINOR 4).
- **C4. Falsified (executed).** MAJOR 1; MINOR 1 and 2.
- **C5. Falsified in its reason (executed, arithmetic).** MINOR 3 and 6. The
  three edges are the right ones. `InBand` beside `Margin` is the same
  refusal of the same lune: the row stays green, and the loop check's finding
  carries no margin. I found nothing else loosened.
- **C6. Stands (executed).** No cell that built now refuses, there is no new
  fault, and every built volume agrees with its pose's other operations, to
  1e-9 for the rods and cones and to the order of ε for the blocks, where the
  base reads the same digits.
- **C7. Stands (read).** Nothing else names `TangentArc` or
  `rebased_arc_tangent`. Nothing matched on them is lost, and an operator's
  refusal now passes through as itself.
- **C8. Falsified in part (executed).** See the mutants.
- **C9. Falsified (read).** MINOR 5, NOTE 6. The PR 9446 correction is made
  in the item that named it.

## Deviations

- The cause is not PR 9446, and the offset is 0.03: reported in the item.
- The row asks for less at three edges: reported, with a reason that is not
  true (MINOR 3).
- The kernel fault that became the user's margin: reported in the body as an
  open doubt, and in the `sectcone` row as "a refusal by its margin", beside a
  "not settled" about which edge it is.
- A tenfold miss in the arc's advice: SILENT.
- The three mutants with no row: reported in the body, and in no tracker
  row, so nothing schedules them.

## Mutants

Planted behind an environment switch, one build. `topo`: every test whose
name holds "gate" (75, my four among them). `sweep`: five rows at 1e-9 and
1e-6 (the rim row; the seam rows of `bisector_nodes` and `rim_star_nodes`;
the arc beside a far node; the near-node poses). The cone row was run only
for the undecided-end mutant.

| Mutant | Red in the unit's own rows |
|---|---|
| gate carries everything | `topo` 6; `sweep` 0 |
| gate carries nothing | `topo` 2; rim row at 1e-6 |
| the base's gate | `topo` 1; rim row at 1e-6 |
| angle not listed as after the pins | `topo` 1; rim row at 1e-6 |
| wedge read before both pins | `topo` 1; `sweep` not run |
| wedge read between the pins | **0** |
| surface residuals read before the pins | **0** |
| only the wedge excused | **0** |
| surface residuals not excused | **0** in `topo`; `sweep` not run |
| every pre-pin check listed as after | **0** |
| post-pin failure excused unasked | **0** |
| undecided angle's arm dropped | 4 at both ε |
| undecided arm's arm dropped | rim row at both ε |
| undecided end's arm dropped | rim row at both ε; cone row at 1e-9 |
| angle at Zero dropped | 2 at both ε |

The body's three gaps, asked whether a body can reach the difference. *Pre-pin
checks listed as after*: yes at the gate, an edge on a pending face whose end
is moved off its carrier is let through. *Only the wedge excused*: yes at the
gate, an edge that one face's plane has already left is refused for a move
along nothing. *Excused without asking*: yes at the gate, and there the
mutant is the better answer (NOTE 2). I found no public verb that reaches any
of them.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7 and Q8 (`euler.rs`'s gate, `chord_join.rs`'s
refusals and the row, each with its surroundings). The ones that matter most
are marked **(★)**.

1. **(★) Two readers of one question** (Q1).
   `chord_join.rs:812` `carried_chord_refusal` and `section_pin_refusal` in
   the same file both say what an end pin's miss means, by the kind of
   carrier. One separates the carrier's rounding from the input, and the
   other does not. MAJOR 1 is what that costs. I would look at every other
   place that lifts `Escalated { EndpointStart | EndpointEnd }`. Confidence:
   sure.
2. **(★) The order of the checks is written twice and joined by prose** (Q1,
   Q2). `euler.rs:2426` `past_the_endpoint_pins` restates the order of
   `run_checks` (`geom-brep/src/certify.rs`) from another crate. The
   exhaustive match makes a new check choose a side, but a check that MOVES
   compiles silently, and MINOR 4 shows that most moves pass. The order
   belongs to the certifier, and the knowledge of it now lives in one of its
   users. Confidence: sure.
3. **(★) A heading broader than the body under it** (Q5). `euler.rs:4436`,
   "A move is refused only for what the move makes false". Two paragraphs
   later an end in band and every pre-pin check are refused unconditionally,
   and NOTE 2 is a third exception that it does not name. `construction.rs:117`
   repeats the broad form for the public door. Confidence: sure.
4. **A second question whose answer is almost always known** (Q7).
   `euler.rs:4542`. One branch handles two classes for which "ask at the
   present ends" means different things: for an end residual it is the whole
   test, and for a post-pin failure it is a formality. I would have expected
   two branches. Confidence: likely.
5. **A doc that explains the history of its own edges** (Q2).
   `bisector_nodes.rs:512-551` runs to about forty lines over a table of
   eight poses, and then `Owes` states the exceptions again with other
   bounds. The doc, `Owes::of` and the assertions by `k` and `what` inside
   the loop are three places for one table, joined by string equality on the
   pose's name. A pose renamed in one place falls to `Alike` with no error.
   Confidence: likely.
6. **Pose names as the key** (Q7). `bisector_nodes.rs:820-835` matches on
   `"one cap"` and the like, and `starts_with("one cap")` catches two of
   them. An enum of poses would let the match be exhaustive. Probably one of
   several in this file. Confidence: likely.
7. **Counts that say little when they go red** (Q3). `built >= 48 + 72`,
   `ring_refused == 14`, `lunes == 7`. The equalities are good guards against
   an empty loop. The inequality is far below what builds, so it holds
   through a large loss. Confidence: likely.
8. **A measured table in a tracker row, with no register** (Q6).
   `work/tang/two-caps-one-off-the-station-desync-the-join.md` gains fault
   counts at two shas, from a probe that is not in the tree. Nothing takes
   them again. My probe's counts fit them, but its grid is another one.
   Confidence: unsure whether it owes one, since nothing computes with them.

The class behind 3, 5 and MINOR 3, 5 and 6: this unit's prose states the rule
wider than the code, and the exceptions stand elsewhere. I would sweep the
eight tracker rows and the two doc comments for "only", "every" and "alike".

## What I executed

Dev profile at opt-level 1, my own target directories outside the worktree,
the base in a second worktree with its own.

- `topo`, fast set, default ε: 6,097 passed, 0 failed (four are my own
  rows), 849 skipped.
- `bisector_nodes` and `rim_star_nodes`: 1e-9 and 1e-6 all pass. 1e-12: one
  red, `a_rod_glued_in_its_bore_answers_alike_in_either_order`, which fails at
  the base at 1e-12 too.
- `a_rod_crossing_near_the_cones_base_rim_refuses_in_every_order`: passes at
  1e-6, 1e-9 and 1e-12.
- `scripts/work.py lint`: 0 problems.
- A probe, head against base, each cell's volume compared across its six
  operations:

| Family | cells per ε | ε |
|---|---|---|
| rods at 90°, 14 poses × 26 offsets | 2,184 | 1e-6, 1e-9, 1e-12 |
| rods at 63° and 126° | 4,368 | the same |
| rods turned off every frame | 4,368 | the same |
| rods mirrored | 2,184 | the same |
| blocks and a ball near a rod's rim, seam and wall | 936 | the same |
| rods near a cone's rim and mid-side | 378 | 1e-6, 1e-9 |

  Rods at 90°, base to head:

| ε | built | faults | limit | margin | in band |
|---|---|---|---|---|---|
| 1e-6 | 549 → 552 | 66 → 42 | 630 → 261 | 915 → 1305 | 24 → 24 |
| 1e-9 | 556 → 556 | 66 → 48 | 627 → 294 | 906 → 1257 | 29 → 29 |
| 1e-12 | 568 → 568 | 60 → 48 | 650 → 308 | 887 → 1241 | 19 → 19 |

  Every family: no cell went from built to refused, and none became a fault.
  The faults at 90° are all `JoinDesync` with both caps; the few in other
  families (at most 5 at an ε) are the same cells at the base. The blocks and
  the ball answer the same on both. Builds that are new here: 3 at 90° and 3
  turned at 1e-6, and 2 oblique at each ε.
- The advice followed, MAJOR 1 and MINOR 1 and 2, as tabled.
- 15 mutants, as tabled.

**Only read:** `editor-core`'s concision chain (not run); `sweep`'s other
rows and the slow set; clippy; the splines and tangent arms of the
certification's order; C1's callers beyond the Boolean and the split; the
tracker; C7. Not run: `Interval`; cones at 1e-12; the cone file's own builds.

## Rows worth keeping

For `crates/topo/src/euler.rs`, `mod tests`, beside
`pillow_of_two_planes_at`. All three pass at the head. The first is red where
the wedge is read between the pins; the second where only the wedge is
excused, where the surface residuals are not, and where they are read before
the pins; the third where the pre-pin checks are listed as after.

```rust
/// A wedge undecided at the edge's own ends does not hide a moved END.
#[test]
fn the_gate_refuses_a_moved_far_end_behind_an_undecided_wedge() {
    use geom_brep::{CertCheck, CertifyError};
    let tol = Tol::witness();
    let zero = Band::linear(tol).unwrap().zero();
    for sine in [0.2 * zero, 6.0 * zero] {
        let (body, he) = pillow_of_two_planes_at(sine, tol);
        let edge = body.get_half_edge(he).unwrap().edge;
        let far = body.get_edge(edge).unwrap().he_minus;
        let v = body.get_half_edge(far).unwrap().start;
        let here = *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
        assert_eq!(body.certify_rebased_run(&[far], here, tol), Ok(()));
        let off = Point3::new(here.x, here.y, here.z + 1.0);
        let got = body.certify_rebased_run(&[far], off, tol);
        assert!(
            matches!(
                got,
                Err(EulerOpError::RebasedCarrier {
                    error: CertifyError::ResidualExceeded {
                        check: CertCheck::EndpointEnd | CertCheck::EndpointStart,
                        ..
                    },
                    ..
                })
            ),
            "sine {sine:e}: {got:?}"
        );
    }
}

/// A later check that is not the wedge: a face's plane off the carrier.
#[test]
fn the_gate_carries_an_edge_its_face_already_left() {
    let tol = Tol::witness();
    let zero = Band::linear(tol).unwrap().zero();
    for gap in [3.0 * zero, 1.0e3 * zero] {
        let (mut body, he) = pillow_of_two_planes_at(1.0, tol);
        let face = body.face_of_half_edge(he).unwrap();
        let s = body.get_face(face).unwrap().surface;
        *body.surface_mut(s).unwrap() = geom::Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(0.0, gap, 0.0),
                geom_core::Vec3::unit_y(),
                geom_core::Vec3::unit_x(),
            ),
        };
        assert_both_gate_arms(&body, he, "a face off its edge");
    }
}

/// A check read BEFORE the pins (a pending face) says nothing of the ends,
/// so a moved end behind it is refused.
#[test]
fn the_gate_does_not_carry_what_a_check_before_the_pins_hides() {
    let tol = Tol::witness();
    let (mut body, he) = pillow_of_two_planes_at(1.0, tol);
    let face = body.face_of_half_edge(he).unwrap();
    let s = body.get_face(face).unwrap().surface;
    body.surfaces[s] = crate::SurfaceSlot::pending();
    let got = body.certify_rebased_run(&[he], Point3::new(0.0, 0.0, 1.0), tol);
    assert!(
        matches!(got, Err(EulerOpError::RebasedCarrier { .. })),
        "{got:?}"
    );
}
```

For
`crates/sweep/tests/a_rod_crossing_a_cones_side_at_a_tangency.rs`, the check
behind MAJOR 1. Run at `CAD_TOLERANCE_EPS=1e-9`, and then at `1e-10`, which is
what the first run's text asks for:

```rust
#[test]
fn the_rim_poses_refusals_as_printed() {
    let tol = Tol::witness();
    let p = rim_pose(tol);
    for (n, a, b) in [
        ("K first", &p.k.0, &p.other.0),
        ("K second", &p.other.0, &p.k.0),
    ] {
        for r in [
            topo::union(a, b, tol),
            topo::intersect(a, b, tol),
            topo::subtract(a, b, tol),
        ] {
            println!("{:e} {n}: {}", tol.eps(), r.expect_err("it refuses"));
        }
    }
}
```

# Read of the fix pass: the cure of MAJOR 1

Head read: `fdb323fd3e7ae95b895ea4bb4d21bcba163b7271`, with the PR text at
`31c5e60f22`. Only the cure of MAJOR 1 was read, and what it touches. The
MINORs were not.

## VERDICT: TAKEN

MAJOR 1 is cured. No new MAJOR or MINOR; 4 NOTEs. The rod by the cone's rim
still refuses, now as the kernel's fault, which is what it is.

**A correction to my report.** I wrote that the chord's end is off along the
curve. That was wrong. From the logged ends at 1e-9, the miss of 1.5361e-8 has
a part of 8e-14 along the section, and the miss of 1.0877e-9 has 2e-16. The
two walls cross there at a sine of 6.06e-3. The lane's account is right: the
marched curve stands off the section, across itself.

## The four claims

1. **Stands (read, executed).** `resolution` has a bound for a line and the
   conics alone, so a marched carrier (`Nurbs`, `Periodic`) and a spiric keep
   the gate's refusal, in band and past it. A closed form in band stands by
   its margin, or is `SectionUnresolved` past its rounding's share.
2. **Stands for an end pin (executed), with one other door noted.** A rod by
   the cone's rim, in both orders and all three operations, at offsets from
   5·10⁻³ inside to 10⁻² past it (two radii past it): the end pin refuses at
   1e-9, 3e-10, 1e-10 and 1e-11, each time as a fault and never as a margin.
   At 1e-8, 1e-7 and 1.37e-12 the poses that I ran stop earlier or build. A site read against
   the marched curve is read at a band widened by the march's own pad
   (`CarriedComponent::witness`), so the march's miss does not reach that
   reading as the input's (read). NOTE 8 is the other door.
3. **Stands (executed).** See the table below: no cell changes its class. No
   input fault was found that is now called the kernel's; NOTE 9 is the edge.
4. **Stands (executed).** Both poses are rows and pass in both orders at 1e-9,
   1e-6 and 1.37e-12. The unit row goes red under the mutant.

| Family, against the head I reviewed | cells per ε | 1e-9 | 1e-6 |
|---|---|---|---|
| rods at 90° | 2,184 | same class in every cell | the same |
| rods at 63° and 126° | 4,368 | the same | the same |
| rods turned off every frame | 4,368 | the same | the same |

At 1.37e-12, the least ε now, there is no such comparison, as my earlier runs
were at 1e-12. The volumes agree across each pose's operations. The faults are
48 at 90° (`JoinDesync`, both caps), none oblique, and 6 turned, all of kinds
that this cure does not touch.

## Mutants

| Mutant | `chord_join` rows (95) | rim row, 1e-9 and 1e-6 | cone row, 1e-9 |
|---|---|---|---|
| a marched miss in band blamed on the input | red: the unit row alone | green | **red** |
| no carried chord's pin blamed on the input | red: the unit row alone | **red** at both | not run |

So each half of the cure is held twice, by the unit row and by a Boolean.

## New findings

**NOTE 8. Another door refuses these poses by a margin, and the march's box is
part of why.** `crates/geom-brep/src/pair_section.rs`, `CarriedSection::site`,
`SectionSiteRead::SiteAtNode`. DEMONSTRATED for the behaviour; unsure whether
it owes anything. With the rod 5·10⁻⁴ inside the rim, every run at 1e-9
refuses `Escalated { Coincidence(Section) }` with a margin of 1.434e-3 m,
"past the ambiguity band — a decided sign this decision cannot use". At 3e-10
and 1e-10 the same bodies are the march's fault at an end pin. At 1e-8 it
refuses so out to 2·10⁻³ inside, and at 1e-7 out to 5·10⁻³. The margin is the
vertex's true distance from the node, and what cannot tell them apart is the
reach of the node's box on the marched curve. So it ranks as the user's margin
though the size is decided. The head I reviewed gives the same answer, digit
for digit, in the pose 5·10⁻⁴ past the rim. It is not this unit's. I found no
tracker row that names it, by a search of `work/` for its words.

**NOTE 9. On a marched curve an end pin's miss holds the vertex's own distance
too.** `section_pin_refusal`'s doc. Read, confidence: unsure. A vertex that
was glued to a wall up to ε off it would show in the pin beside the march's
miss, and the whole is called the kernel's. That is the safer side, and it was
so at the base. I tried to reach it with unequal rods whose rim vertex stands
0.3 to 1.5 zeros off the partner's wall (432 cells at each of three ε). All
refuse earlier, and no pin is read.

**NOTE 10. The past-the-band arm is new for a carried closed form, and nothing
reaches it.** `ResidualExceeded` at an end pin of a carried conic can now read
`SectionUnresolved`, where it was a fault. In the 48 pins that my rod families
reach at three ε, each is an escalated start pin. The unit row tries a past
miss on the fitted carrier only. Confidence: sure of the count, likely that a
row is owed.

**NOTE 11. Two lines of the doc run on.** `chord_join.rs`,
`section_pin_refusal`: the sentence on the marched carrier is put inside a list
that then goes on after a semicolon ("…off each surface; a margin nobody could
read"), so it reads as if the margin were part of the march's case. Style,
confidence: likely.

## What I executed, and what I only read

- `chord_join` rows of `topo`: 95 passed, and again under two mutants.
- The cone row by the base rim: 1e-9, 1e-6, 1.37e-12, and one mutant.
- The rim row under both mutants at 1e-9 and 1e-6.
- The three families above, 10,920 cells at each of three ε.
- The rim scans. In my first one the poses inside the rim refuse earlier
  (`CurvedPierceUnsupported`, the cone's seam in the way), so what I say of the
  inside rests on the unit's own pose, and at 1e-11 that scan ran out of time.
- `scripts/work.py lint`: 0 problems.

Only read: the site and foot readings, the tracker text on the cause, and the
PR text's claims on this cure. Not run: `topo`'s whole fast set at this head,
my mirrored, block and cone families, `Interval`, and clippy.
