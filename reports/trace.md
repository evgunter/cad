# The crosses trace (lane `embedcorner/crosses-trace`, 2026-12-12 22:47Z), summarized by the orchestrator

- **Not live.** Main's `AtRestBody::validate` does not ask the verdict door. Its only caller is `shell::cavity_embedded`. The three tests pass on main.
- **Cause:** PR 8930 (EMBEDCONE, `embedcone/cell-floor`, `c0cad4b55b`) moved the walk's depth floor from the pair to the cell. Before it, the touching pairs hit pair depth 40 and refused `Uncertified { Departure }`. Now they split on to depth 55–62. PRs 8991 and 8948 are not involved.
- **Mechanism, the same for Plane/Plane (d ≤ 2.7e-15) and Plane/Cylinder at `6v1` (d = 2.276e-10)**, logged at `4v1/6v3`, depth 56:
  - `6v3`'s cell holds the shared edge and vertex `20v1`. `4v1`'s cell lies 1.8e-5 past `20v1` along `4v1`'s line edge.
  - `Local` decides that ball clear of `20v1` at first order, so `Near::of` is empty. The pair leaves the touching path for the distance path, and the walk probe offers it.
  - The verifier's two boundary stations evaluate to one point, d = 0. A decided Zero answers `Ask::Below { strict: true }`, so the door reads `Crosses`.
  - Inferred, not logged: the line and the tangent arc part by s²/2r, which is 8.4e-10 at s = 1.8e-5, inside the band.
- **The lane's reading:** a first-order "clear of the shared cell" stands in for "parted from the partner face by more than the band".
- **Orchestrator's note:** DESIGN's "three distances" (near `docs/DESIGN.md` line 1020) prescribe "the rest of an edge that meets what they share … followed … to where it first leaves the band of the other face". It is ratified and unbuilt: EMBED's open PR 8408 (`embed/near-run`), stacked under 8537 and 8634.
