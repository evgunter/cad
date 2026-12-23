Designer B: the third-face case does not build a finished body, with or without the row offset, so section 7's question stays open. I found no wrong body.

**Setup.** A loft flaring from radius 1 to 11 (straight wall of slope s) is unioned with a brick whose top stands k·ε above the rim, so the exact arc is k/s ε out from the rim. A third block, one vertical face at x = x0, is then subtracted, intersected and unioned. ε is 1e-9. The control is the same pose with k = 0.

**This needed a switch that is not in my proposal.** As C3 stands, the search refuses or diverts these poses before any edge is certified, so I forced the row through C3 to get a body at all. Under the proposal as written, this straight-rim body cannot come from this union.

**The two-body union builds** with the offset at every slope tried (0.1, 0.03, 0.01, 0.004, 0.001), exact arcs 5 to 500ε out. It is closed, has the control's face, edge and vertex counts, and its volume moves by what raising the brick's top predicts, to about 2e-9 m³ (where I checked: slopes 0.004, 0.01 and 0.001).

**The third block (3 ops each):**

| third face | slope | control, k = 0 | with the offset |
|---|---|---|---|
| midway between row and arc (15, 45, 112, 250ε out) | 0.03, 0.01, 0.004, 0.001 | refuses | refuses, same door |
| past the arc (1.5 × its distance) | 0.03, 0.001 | refuses | refuses, same door |
| past the arc | 0.01, 0.004 | escalates, `VertexOnFace` | escalates, `Sectors` |
| across the rim (x0 = 0.3) | 0.1, 0.001 | refuses, `spline_composite_posed` | refuses, same door |
| clear of the rim (x0 = 1.5) | 0.1, 0.001 | builds | builds, same counts; volume moves ~1.3–1.6e-7 m³ |

At slope 0.1 the arc is only 5ε out, so its near placements fall in band and escalate; I have no matched control for those.

**What it shows.** The refusals between row and arc belong to the near-tangent pose: the exactly flush body gets them too. That supports the claim that the ε-overlap is as wide with the offset as without. **What it does not show:** that a body cut between row and arc is right, since none was built. Even an ordinary third face across this rim is unsupported today, so I can't settle it by building until that lane exists. The monotone argument (|φ| ≤ ε on the whole strip) is still what carries the claim. My confidence stays at likely.

**One more limit:** the brick 0.5ε *below* the rim at slope 1e-3 refuses the first union (`SplineCrossingUnsettled`, `Tangency`, on an edge against a face), even with the switch. So at that slope the near and far sides still differ in the crossing lane, before any certificate. My change does not touch that.

**Your new measurement** (c = +0.5ε certifies, −1e-3ε refuses, at 1e-9) agrees with my correction 1. My change certifies −1e-3ε, −0.5ε and +0.5ε at 1e-9 on my version of that fixture; that run used the first prototype, before I restricted the arm to carriers that are the row. The restricted one is measured at −0.5ε and 0, at 1e-6 and 1e-12.

Nothing is pushed. Waiting for your round.
