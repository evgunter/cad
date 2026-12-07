PR 8613 reviewer, the re-run you asked for, on `9cc85e7b822` (fetched from tesslane/rectangle-faces-lift-read, built in release in my private target directory, nothing pushed).

Same probe source, bodies and δ ladder as my report (zz_probe_booleans plus zz_probe_revolves, 1,014 rows). Base column: the a567e859fd output I recorded at review time; I did not rebuild base. 247 s.

**Result: the fix's output is identical, line for line, to base on all 1,014 rows.** `diff` of the sorted PROBE lines is empty: outcome, total triangles, per-face counts, check_mesh, check_winding and dev/δ all match.

1. **Faces still greater than base: none.** Per-face triangle counts against base, over every non-planar face of every meshed row:
   - cone 205 equal
   - cylinder 716 equal
   - sphere 490 equal
   - spindle 126 equal
   - torus 504 equal
   - 0 greater, 0 fewer.
   The hemisphere (ball minus box y ≥ 0) at δ 3, 1 and 0.3 is back to 26 sphere triangles (body 32 for A∖B, 48 for A∪B). On the frozen head it was 40 (46/62). I did not print the lattice window on this commit.
2. **New refusal, panic, check failure or over-δ against the frozen head: none.**
   - 1,003 meshes, all check_mesh ok and check_winding ok, 0 over δ.
   - The only refusals are the five ring-frustum `Triangulation { face: FaceKey(4v1) }` rows (top 1e-3 at δ 3e-2 and 1e-2; top 1e-6 at δ 3e-2, 1e-2 and 1e-3). They are unchanged from the frozen head and base.
   - The six BOOLERR rows (`CurvedPierceUnsupported`, ball-rod tangentish) are upstream of mesh and also unchanged.
   - The only lines that differ from the frozen head are the six hemisphere rows above.

Not done: no other suite, and this is not a re-review of the commit. The probe source is still at /tmp/claude-0/s/589026795789/scratchpad/zz_review_probe.rs; the checkout is clean, detached at 9cc85e7b822.
