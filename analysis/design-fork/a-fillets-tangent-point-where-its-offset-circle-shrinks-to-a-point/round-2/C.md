## For Ev

**The decision.** When a fillet's radius is close to the radius of the arc it rounds, what holds the place of the tangent joint along that arc.

Terms used below.
- **ρ**: the signed radius of a leg's offset circle, the leg's radius R minus or plus the fillet's radius r. The fillet's centre P sits at distance |ρ| from the leg's centre O. ρ is small only for a fillet nested inside an arc of nearly its own radius.
- **Tangent joint**: the vertex where the fillet meets the leg, `O + R·(P − O)/|ρ|` (`Leg::tangent_point`).
- **Slide**: how far that vertex moves along the leg when P moves by one rounding: the rounding times R/|ρ|. The lever R/|ρ| belongs to the geometry; no formula removes it.
- **Rounding reach**: `Tolerance::rounding_reach`, the longest lever whose rounding still fits the band's headroom (K−1)·ε. box/reach is 1.97e-4 at ε = 1e-9, K = 10, and 0.2 at ε = 1e-12.
- **Sliver band**: margins between ε and K·ε, where the kernel refuses rather than decides.

**Recommendation (changed from my first report): the joint's place is held by ρ's own band, at the rounding reach.** A fillet refuses when `R·box > reach·|ρ|` on any arc leg, read through the one `Tolerance` door, the way `RigidMotion::least_turn` conditions its quotient. Inside that band everything reads the stored joint exactly as today. Confidence: **likely**.

**Premise check.** My first report rested on the premise that, once fit is re-posed to read the centre, no decision reads the joint's place. That holds only inside the fillet's own door. Downstream it is false (reader list below), so the premise fails and with it my first recommendation.

