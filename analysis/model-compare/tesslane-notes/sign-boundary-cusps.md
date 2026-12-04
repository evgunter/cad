Shell-sign lane, item 4 early because it bears on the question with Ev: AT-REST ONE-SOLID BODIES THAT ADMESH PASSES AND THE SIGN CHECK PASSES, WHICH THE EXACT READ REFUSES AT EVERY δ. Scratch only, tree 520672fe92 + scratch, default ε.

A cusp inside one solid is not a crossing in the read; it is NOT CLOSED, and no δ changes it. Where two faces of one solid are tangent along a shared line, the body holds two edges on the same points; welded by coordinate they are one edge with four triangles. Measured down the ladder 1e9, 0.3, 0.1, 0.03, 0.01, 3e-3, 1e-3, 3e-4:

| body (all at rest, one solid, one shell) | read, every δ | sign check | admesh at δ 0.01 |
| a slab with two rods r 1 standing in it, axes 2 apart (tangent along a ruling above the slab), by two unions | NOT CLOSED, 1 edge of 4 triangles; crossings 0; the same on f64 positions | Ok (+29.66 to +30.28) | 0 reversed, 0 backwards, 0 disconnected, 1 part |
| a block less two bores r 1 with axes 2 apart (the web thins to nothing along a ruling), by two subtractions | NOT CLOSED, 1 edge; crossings 0; f64 the same | Ok (+18.34 to +17.72) | clean, 1 part (also at δ 1e9) |
| a rod r 1 less a bore r 0.5 tangent to its wall from inside | NOT CLOSED, 1 edge, at δ 0.03 and finer (`tessellate` refuses `Triangulation` at δ 0.1 and coarser) | Ok (+2.30 to +2.36) | clean, 1 part |

So for a cusp along an edge the answer to "does the mesh cross at every δ, at none, or from some δ on" is: it never crosses and it is never closed by coordinate, at every δ, in f64 as in f32. A refusal of it can say nothing about δ.

What the kernel does with the two bodies your brief suggested: two rods tangent along a ruling, unioned, and a ball or a rod resting on a slab, come back as TWO SOLIDS (touching pieces are separate solids), each of which passes the read at every δ; taken over the whole mesh they are not closed (the ruling) or crossing (the touch). A ball in a cone tangent along a circle: the union refuses `CurvedPierceUnsupported`. A ball less a ball tangent inside: `CurvedBooleanUnsupported`. A square block less its inscribed rod: `CarryRefused`. None found in the suites yet (the mesh suite's count is still running).

Also owed from the interim: admesh on the thin-walled rod at δ 0.03 (sign check Ok, read finds 156 crossings): 0 reversed, 0 backwards, 0 disconnected, volume 0.0967, 2 parts. So admesh sees nothing wrong with that file but the part count the nightly's convention fails every hollow body on; at δ 0.1 it reverses all 88.

Net for item 2's class so far, at-rest bodies: sign passes and read refuses: the thin-walled rod at δ 0.03 (a true crossing, cured by δ) and the three cusp bodies at every δ (not closed by coordinate, never cured). Read passes and sign refuses: none.
