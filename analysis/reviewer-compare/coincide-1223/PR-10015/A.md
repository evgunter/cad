REVIEW of PR 10015 at frozen head 2ce089be (own diff = merge-tree(7b9d240de7, 6fbcbd9eca)..2ce089be, 49 files). Independent: I read no other review lane's branch, scratchpad, artifact or comment; no glimpse to disclose.

VERDICT: APPROVE-WITH-FIXES. I could not make the door state a false proof with the marks on, and lost no true proof beyond what the body says. The fixes are tests: most marked families and one of the door's two guards have no row that can go red, and one of them (the kept plane) I showed to be load-bearing.

## Findings

MAJOR-1 (sure, DEMONSTRATED by mutation). Most marked sites have no row that fails when the mark is removed. I gated each family's `resting_on` behind an env switch and ran the PR's rows (sweep `a_revolves_wall_names…`, geom-core `sym_resting`, door `a_finding_names_an_edit_it_checked::` + the four new slow rows).
  Killed: cylinder radius `sweep/src/revolve/axis.rs:733`, plane frame `revolve/surfaces.rs:31`, sphere `axis.rs:821-824` (sweep rows and the four door rows).
  SURVIVE every row: horn `axis.rs:952`; kept plane `topo/src/one_record.rs:1230`; path-sweep axis `sweep/src/revolve/leg.rs:176-177`; blend end circle `sweep/src/blend/open/end_face.rs:201`; all section curves `geom-brep/src/intersect.rs:1215…4314` and `pair_section/cylinders.rs:914`; fillet `profile/src/sugar.rs:830,1926`; tangent arc `profile/src/path.rs:3876`; offset corner/foot `topo/src/offset_axial.rs:1962,2420`.
  The kept plane is not idle: with it removed, an on-axis half disc revolved by a typed half turn, united with a copy spun turn/8 about the axis, comes back `SameOriented PlaneLadder CarrierVerdict` (a false proof: the caps are one plane only at t = π); with it, `unproven/Numeric/Mate(Plane)`. No PR row holds that. By memories/review-and-dependency-policy this is a gap on the row's own subject.

MINOR-2 (sure, DEMONSTRATED). The door's two guards cover for each other and neither is pinned alone. In `Standing::settle` (`editor-core/src/coincide/replay.rs:473`), dropping `self.carriers` passes all rows; dropping `read` passes all rows; dropping propagation through arithmetic (`Sym::minted`) or the rests on `Pending::Zero` passes all door rows (geom-core's unit rows do kill those two). Only pairs kill: no-carriers+no-arith, no-carriers+no-pending-rests → all four slow rows red. So a later change that breaks one path stays green.

MINOR-3 (sure, DEMONSTRATED). The two rows that pin wall cells among the fast rows, `a_bushing_stacked_on_its_own_axis_glues_its_walls` (`tests/coincidence_door.rs:3213`) and `two_copies_on_one_axis_glue_their_walls_on_one_axis` (:3112), are red at this head (VertexFusion recourse Assert vs OneConstruction; the PR body says so and cites work/green/main-red-two-coaxial…). While red they cannot show a wall regression: making `settle` always succeed changes their output and nothing in the fast set notices. The MarginIdentity arm (`replay.rs:416`) bypassing `settle` survives the fast rows too; I did not run it on the slow rows.