**What moved me.**
1. *The promise is already written, and it covers the joint.* DESIGN `[placement.frame]`: "the body up to that rigid map, its names and every verdict outside the sliver band are the same in any frame". `[intrinsic.contingent]` names "how floating-point arithmetic happened to round" and "the frame something was computed in" as things nothing is decided on. `[intrinsic.absolute]`: everything is "within ε of what it describes". A tangent joint is a cell of the body: a vertex of the loop, an edge of the swept solid, the end of the leg piece the next verb reads. My first state needed an exception to these clauses for one kind of vertex; the recommended state needs none.
2. *Measured on the crate* (unit scene, ε = 1e-9, K = 10, 150 corners per row, public door with validation, centre placed by geom-core's `Circles`, each body rebuilt in a frame shifted by about 0.4 m):

 | ρ | builds | joint differs between frames by at most | centre, other joint |
 |---|---|---|---|
 | 1e-2 | 150 | 1.2e-13 | ≤ 5e-15 |
 | 1e-3 | 150 | 1.2e-12 | ≤ 5e-15 |
 | 1e-4 | 150 | 7.7e-12 | ≤ 5e-15 |
 | 1e-5 | 150 | 1.3e-10 | ≤ 5e-15 |
 | 1e-6 | 150 | 1.7e-9 | ≤ 5e-15 |
 | 1e-7 | 140 | 1.2e-8 | ≤ 5e-15 |

 The slide is 6 to 17 times `2.2e-16·R/|ρ|` throughout. The loop as a point set agrees to 1.6e-15 in both frames. So the point set is frame-stable and the joint is not: at ρ = 1e-7 two frames put the same vertex 12ε apart.
3. *One ulp of the radius flips the fit verdict where the slide reaches the band.* Scanning a leg's end across the tangent point (241 positions over ±3e-8), a one-ulp change of r changed the outcome at 0 to 9 positions while R/|ρ| ≤ 8.6e5, all of them positions sitting on the band's two edges, and at 11 to 62 positions for R/|ρ| between 3.5e6 and 8.6e6. That is a verdict changing outside the sliver band on a rounding.
4. *My re-posed fit paid for itself badly.* Reading fit at the centre measures it in metres of the centre, which widens the undecided window along the leg by R/|ρ| for every nested fillet, ordinary ones included (r = 0.9·R: ten times wider), or else needs two units. The recommended state keeps one unit.

**Is my first argument answered?** It was: the fillet is its circle, and a slide s moves the loop by only s²·|ρ|/(2rR), so the joint's place is second order. That is true of the point set and the measurements confirm it. It is answered as to cells: the joint is compared, keyed and read as a place, and those readers see the slide at first order.

**Every reader of the joint's place along its leg, and what the slide does to it.** Under the recommended state the slide is at most the headroom (K−1)·ε in the worst box-sized scene and about 0.02·ε in a unit scene, so each reader below keeps its verdict outside the sliver band. The right-hand column says what a slide larger than the band does, which is what the other two states admit.

| Reader (crate `profile` unless said) | What it decides | A slide beyond the band |
|---|---|---|
| `Leg::setback` → `fillet_leg_reach` | the joint is on the leg's side of the corner | sign can flip when the joint is that near the corner |
| `Leg::setback` → `fillet_leg_fit` | a leg piece remains, ends at the anchor, or is overrun | build, escalate and "overruns" exchange on an ulp; the refusal is false in another frame |
| `centre_split`, `split_half_tan_near` | the fillet arc's stored sweep | sweep moves by slide/r; harmless |
| `fillet_select::nearest_joint` | ranks candidate corners by setback (diagnostic) | none unless two candidates tie |
| `OverrunCandidate`, `AnchorOutsideTrimmedExtent` | the numbers a refusal tells | told numbers wrong by the slide |
| `emit_fillet_in`, `push_arc_run_in`, `run_in_end`, `emit_fillet_arc`, `end_side_at`, `retrim_first` | where the leg piece ends and the fillet starts; a Zero fit lands on the anchor | a joint slid past the anchor turns the leg piece the long way round |
| `bound_run_out`, and the next fillet's `leg.len` on the same leg (likely) | the run the following verb has | the next verb's fit inherits the slide |
| `stored_joint` → `seg::joint_tangency` (`path_fillet_joint_turn`) | carrier identity (margin 2·|ρ|), then the joint's turn | none: headings are read at the shared vertex; measured turn ≤ 4e-16 at every ρ |
| `seg::build_seg`, `path_arc_landing`, `path_junction_turn` | each stored piece's flatness, landing, and the anchor-side turn | only through the leg piece's length |
| `Profile::validate` | segment lengths, each joint, adjacent arcs' contact | length of the leg piece only; the contact near a joint is "the joint's own" stretch and is not read |
| `sweep` (extrude, revolve, loft, skin) (likely) | the joint becomes an edge; loft and skin pair sections' vertices by index | the edge, and a loft's ruling from it, differ between frames by the slide |
| `topo` census and splitting (likely) | whether cells of two bodies coincide | a body and its moved copy read apart or in band at the joint |
| `step-export`, `editor-core`, `pncad-py` (likely) | write the vertex; tell refusal numbers; names go by role | written place differs; names unaffected |

The rows marked likely I confirmed by search, not by reading each site whole.

**What the kernel promises of a tangent joint's place, and where.** The same as any vertex: within ε of what it describes, and the same in any frame outside the sliver band. Written in DESIGN `[intrinsic.absolute]`, `[intrinsic.epsilon]` and `[placement.frame]`; how it is kept is written in the geom-core README, "Float rounding" (a quotient whose lever passes the rounding reach puts its pose in band). The sentence in `seg.rs` that "a candidate stands for a stretch, not a point" is about what validation reads of two carriers' contact near a shared cell. It is not a licence for where an emitted vertex sits, and I was wrong to lean on it.

**My whole final state.**
- The centre is placed by geom-core's `Circles`. `LEVER_ULPS`, the least-lever law, its tripwire literal and `FilletOffsetLeverTooShort` go.
- ρ is classified once on every arc leg, by one margin: `reach·|ρ| − box·R`. Not positive refuses, with one story: the fillet's circle is too nearly the leg's own to place the tangent point, and the recourse tells how far to change the radius. A line leg has no lever and no such test.
- Fit and reach read the stored joint through `Leg::setback`, in metres along the leg, in the linear band, as today. A Zero fit lands on the anchor as today.
- A fit decided Positive means a run above K·ε, and the slide is at most (K−1)·ε, so the stored leg piece is longer than ε and never reverses.
- A body built in two frames may differ at a tangent joint by at most the headroom (K−1)·ε in a box-sized scene, about 2e-11 in a unit scene at the band's edge, and by a few ulps at the centre and everywhere else. No verdict outside the sliver band differs.
- Price: fillets with |R − r| below 1.97e-4·R at ε = 1e-9 refuse (0.2·R at ε = 1e-12), though their point set would be right to ulps. At the default ε that is a fillet within 0.02% of the arc's own radius.

**Alternative, ranked second: the place is unpromised.** Fit is read at the centre, every fillet down to |ρ| ≈ K·ε builds, and the joint is promised only as a point of the loop. It buys the fillets priced above, which matters at ε near 1e-12 and hardly at 1e-9. It costs a new exception in `[placement.frame]` for tangent joints, frame-dependent results in every downstream reader in the table, and a fit band R/|ρ| times wider for all nested fillets. Choose it only if you hold that a tangent joint is not part of what "the body" means.

**Rejected: nothing holds it.** Fit decided about the stored joint flips on a rounding once the slide reaches the band (measured, item 3), against `[placement.frame]`.

**Ratified text to change.** DESIGN.md: none. `crates/profile/README.md`, "Enclosing tangency": the band on ρ becomes the rounding-reach band and the sentence passing a Zero ρ through goes (that sentence came in with PR 4259 and I found no comment of yours on it); the refusal envelope loses `FilletOffsetLeverTooShort`. `crates/geom-core/README.md`, "Float rounding": the fillet joins `least_turn` as an instance; no rule changes.

## For the orchestrator

**Checks run.** All in a detached worktree of `origin/main` at 4b3825279ae9 with its own target directory, through `local-scripts/with-build-slot.sh`. Both are now removed, the worktree registration is pruned, and `git -C /home/user/cad status` is clean. Nothing in `/home/user/cad` was checked out, committed or pushed, and nothing of mine is in the shared scratchpad.
- Probe test `zz_probe_small_rho_readers`, appended to `crates/profile/tests/review_s2.rs`, run as `cargo test -p profile --test all zz_probe_small_rho_readers -- --nocapture`, with and without a switch that makes `ArcCarrier::offset_circles` place the centre by `Circles::at(..).crossings()` and skip the lever gate.
- The whole probe is kept as a patch at `/root/.local/share/cad-work/designer-7400390b-fillet-lever-k3v9/probe-round2.patch` (272 lines, applies to the commit above). The same directory holds the first round's Python scripts. All of it is scratch and safe to delete.

**Measurements not in the Ev section.**
- Today's placement, small ρ on the outgoing leg: at ρ = 1e-4 all 150 build and the joint differs between frames by up to 2.7e-8 (27ε); 39 to 235 of 241 scan positions flip on one ulp of r. At ρ = 1e-5, 143 refuse `FilletOffsetLeverTooShort` and 7 build with the joint moving 4.1e-8. This is the textbook formula's defect all three reports agree on; `Circles` placement removes it (table above).
- Today's placement, small ρ on the incoming leg is ungated and behaves like the `Circles` rows.
- Fit scan, class order along the run with a well-placed centre: overrun (`NoCornerOfPair`), `fillet_leg_fit` escalation, built at Zero fit within about ±1e-9, `fillet_leg_fit` escalation, `path_junction_turn` escalation from about 1e-8 to 1.6e-8, then built.
- The 10 of 150 escalations at ρ = 1e-7 are the probe's own doing, not the joint's place. I traced `seg::joint_tangency`: the neighbouring piece on the other leg is 7.5e-5 long, its sagitta (8.6e-10) is below ε so it stores as a line, and its turn against the fillet (4.6e-5 over an arm of 7.5e-5) gives the 3.44e-9 margin in band. A small ρ forces a hairline lens, so the corner sits within about √ρ of the other leg's tangent point and short neighbouring pieces are inherent to such fillets.

**Not measured.** No run at ε = 1e-12 and none in a scene far from the origin; the two-frame figures are for a unit scene only. The worst-case slide of (K−1)·ε is read off the reach's definition, not measured. The downstream rows marked likely were found by search across `sweep`, `topo`, `editor-core` and `step-export`; I did not read those sites whole.

**For whoever implements or files.**
- The margin wants the box extent beside the reach. `SESSION_BOX_EXTENT` is in `geom-core/src/tolerance.rs`; whether the site reads it through the `Tolerance` door or the door grows a lever-admission method is an implementation choice that should not leave a second spelling of the reach at the site.
- The reach charges the whole box, not the scene's scale. That is why the band refuses at R/|ρ| above about 5e3 where a unit scene's slide is still 0.02·ε, and why at ε = 1e-12 a nested fillet needs |R − r| ≥ 0.2·R. If that proves too harsh, the remedy is in the reach, in one place, and is a separate question for Ev.
- The second lever (offset carriers crossing near tangency, centre error about `u·ρ·ρ/half-chord`) is untouched by any of the three states. It belongs with `work/profile/a-line-arc-near-tangent-crossing-resolves-coarser-than-eps.md` or a sibling row.
- `work/profile/offset-circles-centres-are-placed-by-differences-of-squares.md` says "not reproduced at this site"; the outgoing-leg rows above reproduce it.
- The tripwire `an_uncertifiable_tangent_point_refuses_instead_of_being_returned` in `review_s2.rs` pins the fitted law and goes with it; its replacement should pin the reach margin's edge and a two-frame agreement of the joint.
- The profile README change is a design choice on a design page, so it waits for Ev.
