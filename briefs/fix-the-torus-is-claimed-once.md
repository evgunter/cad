# Fixes: the torus is claimed once (PR 11092)

The review is `briefs/reports/review-pr-11092.md`: NOT-MERGEABLE-AS-IS, two MAJORs, both demonstrated. The count is right and closes what it was built for. Its rows are on `scalar/review-the-torus-is-claimed-once` @ `98dde3f2556` (`crates/sweep/review/torus_review.rs`).

**The frozen head is released: push to the PR's branch.** Main first: PR 11105 (`aa82d3fc643`) mends the held value's red (finding 8), so the rows run at their real speed with nothing switched off, and the slow-set timings in `nextest.toml` are taken again.

## Two PRs, not one

- **PR 11092 keeps the census**, with everything below but section 2. It lets no new face through check 6, so it no longer waits for PR 11121, and merges on its fixes.
- **The loop of arcs is a PR of its own**, stacked on it (section 2). That one waits for PR 11121, since it lets a face that is the rest of a torus through to the region door.

## 1. The count is the sphere's (findings 1 and 7, and the first point of style)

One mend answers all three, and it is the ratified text's own rule: "The members' areas, less the area that the region's boundary claims, are a whole number of spheres." Take the same for the torus:

- `Σ C_f − C_R = k·W`, with `C_f` a member's claim in `(0, W)` as now, and `C_R` the claim of the **region's boundary** under the same bit: the half-edges whose mate is in no member. Where nothing bounds the region, `C_R` is `W`.
- The region is claimed `k + 1` times. `k` is a whole number by construction, so nothing is assumed about the bits. The premise that they are all right or all turned goes, and with it the case where eight faces that wrap the torus twice read `Once`.
- What can be in band is then the side of one face, or of the region's boundary. **Each is metered over its own rim**, the half-edges whose mate lies outside it (an edge that one face uses twice is in no rim), so a slot reads as its own width and not as `slot·r/(2R)`.
- A member too thin to have a side is left out, and the region is the one that the others form: an edge shared with a thin member bounds it. Fewer than two that read say nothing, as now.
- A gap too thin to have a side leaves `C_R` open, whatever the number of faces. The rule that three faces settle it goes, unless you find an everyday body that needs it.

Work this through on paper before you build it, the thin cases above all, and tell me where it is wrong. Then see whether the last step, a whole number of wholes, is one function for both surfaces. If it is not, the doc says why.

**Rows**: `c4_split_ring_revolved` and `c4_split_ring_sawn` at 1e-6 and 1e-9, and a slot under the band, which is undecided. The unit rows follow the new arithmetic, with the double wrap at 2.

## 2. A loop of arcs says no side (finding 2; its own PR)

`boundary_material_sign_holding` sends a torus to `torus_material_sign`, which reads a loop that winds neither channel as the side of its disc. A donut with a notch is refused `CurvedSenseInverted`, and the measurement answers −0.3614 m³ for a body of 7.0408.

- Such a loop **encodes no side**. Say it in the closed form's own answer (`Unencoded`, or its like), and not at check 6, so that every asker hears it.
- **The closed form's area and flux follow the rule of the lane's**: the signed area under the sense, brought into `(0, W)` by whole tori, and the flux with it. One rule for both readers of a torus face.
- **A census that errs is then the only thing left to speak** (question 11). Its `Err` is never dropped: check 6 reports it where no other check reports the same faces, by `SeamRegionCoverUnresolved` or by the lane's own refusal, whichever is true, and the door returns it in place of `Err(_) => continue`. The comment "check 7 reports it" is false for a face that check 7 reads in closed form.
- **Rows**: the notched donut (`c7_notched_donut_of_arcs`) finishes, at 7.0408 by both doors. The same turned, a one-face region: say what catches it. A donut with a square hole through its side. A band between two whole loops, as before.

The row for it goes on SCALAR's slate now, P1, so that PR 11092's page can cite it.

## 3. The page and the texts (findings 3, 4, 5, 9, 12)

- **README**: the torus is counted as the sphere is, by the same rule; a loop on it says no side, since the chart is closed both ways and has no singular point. Two *Not yet* marks with their rows: the loops of arcs (section 2), and two regions that share no edge. The PR body names the two things that the paragraph adds: a torus face whose side is not read is not refused, and the sphere's rule binds the torus. Neither changes what is ratified of the sphere, so neither waits.
- **`two-regions-of-one-surface-that-share-no-edge-…`**: the ONE-bit case passes as well (21.425 for 28.827), so a sum of areas does not settle the row; it needs a point read against both faces. The body in its sound form is everyday: a union of a prism and a donut that bulges out in two places.
- `classify_mass_props`' three sentences say "sphere" for the same three errors.
- `census_finding`'s doc, `validate.rs`'s two comments on what check 6 reads of a torus, and `seam_refusals`' numbered rules.

## 4. Pins (finding 6)

- The false arm: a block less a donut, whose torus faces' bits are false (`c1c_groove`), red with the sense ignored.
- `Unresolved` read as `Once` at the last round; a length from the last face alone.
- `SeamRegionSensesDisagree` for a torus at the door, and `SeamRegionCoverUnresolved` on a torus body.
- `claimed_once` compares the whole list of findings, and not with `any`.

## 5. Style, taken

`ReadRegion` as an enum by surface kind. The implied `senses.len() < 2`. "Covered twice" beside a `times`. The areas summed once. The lines that run past the width.

## Runs

`geom-brep`, `topo` and `sweep` fast sets, the torus rows and the sphere's seam rows (slow ones too: the review could not finish five of 22) at the three ε, the random cuts of the review at 1e-6 (none may be `Unresolved` that main passes), clippy, the gates, the doc gate. The drilled row at 1e-6, still owed.
