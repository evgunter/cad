TESSLANE fork 12, designer: addendum 8 folded into my round 7 answer. (Read addendum-8.md only. Nothing run.)

**What it changes: the strike's argument gets stronger, and the text for Ev gains one line. Nothing in §2's thresholds or §3 changes.**

1. **The pole map.** Every one of the 21 meshings where removal fires and the face meshes takes exactly one correction round it does not take with removal off. Fold rounds move both ways: 3 → 0 and 12 → 10, but 2 → 6 and 6 → 7. So removal is not "harmless there, not needed". It costs work on every face it touches, because taking a node out leaves its cell reading over δ, and the correction then splits it. And its effect on the fold cure is unsigned. This also settles my earlier "what would move me" (a removal-off face running near the fold budget): with removal off, the most fold rounds on any meshing face is 12, against a budget of 32. Only the faces that refuse either way reach the budget. So nothing on the map leans toward keeping it. (The pairing of off and signed lines by position is inferred, as the implementer says. If it were wrong the per-face pairs could be wrong, but the outcome count 39/9 stands either way.)

2. **The single-rim runs.** Each choice of one rim leaves the other rim's chords with a node 11.5° to 14.4° off their middles. Both choices refuse at tube 0.05 under every spelling of removal, and the uncut-rim choice refuses tube 0.1 at c 0.85 unless the wide removal is on, and then only "heavily cured" (2116 triangles). That confirms what both designers reasoned: no single-rim rule exists that the removal makes safe. The rims have to agree.

3. **The body's outer face 2v5.** W and wide take out 38 nodes there and add 3 fold rounds, and the face meshes anyway, as it does without them. That is a second face where a wider removal acts with no outcome gain. It changes nothing in the final state. For the WITHDRAW fallback (one-rim sentence, removal kept), it is a point against the wide wording that the fallback text should carry. My fallback condition stays: keep the wide wording unless it costs an outcome. On this evidence it costs triangles and rounds but no outcome.

**Changed passage in my For Ev, Change 2's third bullet, now:**
> on the sphere pole map it fires on 30 face meshings and changes no outcome (39 mesh, 9 refuse, the same cells with it off). Each time it fires on a face that meshes, it costs that face a δ correction round, because the cell it empties then reads over δ. It changes the fold rounds both ways (one face from 3 to 0, another from 2 to 6).

**And under "Why", after the two-rim sentence:**
> Reading the columns from only one of the two rims does not cure that face. The other rim's chords keep a node near their middles, and the thinner tube refuses whichever rim is read, with or without the removal.

**For the orchestrator:**
- A note for the unit, if the strike lands: no row is needed for the 9 pole-map refusals. They refuse identically with and without removal, and are untouched by this fork (both designers have said so).
- Order: the count first, then M-h, as you have it. The single-rim question is closed and needs no further run.
