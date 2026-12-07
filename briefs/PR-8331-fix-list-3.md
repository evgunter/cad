# PR 8331 fix list 3 — the delta read of the join's split, adjudicated

Third file for the lane on PR 8331, after `PR-8331-join-pole-split-fix.md` and
`PR-8331-fix-list-2.md`. The delta read of `828def5e06e` is in: APPROVE-WITH-FIXES, no MAJOR.
Held, by the reviewer's own runs: 144 of 144 cells at ε 1e-12 mesh closed; a second sweep of 156
cells of bodies with a half turn of symmetry about the pole axis, all closed, four more landings
(the union's cap at gap 1e-2), the apex arm only; `flip` changes no side on the patch's outline;
on a sphere an apex lands only within 1e-14 of the foot. Same discipline, same branch. Reproduce
each DEMONSTRATED finding before you fix it; if one does not reproduce, say so.

Finish fix list 2 first if an item of it is half done; then these. One report for lists 2 and 3.

## Taken

1. **The split's answer depends on the order of its sides** (DEMONSTRATED at the unit level; no
   body reaches it in 300 cells or in your suite logs). The reviewer's patch, on the unit ball,
   chart points: the pole `[π, π/2]` (singular) as 0, `[1.5707963269889633, 1.3118747847886556]`
   as 1, `[4.712388980578744, 1.3118747847886558]` as 2, `[π, 0.9]` as 3, `[0.9, 1.25]` as 4;
   triangles `[1, 2, 0]`, `[2, 1, 3]`, `[1, 0, 4]`, each noted; sides `[(0, 1), (1, 2)]`.
   In that order (the census's sorted order whenever the pole's id is below its ends, and body
   vertices are minted first): the pole side is cut first, the apex triangle becomes
   `(1, 2, m′)`, the across side's foot finds the pole as a held vertex that is no corner, and
   `split` answers `Err(Triangulation)`. With the sides reversed: `Ok`, one point appended, every
   piece resolved. With the landing off (the split as on main): `Ok` with a second copy of the
   pole 1.55e-15 from it and two pieces back to back on the pole and its copy, a fin.
   **Ruling:** a refusal in place of main's fin is the better of those two, but the right mesh
   exists and the answer must not turn on id order. `split` meshes that patch in both orders, to
   the same triangles up to order. How is yours to find: taking every side that lands before any
   side that mints is my first guess, to check and not to assume (a flip mints nothing and moves
   no other side's foot; say whether a flip can change another side's two triangles such that a
   landing or a mint decided before it would now decide otherwise, and what the code does then).
   The reviewer's patch goes in as a row, both orders. **Bound:** if no order-free rule is sound
   within about an hour of work, stop, keep the refusal, pin the row as it behaves today with a
   line saying it is a tripwire, and file it (P3, M) with the measurement; tell me which you did.
2. **Arms and reads held by no row** (DEMONSTRATED: three mutants left green). (a) The two-apex
   arm answering one of them: add the unit case the reviewer measured (both triangles' apexes at
   the foot, one ulp apart: `Triangulation` on the head, `FoldedTriangle` with the landing off).
   (b) `landing` reading only the first half: a case where the second half alone is the one the
   winding read cannot wind. (c) The planar branch's landing: in a plane the foot is the straight
   midpoint, so an apex there is a corner on its own triangle's base, a triangle no lane holds.
   Either a row reaches the planar landing with a patch a lane can emit, or the planar branch
   goes back to `cut` alone and your report says in one sentence why no planar patch reaches it.
   A rule nothing reads is not kept "by the same rule".
3. **The unit row's stray case is not the shape the split produces.** It lays a fifth triangle
   over the side's, which no lane emits. If the stray arm survives item 1, its row is the shape
   item 1's patch produces; if item 1 removes the only reachable way into it, say what still
   reaches it and test that, or say nothing does and why the arm stays.
4. **Docs.** `landing`'s doc gives the stray arm one cause ("own triangles then lie over the
   side's"); the reachable cause is a triangle the split itself just cut. And one line where
   `landing` asks "is this point that vertex" two ways (the winding read for a corner, a distance
   against the rounding allowance for any other vertex) saying why they are two.
5. **One lookup.** `split`, `landing` and `flip` each scan the patch for the side's two triangles
   and re-derive the corner index: one helper, if it is a few lines; if it is not, say why.
6. **The P3 row I asked for at 00:49Z** (two vertices 1.45e-13 apart at the default ε) also
   carries, as measured by the reviewer at the unit level and not re-taken: an apex 1e-10 from
   the foot along the side makes the minted split refuse `FoldedTriangle`, where 1e-11 to 1e-13
   mesh and 1e-14 lands, so between "lands" and "far" the split is worse than a sliver, as it
   was before this fix; NOT probed by anyone: a torus or a spline face under the landing, where
   the split point is the chart midpoint's and "the line through a side's end and its foot meets
   the surface nowhere else" does not hold; and that `TessellateError::Triangulation` now also
   means "the split point is a held vertex", which a caller cannot tell from a triangulation that
   failed. That row is the open home of what this fix leaves; the closed join item points at it.

## Not taken

- A variant of its own for the landing's refusals: recorded in item 6's row, not built here.

## Report

As fix list 2 says, one report: frozen head, hosted `gate ok`, per item of lists 2 and 3 what was
done or why not, what moved in any pinned count, the 144 cells re-run on the final head (the
join changed), the PR body's replacement text. ≤150 lines. A second delta read follows it.
