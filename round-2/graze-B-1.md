**Designer B: a graze of the surfaces off the faces**

**Recommendation.** The guard asks "can a closed loop of the section lie inside both faces?" first, and only over the part of the wall where both faces can be. If the answer is a proved no, the pair clears and the graze is never read. Otherwise everything runs as today. The section value of the carrier pair is unchanged and still refuses the graze by name. This is sure on klein, likely as a general design.

Terms. *Wall*: the spline face, chart (u,v). *Partner*: the implicit face; *φ*: its canonical form along the wall, zero on the section. *Window*: the partner face's range in its own chart coordinate (for a cylinder, height along the axis). *Sweep*: C5's regularity sweep, which cuts the wall's rectangle into cells and proves each either free of the section or free of critical points of φ. *Pass*: the boundary pass, which finds where φ vanishes on the rectangle's sides. *Stage*: the new use of the sweep. ε is the band's zero.

**1. Corrections to the premise**

- **The graze is not what stops klein today** (measured at 1e-9, base commit 47b1c9146). The guard's refusals are held and raised only after the join, and the join refuses first: `GermFrameUnsupported {6v1 Cone, 3v3 Nurbs}`, for union and subtract, which is also what `wall3_pinned` pins. With my stage on, the final error is the same (1e-6 and 1e-9). Fixing the graze is necessary for walls 3 and 4 but moves no pin by itself.
- **The guard holds 32 refusals, not 16** (one operation, 1e-9): your 16 cylinder × spline grazes, and 16 cone × spline pairs that refuse as R-reach because that composite has no arm. With the stage on, the 16 grazes are gone and the 16 cone pairs remain.
- **There is a second refusal behind the graze.** Running the sweep before the pass, with no window, declines at the shared corner (measured on 4v1/6v1; you measured it on wall 3), where φ and ∇φ both vanish on the rim. Reordering alone does not fix it.
- **"The neck lies at z ≤ 3 and the wall leaves upward" does not separate the faces.** The wall is a quarter of the circumference, not of the spine: its net's lowest z is 0.6 (measured), because it goes over the top and comes back down through the neck's height range. No single plane argument works.
- "Slope margin exactly 0" is what `roots` reports when the slope's enclosure straddles zero over an unsettled root, not a measured slope. The graze is still real: evaluated in multi-precision from the net, φ on side u=1 is positive on both sides of v≈0.0068733 and 4e-17 at it. Tighter numerics cannot remove it.
- **The order that causes this is agent-written and undoes a choice Ev made.** On PR 5990 the case put to Ev was a boundary graze that the loop test clears and the whole reading refuses; Ev let the loop test reach past it ("oh yeah, certainly we can have checks which are better than another more time-intensive check's frontier"). PRs 6121 and 6150 then put the pass, and so the refusal, in front.

**2. The final state**

After the hull (apart, coincident) and the collapsed-side door, which stay first:

1. The guard runs the one sweep with a third way for a cell to be settled: the partner coordinate over the cell is past an end of the window. A cell is *strict* if |φ| is past the band or it is decided past an end; *at-end* if it is past or at the end only to within ε; otherwise it must be *regular* (∇φ ≠ 0).
2. C5 requires every settled non-regular cell to be joined to the rectangle's boundary. Joins run through strict cells only. An at-end cell that is not regular is accepted only if its connected patch of at-end and regular cells contains no regular cell that is not at-end.
3. Every side of the rectangle that a non-strict cell touches must bound the wall's face (`chart_side_bounds`), else the stage declines. This covers what the pass was providing.
4. The height is one linear function of the wall's net, a·(P−o), decided against the band in metres. That is well-posed when the axis is tilted and needs no allowance.
5. Success clears the pair. Any decline falls to the classification as it stands.

The window belongs to the guard, not to the section value, so C3 and C5's "one value per carrier pair" hold. Windows for the other kinds are the same idea on their own coordinate: cone height, sphere latitude, torus angles, a plane face's extent.

**Text to change** (`crates/geom-brep/README.md`, C5)

- *Now:* "The interior-loop guard's loop-free stage is that sweep's verdict outside the touches it decides: about a touch decided Zero, …". First written in PR 6121 by an agent; Ev approved the PR ("cool, i think this design sounds good!") without discussing this sentence.
  *Becomes:* "The interior-loop guard asks its loop question first, and only where both faces can be: its loop-free stage is that sweep, run before the boundary pass, with a cell also excluded where the wall stands past an end of either face. A contact of the two surfaces off either face decides nothing for the guard. Outside a cell so excluded, about a touch decided Zero, …" (rest unchanged).
- *Now:* "The guard clears it where each of those sides bounds the face, and otherwise reads it whole." From PR 6150, reworded in 6304; agent build PRs, not Ev's words.
  *Becomes:* "Where its own stage declines, the guard clears it where each of those sides bounds the face, and otherwise reads it whole."
- `[one-way.readings]` in DESIGN.md does not change: one rule, one more stage reach. C3 "No face's trim sizes a domain" and C5 "No face's or site's extent enters it" do not change.
- Code docs in `section_cert.rs` (W1′, R-tan, "A touch") follow. The row `a_graze_is_refused_by_name` changes for the guard; `a_touched_side_refuses_at_the_pass_before_the_sweep` stays, being about the value.

