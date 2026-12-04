FINAL REPORT, shell-sign lane. Branch `tesslane/shell-sign-at-export`, head a2359fb9e9 (pushed; 24 files, +1118 −51 against main 2ec9e86dd9). No PR opened. Unit status `review`.

WHAT WAS BUILT
1. The check: `mesh::validate::check_shell_signs(&Body, &Mesh)`, with `shell_volumes`, `ShellVolume`, `ShellSignError { ForeignFace, Unresolved, Inverted { outer } }`. Per shell, per solid; no ε, no δ. Allowance: `cert::rounding_allowance(scale) × shell mesh area + cert::rounding_allowance(Σ|a||b||c|)/6`, the fold added with `geom_core::exact::two_sum` so it does not grow with triangle count. Changed since the interim: my first form used a bare `f64::EPSILON` and an n·ε fold term; the `bare-rounding-allowlist` gate refused the first and the second would have called a 10⁷-triangle thin body unresolved.
2. The door: `stl::solid_boundary(&AtRestBody<f64>, &Mesh, delta) -> Result<&Mesh, NoInside>` (crates/stl/src/solid.rs), the check's one caller. `NoInside { delta, found }`; its text says a finer δ is the lever for a body thinner than δ and promises nothing. Writers unchanged. The tour, demos/wild and export_acceptance.rs call it in place of their asserts; all three hold an at-rest body there (the tour's finish moved up from its STEP lane; wild's import is one already).
3. Docs: `signed_volume` (sign not promised by the windings), `check_volume` (where the argument fails), `check_mesh` and `check_winding` cross-references, stl's crate doc, the README sentence.
4. The two rows: `reach_probes::geometry` reads the sign on every mesh it is handed; `geometry_of_no_inside` is its twin for a cell thinner than δ. The bored-ball row pins its 8 no-inside cells (r 1.05, sign −1, δ 3, 1, 0.3, 0.1, both splits) to everything but volume and to `Inverted { outer: true }`; the same 8 at ε default, 1e-6, 1e-12.
5. Rows: crates/mesh/tests/shell_signs.rs (4), crates/stl/tests/solid_boundary.rs (3).
6. PYTHON NOT WIRED, filed: a Python `Body` is `HostBody::Plain` (construction state) or `Held`, so "keeps its body" does not give the door an at-rest body; `NodePick.mesh` is a second way to a `Mesh`; `StlRefusal` has no arm and the shell key does not cross. That is your stop criterion.

MUTANTS (each applied, the 8 rows run, reverted; all red)
- volume held against 0 not its allowance: sheet rows (mesh, stl)
- every shell owes positive: void row
- summed over the whole mesh: two-lumps, void rows
- outer = solid's first shell: void row (the grown cavity)
- outer = body's largest: two-lumps row
- allowance ×1e9: the 2·10⁻⁹ plate cell
- sign not read: 5 rows incl. the bored-ball row and the door's
- door does not call the check: both door rows and the one-caller guard
- door names another δ: both door rows
- bored-ball row holds every cell to an inside / a good cell to none: that row
- `tessellate` calls the check: the guard, red with my scratch hook in tessellate.rs ("crates/mesh/src/tessellate.rs: 1")

WHAT RAN, on which tree
- a2359fb9e9: clippy `-p mesh -p stl --all-targets --all-features -D warnings` clean; `cargo doc -p stl` with -D warnings clean; the 8 rows pass.
- b5d40daa1e (code identical to head; head adds stl's crate doc and the unit file): `cargo fmt --check`; `scripts/run-gates.sh` exit 0; `work.py lint` ok; fast sets `--profile ci -p mesh -p stl` 497 passed at ε default, 1e-6 and 1e-12; `export_acceptance` + `scripts/check_admesh.sh` exit 0 on its 13 bodies.
- eae7f02 + later test-only commits: clippy `--all-targets -D warnings` in demos/tour and demos/wild, exit 0 each.
NOT RUN: mesh's slow set after `geometry` took the sign (the count below ran it on main's code with the check logged: no mesh any `geometry` row reads is refused but the 8); the slow set at 1e-6/1e-12; pncad-py; the whole workspace; hosted CI.
ONE THING FOR YOU: in my sweep subset 4 rows failed on Boolean refusals `TiedVertexUnread { cause: HigherOrder }` (`bisector_nodes` ×3, `a_closed_conic_in_the_partners_face::a_hole_sharing_the_rim_along_an_arc_then_leaving_it_tangent`), debug build, default ε. The diff touches nothing they read; EMBEDCORNER and TANG have open rows naming them. I did not check whether main's nightly is red on them.

