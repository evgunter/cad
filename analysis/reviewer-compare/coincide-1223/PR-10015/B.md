# Review of PR 10015 at 2ce089beac

**Verdict: NOT-MERGEABLE-AS-IS.** One false proof of exactly this PR's class is still there, the sweep does not list it, and the lint is silent on it. The mechanism itself is sound where I tested it. One site family is missing.

## Findings

**MAJOR 1. An extrude merges two arcs into one wall on a Zero that nothing marks or records.** `crates/sweep/src/swept.rs:1243` `cosurface`, run by `cosurface_pairs` (:1383). Sure. DEMONSTRATED.
- `side_cylinders_cosurface` decides "centre distance + radius difference" Zero, returns a `bool` and drops the margin. The run becomes one wall on its first arc's carrier.
- Scene: a pin whose wall is two tangent quarter arcs (`ArcTo Sweep{a}`, `Tangent`, `ArcTo Sweep{b}`), a = b = 0.5, with a pad of radius `a` against the `b` quarter only.
- At b = 0.5 the wall row is `SameOpposite CarrierLadder CarrierVerdict`, all four vertex rows are `MarginIdentity`, and `unproven-coincidence` reports 0 findings.
- At b = 0.49 the document still builds, with two cylinders (0.5, 0.49), and the union has **2 solids instead of 1**. Same result in both member orders.
- The other answer does not refuse, so the gate reading does not excuse it. No row records the radius equality either.
- `swept.rs` is not in this PR's diff, so the hole is inherited. It still falsifies claims 1 and 3, and it is in neither the PR's "Marked", "Not marked" nor "could not match" list. The PR names the run only as *classed* by its first leg.
- The revolve shares the function. A meridian of two such arcs builds one torus at a = b and two at b = 0.49 (DEMONSTRATED). I have no false proof there: my torus pair was unproven even with one variable. A dome of two arcs is already left unproven when b is free.
- The collinear-line half looks unreachable from a document: two `LineTo` legs refuse with `JunctionTurnWithinTolerance`, and `ContinueTo` gates. I tried only those two spellings.

**MINOR 2. `Standing::of` reads fewer carriers than DESIGN says.** `crates/editor-core/src/coincide/replay.rs:435-465`. Sure of the code, unsure of any harm. BY-INSPECTION.
- DESIGN: the door answers for each Zero "the row's margin and its cells' carriers reach". The code takes carriers only for `SameOriented`/`SameOpposite` and only for face cells. `CoRuled`, `SurfaceTangent`, `Coaxial`, `AxesMeet` and edge-edge rows get none.
- I looked for a false proof and found none. A `CoRuled` fillet row over a wall typed by two radii came out unproven through its margin.

**MINOR 3. Neither half of `settle`'s conjunction is pinned.** `replay.rs:472`. Sure. DEMONSTRATED by mutants.
- Ignoring all carrier marks: 63 of 63 pass. Ignoring the row's own read: 63 of 63 pass. Only dropping both goes red.
- Skipping one carrier (first or second) reddens one row, `a_wall_whose_two_ends_are_two_variables_is_not_one_radius`. By reading, that is because the skip also drops the radius used to name the component, not because a proof is taken.

**MINOR 4. Most marked sites have no row.** Sure that no row in my run reaches them, by a log of marking call sites over those rows.
- Reached: `revolve/axis.rs:733,821,822,824`, `revolve/surfaces.rs:31`, `intersect.rs:1215,1393`, `blend/open/end_face.rs:201`.
- Reached, but the mark can be dropped with everything green: all of `intersect.rs`, and `end_face.rs:201`.
- Never reached: horn torus (`axis.rs:952`), half-turn kept plane (`one_record.rs:1230`), path sweep's shared axis (`leg.rs:176`), all `profile` marks, `offset_axial.rs`, `pair_section/cylinders.rs:914`.

**MINOR 5. EX3 narrows the ratified sentence.** `crates/geom-core/README.md` EX3, third bullet. Likely. BY-INSPECTION.
- DESIGN: "What a proof rests on includes every Zero that gave a form it reads". EX3 exempts refusing gates in a design page that binds later work. The PR body discloses it under "What to weigh". I think it needs Ev's word. The reading gave no wrong answer in my scenes (claim 4).

**NOTE 6.** `editor-core/src/eval/wire.rs:2539` takes `Revolution::Full` on a Zero (angle against 2π), unmarked and unlisted. It changes cells, not surfaces. Sure of the code, BY-INSPECTION.

**NOTE 7.** `sweep/src/extrude.rs` (~1088, `spelled`) replaces a proved-zero coordinate with `T::zero()`, which drops its marks. The PR discloses `from_f64` in general, not this place. I found no false proof through it. Unsure, BY-INSPECTION.

