**Fix pass: contact-depth (PR 8634), from the adjudicated union of both reviews.** The frozen head was `39f4dd1b99` on `embed/no-run-gate` `72682e4ba2`.

- One review says NOT-MERGEABLE-AS-IS, on one demonstrated MAJOR (item 1). The other says APPROVE-WITH-FIXES.
- Both found the order-two argument sound at every site they checked. Each reproduced the PR's mutant list by name and count.
- Neither made anything certify a crossing deeper than ε.

Below is what is TAKEN, then what is NOT and why. Each item names its source as (R1 …) or (R2 …). You are not given the reports; this brief is the whole of what you owe.

- **Standing discipline:** `docs/prompts/implementer-discipline.md`.
- **Gates:**
  - `scripts/gates/` whole, as `ci.yml`'s lint job runs it, with its `payload-rung-sweep.py --check` step (`GATE_BASE` = the base's sha). Its one red, `StrangerPart`, is inherited from near-run and is near-run's to carry.
  - rustfmt;
  - `cargo clippy --workspace --exclude viewer --all-targets --all-features -- -D warnings`;
  - the doc gate;
  - `work.py lint`;
  - geom-core's `certified_endpoint_census::every_production_endpoint_read_is_counted_and_dispositioned`, with `--run-ignored all --ignore-default-filter`;
  - `scripts/check-fast-set-times.py`'s bars (0.25 s for an added or edited row, 1.0 s for any) and `check-slow-set-names`, read the way the hosted kernel job reads them.

  A red is fixed at its cause, never by raising a pin or a list entry the change does not owe. Name each probe's command and where its output lives.

Both reviewers left probes on branches with no PR. You may take rows from them, renamed to this file's naming, but none of their production-code mutant switches:
- `embed/contact-depth-review-a95759` (`03856fef9c`; rows in `crates/topo/src/injective/review_probe_contact.rs`, plus one in the tie body's sweep file):
  - `review_a_spline_charts_point_read_is_the_rectangles`;
  - `review_sine_along_encloses_the_true_rate`;
  - `review_a_curvature_changing_sign_along_the_contact_is_never_within`;
  - `review_no_within_cell_crosses_deeper_than_the_band`;
  - `review_a_tie_whose_rim_is_pushed_through_the_wall`.
- `embed/contact-depth-review-375fb9` (`2786f8ea3e`):
  - `tied_rows::review_probe_a_deep_corner_splits_at_every_cell`;
  - `review_probe_the_depth_is_blind_to_the_rates_sign`;
  - `review_probe_end_bodies_in_every_pose`.

## TAKEN

### 1. On a spline chart the contact's point is read off the whole rectangle (R1 M1, demonstrated; R2 M6 touches the slope half)

- **Cause.** `Presented::jet_on` (`injective.rs:3472-3481`) returns the whole rectangle's jet for any flat box on a `Surface::Nurbs` under `Map::Chart`.
  - `sine_along` (`:1977`) takes its anchor `g(t_m)` and its slope from `jet_on`.
  - `contact_depth`'s point read (`:1909-1926`) calls it at `(mid, mid)`.
  - So on a spline-presented face neither the point read nor the mean-value form is anchored on the contact. Both read the cell's box.
- **R1's probe.** The sheet `(u, v) ↦ (u, v, v²/2)` against the plane `z = 0`, exactly tangent along `v = 0`, curvature 1. The cell is `u ∈ [¼, ¾]`, `v ∈ [0, h]`, read through `end_parted` with the edge classed `End`.
  - It reads `Refuse(1.0)` at h = 2e-2, 2e-3 and 2e-4, `Split` at 2e-5 and `Within` at 2e-6.
  - The true rate at the point is 0.
  - "A reading that fails at a point fails on every cell holding it" is false as built. No population body reaches it today, but the rule that no body main certifies may refuse is broken in mechanism.
- **Owed.**
  - On every chart kind, a reading this unit documents as "at the point" reads at the point.
  - A piece's enclosure narrows with the piece: `jet_on`, or a reader beside it, encloses over the piece's own box on a spline chart.
  - Do the same for `corner_depth`'s corner-point rate (`:2033-2036`, against its doc at `:2012`).
  - **Class sweep:** list every caller of `jet_on` (and of anything else that widens a flat box to the rectangle) whose doc says point, side or piece, and say what each reads after the fix.
- **Rows:**
  - R1's sheet at all five h reads `Within` (or `Split`, then `Within` below), never `Refuse`. Check that its verdict at the point is the same in every cell holding it.
  - R1's `review_a_curvature_changing_sign_along_the_contact_is_never_within` (sheet `z = (u − ½)·v²`): no cell holding `u = ½` is `Within`. Its one-sign control `[0, 0.4]` no longer refuses at once (R1 m5).
- **Mutant:** the rectangle's jet restored on spline charts. It must be red by name on these rows.

### 2. The corner splits to the floor where its point already decides (R1 m3 by inspection, R2 M2 demonstrated; bilateral)

- **R2's probe.** The corner row's sphere/plane at β = 1e-2, the cell halved 45 times down to 2 mm·2⁻⁴⁴: every halving reads `Split`.
- **Why it can never resolve.**
  - G at the corner point is fixed.
  - L and S converge to their values at that point.
  - So G²/(2L), read at the point, is a lower bound for every cell holding it. This is the same monotonicity that licenses the end's point-first refusal.
  - The deviation's reason, "a smaller cell narrows L and S" (the `corner_depth` doc at `:2003-2021`, the PR body, the row's doc), is false in exactly the case it covers.
