# Review: PR 8667, embedchart/reflex-unshared-clip (P0 cause C, the zero rule alone)

PR https://github.com/evgunter/cad/pull/8667, head 1cc2e2381059. Row `work/embedchart/a-cell-beside-a-reflex-chart-corner-on-its-unshared-clip-names-no-zero.md`; umbrella `the-departure-arm-refuses-valid-bodies-at-the-merged-gate.md`. Measure: `origin/embedchart/reflex-unshared-clip-measure` (TMP_REFLEX_OFF; `measure/reflex-unshared-clip/buckets.tsv` @ d6165efb9f).
Discipline: `briefs/review-common.md` here and `docs/prompts/reviewer-style-lane.md` on main. You are the only reviewer, so cover soundness, rows and docs.

## The change (the lane's account; verify it)

In `zero_of` rule 3, a `rect_corners` corner, with the touch unchanged (into = 0), now names `Zero::Point` also where all of these hold:
- exactly one non-collapsed line clip holds the vertex;
- that clip's side is one of the corner's two sides;
- the pair shares an edge in reach.

With no shared edge in reach, Through is read as before.

Soundness, as claimed:
- (a) the clip on a corner side makes the corner the vertex;
- (c) the lines lie at or outside the sides.

Not soundness conditions, as claimed:
- (b) unshared edges, which is rule order;
- (d) the face being the whole rectangle.

Expected effect: it turns 0 of 22 bucket tests alone. 19 wait on EMBEDSMOOTH's new P0 Seam row and 2 on EMBEDWALK's distance walk. The census door and the tour are identical.

## Attack

1. **Forge a false certificate.**
   - A cell where one clip holds V on a corner side, but the rectangle's corner is not V: an off-grid clip, a collapsed neighbour, a curved clip.
   - A cell holding a second shared point: a line inside by less than the touch.
   - A case where ψ vanishes on a side through the corner, and sign_on's strict read still passes.
   - Read `sign_on`'s Point reading and check what it actually verifies.
2. **Claims (b) and (d).** Is "a shared edge on the side fails to sign rather than forges" true? Find the read that guarantees it.
3. **The shared-edge gate.** Why does the rule require a shared edge in reach? What happens if it is dropped, beyond the existing Through row turning red?
4. **The new pin's shape.** Does `a_cylinders_cell_beside_its_reflex_corner_is_parted_from_a_plane_on_its_ruling` (a plane 45° off tangent) certify for the right reason, and does it fail on main for the stated reason?
5. **Rows and mutants:** re-run at least the (a)-dropped and the touch-both-ways mutants.
6. **Filed rows:**
   - `work/embedsmooth/no-first-order-separator-parts-a-tangent-seam-ruling-at-any-depth` is filed at P0, on another program's slate. Is the band right, and is it a true duplicate-free finding?
   - EMBEDWALK's added section.
7. **The PR body's sweep blind spot:** curved presentations read corners by walls. Is there a twin defect there worth a row?

Push probes to `embedchart/reflex-unshared-clip-review`. Do not merge. Report via send_message to "@parent" with findings graded MUST / SHOULD / NOTE.
