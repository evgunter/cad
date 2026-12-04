## For Ev

**Recommendation (likely).** Three changes to what PR 7592 accepted, and one thing to know.

1. **The read asks no role of anyone.** For each solid, on the mesh alone: the mesh is closed; each shell's signed volume is resolved; exactly one shell's is positive; and the solid's sum is positive and resolved. The last is the fact the accepted sentence lacks.
2. **The mesh carries what the read needs.** `tessellate` stamps each patch with its shell and solid, and the mesh with its δ. The read takes the mesh and nothing else.
3. **The STL writers take only a mesh that passed**, by type. The door `stl::solid_boundary(body, mesh, δ)` goes away. Python gets the read with no body kept.
4. **To know:** no sign read establishes that a mesh has an inside. The hollow rod at δ 0.03 passes every read here, the PR's, and admesh, with its cavity through its outer wall (worked example below).

Terms. δ: the chordal tolerance a mesh is made at. Shell: one connected closed piece of a solid's boundary. Signed volume: the divergence-theorem sum over triangles, positive when they wind outward around a region. Resolved: larger in magnitude than the rounding of its own sum. Embedded: no two triangles meet except along an edge or corner they share.

### Premise check

- **"Has an inside" is a property of the mesh, not of the mesh and its body** (sure). A closed mesh has an inside when it is embedded and its pieces nest with alternating winding, outermost outward. Nothing in that needs the body. The accepted text's reason for taking the body ("a void's shell is rightly negative, so the read needs the body's shells") does not follow: a cavity is a negative shell in a solid whose sum is positive, and the mesh shows both.
- **The body supplies one fact to a volume read: which shells make one solid** (sure). It is stored (`Face::shell`, `Shell::solid`), costs no ε, no finished body, no certificate. A shell's role is not needed, so the question of where a role lives does not arise here.
- **A role from the body would buy nothing sound** (likely). With the solid's sum read, the body's roles change the verdict only when a solid's outer shell and a larger cavity are both inverted. Both are then collapsed sheets whose signs are near chance, and the role read passes that garbage about as often.
- **This is not the only valid body that will not export at a δ** (likely). `TessellateError::OverusedSide` already refuses a body at a δ, in words "a different δ may clear it"; the unit records the unsplit bored ball, a finished body, refusing so at exactly these δ. Two faces closer than δ already has a typed refusal when they share chord points. This is the same event when they share none. What is refused is a δ for a body, never a body.

### Worked example: the hollow rod (wall 0.01)

- **δ 0.1 and coarser.** Outer +2.828, cavity −2.941, solid −0.112. The accepted sentence with the body's roles: passes. The PR: refuses, calling the cavity the outer shell. Recommended: refuses, "this solid's mesh encloses −0.112".
- **δ 0.03.** Outer +3.037 (a 14-gon, by the measured +0.097), cavity −2.941, solid +0.097. Every read passes. The 14-gon's flats sit at radius 0.975; the cavity's corners at 0.99. Eight offsets 3.2° apart put a corner within 1.6° of a flat's middle, 0.015 outside the outer mesh (arithmetic sure; that the mesher's ring is a regular 14-gon is inferred from the volume, likely).
- **δ under about 0.01.** Embedded.

### The read, as a final state

Makes true: the hollow rod at δ 0.1 refuses with a true sentence; the hollow cube scaled to within 2e-13 refuses as unresolved, with no dependence on shell order (likely); a mesh with dropped faces refuses as not closed (sure, `check_mesh` reports the open edge); a mesh of another body cannot be paired with this one, since nothing is paired.

Leaves possible: an outer shell and a larger cavity both inverted passes (sure). Crossing sheets with every sum of the right sign pass (the δ 0.03 rod). `Mesh`'s fields are public, so a hand-built mesh can lie about its solids, as it can about anything today.

Reversible: yes. The read is one public function; the stamp is data.

### What a refusal says

Only what was measured on the mesh: the solid, each shell's volume, the sum, its rounding, and the mesh's own δ. It says "a shell wound inward" or "outward", never "the body's outer shell" or "its cavity". The lever, worded as far as it is true: "for a finished body this happens only where faces lie closer together than δ; a finer δ separates them". The PR's door takes δ as an argument it never reads and repeats it to the caller. A δ the mesh carries is a fact.

### Where it lives: three final states

- **A. The STL writers demand it by type (recommended, likely).** `tessellate` returns any closed mesh within δ, as accepted. The viewer draws thin bodies at coarse δ. No export path, Python included, can skip the read. The PR holds its one caller in place with a test that walks source files; the type does that instead.
- **B. `tessellate` refuses it, beside `OverusedSide`.** One family of "δ too coarse for this body" in one place. But the viewer could not draw a thin body at a coarse δ, and "every mesh has an inside" would still be false (the δ 0.03 rod). It reverses the accepted "`tessellate` returns that mesh".
- **C. A body-taking export door that meshes finer until the read passes.** This is the answer to your reservation: every finished body exports at any δ asked, δ being an upper bound. It is unsound today: asked for 0.1, it stops near 0.03 and writes the rod with its cavity through its wall, silently. It needs an embedding read first.