- **Owed.**
  - Read the corner point first, as the end does. Where its depth is past ε, refuse naming the contact (`TangentContact` with its radius), as the contract says for a question no smaller cell resolves.
  - Fix the three docs, and take the corner's entry out of the deviations.
- **Row:** R2's probe refuses `TangentContact` at the first cell.
- **Mutant:** the corner's point read removed. It must be red by name.

### 3. The hosted gate is red on this unit's own rows (R2 M1, demonstrated on run 49257114076; the orchestrator read the same run)

- **The stale slow-set entry.** `.config/nextest.toml:1274` names `clearance::lens_pencil_rows::the_curvature_is_read_from_below_at_any_angle_and_radius`, which this diff renamed. It "matches no test".
- **`the_lens_is_read_with_no_length_at_any_angle_and_radius`** takes 0.746 s alone against the 0.25 s bar.
- **`a_brick_on_a_tangent_cylinder_holds_a_tie_and_a_horn::the_tie_pair_is_parted_and_the_body_refuses_at_its_horn`** takes 2.19 s alone against 0.25 s, which is also over the 1.0 s ceiling.
- For each slow row:
  - find where its time goes;
  - make it cheap where the cost is waste;
  - otherwise give it a slow-set entry with its measured cost and the reason. The brick row is over the ceiling, so its reason goes in the body.
- **Inherited, not yours to fix here; name them as inherited in the body:**
  - lint's `StrangerPart`;
  - the `near_run_bodies` "listed twice" entries (already on the base);
  - the near-run, fin-crown, closed-spine and notch timings.
- The body's Gates section states the gates as measured on the new head, `check-fast-set-times` and `check-slow-set-names` included. I will read every hosted job's own conclusion.

### 4. A depth blind to the rate's sign: rows pin bodies that do not cross (R2 M5, demonstrated)

