# Review of PR 10408 (canal/band-contact) at fb7a187534, base 27b7d71c12 — lane this-lane

## Verdict: APPROVE-WITH-FIXES

The reader is sound in everything I could make it do: I found no edge read from a description that no longer holds, and no cusp or knife marked a seam. The fixes are one unreported gap against C7's third bullet (replace-face), a false bound in both test fixtures, and several changed arms that no row guards.

All probes ran in my own clone at the frozen head, ε 1e-9, f64. Faults were planted behind an env switch (`REV_FAULT`). Nothing was pushed or posted. I glimpsed no other review; I saw the directory name `scratch-this-lane` in a listing and did not open it.

## Findings

**MAJOR-1. Replace-face moves a named support and neither restates nor refuses.** `crates/topo/src/replace_face.rs` ~3465 (rewrites any `Intersection` on the moved pair to `Witness`); only `recharted_onto` restates (`crates/topo/src/attach.rs:297`).
- DEMONSTRATED (probe S1): on the PR's block, `replace_face_offset` of a support plane by −0.1 returns Ok. The foot becomes a `Chart` iso edge with a measured crease (margin 0.436 ball, 1.53 chamfer). The band's description is unchanged: it still names the plane where it was.
- The edge reading is right (it is measured). But C7 says such an operation "restates the description and certifies the fit again, or refuses", and the PR body repeats that sentence while listing only motion, reversal and union.
- The result is a band stored as a ball rolling against a plane that is no longer on the body. No approximation finding appeared at tier 3; I could not run a clean tier 3 because my probe did not re-mint pcurves.
- Offset by +0.1 refuses `ReanchorPastCarrierEnd`; by 1e-10 refuses `EdgeSection{NoBranch}`.
- Not reported by the PR. No operation makes bands today, so no user door reaches it.
- Confidence: sure of the behaviour, likely that it needs a fix or a *Not yet* mark before merge.

**MINOR-2. Both test fixtures' nets are about 394 ε off the round they claim to be within ε of.** `crates/geom-brep/tests/a_bands_contact_is_read_from_its_description.rs:83-100` (doc at :8); `crates/sweep/tests/a_bands_edges_read_as_its_description_says.rs:55-75` (doc at :9, forged certificate at :195-203).
- DEMONSTRATED twice: an independent Python recomputation gives 3.94e-7 as written and 2.2e-16 with the first new control mixed at `1−KNOT`; sampling the built surface gives 3.944e-7.
- The second knot insertion uses ratio `s` for both new controls. Feet rows and their tangents are exact, so every row still tests what it means to.
- The sweep fixture's `BlendCertificate{hull_sup: 0.5ε, spine_sup: 0.5ε}` therefore states a false bound. Consequences seen: the kernel recertifier refuses the hand band (`Blend(NotABand)`, S4), so no hand-block row can show a restatement or a mirrored finish.
- Confidence: sure.

**MINOR-3. No body-level row goes red if the reader silently reads.** `crates/sweep/tests/a_bands_edges_read_as_its_description_says.rs:357` (`a_replaced_support_leaves_its_edge_to_the_measure`).
- DEMONSTRATED: with `one_content` forced true, all 5 fast sweep rows and both slow rows pass. The 4 geom-brep rows do go red, matching the PR's count.
- The replaced-support row is satisfied by the pair-key check: the test door leaves the edge description naming the old key (probe S3: tier 3 reports `DescriptionNotAdjacent` on that body).
- Confidence: sure.

