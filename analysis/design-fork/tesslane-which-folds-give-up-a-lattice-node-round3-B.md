TESSLANE fork 12, designer, round 3 answer. (Read `round3-for-B.md` only; nothing run.)

**1. Your reading is right.** I sign every item under "Agreed by both".

**2. The open clause: I sign the other designer's test.** The paragraph is struck when, with columns aligned, no face *needs* removal for its outcome, even if removal still fires. The argument that decides it is one I made myself in my first report ("if it changes no outcome anywhere, it is a mechanism nothing needs") and then wrote more loosely in round 2 as "takes a removal round". A removal that fires and leaves every outcome as the centre cure would have left it is a second path to the same place, kept in step with the first by hand. No split goes to Ev.

Two small amendments to the other designer's text, neither a disagreement on substance:

- *Branch condition:* "needs removal for its outcome" should be read at every δ the sets are run at, not "at δ 1e9 or 1" only. The pole map runs from δ 0.2 down to 2e-4, and a face there that meshes with removal and refuses without is as much a need as one at δ 1e9. Outcome means what the lane compared: meshes and passes its geometry check, or the refusal.
- *The rim sentence's last clause:* "where a triangle on that chord **can be** wound against the face", not "is". Under a chord's middle a node folds only where the surface is thin against the chord's sag (the inner half of a thin torus); on a thick tube or an outer half it does not. With that word I sign the other designer's round 2 sentence in place of the round 1 one.

**3. `## For Ev`, as it would go in the PR.** Blanks are named in <angle brackets> for the measurements to fill.

## For Ev

**Recommendation (<likely | sure>): fix the count, and let one measurement decide whether the removal you signed on 2026-12-14 stays.** Both designers agree on all of it.

**What was found.** The removal as signed meshes two of the eight refusing cells. All eight have one cause. The face cuts its `u` window into columns and the rim cuts its arc into chords, each by its own ceiling at the angular cap (50.625°), over two different spans (the box's section curve bulges past the rim's ends). Where the two counts differ by one, a column stands under a chord's middle; on the inner half of a thin torus a node there is past the chord and every triangle on it is wound against the face. Where they are equal, each node stands at a chord's end and nothing folds, at any thickness.

- Computed: counts differ ⇔ the cell refuses, on every tabled cell at tubes 0.1, 0.05 and 0.02.
- Measured: <a: N cells, exceptions>.

**Change 1 (unconditional).** Add to "Rim chords use the face's grid step", after its first paragraph:

> A rim and the lattice divide the axis the rim runs along as one: the lattice lays a line through each chord point of such a rim, and keeps its step past the rim's ends. Today's means: a face's columns are read from its rims' chord points. With a column at each chord's end, no node stands under a chord's middle, where a triangle on that chord can be wound against the face.

- Measured with the columns laid this way: <b: the eight cells at δ 1e9 and 1, fold and removal rounds>; <g: tubes 0.09 and 0.095>; <d: ci set and pole map, outcomes changed>.
- Scope: <every arm with a rim along an axis | "On a torus face", because the run on cylinder, cone and sphere rims showed …>.

**Change 2 (one of two, by measurement).** The removal cured the thin torus only by deleting most of the face's lattice. It works at tube 0.1 because the inner equator clears the rim chord by under 1% of the radius <g: tube 0.09 under removal>, and at δ 0.3 the δ correction puts a point back where the node was.

- **If, with columns aligned, no face needs removal for its outcome** (none meshes with it and refuses without it, at any δ run, over the ci set, the pole map, the cells and the two-rim body): **strike** the second paragraph of "The lattice keeps clear of the boundary" whole, and the code's removal path with it. Folds keep the centre cure and its typed refusal, as before PR 8761. The other addition of PR 8761 (the chord's cut on plane, cylinder and cone faces) is untouched.
- **If some face does need it:** keep it with its trigger matched to its reason, and that paragraph becomes:

  > A lattice node that is a corner of a triangle wound against its face (a fold) is taken out for good, and the face is triangulated again; no point is added for such a fold. A boundary point is fixed by the chords both faces share, and a point the fold's cure or the δ correction added comes back when it is taken out, so the lattice node is the one corner the lane can give up. A node taken out stays out, so taking out ends. A fold with no lattice node, one of boundary points alone included, keeps the cure at its centre.

  The removal's round budget goes (rounds cannot exceed the face's node count). If this wider trigger is measured to cost an outcome that the signed one does not, the paragraph stays as signed and the gap goes to a tracker row.

- Measured: <d: faces that mesh with removal and refuse without, listed, or "none">; <c: any-node removal with columns aligned, outcomes changed>. Which branch: <strike | keep>.

**Left possible, each its own tracker row, not this decision:** a face whose two rims on one axis are chorded at different points <f: outcome>; a δ-correction point that lands past a chord at δ 0.3 and below <b: outcome at δ 0.3, 0.2, 0.1>.

**Provenance and reversibility.** Both bullets are agent-written text you approved (PR 8761: "this plan sounds good"). Every change here is reversible.

## For the orchestrator

- Nothing open between the designers after this answer, if the other signs the two small amendments in 2 (the δ range of the branch condition; "can be").
- What still voids the whole answer, as both said: measurement (a) finding a cell away from a count boundary where mismatch and refusal disagree, or (b) showing a fold at δ 1e9 or 1 with columns aligned.
- If the branch is strike, `tesslane/lattice-node-out`'s code has no README sentence behind it, and the tracker row's cure becomes the column change; sequencing is yours.
