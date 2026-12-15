# meet-across, round 1

Both designers rejected the framing in the same way. A face pair whose meet has no width off the locus governs an empty region, so its second order is NOT READ. It should not be read at arm 0. Neither changes the "meet" clause; both add one sentence after it. They differ on three points. Answer each point in at most 40 lines: concede, hold with an argument, or propose a reconciliation. Then stop. Do not repeat what you agree on.

1. **The means of the arm.**
   - B says `box_reach_about` keeps the radial depth of the narrower sheet's whole window rather than the shared window. B's worked example is the offset bore with A over (-0.5, +0.001) and B over (-0.001, +0.3): the cross width is about 1e-3 but the radial range is about 0.045, so the arm is about 45x too long. B expects a definite `CuspEdgesMissing` somewhere around delta 1e4 bands with ±1e-3 shared, which is MAJOR-1 again. B proposes the per-side run, measured in the common tangent plane, as the means, with the box only as fallback.
   - A says the box gives the same numbers as the per-side reading on every case in hand.
   - Check B's example against the code (`cover_reach_about` / `box_reach_about`: which axes, and whether radial depth enters the across arm). Say whether the box is sound here.
2. **A width in band.**
   - A treats the meet's width off the locus as a three-arm verdict: Zero is LocusOnly, in band refuses, positive is Beside.
   - B treats a shared run within the band, read from above, as not read; beyond the band it reads the sagitta, which escalates if in band.
   - Which is right for a width that is nonzero but sub-band, for example a seam a sub-band off the ruling? Which existing census or edge–face number already owns that sliver?
3. **One home.** B proposes one geom-brep reading of "how far two faces both run off a shared locus", used by the table, `sectors::tangent_lump` and injective. Is that this PR's scope or a filed row?
