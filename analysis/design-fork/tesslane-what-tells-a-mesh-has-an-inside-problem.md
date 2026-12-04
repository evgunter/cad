# The problem: what tells a reader that a mesh has an inside

You are a designer. Read `docs/prompts/designer.md` in full first; it binds you. This is the statement of the PROBLEM. The options are yours to find.

## Where to read

A checkout of the pull request this arose on (PR 8233, head `a2359fb9e9`) is at `/root/.local/share/cad-work/tesslane-sign`. Read it; do not edit it, build in it, or push from it. Read no branch under `analysis/`, no pull request's comment thread, and nothing else under `/root/.local/share/cad-work/`. You may run `git log`, `git show` and `rg` there.

- `crates/mesh/README.md`: the promise paragraph ("δ does not bound volume ...") and `[mesh.winding]` (its last bullet, "The sign of a shell is read where a solid is needed"). `git diff 2ec9e86dd9d a2359fb9e9f -- crates/mesh/README.md` shows the one sentence this PR added to it.
- `crates/mesh/src/validate.rs`: `signed_volume`, `check_volume`, `shell_volumes`, `check_shell_signs`, `ShellSignError`.
- `crates/stl/src/solid.rs`: `solid_boundary`, `NoInside`. `crates/stl/src/lib.rs`: the writers.
- `work/tesslane/a-body-thinner-than-delta-meshes-inside-out-and-nothing-refuses-it.md`: the unit, with the measurements, the earlier design weighing (2026-11-23), and the owner's answer.
- `topo`: `entity::Solid`'s doc on shell roles; `props::shell_role` and `classify_shells`; `AtRestBody`. `crates/step-export`: how the STEP writer's door takes a body.
- `crates/pncad-py/src/py/mesh.rs` (`to_stl_ascii`, `to_stl_binary`) and `work/pydoor/python-to-stl-writes-a-mesh-with-no-inside-and-keeps-no-body-to-ask.md`.
- `docs/DESIGN.md` `[tolerance.chordal]` and whatever else of it bears on this.

## What is decided, and by whom

`mesh::tessellate` turns each face of a solid into triangles within δ (the chordal tolerance), each triangle wound outward against its own face. It promises distance and a closed manifold. It does not promise volume: a body with two faces closer together than δ can come back as one sheet counted twice, a closed mesh of zero or negative signed volume. The owner (Ev) accepted this on PR 7592, in text written by agents after a three-designer weighing, with these words: "ok sure, i think that works, though i'm not sure that refusing it at export is necessarily what we'll want in the long run (it's a little weird to have this be the only thing that is valid internally but won't export, which i think it is)". The accepted text says `tessellate` returns such a mesh, and that "a reader that needs a solid's boundary reads the sign of each shell": "A public check beside `check_volume` takes the body and reads, for each of its shells, that the mesh's signed volume has that shell's sign and is resolved above the rounding of its own sum. It reads no ε. The export path calls it and refuses typed, naming δ as the lever. `tessellate` does not call it".

A shell is a connected closed piece of a solid's boundary: its outside, or the wall of a cavity in it.

## What building it found

1. **No export path holds a body and its mesh together.** The STL writers take a mesh. The tour, `demos/wild` and an acceptance example each tessellated and wrote by themselves, each with a hand-written assertion that the whole mesh's signed volume is positive. Python's `Mesh.to_stl_*` checks nothing, and a Python `Mesh` keeps neither its body nor its δ. The PR adds one door, `stl::solid_boundary(&AtRestBody, &Mesh, δ)`, and moves the three Rust callers to it; Python is not wired.
2. **A shell's role is stored nowhere.** `topo::entity::Solid`'s doc says outer and void are "not stored ... DERIVED from orientation". The one reader, `topo::props::shell_role`, is crate-private, reads ε for a solid of more than one shell, and its public door `classify_shells` wants a finished body and builds each shell's volume certificate. The PR's check therefore reads the role off the mesh: a solid's only shell owes a positive volume; among several, the shell of the largest volume in magnitude is taken as the outer one and every other owes a negative one. One sentence saying so was added to the README bullet, called an elaboration.

## What review then demonstrated (all measured, on the PR's head)

- **A body at rest that the door refuses.** A rod (radius 1, height 1) less a 16-sided prism (circumradius 0.99, from z 0.01 to 0.99): one solid, two shells, a wall 0.01 thick, built through the public doors and finished. At δ 0.1 and every coarser δ, including 1e9 (the δ the viewer uses to size a body), the outer cylinder meshes as an octagon, volume +2.82843, and the cavity, whose faces are flat, is exact, −2.94053. The whole mesh is −0.112. Written raw, admesh reverses all 88 facets. At δ 0.03 and finer the whole is positive (+0.097 and up) and admesh reverses nothing. A 64-sided prism at 0.999 does the same at δ 0.03 and coarser.
- On that mesh **each shell's volume has the sign its role in the body owes it** (outer positive, cavity negative). The mesh still has no inside. The PR's check refuses it, as `Inverted { shell: <the cavity's>, outer: true }`: it names the cavity's shell as the solid's outer one.
- A hollow cube whose cavity's mesh is scaled to within 2e-13 of its outside's volume passes the PR's check, the whole's volume under the rounding allowance of either shell. At an exact tie the verdict depends on the order the body stores its shells in.
- The check never establishes that the mesh is closed: a cube's mesh with one or three faces' patches dropped passes, and the door hands it on.
- The PR's own stated gap: an outer shell and a cavity both inverted, the cavity the larger, passes.
- Counts through the door's check as built: over `mesh`'s suite 13,521 meshes, 41 refused, none of a body at rest (split, unfinished bodies and bodies a test turns inside out); `stl`'s suite 494, none; the tour's 96 exports, none. Every mesh it refuses, admesh reverses; none that admesh passes is refused.
- Python today writes the hollow rod at δ 0.1 inside out, with no refusal.

## What needs deciding

What does a reader that needs a solid's boundary have to know about a mesh, and about the body it came from, to say that the mesh has an inside? Which of those facts exist today, where, and at what cost (ε, a finished body, a certificate), and which would have to be made? What should the decided text say, given that the sentence the owner accepted ("has that shell's sign") is satisfied by the hollow rod's inside-out mesh when the roles are the body's, and is not what the PR built? What does a refusal say, truthfully, to a caller? And where does this read live, given the owner's reservation that a body valid in the kernel which will not export is an odd thing to have, and that Python, the door most users hold, has no read at all?

State the design you recommend as a final state of the code and of the text, and say what in the accepted text you would change.
