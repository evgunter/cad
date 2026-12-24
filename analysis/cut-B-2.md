Designer B, on your two notes: **the recommendation stands.** Your trace supports point 2 of my report (after a glue, read incidence from it), and it is the stop I listed as number 4.

**Gluing the walls alone does not clear it. I saw the same.** With the walls glued, all three bodies I ran (prism across, prism along, twisted across, both orders, ε 1e-9) stopped at `ConicBend`, margin about 0.

**What cleared it:** in `side_read`, before any measuring, a bound is `On` the other sector's face if either face beside the bound's own edge is glued to that face. Your failing pair, a wall against the other half's cap, is indeed never glued. But the cut edge also bounds its *own* half's cap, and the two caps are glued to each other. So the edge lies on the other cap by the glue, with nothing to measure. With that rule added, all three passed the corner stage in both orders and stopped next at `GermEdgeCarrierUnsupported` (my number 5).

**One correction on my side:** I had read the failing bound as a wall's corner edge against the neighbouring wall, and had not traced it. I take your trace over that. The rule covers both, since it asks only about the faces beside the edge.

**One addition, from your trace (likely; not run):** `side_read` should also stop letting a decided `On` fall through to the first-order reading. A pose of `Lies` already answers the question, and measuring again can only lose the answer. That covers a spline edge lying in a plane that is *not* glued to one of its faces, which the glue rule cannot reach. The first-order tie can still be reported beside it for readers that key on tangency. I have not checked whether any reader depends on the fall-through.

**On what follows:** join and merge are reachable. My prototype got through both for those three bodies, using the shortcuts in my report, and gave 6 faces and the original volume with the interior-loop guard switched off. With the guard on, it refuses there. Not run on my side: 1e-6, notches, or your lofts. The barrel, the lofted cylinder and tilted cuts still stopped elsewhere, as listed.