- The depth r²/(2κ) ignores the rate's sign. A cylinder leaving at +α and curving to +y never dips under y = 0 in the cell, yet it refuses exactly like −α, which does cross by R·sin²α/(2cos α).
- The contract's depth is sign-blind, so the code is the contract. A sign-aware depth would be a revision of `[topology.tiers]`, and it is not built here.
- **Owed:**
  - **The rows.** These rows' docs say what they pin: a depth the sign-blind reading concedes, not a crossing. Beside each, add its twin that does cross (the rate's sign flipped) and refuses the same:
    - `contact_depth_rows::a_contact_leaving_at_an_angle_refuses_at_its_point`;
    - `tied_rows::a_tie_leaving_at_an_angle_is_read_by_the_depth_it_concedes`;
    - `crease_rows::a_creases_curve_is_read_by_its_bend_and_its_depth`.
  - **An issue** (`work.py new … --kind issue --program embed`, P3). The depth is blind to the rate's sign, so valid near-tangent bodies that part refuse. Give R2's measurement, and note that a sign-aware depth would need a revision of the ruled clause.

### 5. A point-first refusal pre-empts the cell's later arms (R2 M7, by inspection, `unsure`; R2 N3 for the end)

- `first_order`'s `deep.get()` early return (`:17635`) returns `TangentContact` before the vertex-alone planes and the remaining separators are tried. Main's tie reading returned false where it was not `level`, and those arms then ran.
- A point-first refusal says this reading fails on every cell holding the point. It says nothing of the other separators.
- **Owed.** Hold the refusal, as near-run holds an ask's refusal for its walk. Try the cell's remaining arms. Refuse with the held `TangentContact` only if none parts.
  - Do the same at the end, where one separator's point-first failure must not pre-empt another separator that would part.
  - Build the case if you can: a tie deep by the sign-blind reading (item 4) that another arm parts. If you cannot, say why.
- **Mutant:** the early return restored. It must be red on that row, or, if the row cannot be built, state that the mutant is unpinned and why.

### 6. `opening`'s guard multiplies a rate by a length and decides it at the band (R1 m1, R2 M8; bilateral)

- The guard is `is_zero(t.off * t.reach, band)` (`:2370-2371`), where `reach` is `sup|f|` times the rectangle's width. It gates the tie's certificate beside a tangent contact.
- The contract says no rate in the proof is multiplied by a length. The unit's own audit row and `tied_parted`'s doc ("no length of the faces enters") say otherwise of what is built. It only narrows (it refuses or splits), so it is not unsound.
- **Owed.** Replace it with a reading that multiplies no rate by a length: the opening's sign decided against no band, or the depth. If no length-free reading is sound there, file it as a P2 issue with the reason, and make the audit row and `tied_parted`'s doc say what is built.
- `opening` returns the opposite-side sum `x.sine + y.sine`, and its one caller reads only `is_none()` (R1 style). Return what is read.

### 7. Enclosures and the rows that pin them

- **R1 m2, R2 M6 (bilateral).** No row pins that `sine_along`'s slope is enclosed over the piece. The mutant that reads the slope at the piece's middle point survives all 731 topo rows.
  - Take R1's `review_sine_along_encloses_the_true_rate`: a torus's top circle under a plane tilted β, with true rate `∓sin β·cos u`. It misses by 1.29e-10 at β = 1e-9 under the mutant.
  - With item 1, add a spline row whose g″ ≠ 0 along the side.
- **R1 n2.** `sine_along`'s half-width `(t.1 − t.0)/2` and its middle are rounded to nearest, so the true `|t − t_m|` can exceed it by an ulp. Round outward.
- **R1 n1.** A `None` from the point's `sine_along` (a speed enclosure that is not positive) refuses at once as `TangentContact` (`:1918-1926`). That is "read nothing", not "failed at the point": split.
- **R1 n4, R2 N1.** The mutant that takes the radius from the largest magnitude survives, because a point's curvature enclosure is a rounding wide. Not owed; list it as an unpinned survivor with that reason.

### 8. The cusp reads two points (R1 m4, by inspection)