**3. Worked examples**

*Klein 4v1/3v3.* Window: height −0.4196 to 0 from the rim. Row v=0 of the wall's net is exactly at 0 and the wall rises from it, so the cells along the rim are at-end, and their patch has no regular cell inside the window (read off the stage's success, not off a dump of the cells). The graze at height 0.053 is past the window's end. Where the wall comes back down to the neck's heights it is far from the cylinder: strict by φ. Result: loop-free, 19 cells, 0.10 s at 1e-9 (also loop-free at 1e-6 and 1e-12). Before: `Pinched` in 0.15 s.

*A real small loop beside a tangent rim.* Wall ρ = 1 + k·v²·((u−½)²a + (v−v₀)² − r²) on a unit cylinder, tangent to it along v=0, with a closed loop of radius r about v₀.

| pose | answer |
|---|---|
| loop inside both faces, k=1, v₀=0.3 r=0.1 and v₀=0.1 r=0.03, axis upright and tilted 0.7 rad | not cleared (≈1 s) |
| same loops, wall leaving the rim away from the face; also k=100, v₀=0.02, r=0.01 | cleared, 0.01–0.04 s |
| wall leaves the rim upward, folds back, real loop inside both faces | not cleared: stopped at the loop's own extremum (12 s) |
| face end moved to m past the loop's top, m from −1e-2 to 1e6 ε | never cleared (5–8 s) |
| loop dips below the end by 1, 2, 20 ε | not cleared |
| loop dips by 0.5 ε | cleared; the whole loop is within ε of the face's edge |

All measured at 1e-9. The off-face loop at k=1e6 was not cleared (the march would not settle). The inside loop at k=100 had no answer after minutes; two deeper dips (1e3 ε, 1e5 ε) were not reached.

**4. Why it is sound**

A closed loop inside both faces bounds a disc in the wall's chart, and φ has an extremum in it, where ∇φ = 0. That cell is not regular, so it is strict or at-end.

- *Strict*: it is joined to the rectangle's boundary by strict cells. That chain must cross the loop, but no strict cell contains a point of the section on the partner face. Contradiction.
- *At-end*: its patch reaches the loop or is cut off from it by strict cells (previous case). If it reaches the loop, the loop's own cells are at-end or regular, so they are in the patch, and the patch has no regular cell reaching inside the window. The whole loop then lies within ε of the face's edge, which by D4 is on the edge.

*Right beside the rim* this is why at-end cells may not serve as joins: a loop that touches the end's ε strip but runs deeper has a regular cell inside the window next to an at-end one, and the stage declines. My first version allowed such joins; I replaced it.

An open arc is not the guard's question: it leaves through an edge, and the edge × face sweep must record that crossing. The stage relies on that exactly as today's guard does (likely; read, not tested).

The hull must stay first. A wall inside the band everywhere can have ∇φ ≠ 0 throughout and would read loop-free; the row `a wall within the band of the plane everywhere is refused` holds that.

**5. What else changes**

- Every spline pair of klein with a cylinder or torus partner that the guard asks reads loop-free: 64 of 80 per operation at 1e-6 and 1e-9, and for the one operation that finished at 1e-12. The other 16 are the cone pairs, which keep today's path. **They are the next guard work after the graze.**
- Teapot (sphere × spline, 48 readings) and lily (2 torus pairs seen) read loop-free without any window. I did not compare them with today's verdict pair by pair, and neither survey ran to its end.
- **Cost.** A pair whose wall leaves a tangent rim *into* the face now declines slowly (1 s, some over 20 s) where a graze used to refuse in 0.15 s. It is a refusal either way.
- A pair that needs the whole reading and also grazes off the faces still refuses. That is a limit, not a wrong body.

**6. Alternatives**

- *Reorder only*: stops at the shared corner (measured).
- *Clear a graze that lies off a face*: the pass stops at its first graze and says nothing about loops, and the sweep behind it still declines at the rim.
- *A separating plane, weakened to touching*: klein's wall re-enters the height range, and where a face's extreme is interior the ε slab is √(2Rε) wide, so real loops fit in it.
- *Cut the section's domain to the faces*: breaks one value per carrier pair, against C3 and C5, and invents ends.
- *Tighter numerics or an allowance at the graze*: the graze is real, and an allowance works around rounding.
- *Hand in the shared rim as a known section*: settles the rim, not the graze past it, and only where a record exists.

**7. What would prove me wrong**

A loop deeper than ε inside both faces that the stage clears; an edge crossing a face near a graze that the edge × face sweep neither records nor refuses; or the join later needing this pair's section and building a wrong body rather than refusing by name.

**8. Confidence**

- *Sure, measured*: the graze, the corner behind it, klein's answers, the loop table, the masked final error.
- *Sure, read*: the pass runs before the sweep; guard refusals are raised after the join; the PR history above.
- *Likely, inferred*: the soundness argument (not reviewed by anyone else); windows for the other partner kinds.
- *Unsure*: whether anything beyond the germ frame and the cone pairs stops klein.
- *Not built or not run*: step 3's side check, windows other than a cylinder's height, the wall face's own trim as a window, and the repository's test suite on the prototype. Without step 3 the prototype is not sound in general.

Nothing pushed or posted. I'm available for further rounds.
