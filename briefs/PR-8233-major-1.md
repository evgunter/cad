# PR 8233: a MAJOR from review, sent as soon as it was demonstrated

Confirm receipt in one line. The head stays frozen for the reviewer until its full report is in: build this locally and commit, do not push until I say. The code is right here; what is false is the unit's central measurement, and two things that rest on it.

## The finding, as the reviewer sent it

**An at-rest body that the door refuses, built from public doors only.** `rod(r = 1, z 0..1)` less a 16-gon prism of circumradius 0.99 over z 0.01..0.99 (`six`'s "A ∖ B"; the prism a `bulge_loop` polygon with bulges 0 on `SketchPlane::xy_at(z = 0.01)`, extruded by `Distance 0.98`): one solid, two shells, finished (`posed`, identity), a wall 0.01 thick.

- At δ 1e9 (the viewer's probe), 3, 1, 0.3 and 0.1 the outer cylinder meshes as an octagon (its shell +2.82843) and the cavity is exact (−2.94053): the whole is −0.112. `check_shell_signs` answers `Err(Inverted { shell: ShellKey(2v1) [the CAVITY], volume: −2.9405, allowance: 5.4e-14, outer: true })`.
- At δ 0.03 and below it passes (+0.097 and up). A 32-gon at 0.995 is refused at δ ≥ 0.1; a 64-gon at 0.999 at δ ≥ 0.03 (−0.030 at 0.03).
- admesh on the STLs written raw: at δ 1e9 and 0.1 "Reversing all facets because volume is negative", 88 of 88; at δ 0.03 none. So the door refuses exactly what admesh reverses: the refusal is right, and "a finer δ is the lever" is true of it.

## What it makes false, and what to do

1. **"No at-rest body is refused at any δ"** (the PR body; the unit's "Built" section) is false, and so is the unit's answer to its own open question ("has its measurement for at-rest bodies: none fails"): one fails at the viewer's probe δ. Correct both in place, with this body and its numbers. The open question (could the read move into `tessellate`) is answered by it: no, the viewer's probe would refuse a thin-walled hollow body.
2. **The filing on `pydoor`** says "No at-rest body is known to reach the refusal today ... a door left open, not a wrong file known to have been written". False: Python's `Body.tessellate` and `to_stl_binary` write this body inside out today. Correct the row with the witness, and re-band it P1 (a wrong file written with no refusal, on a body a user can build, at a δ ten times its wall); say in the row why P1 and not P0 or P2.
3. **The witness becomes the door's row**: this body through `stl::solid_boundary`, refused at the coarse δ with δ in the error, written at δ 0.03 and below; one cell at 1e9. It replaces the split-ball stand-in in `solid_boundary`'s rows (the at-rest ball handed its split twin's mesh), whose doc said no at-rest body was known to mesh so. Keep the squashed-cube row for `Unresolved` unless this family gives a natural one (a wall thin enough that the two shells' volumes cancel inside the allowance: say if one exists).
4. **The refusal names the cavity's shell as "a solid's outer shell"**, which is false of the body and true only of the size rule. The check cannot know which shell is the body's outer one; its error must not say it does. Reword the type and its text to what the check knows: within one solid, the shell of the largest volume in the mesh is negative (so either the outside is inverted, or a cavity's mesh has outgrown its outside's), naming that shell without calling it the outer one; and for a smaller shell of the wrong sign, likewise what was read. Wait for the reviewer's full report before settling the shape of this one: it says more on the role rule is coming.
5. The README sentence added to `[mesh.winding]` stays true as written ("the shell of the largest volume in the mesh is the outer one"), but read it again against item 4's wording and against this body, and adjust it if it now says more than the check knows.

Nothing else changes yet; the rest comes as one list after the full report.