- `shared_normal` (`:3648`) reads each face at the middle of its own presented side, and `cusp` sums the two.
- On two curved faces whose cells cover different stretches of the edge, `n_x(P₁) + n_y(P₂)` is off zero by the normals' turn between the two points. A true cusp then does not fire, and the pair walks to the floor.
- **Owed.** Read both faces' normals at one point of the shared edge, mapped into each face. Add a cusp row on two curved faces whose cells differ, since both current cusp rows are on a plane.
- It certifies nothing either way, so if one edge point is not readable in both charts, say so and correct the body's sentence instead.

### 9. The must-refuse body on the live path (R2 M4; R1 claim 8; program rule)

- Neither reviewer built one.
- **The end:** both agree it cannot be built. An `End` needs α × lever < Kε, so depth > ε needs κ·reach² < K²ε/2, which tier 3 classes `Crease` first.
- **The tie (R2 `unsure`):** if tier 3 admits slopes up to Kε/arm with κ just past 2Kε/arm², the depth reaches Kε/4 = 2.5ε. `tied_vertex::read_tie` decides only the parting's sagitta.
- **Owed:**
  - Trace what bounds a tie's slope before this reading, and build that body if it is constructible.
  - If it is not, put the bound, with its line, in the filing.
  - R1's attempt (`review_a_tie_whose_rim_is_pushed_through_the_wall`) found that the boolean's own band refuses the pushed tie first. Cite it.

### 10. Filings and docs true on the head

- **The crescent-tip filing** (`a-sound-crescent-tip-body-carries-two-coincident-unshared-edges`, P3).
  - Both reviewers question the band. A body the finish pins `SOUND` (`Tip::Built`) while its boundary meets itself reads close to `work/README.md`'s "a live wrong answer" (R2 M9, R1 claim 13).
  - Re-measure the coincident edges on the head: which public op returns it, and what does the user see. Band it by the README's definitions, and put the measurement in the filing.
- **The no-depth filing.** `the-certificate-proves-no-depth-for-the-conceded-crossing-between-an-ends-stations` stays `status: open`, though the unit row says it closes it (R2 M9). Close it, or say what is still open.
- **The shell sentence and `TangentContact::say()`** name only half the refusal: "deeper than the band" (R2 M3, R1 n5).
  - The refusal also fires where the relative curvature is not one sign at the point. Then the radius is infinite and prints `inf m`.
  - The depth is decided past ε, not past the band.
  - Name both halves and the right threshold, as `clearance.rs`'s doc does.
- **Stale "what went" prose** (R2 style):
  - the module doc at `:219-222` and `curving` at `:1611-1614` still say the second-order arm concedes the first-order terms;
  - `lean` at `:2596-2602` reasons with `K·zero/arm` and `√(zero·arm/K)`;
  - the `Implicit` doc at `:15807` cites the test-only `Psi::lipschitz`;
  - `SELF_INTERSECTION_DEPARTURE`'s doc (`:268-275`) names the wrong constant (R1).
  - With item 1, the three "never over the cell's box" sentences (`:237`, `:1878`, `:2012`) must be true.
- **The sweep row's doc** says "in every pose: the wall and the cylinder, asked alone, are embedded", but the pair alone is asked only as built (R2 M10). Ask it in every pose, or say what is asked.
- **The brick row** pins a valid body's refusal at its horn, and finds faces by `Debug` strings (`"FaceKey(6v1)"`) (R1, R2 style).
  - Find the faces by geometry.
  - Cite the open row that owns the horn refusal, as `pin-cites-an-open-row` asks of a pinned red.
  - Run the tie's bend-sign mutant against this sweep row and say whether the row sees the tie reading at all.
- **Deviations not reported, to add to the body:**
  - a zero that is a curve across the rectangle now always splits in `contact_depth` (R1 n3);
  - the depth is blind to the rate's sign (item 4);
  - the corner change (item 2).

### 11. Structure