**MINOR-4. Changed arms that no row guards, beyond the two the PR discloses.** DEMONSTRATED by fault, against all 11 geom-brep rows, the 5 fast sweep rows and both slow rows:
- holds-path incidence read skipped (`crates/geom-brep/src/certify.rs:6188`, `stated_analytic_read`): 0 red. My own probe G5 shows the read works (floor 100 ε off the row refuses).
- described branch of `description()` skipped (`crates/geom-brep/src/edge_wedge.rs:571`): 0 red, and no effect in my split-then-join probe either. It is either unguarded or not needed.
- stored-row mint arm (`crates/topo/src/pcurves/mint.rs:1354`): 0 red.
- loop-joints arm (`crates/topo/src/loop_joints.rs:361-377`): 0 red (disclosed).
- edge-join arm (`crates/topo/src/boolean/edge_join.rs` ~819): 0 red in the PR's rows. My probe S6 (split both feet, then `join_edges`) goes red under it with `JoinUndecided`, in under a second.
- `is_described` (`crates/topo/src/edge_wedge.rs:118`): red only in the 245 s glue row (`LeverArm(Seam)` escalation).
- The PR body lists edge join and mint as "changed" and discloses only the splitter and loop joints as untested.
- Confidence: sure.

**MINOR-5. A described edge beside a spline support certifies with nothing read.** `crates/geom-brep/src/certify.rs:6210-6222`.
- DEMONSTRATED (G5): a hand band described against a spline floor certifies Ok with the floor at z = 0, at −100 ε and at −5.
- This relies on a foot bound that the base certificate cannot give: it serves plane, cylinder and sphere supports only. Such a slot cannot certify today, so no body reaches it. The PR's limits mention the under-determined mark there, not the absent read.
- Confidence: sure of the behaviour, likely of its weight.

**MINOR-6. The restatement is edited in place before the write gate, with hand-kept undo on two exits.** `crates/topo/src/attach.rs:204, 284, 374` (`put_back`). BY INSPECTION. A third error exit added later would leave restated slots behind. `restate_bands_onto` (:297) also does not check that the moving face's old surface was the named support; only the recertification guards it. Confidence: likely.

**NOTE-7. Same surface in place, other numbers: measured, and can certify as a faint crossing.**
- DEMONSTRATED (G5): a hand ball 0.3 ε off, beside the same floor in another frame, certifies Ok as a crossing with margin 4.2e-7.
- The kernel's fitted ball beside a quarter-turned cylinder refuses typed (`Escalated{Transversality}`, G6).
- Also bitwise: a plane origin at z = −0.0 is not the support (G1), while a −0.0 in `u_ref` is, since the frame normalises it.
- The README and PR body disclose value identity. Confidence: sure.

**NOTE-8. A determinate but unbounded tangency is marked `SmoothUnderdetermined`.** `crates/topo/src/validate.rs:8572`. DEMONSTRATED (G3): ball r = 1 in a tube of radius 1+1e-9, or gouging (0.999999, 0.5, 0.1), reads Seam `UnderDetermined`. The README says that mark means the surfaces agree to a higher order. A gouging ball is not that. Confidence: likely.

**NOTE-9. Stale comments.** `crates/topo/src/validate.rs:9371` ("a tangency they agree on … is never carried across the spans") and :3227, :8536 ("a tangency, which no span carries") are no longer true of a band row. BY INSPECTION. Confidence: likely.

**NOTE-10. Work row's Done-when says "a blend of all edges"; the row blends only the fillet's own two feet** (`a_blend_of_the_fillets_own_edges_leaves_them`, sweep test :396). Confidence: sure.

## The eight claims

1. **Read while it holds, measured or refused once it does not: held.** Not described: other support, negated plane normal, swapped keys, band under both keys, first row beside the wrong wall, −0.0 origin, equal-in-place frame. Described with a wrong `side` in the description: read, and the edge certificate passes; the side is the slot certificate's job. One that holds and is measured anyway: the −0.0 origin, and every dual or symbolic scalar (disclosed).
2. **Tangent and bend: held.**
   - Tube inside, ρ = 2: Seam Determinate; opposed senses End Slit, margin 0.25.
   - ρ = 1+1e-6: Determinate, margin 5e-7. ρ ≤ 1+1e-9, ρ = 1, and gouging: UnderDetermined, opposed `InBand(Span)`.
   - Outside a tube of radius 0.1: Determinate. Radius 1e-6: UnderDetermined.
   - Sphere, inside and outside: Seam or End Cusp by senses. Sphere of the ball's radius: UnderDetermined.
   - With the Outer/Inner sides swapped, 1 geom-brep row goes red.
