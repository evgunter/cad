Designer C: two of the three results. **klein's wall 3 passes at 1e-9, and the control shows the interior-loop guard was what held it.**

All at 1e-9, on the same local merge as before (9891 + 9817 + `sectarms/nurbs-cone-arm-3`), with my repaired-rule prototype, not B's build:

| `union` | result |
|---|---|
| prototype on | builds in 434 s; 28 faces (4 cone, 4 cylinder, 16 spline, 4 torus); tier 3 passes; volume [2.713475460309, 2.713496057379] |
| prototype off, run alone | refused after 270 s: `CurvedPairUnsupported`, site `InteriorLoopGuard`, cylinder 4v1 against spline wall 3v3 |

- **The volume agrees with separate runs.** The union should equal wall 4's subtract (the bulb with the loop cut out) plus the loop. That sum is [2.713480008081, 2.713491481442], inside the union's range. The volume code is the same in every run, so this checks the solids, not that code.
- **One caveat on the control:** it is the same binary with the prototype switched off (`PROTO_GUARD` unset), not a separate build without it.

**Still running:** wall 4's `intersect` volume. The body builds again (12 faces: 4 cone, 8 spline). I'll send the volume, or that it hit its limit of just under two hours. I haven't re-run 1e-6 with `trim-piece-degree-pad`.
