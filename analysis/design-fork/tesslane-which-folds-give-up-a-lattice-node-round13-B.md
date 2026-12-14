TESSLANE fork 12, designer, round 13. (Read round13-for-B.md only; nothing run.)

**1. The end rule.** Nobody puts line-dropped first: I withdraw my "if both are clean, line-dropped". The other designer's case split is the one I gave (a gap of two steps wherever the window runs past the rim's end, which is the usual case), and their closing line is the right test: a chord point with no line is never a problem; a line with no chord point is the only problem. Line-dropped removes a line the rest of the face needs. The one rule, by outcome:
- *Slivers mesh* (end pieces of 1e-3°, 1e-6°, 1e-9° outside ε take no round beyond the same cell without them): the ε rule as written.
- *Slivers do not:* the ε rule with a floor, the end serving within the larger of ε and the winding read's own resolution for that triangle, written as derived. I sign that provided the floor stays far below the distance at which a node inside a span can fold (it must be orders under a sixteenth of a step, or it is the withdrawn rule again). If the floor has to be a fraction of a step, I want another round.
- *The wide-gap cell* now tests only a control. Clean or not, it does not choose the rule.

**2. The wide removal.** I sign the other designer's wording: conditions (i) and (ii), with nodes, rounds and triangles on faces that mesh with removal off reported in the PR body. It was my offer and I hold to it.

**3.**

## For Ev

**Decision asked: one sentence added to `[mesh.sizing]`, and one paragraph struck from it, the lattice-node removal you signed on PR 8761 on 2026-12-14.** Both designers recommend both (⟦likely | sure, by the run⟧).

**Terms.** A *rim* of a face is an edge of its boundary, of nonzero length, whose curve on the face's chart holds one coordinate fixed while the other runs along an axis of the chart (the circle at the top of a tube, say; a pole or an apex is not one). The mesh draws a rim as straight *chords* between *chord points*. A face's *lattice* is the grid of points the mesher lays inside it; its *lines* cross the axis a rim runs along. A *fold* is a triangle wound against its face. A *run* is the faces that lay a lattice and are joined through shared rims around one axis. The *removal* is PR 8761's rule: a lattice node that a fold joins to two boundary points is taken out and the face meshed again.

**What was found.** Built as signed, the removal meshes two of the eight thin-torus cells it was written for. The cause is upstream of any fold. A face's rims and its lattice each divide the same axis on their own, so a lattice line can fall inside a rim chord's span. On the inner half of a thin torus a node there is past the chord's straight line, and every triangle from that chord to it is a fold. Adding points does not help; taking nodes out helps only while the tube is thick.

**Change 1. Add to "Rim chords use the face's grid step", after its first paragraph:**

> The rims a face's lattice reads along one of its chart's axes, and that lattice, divide that axis as one: no line of the lattice falls inside a rim chord's span, where a triangle on that chord can be wound against the face. Today's means: the axis is divided once, from the chart's origin, at the largest count anything in its run asks, rims and lattices alike (a run being the lattice faces joined through shared rims); each rim takes that division's points inside its arc, together with its own ends, and the lattice's lines across that axis are its run's division points; ⟦an end within the body's tolerance of a division point serves as that point, which is not laid | the same, with the floor the run shows is needed, stated as derived⟧. A face with no such rim keeps its lattice's own columns.

What it does, measured on a probe of this rule (not the final code):
- the tracker row's refusing cells, a thin torus less a box at ten box positions over three tube thicknesses and five tolerances: ⟦all mesh, no fold or correction round⟧;
- a torus whose two rims are cut differently, which refuses today at both thicknesses tried: ⟦meshes at both⟧;
- a face that wraps a full turn: ⟦meshes⟧;
- over the mesh crate's test set and the sphere pole map: ⟦outcomes changed, expected none⟧; ⟦rounds⟧.