3. **Stations decide only the facing: not falsified.** Sub-ε knot spans whose foot normal turns up to 90° read `InBand` at rung Normal on both paths; the regularity gate refuses before the pairing. Edges down to 1e-9 read Seam Determinate; the certificate refuses `ParamSpan` at ≤ 1e-8. No false refutation of a chamfer found.
4. **Certificate: held on analytic supports.** Wrong row, wrong way, slid by 0.5: `Image(MapResidual)`. Spans outside the stretch: `Image(ChartIncidence)`; overshoot of 1e-10 or 1e-9 passes. Wrong support for the foot: incidence refusal. Spline support: MINOR-5.
5. **Operations.**
   - Rigid move and mirror: sides, witness and length carried; the kernel's band on the block finishes after a mirror (S7); without the reversal's restatement 1 row red.
   - Glue: restates onto the kept record both ways with the kernel's fit (S7; the description's plane origin moves to the kept record's), tier 3 ok, feet Tangent.
   - Split: `CurvedBooleanUnsupported{Approx}`, as the PR says. Split-edge then join: rows kept, tier 3 ok.
   - Offset of the band and shell: `Offset{ApproxNesting}`, typed.
   - Replace-face: MAJOR-1.
   - A restated band is the same fit under a new description, recertified.
6. **Consumers: none found missed** over every `Intersection {` match, `classify_dihedral`, `seam_reading`, `edge_wedge`, `ContactMark`, `is_conventional`. Misplaced or unguarded: MINOR-4.
7. **`rekeyed`** (`crates/topo/src/attach.rs:2109-2119`): right, BY INSPECTION. The old code kept a shared row's images in the old key order when a retired key mapped to one sorting on the other side. That would make the shared row's certificate refuse: a false refusal, not a silent one. A band's key is not retired in the glue, so today only shared rows are affected. No row tests it; I did not reproduce the old failure on a body. Confidence: likely.
8. **Tests.** Always-measure: 5 geom-brep and 5 fast sweep rows red. Always-read: 4 geom-brep, 0 sweep (MINOR-3). No union restatement: the glue row red, typed. The hole row (126 s) went red under nothing I ran that a faster row did not also catch; I did not run it under always-measure. Cheaper rows exist: see Scope.

## Deviations from the spec
- C7 third bullet, replace-face: not reported (MAJOR-1).
- Value identity narrows "lies on the surface the description names": reported.
- Spline support read as under-determined: reported; the absent incidence read is not (MINOR-5).
- Done-when "a blend of all edges": not reported (NOTE-10).
- The PR relies on more than the base certificate states only on spline supports (MINOR-5).

## Style

Ratings: idiom and structure 3/5 (one clean reader, but a third "same surface" test and a duplicated re-key); test quality 3/5 (the geom-brep rows discriminate well; the body rows do not catch a silent read, and the fixture is not what it says); doc and comment honesty 3/5 (limits are candid; two fixture claims are false and three validator comments went stale).

Questions exercised: Q1 (one mechanism), Q2 (what is left behind), Q3 (comments true and short), Q4 (over-building), Q5 (public surface), Q6 (tests show the claim), Q8 (cost of rows). Q7 not exercised separately.

