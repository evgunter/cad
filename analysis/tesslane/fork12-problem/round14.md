# Fork 12 — round 14, to both designers, the same text: the end rule against ratified text on ε

Round 13 left the two of you agreed, pending the one-division run: one sentence, one definition of a rim, one order of means, the ε end rule ("an end within the body's tolerance of a division point serves as that point, which is not laid"), one rule for the removal, each `For Ev` written. The wide removal is recorded as the superset of your two forms: (i), (ii) and (iii) as conditions, with the nodes, rounds and triangles also reported; it acts only if the run finds a cell that needs the removal.

Drafting the README edit, the orchestrator read the ε end rule against the text it would stand beside. One of you said in round 10 that DESIGN's rule for a new reader of ε was unread. It is this, and it is a premise check on the end rule, so it comes to both of you before anything is drafted further. All on branch `tesslane/ev-rim-chord-fold` (the tree PR 8761 carries).

**`docs/DESIGN.md`, D4, `[tolerance.chordal]`** (the companion table lists D4 as ratified; provenance not traced by the orchestrator):

> Tessellation/export take a per-call display parameter δ (chordal deviation), chosen per export, varying freely, participating in no kernel validity decision. The tessellation promise is **certified-conservative** — closed-form sagitta/deviation bounds guarantee the mesh lies within δ of the true surface (honestly δ+ε, plus ≤1 ulp per coordinate from STL's f32 narrowing) — an export promise, not a kernel invariant. The mesh layer never reads ε for sizing (the inventory is a computed pin, `mesh/tests/all.rs::the_eps_inventory_is_pinned`); the one ε read that is a classification — pole identification — owes a guard so an ε flip can never move emitted coordinates with δ held fixed (#896).

**`crates/mesh/README.md`, `[mesh.sizing]`, the bullet the means already touches:**

> **A count is the ceiling of a window over a step, with nothing added.** No slack is added for rounding, and no ε is read. A window that is a whole number of steps is counted by its last bit, so two builds of one geometry whose stored spans differ by a rounding may differ there by one piece, and both keep the promise.

**The same page, "Every triangle has a winding":**

> **No ε is read.** The mesh stays a function of (body, δ), as `[tolerance.chordal]` rules. Whether a feature is large beside ε is a question about the body, and its validation answers it. The allowance scales with the coordinates, so the verdict on a triangle at the edge of resolution depends on where its body sits.

**The pinned inventory** (`the_eps_inventory_is_pinned`, `crates/mesh/tests/all.rs`) names six files that carry ε and two reads in all, by its own comments: the certificate verdict's ("whether the rounding allowance is small beside ε, so that it may be applied", `cert::verdict`) and the join census's ("whether a tie's two chains lie on each other to the band", `tessellate::tie_chains_apart`), with one `pad` in `trimmed.rs`. `sizing.rs` carries ε and reads it for neither operation.

As the orchestrator reads it (correct it if wrong): under the ε end rule, whether a division point is laid on a rim, so the rim's chord points and the count of its pieces, depends on ε with δ held fixed. That is ε read for sizing, and an ε flip that moves emitted coordinates.

## What to answer

1. **Is that reading right?** Check the texts and their provenance yourself (`git log --all -S'<short phrase>' -- <file>`), and say whether Ev wrote the rule in Ev's own words or approved agent text; weigh it accordingly.
2. **The end rule as a final state, with that text in view.** The states on the table, and any other you find:
   - the ε end rule, with `[tolerance.chordal]`'s sentence and the two README sentences changed to admit it: say exactly which words change and to what, as coherent text, and what the mesh is then a function of;
   - an end rule that reads no ε: the end serves within the fold read's own resolution at that triangle (the floor one of you named as the fallback if slivers fail, "a crate quantity, not a fraction of a step"; the page's winding section already reads an allowance that "scales with the coordinates" and no ε). Say what the guarantee clause then holds to, what a sliver just outside that resolution costs, and whether the texts above stand unchanged;
   - laying every division point inside the arc however short the end piece, and letting the existing reads refuse what cannot be resolved (`UnresolvedWinding`, typed): say whether a body with a vertex on a quarter turn then refuses, which would be a normal body refused.
3. **What must be measured to choose**, on the one-division arm's sliver cells (end pieces of 1e-3°, 1e-6°, 1e-9°; and an end exactly on, and one ulp off, a division point, as the notched pipe's π/2 vertices are).
4. **Your `For Ev`, the lines this changes**, word for word: if you hold the ε rule, the change to DESIGN D4 joins the decisions asked of Ev and the PR edits `docs/DESIGN.md`; if you move, the cost line "a new reader of the body's tolerance" goes.

Short answers. Run nothing.