FILED
- work/pydoor/python-to-stl-writes-a-mesh-with-no-inside-and-keeps-no-body-to-ask.md (P2, M), with `Mesh.triangles`' false doc named in it.
- Dated lines on work/export/log.md, work/pydoor/log.md, work/bind/log.md; a dated section on work/export/exchange-writers-take-a-body-no-at-rest-gate-read.md. Nothing of theirs closed.

PR BODY

**The sign of each shell, read where a solid is needed: `check_shell_signs`, and `stl::solid_boundary` at export**

Closes `work/tesslane/a-body-thinner-than-delta-meshes-inside-out-and-nothing-refuses-it.md` (decided on PR 7592).

`mesh::tessellate` owes distance and a closed manifold, not volume. For a body thinner than δ it may return one sheet counted twice, with zero or negative volume, and nothing read that.

**The check** (`mesh::validate::check_shell_signs`). A shell's triangles are its faces' patches. Its signed volume must exceed the rounding of its own sum and have the shell's sign. It reads no ε and no δ. Two refusals: `Unresolved`, `Inverted`.

*How the sign is known.* The body stores no outer/void designation (`topo::entity::Solid`), and `topo`'s reader asks ε and a finished body. So: a solid's only shell owes a positive volume; among several, the largest in the mesh is the outer one and every other owes a negative one. A cavity whose mesh is larger than its outer shell's is read as the outer shell and refuses (row). **The gap:** an outer shell inverted beside a cavity inverted too and the larger of the two passes. The door does not close it: an at-rest body's shells are wound right, and this is two shells of one mesh both wrong at once. No such mesh was found.

*The rounding.* 8 f64 epsilons of the coordinate scale times the shell's mesh area (the twin of `resolved_normal`), plus one allowance at the sum of the terms' magnitudes; the fold carries what each addition loses. First order.

**The door** (`stl::solid_boundary(&AtRestBody, &Mesh, delta)`). The check's one caller. Refuses `NoInside` with δ and the cause. It takes a body at rest, as the STEP door does. The writers still write any mesh. The tour, `demos/wild` and the acceptance example go through it where each asserted `signed_volume > 0` by hand.

**README, `[mesh.winding]`, elaborated (not changed):**
Before: "...that the mesh's signed volume has that shell's sign and is resolved above the rounding of its own sum. It reads no ε."
After: "...that the mesh's signed volume has that shell's sign and is resolved above the rounding of its own sum. A solid's only shell owes a positive volume; among several, the shell of the largest volume in the mesh is the outer one and every other owes a negative one. It reads no ε."

**Measured (default ε)**
- The unit's table on main: sign −1 negative at δ 3, 1, 0.3 (−0.0715) and 0.1 (−0.0390), positive from 0.05 down; sign +1 positive throughout. The check refuses those four cells; admesh reverses every facet of exactly those.
- **No at-rest body is refused at any δ.** The split ball does not finish; `tessellate` refuses the unsplit one `OverusedSide` where the split one has no inside. Lenses (two unit balls 1.9 to 1.999 apart) and caps (0.05, 0.005 high) pass from δ 1 to 0.001. So the door's rows hand it the at-rest ball with its split twin's mesh, and say so.
- Meshes returned / refused: `mesh` whole suite 13,521 / 41 (8 split-ball cells; 2 of a hand-built two-face lens, volume exactly 0; 31 of bodies a row reverts to their void). `stl` 494 / 0. The tour 96 / 0 (admesh on its 85 files: no reversed facet; 9 fail the single-part convention, all bodies of several shells). `sweep` 2,583 / 0 from 229 of its 651 meshing tests; stopped there for time.
- No body admesh passes today is refused.

**Not in this PR**
- Python: `Mesh.to_stl_*` still write any mesh (`work/pydoor/python-to-stl-writes-a-mesh-with-no-inside-and-keeps-no-body-to-ask.md`).
- The sign is necessary, not sufficient: two sheets can cross with a positive net volume.

**Sweep for the claim "outward winding makes the volume positive"** (pattern: `volume.*positive|positive.*volume|orientation invariant`, case-insensitive, over mesh, stl, viewer, pncad, pncad-py, the demos, DESIGN.md)
- `validate::signed_volume` doc: fixed. `check_mesh` doc ("orientation backstop"): fixed.
- tour, wild, export_acceptance asserts: replaced by the door.
- `pncad-py` `Mesh.triangles` doc: not this unit, on pydoor's row.
- Six test asserts of a positive volume on particular bodies (mesh tests `exact_vs_mesh`, `review_m2_pr6_walk_shapes`, `common`, `placed_balls`, `newell_probes`; stl `export`): left, each is about its own body.
- Blind spot: a claim worded without "positive" or "volume" ("encloses the body", "inside"). Second pass, `orientation backstop|encloses the`: the one hit above, and `check_winding`'s pointer to `check_volume`, extended.

**Mutants**: as listed above, eleven plus the guard; all red.