- **(matters most) Three tests of "is this the same surface".** `crates/geom-brep/src/described_contact.rs:96` (`one_content`), `crates/geom/src/surfaces/approx.rs:332` (`surface_same_values`, private), and `shares_content_by`. They differ: an approximating surface is compared by fit alone in one, and by description, fit and window in another. `crates/topo/src/edge_wedge.rs:104` adds a fourth gate by pair key. The class is "identity of content decided per caller". Confidence: sure.
- **(matters most) `rekeyed` and `remap_description` are near-copies.** `crates/topo/src/attach.rs:2109` and ~4225. The second already used the selector's own remap; this PR fixes the first to match and leaves both. The bug this PR fixes is the kind two copies produce. Confidence: sure.
- **(matters most) Fixture prose states a bound the fixture does not meet** (MINOR-2). The class is a doc claim about test data that no assertion checks. Confidence: sure.
- **Code for supports no certified band can have.** Cone span rule, torus, spindle, spline compare and the spline holds-path in `described_contact.rs` and `certify.rs:6210`. The base serves three support kinds; the rest cannot be exercised on a body. Confidence: likely.
- **Public surface.** `classify_neighborhood`, `classify` and `apply_rule_b` (`crates/topo/src/splitting/rules.rs:507, 576`) change bound from `ScalarLanes` to `AtRestPolicy` for an arm the PR says no band reaches. New public `DescribedContact`, `BandRow`, `BlendFoot`, `WedgeWalk::described_by` and two `RowRefusal` variants are each used. Confidence: likely.
- **Naming.** The band arm in `mint.rs:1354` schedules under `PcurveMintRead::SharedRow.key()`, so a band row's mint reads as a shared row's in any diagnostic keyed on it. Confidence: likely.
- **Left behind.** Stale comments in `validate.rs` (NOTE-9). Confidence: likely.

## What using the change showed about its scope
- The kernel's own fit can be put on the PR's cheap block (probe S7, `blended_k`). The body then finishes, glues both ways and mirrors.
- A chamfer builds, finishes and glues plain-first in under 2 s. A ball takes about 17 s to finish and 7 s per union in a dev build.
- With the union's restatement removed, the ball's plain-first union on that block refuses typed, and the chamfer's description visibly keeps the old plane.
- So the restatement can be shown in about 25 s rather than 245 s, and a row asserting the restated plane would catch the chamfer case that today passes silently.
- The hand net cannot show it: plain-first refuses on the hand ball (`OneRecordUncertified`, Transversality margin 1.7e-9). I believe that is MINOR-2's net failing the real certifier; I did not verify the cause.

## Not checked
- Any ε but 1e-9; the interval, dual and symbolic scalars.
- Full suites, clippy, and the PR's 113 topo library tests.
- The hole row under always-measure; the old `rekeyed` failure on a body; `rekey` fault against the slow rows.
- Import; cone, torus and spindle supports on a body.
- A clean tier 3 on the replace-face result.
- README sections C2, C4, C8 and O2 were not re-read in full; C7, O5 and "What a blend means" were.

## Gate runs
- Hosted, head fb7a187534: CI run 51518138316 "success", but only the change filter and `gate ok` ran. Every test and lint job was skipped because the PR is a draft. Closure run 51518138343 skipped. Merge-ref run 51518132047 success. No hosted job has exercised this head.
- Local, fb7a187534: `python3 scripts/work.py lint` ok. The PR's 11 geom-brep rows pass (5.2 s). Its 5 fast sweep rows pass (0.1 to 2.0 s each). The two slow rows pass unfaulted in effect: both passed under faults that do not touch them (175 to 227 s together).

## Files
- Probes and fault switches as one patch: /home/user/scratch-this-lane/probes.patch
- Logs: /home/user/scratch-this-lane/ (s1.log, s236.log, s4.log, s7.log, s7-noglue.log, slow-combined.log, slow-combined2.log, slow-faults.log)
- Clone: /root/.local/share/cad-work/this-lane/cad (detached at the head, uncommitted probe edits only)

## For memory
Nothing came from memory (the folder held no notes). Worth keeping, learned here: a draft PR's hosted CI reports "success" with every test job skipped, so a green check on a draft head says nothing about the tests.