## The twelve claims
1. **False** (MAJOR 1). Four other scenes held or refused properly: dome, `CoRuled` fillet, a station on a bore, mated annulus.
2. No unexpected loss seen in my scenes. I did not re-run the corpus comparison.
3. **False** (MAJOR 1, NOTE 6).
4. Gates: held. A bore `bore, bore, ContinueTo(bore2)` proves in one order with `bore2` free, and moving `bore2` refuses the build (`ContinuationTargetOffRay`). Rung 1: held. The mated annulus proves `SameConstruction`, and moving its second height makes the mate refuse (`NotPlanar`). "Recorded, so its finding speaks": not true of a radius equality at a tangent joint. The other recorded classes I only read. Cylinder radius without axis: no counterexample found.
5. Arithmetic, cancellation, projection and copies keep the mark by reading; a session mismatch gives `LOST`, which never discharges. Exits: the disclosed ones and NOTE 7.
6. Holds by reading: every `CarrierVerdict`/`MarginIdentity` return goes through `settle`; only rung 1 bypasses it, by design.
7. Holds by reading: the mark is beside the node, and `resting_on` is the identity at other scalars. I did not compare builds bit for bit.
8. No wrong proof found from the retired rim check. I did not run the base side by side.
9. MINOR 3 and 4. The four advertised scenes do go red with marks off.
10. Not settled. Two door rows, three runs each, one thread, opt-level 1: 4.8-5.2 s user with marks, 3.5-4.0 s without. The two sides reach different outcomes, so part of that is the edit search. I did not measure the corpus, the largest document, or a non-door build.
11. One place per rule for the discharge: yes. For marking: no, see Style 1.
12. The four rows read as accurate, with sensible programs. I re-ran none of their scenes. MAJOR 1 needs a fix or a row.

## Style
Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8. **Bold** marks the ones that matter most.
- **S1 (Q7, Q1; the fix mints a fresh instance).** `swept.rs:1243`, `topo/offset_derive.rs` `holds_the_move`. A `bool` from a decided Zero is how a mark gets lost, and nothing in the types says so. Where the variant carries the margin (`WallKind::Plane{level}`, `EndSection::Circle`, `CcStance::Parallel{parallel}`) forgetting is hard; everywhere else a new construction learns it only from EX3 or the `resting_on` doc. Sure.
- **S2 (Q5).** PR body, "The sweep". It says every arm that builds geometry was read, and lists what the search could not match. `cosurface` is a plain `Sign::Zero` arm that selects a carrier, and it appears nowhere. Sure.
- **S3 (Q3).** `replay.rs:467`. The doc calls `settle` "the one conjunction every rung passes", but no test separates its two operands (MINOR 3). Sure.
- S4 (Q2). `crates/geom/src/scalar_lift.rs:348`. The new `Radius` impl was inserted under the doc line "A frame in a record map", so that line now documents `Radius` and `Frame` has none. Sure.
- S5 (Q2). `sweep/src/revolve/leg.rs:129`. ": that Zero, where they are one." is grafted onto a finished sentence and reads as a fragment. Sure.
- S6 (Q1). `(sign == Sign::Zero).then_some(margin)` is spelled by hand at `intersect.rs:1092,2944,3450,3677`, `leg.rs:154`, `offset_axial.rs:1847`. It is one role, "the Zero, if it was one", with no name. Likely.
- S7 (Q4). `swept.rs:1230-1242`. The `cosurface` doc calls the shared surface "identical-by-construction", while the test is by value at today's numbers. The new clause makes that wording false. Sure.
- S8 (Q6). The disclosed deviations are improvements or are scheduled in rows. The unmarked refusing gates are disclosed but not scheduled for a ruling. Likely.
- Q8: context was sufficient; nothing further.

## Spec deviations
- Reported by the PR: gates unmarked, cylinder axis unmarked, rung 1 unchanged, lane exits, loft corner, offset held edge.
- Not reported: `cosurface` (MAJOR 1), carriers read for two relations only (MINOR 2; the body says "two faces read as one carrier" without naming it a narrowing), `Revolution::Full` (NOTE 6).

## Ratings
- Idiom and structure: **4**. The interned set beside the node is clean, and discharge has one home.
- Test quality: **3**. Four strong scenes go red with marks off, but most marked sites have no row.
- Doc and comment honesty: **4**. Unusually full disclosure, but the sweep's completeness is overstated.

## What I ran
All in my own container: `CARGO_TARGET_DIR=/tmp/t`, opt-level 1, debug 0. I used a small local test target `zz` holding `coincidence_door`, `a_finding_names_an_edit_it_checked` and my probes.
- `cargo test -p editor-core --test zz -- --nocapture --test-threads 1 <filter>` for the probe scenes.
- Baseline of those two suites: 63 pass, 2 fail, 6 ignored. The failures are the two rows you named, matching the PR's count.
- `sweep` `a_revolves_wall_names…`: 3 of 3. `geom-core` `sym_resting` + `sym_deferred`: 16 of 16.
- 13 mutants by environment variable in one instrumented binary, skipping the two known reds. The baseline and mutants ran on that binary, with no mutant active for the baseline.

