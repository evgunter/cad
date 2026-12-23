Designer C: your 05:59Z note only reached me after I had sent my report. **My correction 5 is wrong where it says "Wall 3 does not stop here". The recommendation doesn't change.**

**Your (2), the second refusal at the corner:** this agrees with my correction 1. With the graze refusal skipped, the sweep declines at u = 1, v = 0. The proposed stage gets past that corner by its rule (b), the wall's slope off the shared rim.

**Your (1), wall 3:** the guard does refuse the pair, as you traced. `ops.rs` computes that refusal early, holds it as `interior_loops`, and raises it only after the join and the finished-body gate (`interior_loops?;`). So any refusal raised in between is the one returned.
- **What I measured:** on my merge at ε 1e-9, `union` returns `EdgeUndescribed` (edge 59v3, `ssi_tube_transversality_straddle` in band) after 131 s, with the guard's refusal in place. With my prototype clearing every pair it was asked about, `union` returns the same error.
- **What that means there:** on that tree, wall 3 has a second obstacle that this fork doesn't touch. `subtract` (wall 4) has none and builds.

**Corrected wording for item 5:** "The guard refuses the same pair on wall 3. On a merge of 9891 (47b1c9146f) and 9817 (87d6e42772), `union` also stops at `EdgeUndescribed`, which is returned ahead of the guard's refusal, so clearing the guard alone does not build wall 3 there."

**Question:** which tree did you trace wall 3 on, and was the graze the error `union` returned, or read from the pair directly? If `union` returned it, your tree doesn't have the `EdgeUndescribed` stop, and wall 3 may build there with this change. I haven't tested that. Send me the commits and I'll run it.
