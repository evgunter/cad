# Oblique trihedron probes (PR 9757)

Instrumentation patches for
`work/embedgate/the-oblique-trihedron-fillet-at-the-dual-scalar-is-refused-departure-on-the-merge.md`.
None is wired into any target. Each is a `git apply`-able diff of
`eprintln!` probes and probe rows, to be run and then reverted.

- `merged-gate-probe.patch`, on `2f3cc3c2a1`: probes at `clearance`'s
  depth-floor refusal, in `injective::first_order` before its departure
  fallback, in `pieces_parted` and in `unread_corners`. Run with the dual
  row (`sweep general_circle_octant_dual`) to read the floor pair's trace
  on the gate tip.
- `pre-merge-gate-probe.patch`, on `c4175e1de3`: the same probes on the
  gate before main's merge.
- `sphere-cusp-side-probe.patch`, on PR 9757's head `d34058f8d4`: a
  sphere corner of a meridian and a small circle tangent to it at the
  vertex (`small_circle_cusp`, tilt `alpha`), presented at the vertex
  alone. It prints which reading `unread_corners` credits on each chart
  and the side read in `convex_on_sphere` (`sphere_admits` since). The
  side is a point read off mid-point directions, so a cusp's side is
  decided by a rounding:
  `−2.9e-17` on the stored chart and `+2.0e-17` in the small circle's
  pose at `alpha = −0.2`, never undecided. That is
  `work/embedchart/a-quadrants-side-test-decides-a-cusps-side-at-a-rounding.md`.

Run a patch with `git apply probes/oblique-trihedron/<patch>`, then the
row it names with `--no-capture`, and `git checkout` the files after.
