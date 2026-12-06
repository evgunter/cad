# Trace and fix: a sphere meeting a cylinder at a shallow angle splits to the floor at the seam vertex (P0)

Row: `work/embedchart/a-sphere-meeting-a-cylinder-at-a-shallow-angle-splits-to-the-depth-floor-at-the-circles-seam-vertex.md` (on main).
- It was re-banded to P0 by EMBEDGATE: it blocks their f64 cavity switch (`work/embedgate/the-f64-cavity-gate-refuses-thirty-two-valid-shells`).
- Discipline: `briefs/trace-then-fix-common.md` on `embedchart/briefs` binds.
- Branch: `embedchart/shallow-seam-vertex`.

## The failure

`shell_curved_mouth::a_dome_short_of_tangent_shells_at_its_upper_root` at f64, with the cavity gate asked at f64. At gaps 1e-12, 5e-10 and 2e-8 (angles 2e-6 to 3e-4) it fails with `Uncertified { 2v1, 3v1, Edge(4v1), Departure }` at the depth floor, after about 19 s.
- The last pair stands on opposite sides of the seam (sphere u ≈ 0, cylinder u ≈ 2π), at the vertex where the circle meets the seam.
- Splits scale like 1/angle.
- The exactly tangent dome holds in 52 cells.
- To reproduce the gate's question without EMBEDGATE's local switch, ask `Embedded` on the cavity shell directly in a probe row. EMBEDGATE's PR 8485 may have left a helper.

## Step 1: trace

- Is the seam vertex necessary? Measure a same-side pair at these angles.
- Is the `-5e-324` lower bound on the sphere cell's u a sign of a wrap or window bug? Follow it.
- Why does the departure split not part the pair? What separator should certify a transversal crease at angle θ, at a cell size around θ?
- Note the plane-faced neighbour, `work/embed/a-clear-plane-tongue-whose-faces-leave-a-shared-edge-at-a-sine-of-5e-5-is-refused-at-depth.md`. Check whether EMBED has a lane or PR on it (search the open PRs) and whether one fix serves both.
- If the root is the seam (a window or wrap reading), fix it here.
- If it is a missing separator for shallow creases, report the trace and options before implementing: that may be a design fork.

## Step 2: fix

- Sound, and no new ε.
- Pin the three gaps as rows, in the slow set if they are slow.
- Add a unit row for the mechanism.
- Post timings: the walk is ~19 s now.

`clearance.rs`, `boundary_of` and `window_of` are EMBEDWALK's: log any change there in `work/embedwalk/log.md`.

Open a PR, but do not merge it. Report via send_message to "@parent".
