# PR 9992's fix pass (an edge's error with no locus certificate)

Read `briefs/_common-1222.md` first (branch `embed/w3-briefs`). **Branch:** `embed/trim-error-without-locus`, PR 9992, head `fcc2c54aee`. Merge `origin/main` first.

**The review**, approve-with-fixes with no MAJOR: `git show origin/analysis/reviewer-compare/embed-1222:analysis/reviewer-compare/embed/PR-9992-R1.md`. Read it in full; read no other file there. Its probes and mutant switch are on `embed/trim-error-without-locus-review-a3f91c` (three test modules in `crates/topo/src/cell_region.rs`). Take what you need, adapted; the branch does not merge.

The reading holds: no derived error under the true distance in 8,500 readings, and no cell of 4,512 placed wrongly. The fixes are rows, sentences and one cost to settle.

## Settle first

1. **Which curve does a point door read as the trim of a curved face?** (Claim 4.) The review says a curved edge is read through the face's pcurve row, whose envelope is held only within ε, so that a station placed at `(m/2, m)` has no slack against it. `StopError`'s doc says the door reads the edge's carrier in space, and `[topology.tiers]` says "on the face's edge curves". Read the doors (`crates/topo/src/contain.rs`, the ruled, torus and sphere regions) and say which, per kind. If one does read a pcurve image, that image's distance from the carrier belongs in the error or in the band: stop and tell me before you build it.
2. **The gap at a corner** (claim 5). I make it covered. Let `E` be the carrier's end, `V` the vertex, `|EV| ≤ pin`, and `X` a point between them. `X` is within `miss + |XE|` of the face's carrier, so its foot is within `|XV| + miss + |XE| ≤ miss + pin` of `V`, which is the vertex's error. Check it, and put it in a sentence where `at_ends` is made if nothing there says it.

## Rows (`cell_region.rs`)

3. **The error is over the whole span** (MINOR 1): cases whose distance peaks inside it, a chord sagging inside a sphere and a cylinder, and an arc tilted against its face. The mutant that reads the ends alone goes red.
4. **`every_kind_of_edge…` compares with the sampled distance** (MINOR 2): its lower bound can bind. Let the table's faces be all five analytic kinds, and its carriers hold an ellipse and a fitted spline. One table of a surface moved and its distance, not three restatements of each kind with a panic arm (style, Q1).
5. **The periodic row says read or derived outright**, by the certificate's own count if that is reachable from here (`locus_certificate::counts`), in place of the ends' error standing for it. If not, leave it and say so.
6. The surviving mutant "end distances from below" is equivalent on points at `f64`; make a row for it only if an interval vertex reaches this code.

## Code

7. **The miss is one expression** (Q7): both arms end in `distance_within(lifted, ε)`, so say what the certificate gives: the reading not taken again, and the ends' residual. The smallest shape that shows it. If one lift helper then serves `lift_boundary` and the rows (Q1), take it.

## Cost (MINOR 3)

8. The cost is of a spline carrier against any analytic face, a plane included, and a body a user would build pays it: a cylinder wall under a spline dome, or a hole through a spline face, whose rim is derived on the cylinder at every lift.
   - Build one such body, ask `Embedded` of it on main and on your head (opt level 1), and count the derivations and their time.
   - Then the tour's bodies at main and at your head: which gained time, by how much.
   - If the gain is over a tenth of a body's time, find where it is lifted more than once for one ask, and say what would hold it (an error kept with the edge for the length of the question). Build that only if it is a few lines in one place; else a row, P2, with the figures.
   - Put the figures in the unit's row, with the profile each was taken in. The body's 606 to 298 s and the row's 100 to 45 s are one test in two profiles: say which.

## Sentences

9. `derived`'s doc and its `#[expect]` reason (MINOR 4): a body at rest derives every edge with no certificate now, so what is dropped is no longer nothing at rest. Say why dropping the record is still right, or keep the record if it is not. Look at the file's other reasons of that kind.
10. `StopError::Certified`'s "certified by its edge"; `margin_rows`' header, half of whose rows are off the cube; "every edge on an analytic face" in the third tracker row, true only where the reading certifies.
11. `of`'s doc is longer than what it does: cut it as you correct it.

I do the PR body. Do not edit it. Give me the sentences your changes make untrue in it. MINOR 5 asks for nothing but your local run.

## Checks

By the common rules: `topo` and `sweep` at the `ci` profile, `mesh` and `editor-core` too if a line of kernel code moved in more than shape; the slow rows of the files you edit; `cell_region`'s rows at ε 1e-6, 1e-9 and 1e-12.

**Marker:** `TRIM ERROR FIXED <head>`, then the common report, each item above answered by number. Then hold the head still.