| Mutant | door rows red (of 63) | sweep rows red (of 3) |
| --- | --- | --- |
| `settle` always Ok | 5 | 0 |
| ignore carriers / ignore the read | 0 / 0 | 0 / 0 |
| skip first / second carrier | 1 / 1 | 0 / 0 |
| every mark off | 9 | 2 |
| `axis.rs:733` radius | 7 | 1 |
| `axis.rs:821+822+824` sphere | 1 | 1 |
| `axis.rs:824` alone / `821+822` alone | 0 / 0 | 0 / 0 |
| `surfaces.rs:31` plane | 1 | 1 |
| all `intersect.rs` | 0 | 0 |
| `end_face.rs:201` | 0 | 0 |

**Not checked:** the 6 ignored slow rows, full crate suites, 1e-6/1e-12 rows, clippy, `pncad-py`, `viewer`, the base side by side, and whether marking `cosurface` turns my row green. No hosted CI verdict exists.

**Independence:** I read no other review lane's work and had no glimpse of any. The PR had no comments when I read it. I posted and pushed nothing.


## Test for MAJOR 1
```rust

/// **Two arcs that sweep one wall are one cylinder only where their radii
/// are one** (`side_cylinders_cosurface`). A pin's wall is two tangent
/// quarter arcs, of radii `a` and `other`; at equal values the extrude
/// builds one cylinder, on the first arc's carrier. A pad of radius `a`
/// stands against the second quarter alone. With both arcs reading `a`
/// nothing is found; with the second reading `b` the wall is left, and at
/// `b = 0.49` the pad comes off the pin.
#[test]
fn a_wall_swept_by_two_arcs_is_one_cylinder_only_where_their_radii_are_one() {
    use crate::corpus::{PlacePart, Recorder, placed_in};
    use editor_core::{Coord, Dimension, DocEdit, FreeVar, Operand, TargetAxis, VarDecl, VarName};
    let scene = |other: &'static str, value: f64| {
        let mut r = Recorder::new();
        for (name, v) in [("a", 0.5), ("b", value)] {
            r.push(DocEdit::DeclareVar {
                name: VarName::from_static(name),
                def: VarDecl::Free(FreeVar::continuous(Dimension::Length, v)),
            });
        }
        let var = |n| Formula::named(VarName::from_static(n), Dimension::Length);
        let zero = || Formula::zero(Dimension::Length);
        let turn = |n| Formula::turn_over(n).unwrap();
        let arc = |r, n| {
            ProgramStep::ArcTo(ProgramArcData::Sweep {
                r,
                side: profile::ArcSide::Left,
                angle: turn(n),
            })
        };
        let to = |p| ProgramStep::LineTo(ProgramTarget::Point(len2(p)));
        let mut swept = |mut steps: Vec<_>, h| {
            steps.push(ProgramStep::LineTo(ProgramTarget::Start));
            let p = r.insert(Node::Profile(ProfileProgram {
                loops: vec![LoopProgram::Chain(steps)],
                ids: vec![],
                on: None,
            }));
            r.insert(Node::Extrude {
                profile: p.into(),
                distance: len(h),
            })
        };
        let pin = swept(
            vec![
                ProgramStep::At([var("a"), zero()]),
                ProgramStep::Angle(turn(4)),
                arc(var("a"), 4),
                ProgramStep::Tangent,
                arc(var(other), 4),
                to([0.0, -0.2]),
            ],
            2.0,
        );
        let pad = swept(
            vec![
                ProgramStep::At([zero(), var("a")]),
                ProgramStep::Angle(turn(2)),
                arc(var("a"), 8),
                to([-1.5, 1.5]),
                to([0.0, 1.5]),
            ],
            1.0,
        );
        let axes = [TargetAxis::X, TargetAxis::Y, TargetAxis::Z];
        let up = editor_core::Placed {
            mates: vec![],
            values: (axes.iter())
                .zip([zero(), zero(), len(0.5)])
                .map(|(&a, by)| (Coord::slide(a), by))
                .chain(axes.map(|a| (Coord::Spin(Some(a)), Formula::zero(Dimension::Angle))))
                .collect(),
        };
        let pin = Operand::output(pin, 0);
        let pad = placed_in(&mut r, &pin, Operand::output(pad, 0), up);
        let union = r.insert(Node::Union {
            members: editor_core::Bodies::spelled(vec![
                editor_core::BodyRead::plain(pin),
                pad.into(),
            ]),
        });
        r.place_part(union);
        let ev = run(&r.doc);
        let solids = crate::corpus::body_of(&ev, union).solids().count();
        (unproven(&r.doc, &ev).len(), solids)
    };
    assert_eq!(scene("b", 0.49).1, 2, "moved, the pad comes off the pin");
    assert_eq!(scene("a", 0.5), (0, 1), "one radius, at every value");
    let (found, solids) = scene("b", 0.5);
    assert_eq!(solids, 1);
    assert!(found > 0, "the wall rests on a == b, and nothing says so");
}
```
