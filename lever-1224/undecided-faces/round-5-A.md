# Designer A, round 5 (no new computation; neither tree edited)

**I move to whole runs, every edge with a changed face** (likely). Records only at rest: held.

**What decides it:** an operation should alter only what it reached. This rule never merges two faces the operation left alone (0, against my 295 of 20,000), and it still removes most of the dependence on build order (4,646 to 371 at ε scale, 1,982 to 357 at part scale). Mine reaches 76 and 229, so the price is real, but it is paid in neatness and never in a wrong solid. `[intrinsic.contingent]` was my deciding argument. No rule here meets it in full, so it ranks the rules and does not require mine.

**B's argument on meeting the ε edge again.** Against my old rule it holds, and it is part of why I move: a cut at one end of a run re-read untouched pairs further along, where nothing but rounding or a distant edit could have changed the answer. Against this rule it mostly fails. An untouched pair may be read, but it can never merge. A pair with a changed face has a new extent, so its reading is a new question. It meets the edge once for each operation that changes one of its faces, not once for each later operation. What remains: a face trimmed many times is asked many times, merges are never undone, and each merge can move points by up to ε. That is the drift the 8544 row already holds.

**Two conditions the rule needs** (by reasoning, not built):
- *Changed* means that the face's extent changed. A placement, a new record name or a split boundary edge is not a change. Otherwise B's argument returns.
- Neighbours already on one record merge first, whatever the rest of their run does. Otherwise a run left whole could fail the records check at rest. The cuts that `[topology.conventions]` keeps stay.

**Strongest body against it:** C's unheld crown with one end cut off stays divided, though the same shape drawn directly is one face. It is valid and less neat.

**Could I sign the others as final?** Asked again: yes, with runs closed and records at rest. Asked once: yes. It is sound and simplest, but the half-bars give 7 faces or 6 for one solid, and it loses most on build order.

**Sentence for `docs/DESIGN.md`** (changed; this replaces mine from round 4):
> How a finished body's boundary is divided into faces is what its author drew, less what an operation showed to be one surface among the faces it made or changed; it never merges two faces that it left as they were. Closeness is not transitive, so more than one division can be right, and none is a defect.

I take C's `[topology.conventions]` text with the two conditions added. My `[intrinsic.absolute]` addition becomes: "Whether two neighbouring faces can be one is a question about how far they run, so an operation that changes how far one runs asks it again, and no other does."

**Unchecked:** curved faces; whether every operation can name the faces it changed. Where one cannot, C's fallback (treat all its faces as changed) is sound, but B's argument applies there in full, so each such operation should be listed.