So A now. C is sugar over A once a read that is sufficient exists.

### The embedding read

Triangle pairs that cross, read on the mesh, exactly. It is the whole answer to the question asked, needs nothing of the body, and its refusal names the two faces that are closer than δ, which is the thing a caller wants to know. I lean to measuring first (unsure): how many meshes in the suites cross with every sum positive, at which δ. If any at-rest body does at a δ someone would export at, build it, then C.

### Ratified text I would change

`crates/mesh/README.md`. Both passages were written by agents in commit `21835d7f6ff` (PR 7592) and approved with "ok sure ... though", a reservation attached. I weigh them as approved in passing.

- Promise paragraph, last sentence: "reads the sign of each shell" becomes "asks whether each solid's mesh encloses".
- `[mesh.winding]`, last bullet, replaced by:

  > **Whether a mesh encloses is read on the mesh, where a solid is needed.** Each patch names its shell and solid, and the mesh its δ. A public check beside `check_volume` reads, for each solid, that the mesh is closed, that each shell's signed volume is resolved above the rounding of its own sum, that exactly one shell's is positive, and that the solid's sum is positive and resolved. It reads no ε, no body and no shell's role. It is necessary and not sufficient: two sheets may cross with every sum of the right sign. The STL writers take only a mesh that passed, and refuse typed with what was read and the mesh's δ. `tessellate` does not call it: the viewer draws a body at a δ above its thickness.

- The sentence this PR added ("among several, the shell of the largest volume in the mesh is the outer one") goes. It was a decision, not an elaboration.

## For the orchestrator

**Not checked (read-only, no builds).**
- The δ 0.03 crossing is arithmetic on the brief's numbers, not a measurement. Before this goes to Ev, measure it: any cavity corner of the rod's mesh at δ 0.03 tested against the outer ring's polygon. If the outer ring is not a regular 14-gon with corners on the circle, the example needs its real numbers; the conclusion holds for any ring whose flats sit inside radius 0.99.
- That the hollow cube at 2e-13 lands under the solid sum's allowance, and that a solid's allowance should be one fold over the solid's triangles and not the sum of its shells'. Implementer's call.
- That the unsplit bored ball finishes. I read it off the unit's "the split ball does not finish, and `tessellate` refuses the unsplit one `OverusedSide`".
- How many places build a `Mesh` literal and would have to state shells, solids and δ. Cost only; not weighed.
- Whether the viewer's display rungs, not only its scale probe, survive a `tessellate` refusal. This bears on state B only.

**Assumed.**
- "Exactly one positive shell per solid" reads the meaning `entity::Solid`'s doc states ("its one outer shell and the void shells"). A body mid-construction with two outer shells under one solid would refuse at STL. I took that as right; `tessellate`'s doc already says its input is expected at rest.
- The stamp's form (keys on `FacePatch`, or a grouping on `Mesh`) is the implementer's. Python payloads name a solid and shell by ordinal, as `Mesh.patch` already uses the patch index, so no arena key crosses.

**What the recommendation does to open rows.**
- `work/pydoor/python-to-stl-...`: its three questions go away (a `Plain` body, `NodePick.mesh`, an arena key in the payload). It still needs the `StlRefusal` arm, the words, the stub and census rows, and the `Mesh.triangles` doc fix.
- `work/export/exchange-writers-take-a-body-no-at-rest-gate-read.md`: the "STL half" note this PR added describes a door the recommendation removes. Whether an STL export should demand a finished body is that row's question and stays separate; the read no longer needs one.
- The unit's `ForeignFace` arm, the `delta` argument and the one-caller source-walk guard all go.

**Defects off the question.**
- Three meanings of one phrase. `Mesh`'s doc and `check_mesh`'s doc call a closed, consistently wound mesh "the mesh of a solid" and say callers ask it "whether it is holding a solid's boundary"; `tessellate`'s doc says "watertight"; the PR's door says "the boundary of its body's solids". None reads embedding. The README should name the ladder once (closed; encloses; embedded, unread) and the docs follow. Belongs with this unit.
- `validate::check_shell_signs`' doc says a cavity read as the outer shell "reaches outside its material". That is true of the rod and is not what the check established.
- `step-export`'s writer re-reads shell roles through `classify_shells_of` with the caller's `tol` and can refuse `ShellUnclassified` on a finished body whose gate already decided those roles. That is the same "valid, will not export" shape Ev named. A role kept among the finished body's gate facts would remove it. Unsure it is reachable; worth an issue under EXPORT.
- The viewer sizes a body by tessellating it at δ 1e9. That consumer is one of the two reasons the read is not in `tessellate`, and it wants a box, not a mesh. Not this fork's.
- The read runs on f64 positions and the file is f32. A sum just above its f64 rounding may not survive narrowing. Unmeasured.

**Brief.** No errors found in its measurements. Its closing question presumes the answer involves the body's roles; the report's first premise bullet is the correction.
