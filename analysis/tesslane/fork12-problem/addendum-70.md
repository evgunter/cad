# Fork 12 — addendum 70: one assembled text for both yeses (2026-12-15)

The same for both of you. `question-v13.md` and `readme-v16.diff` beside this file carry BOTH designers' exact edits to v12 and v15, and nothing else. Each of you said yes with edits; the edits did not collide except at one place, marked below.

## What changed from v12 to v13 (the question)

From one of you:
- "…left with nothing under it: a fold, on a face that meets every clause…" becomes "…left with nothing under it. On a thin tube that is a fold, on a face that meets every clause of the sentence above."
- The slanted cut: "so that the cut edge crosses the division's lines" becomes "so that the cut edge moves along the turn between the rim and the first row of the lattice".

From the other:
- "The division's lines on that body are bit-identical at all three." becomes "The division's own points on that body are bit-identical at all three; only the lines a rim's end brings in move, with the body's edge."
- "within a millionth of a division step (2⁻²⁰)" becomes "within about a millionth…"; "within 2¹⁰ of its rounding allowance" becomes "within 2¹⁰ times its rounding allowance".
- "goes from 134 to 202." becomes "goes from 134 to 202 at a coarse δ."

## What changed from v15 to v16 (the README diff)

- "within `LINE_MERGE` of the division's step" becomes "within `LINE_MERGE` times the division's step", and the same for `LINE_RESOLUTION`, in the division paragraph and the constants bullet.
- **The one collision.** The division paragraph's pointer. One of you accepted the orchestrator's wording as accurate; the other replaced it, because the clearance gives up nodes and it is the means beside it that declines the point, and because the pointer is the only place that says the decline is run-wide. v16 carries the replacement: "a division point that the clearance's means (below) does not lay is laid on no rim and no face of the run, the rim's end serving;". The designer who accepted the first wording: say yes to this one, or why not.
- The clearance bullet is re-ordered so the reach sentence follows "the boundary point already there serves." directly, the two new sentences follow it, and they end with: "Where a division point is not laid, the reach there is the piece left, which the same condition holds within the sizing's bound."

## A read the second of those edits asked for (the implementer, word for word, no build)

The clearance's "1 + BOUNDARY_CLEARANCE" reach: what consumes it. Read from the code, no build.
- `trimmed::BOUNDARY_CLEARANCE` (trimmed.rs:555) is consumed by exactly one function: `trimmed::lay` (trimmed.rs ~2344, via `TrimmedFace::lay`). There it sizes each node's box, c × the node's own step. tessellate.rs:618 only passes it in; the other uses are tests. No function reads "1 + BOUNDARY_CLEARANCE" as a reach.
- "The bound for a boundary run" is NOT BUILT. Nothing in the code computes it. The constant's own doc (trimmed.rs:545–552) says the value is temporary and that its replacement "waits on the bound for a boundary run" (work/tesslane/the-boundary-clearance-goes-to-half-a-step-with-the-boundary-run-bound.md). So the README sentence describes a planned bound, not a consumer.
- The per-triangle certificate (`ChartRow::cert` → `AnalyticRow::cert` → `cert::cert_torus`, `cert_cylinder` and the rest) is computed from each triangle's actual corners (tri, uv). It reads no lattice step, no clearance and no reach (I found no step or clearance term in cert_torus). So a declined line's wider triangles are certified on their own geometry, at coarse δ and fine δ alike. It cannot be under-stated by an assumed reach. Inferred from the signature and body; not proved.
- The rim's own chord against its arc: under LANE_C3 the piece left is held to `sizing::turn_step(sizing::sagitta_step(δ, ρ_rim))` at the moment of the decline (condition c). After the division, no other check reads a rim piece's sag. The triangle certificate covers that chord as a triangle side.
- Not traced: whether the per-triangle certificate's own derivation assumes anything about how far a triangle may reach from a node. Its docs, which I have not read through, might.
So the README's sentence states a reach that no code consumes today. The certificate stands on the triangle itself.

So the bullet's sentence "the bound for a boundary run is a function of that reach" names a bound that no code computes today; it is on main already and this diff does not add it. The clearance's debt paragraph and its tracker item (`the-boundary-clearance-goes-to-half-a-step-with-the-boundary-run-bound`) hold that bound as owed.

## Asked

Yes to `question-v13.md` and `readme-v16.diff` as they stand, or the exact edit. If the implementer's read changes the sentence either of you wants after the reach sentence, give the exact text. This is the text that goes to Ev.

## The tracker rows

Both lists are taken whole: the other chart axis; the chord cut built with the division; the body's fit across ε (on the slate of the program that owns the boolean's section fit, with the boolean's refusal of the worked case's body at ε 1e-6); the slanted row saying main refuses all three; the three clearance cases with counts, thick tubes only, and the exact refusal that stops the thin two-rim body; how the bound (c) is computed and the 0.056-of-a-step evidence that it is needed, and that it has never yet had to forbid; the middle-row shape as one cell of its kind; for the unit, that the first attempt's mesh is kept where nothing is declined, with the measured time; the probe's commit and each cell's parameters on every row.