MINOR-4 (likely, BY-INSPECTION). Claim 1 is true only for the marked sites. The PR files the known unmarked Zero-chosen forms (offset door's held edge/corner, loft pinned corner, revolve vertex on the axis) at P3, and the offset row itself says a row reading such an edge at Sym "could prove without naming them". The row this PR closes was P1 for the same defect class. I built no scene that reaches one, so no false proof is shown.

MINOR-5 (likely, BY-INSPECTION). A mark is lost on any lane exit: `Sym::opaque`/`from_place`/`from_f64` start at `Rests::NONE` (`geom-core/src/sym/scalar.rs:354`), not `LOST`. I found no exit between a marked site and the door in sweep/revolve, so no live hole; the PR and EX3 say this, but no work row tracks it.

MINOR-6 (sure, BY-INSPECTION). Nothing makes a new construction mark. `decide` returns a `Sign` with no hint; the list of sites is a hand census in the PR body; no lint or gate mentions `resting_on` (grepped scripts/, tools/, .github/). Claim 11's "how a new construction learns to mark" has no answer in the tree beyond EX3 prose.

NOTE-7 (sure, DEMONSTRATED). Claim 2 holds where I pushed: a variable read through a definition (b := a) still proves every stacked row; an off-axis half ring slid along its axis proves (correct, caps never joined); `Real::pi()` half turn proves, typed π does not.
NOTE-8 (sure, DEMONSTRATED). Rung-1 claim holds: annulus mated on annulus with two height variables → `SameOpposite PlaneLadder SameConstruction`; with one height a literal the mate refuses at build (`PoseRead … NotPlanar { carrier: Cone }`). No PR row pins either.
NOTE-9 (sure, DEMONSTRATED). Margin-rung rows reach the marks: bore pair unproven in both orders; shared-end rim rows prove by MarginIdentity, which is true geometry.
NOTE-10 (sure, measured). `Sym<f64>` 32 bytes, `Sym<Interval>` 48, `Rests` 4: the new field sits in padding. `Sym` derives only Clone/Copy/Debug, so no comparison or hash changes; Debug output gains a field.
NOTE-11 (unsure, BY-INSPECTION). `ApexEnd`'s Zero is not in the horn mark; `meeting` (`scalar.rs:547`) keeps only the first operand's rests; `intern` (`sym/resting.rs:83`) keeps an arbitrary enclosure for a duplicate node. I found no path where any of these matters.
NOTE-12 (likely). PR body: "a half turn marks both caps" is true only where the profile touches the axis (`rest_plane_on` joins across an on-axis edge); off-axis caps are two faces and carry no mark, correctly.

## Claims
1 holds for marked sites (see MINOR-4). 2 holds as far as probed. 3 not complete by the PR's own filing; I sampled Zero arms in profile, extrude, revolve (refusing gates or marked) but did not audit every arm in geom-brep/topo. 4 readings plausible (below). 5 holds: every Sym constructor is in `sym/scalar.rs`, every deferring Zero goes through `deferred::defer`; exits are MINOR-5. 6 holds: `settle` is the only path for CarrierVerdict/MarginIdentity; rung 1 (`coincide.rs:1271`) bypasses it by design. 7 holds: `CcStance`, `EndSection`, `WallKind` gained margin fields but derive no Eq/Hash; `onto.rs` land/close refactor reads f64-equivalent. 8 not independently re-derived beyond reading. 9 see MAJOR-1, MINOR-2/3. 10 not reproduced (below). 11 MINOR-6. 12 rows exist, lint passes, text matches code; priority doubt in MINOR-4.

## Spec deviations
Reported by the PR: rung 1 does not pass through `settle`; a refusing gate carries no mark; recorded coincidence carries none; a cylinder answers for its radius and not its axis. Each departs from a literal reading of [coincidence.structural] ("every Zero") and each argument reads sound to me; evgunter's PR 9886 comment agrees with the rule but did not see these four readings, so they want Ev's eye.
Not reported: none found beyond the PR-body wording in NOTE-12.

## Style
Exercised Q1, Q2, Q3, Q4, Q6, Q7, Q8 on the added lines; Q5 not exercised (no public API naming question arose).
- (*) Q6, sure: a disclosed limitation with no tracked row (the lane-exit loss, MINOR-5) — class: caveats stated in prose only.
- (*) Q3, sure: one operation spelled four ways — `resting_on(&record, z)`, per-field `x.resting_on(z)` inside `Point2::new` (`axis.rs:821-822`), wrapper methods `Stride::resting_on` (`profile/src/path.rs:3433`), tuple fields (`offset_axial.rs:2420-2421`) — class: a new idiom without one spelling.
- Q2, likely: plane and sphere frames are marked whole while the cylinder is marked on radius only; the asymmetry is argued in the PR body, not at the sites.
- Q7, sure: the four new door rows take ~100 s together at opt-0 and the fast set ~50 s — class: slow rows on the default tier.
- Q1/Q4/Q8, sure: prose greps over added lines (status words, "final", history narration) came back clean; comments are present tense.

## Ratings
Idiom and structure 4 — one small type (`Rests`, 4 bytes, interned) and one gate (`settle`); marked down for the four spellings and the hand census.
Test quality 2 — the rows that exist are sharp and go red (cyl/plane/sphere, pairs of guards), but 8 of 11 mark families and each single guard survive mutation.
Doc and comment honesty 4 — limits are stated in the body and EX3; marked down for the half-turn wording and the unfiled lane-exit gap.

## What I ran (target dir outside the checkout, dev profile)
- `gh api` check-runs on 2ce089be: all `skipped`, `gate ok` queued (draft). No hosted CI evidence exists for this head.
- `python3 scripts/work.py lint` → ok.
- `cargo test -p geom-core -p sweep -p editor-core --no-run`, then the editor-core test binary with `coincidence_door:: a_finding_names_an_edit_it_checked::` → 63 passed, 2 failed (the two in MINOR-3), 6 ignored, 892 s.
- Mutants via a local env switch (`REVIEW_MUT`), local only, uncommitted: sweep rows × {cyl, plane, sphere, horn, kept, pathsweep, blend, section, arith, pendingrests}; geom-core `sym_resting` × {arith, pendingrests}; 15 fast door rows × 14 mutants; 4 slow door rows × {settle_all, no_carriers, no_read, arith, pendingrests, two pairs, cyl+plane+sphere}.
- Eight door probes and one sweep probe (results in the notes above).
Could not check: cost against the base build (the body's 152.9 s vs 155.7 s not reproduced); census tests (ignored by default); pncad-py and the viewer; the interval lane; fillet/path-sweep/blend/offset scenes at the door; a full Zero-arm audit of geom-brep and topo; release-profile timing.

## Test worth adopting (kills the `kept` mutant; add to crates/sweep/tests/a_revolves_wall_names_the_zero_it_was_read_on.rs, using that file's own `S`, `p`, `revolved_about_y_at`, session helper)
```rust
/// A half disc that touches the axis, revolved by a half turn, keeps one
/// plane across the axis. That plane is one plane only where the angle is
/// the half turn, so under a typed angle it names that Zero.
#[test]
fn a_half_turns_kept_plane_names_the_angle_it_was_joined_on() {
    let planes = |theta: fn() -> S| {
        with_deferred_session(budget(), SymRules::shipped(), SymRetry::none(), || {
            let z = S::from_f64(0.0);
            let body = revolved_about_y_at::<S>(
                vec![
                    (Point2::new(S::from_f64(0.0), p("e", 0.0)), z),
                    (Point2::new(p("c", 1.0), p("e", 0.0)), z),
                    (Point2::new(p("c", 1.0), p("g", 2.0)), z),
                    (Point2::new(S::from_f64(0.0), p("g", 2.0)), z),
                ],
                Revolution::Partial(theta()),
                Tol::witness(),
            );
            let mut free: Vec<bool> = body
                .described_surfaces()
                .filter(|(_, s)| matches!(s, Surface::Plane { .. }))
                .map(|(_, s)| rests_or_why(Rests::of_all(s)).is_ok())
                .collect();
            free.sort();
            free
        })
        .0
    };
    assert_eq!(planes(|| p("t", std::f64::consts::PI)), [false, true, true]);
    assert_eq!(planes(<S as Real>::pi), [true, true, true]);
}
```
Two door rows I would also add (I have them as probes, not polished): the same half disc united with a copy spun turn/8 about the axis (typed π → `SameOriented PlaneLadder unproven`, turn/2 → `CarrierVerdict`); and annulus mated on annulus with two height variables → `SameConstruction`.

Nothing was posted on GitHub and nothing committed or pushed; the checkout holds my uncommitted instrumentation and probes only.