- **"Is this enclosure one strict sign"** is spelled five ways (both reviews):
  - `curves_off`'s `matches!`;
  - `definite_as(..) == Some(Positive)` at the tie and the lens;
  - the cusp's `is_ok_and(|s| s != Zero)`;
  - the pencil's `.ok()`;
  - `least_curvature`'s hand `lo > 0 / hi < 0`.

  Make it one helper. Where two sites deliberately differ in which signs pass, the helper takes the side. In the same way, make the sign-then-least-magnitude feed to `depth_within` one spelling.
- **"Certified and strictly positive"** on a speed or norm is pasted three times (`:1997`, `:2043`, `:3670`): one helper. **The radius** is spelled twice (`:1916`, `:2332`), and `least_curvature(here)` is called three times in `contact_depth`: once each.
- **`EndRead`, `Depth` and `EndExit`** are three enums for one ladder, and `EndRead::Deep(_) => EndExit::Refuse` (`:1753`) is unreachable. Collapse them where item 5's held refusal lets you; at least remove the unreachable arm.
- **The tie's refusal** leaves `pieces_parted` through a `Cell<Option<f64>>` out-parameter of a `bool` closure. The last refusing piece pair visited sets the radius, and `notch_apart`'s throwaway cell drops a tie refusal on the notch path. Carry the third outcome in the return type. This is likely the same change as item 5.
- **Test-only leftovers** (both reviews):
  - `parts`, `extent_of` and `Psi::lipschitz` survive as `#[cfg(test)]`, and about thirty `margin_rows` rows now exercise only them. Remove them and their rows. If a row pins something a production reading still owes, port it onto that reading.
  - `Facts::edge_runs` and `vertex_runs` are built for every face in production under `expect(dead_code)`: remove them, or name a production reader.
  - Remove the dead `_arm` parameters, the "at arm {arm}" loops, `let arm = 1.0`, and the module header's "an end with no run" (R1; grep the class across the restated row modules).
  - `an_end_is_read_at_second_order_with_no_run` and `the_opening_is_read_for_its_sign_alone` name reds their signatures no longer admit. Make each pin something, or remove it.
- **`order_two::depth_within`.** This branch's copy reads depth 0 (`Within`) at a speed ≤ 0. Main's copy, landed with corner-order-up, reads no depth. Take main's behaviour and signature now, so that the stack's merge of main is clean (R2 style, R1 `metres_per_unit`).
- **`CONTACT_PIECES = 4096`** decides no verdict (both reviews' mutant at 1). Say so at the constant, with that measurement and the most pieces you measured. Item 1 must keep a spline cell from spending all 4096 on an anchor that does not narrow.

## NOT TAKEN

- **A sign-aware depth** (item 4): it revises the ruled clause, so it is filed, not built.
- **R2 N2** (a κ = 0 point that is no cell's middle walks to the floor): inherent to reading the middle point.
- **R2 N5** (near-flat contacts newly certify): inside the ruled contract; the band over a long reach is the distance asks' business.
- **R2 N4** (an in-band near-cusp's refusal changes kind): routes only.
- **The census hook and the crescent-tip `Crosses` diagnosis.** Neither reviewer re-ran them. Item 10's re-measure covers the diagnosis, and the gates list covers the census.

## Merge, then freeze

`embed/no-run-gate` has not moved since `72682e4ba2`; merge it if it moves. Do not merge main: the stack takes main through its base.

Then re-run, each on the new head:
- topo whole at ε 1e-9, 1e-6 and 1e-12, with each red run alone on the base;
- sweep's embedding modules with the slow set, and the two-cones row;
- the tour at default ε and at 1e-12;
- the mutant table, with items 1, 2 and 5's mutants and R1's spline row under the slope mutant;
- every gate, the census and the fast-set bars included.

Push. Report with `send_message` to the orchestrator (`session_018u3gVFQSECnnYvnvggrF2a`): send the body whole (more than three sections change), and the commits by sha. That head is frozen for the delta review by the same two reviewers. Put no trailer on commits. Push nothing to `embed/no-run-gate`.
