PR 8233 review @ a2359fb9e9 — MAJOR (demonstrated), sent on its own per the brief. The code acts correctly here. What is false is the PR's and the unit's central measurement, and the pydoor filing's premise.

CLAIM 8 FALSIFIED: an at-rest body that the door refuses, built from public doors only.
Body: rod(r=1, z 0..1) ∖ (a 16-gon prism, circumradius 0.99, z 0.01..0.99), through `six`'s "A ∖ B". One solid with 2 shells, finished via `posed` (identity). The wall is 0.01 thick.
- At δ 1e9 (the viewer's probe), 3, 1, 0.3 and 0.1 the outer cylinder meshes as an octagon (shell +2.82843). The cavity is exact (-2.94053), so the total is -0.112.
- check_shell_signs => Err(Inverted{ shell: ShellKey(2v1) [THE CAVITY], volume -2.9405, allowance 5.4e-14, outer: true }).
- At δ 0.03 and below it passes (+0.097 and up).
- 32-gon@0.995: refused at δ ≥ 0.1. 64-gon@0.999: refused at δ ≥ 0.03 (total -0.030 at 0.03).
- admesh on the raw-written STLs: δ 1e9 and 0.1 give "Reversing all facets because volume is negative", 88/88 reversed. δ 0.03 gives 0 reversed. So the door refuses exactly what admesh reverses. The refusal is right, and "a finer δ is the lever" is true.
Consequences:
 (a) PR body and unit "Built" section: "No at-rest body is refused at any δ" is false. So is the unit's answer to the open question ("has its measurement for at-rest bodies: none fails"), which feeds the later decision on moving the read into tessellate. It fails at the viewer's own probe δ.
 (b) work/pydoor/python-to-stl-...md says "No at-rest body is known to reach the refusal today ... a door left open, not a wrong file known to have been written". False: Python `Body.tessellate` + `to_stl_binary` writes this body inside out today. The P2 band rests on that sentence.
 (c) The refusal names the cavity's shell as "a solid's outer shell". That is false of the body, and true only of the size rule (the documented consequence; see the role finding in the final report).
Probe: crates/mesh/tests/zz_review_probe.rs, local scratch, not committed. `annulus(n, rho, _, cavity=true)` = bulge_loop polygon (bulges 0) on SketchPlane::xy_at(z=0.01), extruded with Distance 0.98. Then op_of(rod(1,0,1), prism, "A ∖ B"), then tessellate, check_shell_signs. Worth keeping as a row: it is the door's only at-rest refusal cell, and it removes the split-ball stand-in from solid_boundary's rows.
Full report to follow.