**What it costs.**
- *Finer meshes.* Every face in a run is divided at the run's finest count, so some are finer than their own tolerance asks: ⟦triangles before and after, over the test set; the largest single face⟧. `[mesh.sizing]` allows this where exactness would be more code ("refines slightly past it").
- *A new reader of the body's tolerance.* Where a rim's end stands within ε of a division point, the end serves and the point is not laid: ⟦how often, over the test set⟧. The guarantee above then holds to within ε, as every statement on the page does. This adds a line to the pinned ε inventory.
- *It is wider than the need.* The fold can only happen on a rim where the face's normal leans out of the rim's plane (the top and bottom circles of a torus; not an equator, not a cylinder's circle). The rule is applied to every rim because telling them apart is more code than one division.

**Change 2. Strike the removal** (the second paragraph of "The lattice keeps clear of the boundary", and its code). You approved it a few hours before this was written. Plainly: with Change 1 in, nothing measured needs it.
- The thin torus it was written for never reaches it: ⟦no removal round on any cell⟧.
- On the three bodies where a removal had seemed needed, the list "meshes with the removal, refuses without" is ⟦empty⟧.
- Over the test set it ⟦never fires⟧.
- On the sphere pole map it fires on 30 face meshings and no outcome changes with it off (39 cells mesh and pass their geometry check, 9 refuse, the same cells). It is not free there: each of the 30 then needs a correction round it does not need otherwise.

After the strike every fold keeps the cure it had before PR 8761 (a point at its centre, a typed refusal when the rounds end). A future face that folds on a chord that is no rim's would refuse typed and be tracked with its body in hand.

⟦Only if the run finds a cell that meshes with the removal and refuses without: Change 2 becomes "keep it", as signed; or widened to every lattice node of a fold if that cell's fold is one the signed removal's own gap made and the wider wording turns no outcome worse, with its nodes, rounds and triangles given here.⟧

**Other ratified text this touches** (edited in the same PR, each to say that a rim in a run is counted on its run's division): "A count is the ceiling of a window over a step"; the first paragraph of "Rim chords use the face's grid step" (its per-edge pieces); the `MAX_ANGULAR_TURNS` paragraph (what `turn_count` and `axis_count` count). PR 8761's other addition, the chord cut on plane, cylinder and cone faces, is untouched: it runs after the division, and its point is a chord point with no lattice line, which the guarantee allows ⟦chord cuts landing on a divided rim, over the test set⟧.

**What this revisits.** Fork 11 recorded "one chord count for both rims" as not chosen. This is that idea in a form that needs no comparison of points: one count for the axis.

**Left as tracker rows, not part of this decision:** the 9 pole-map cells that refuse today and still do; two box positions where the boolean itself panics; test rows that stay green while the meshes they name change.

**Confidence.** The cause: sure (measured on 130 cells; the one cell a count alone did not explain is explained by the same inequality). Change 1 cures the row: ⟦sure, by the run⟧. Costs no outcome elsewhere: ⟦by the run⟧. Strike: ⟦likely | sure⟧. Both reversible. The text changed is agent-written and was approved by you on PR 8761 ("this plan sounds good").

**Brackets that, filled the wrong way, mean another round before this goes to you:**
- any control not meshing under the one-division run, or meshing only with rounds;
- a cell that meshes only with the removal (the bracketed alternative to Change 2 then needs that cell's fold read first);
- an outcome worse anywhere on the test set or the pole map;
- the end rule needing a floor that is a fraction of a step;
- triangles over the test set up by more than about a tenth, or a face more than doubling (the cost would then want weighing against scoping the rule to rims that can fold);
- a chord cut's foot within ε of a division point with no rule deciding it;
- the lane reporting that the patch memo could have served any of these runs from cache.

## For the orchestrator
- The count behind "130 cells" and "10 cells, five tolerances" is from the cut and one-rim probes; the brackets beside them are for the one-division run to confirm. If that run covers fewer cells, the sentence should say what it covered.
- "Sure" on the cause rests on the corrected predicate being run over the 130 cells (asked in my reply to addenda 2 and 3, queued behind the arms). If it has not run by then, the word is "likely".
- The row for the unit: the rim's definition is in the Terms here and nowhere in the README sentence. Both designers signed it as text; it wants a home on the page (a clause before the sentence, or in the bullet's first paragraph), and the PR should show which.
