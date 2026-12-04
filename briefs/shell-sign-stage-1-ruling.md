# The shell-sign unit: the ruling on your stage-1 interim

Confirm receipt in one line. Your interim is read in full, and I checked what it rests on in the tree before ruling (`crates/stl/Cargo.toml`'s "sole dependency" note; the three hand-written `signed_volume` asserts; `pncad-py`'s `to_stl_*`; `topo::entity::Solid`'s "not stored ... DERIVED from orientation"; and one thing you did not cite, below). Go on with stage 2 as follows.

## (A) The door: accepted, with one change

**The door takes `&topo::AtRestBody<f64>`, not a bare body**, as `step_export::step_string` and `write_step` do since PR 5684. The STEP writer's door reads the at-rest gate by its type, so an inside-out or mid-surgery BODY cannot reach it; EXPORT's open row `work/export/exchange-writers-take-a-body-no-at-rest-gate-read.md` records that and says "the STL half, unchanged". Your door is that STL half for a writer that is handed a mesh: the body's own orientation is the gate's, and the one thing the door adds is the mesh's (a shell whose mesh has no inside at this δ). That also answers your 31 bodies reverted to their void: they are not at rest, cannot be handed to the door, and so the door's refusal never has to explain a body no δ cures.

- One function in crate `stl` (it gains `topo` directly), named for what it returns; it makes the ONE call to the check and its error is typed and carries δ. The writers stay as they are: a hand-built mesh still writes.
- The tour's export, `demos/wild` and `crates/stl/examples/export_acceptance.rs` call it in place of their own asserts. If one of them does not hold an at-rest body where it writes, say which and what it holds.
- **Python**: `Mesh` keeps what it was tessellated from (the body and δ) and `to_stl_ascii` / `to_stl_binary` call the door for such a mesh, raising through the binding's existing error taxonomy; a mesh that did not come from a body writes as today. If that is more than a small change (a `Mesh` that can be built or unpickled without a body in ways that make "keeps its body" a design question, or an error class the taxonomy has no place for), stop there: do the Rust door and its three callers, file the Python wiring on `pydoor`'s slate with what you found, and tell me.
- The mesh-level check itself (`mesh::validate`, beside `check_volume`) takes `&Body`, as `tessellate` does: the unit's rows on split, unfinished bodies read it directly.
- Tracker, in your branch: a dated line on `work/export/log.md`, `work/pydoor/log.md` and `work/bind/log.md` ("From TESSLANE's shell-sign lane: ...") saying what landed on their ground and why; a dated section on EXPORT's row above saying what of its STL half this is and what is left (the bare writers still take any mesh). Close nothing of theirs.

## (B) The roles: accepted as you propose

No ε: a solid's only shell is its outer one and owes a positive volume; among several shells of one solid the outer is the one of largest |volume| in the mesh and every other owes a negative one; each resolved above the rounding of its own sum, by your three terms. Per solid, where the body has several.

- The gap goes at the site and in the PR body as you state it (an outer shell and a cavity both inverted, the cavity the larger in the mesh), with why the door does not meet it (an at-rest body's shells are not inverted; a mesh that swaps the two is what the largest-volume rule exists to refuse or pass?). Work that sentence out exactly: say what the rule answers when a void's mesh is LARGER than its outer shell's mesh (a thin shell body whose outer sphere is laid coarser than its cavity), and add a row for it: that mesh is not a solid's boundary, and the rule should refuse it.
- `crates/mesh/README.md`'s bullet says the check reads "that the mesh's signed volume has that shell's sign": add how the sign is known, in the page's own voice (present tense, no history). That is an elaboration of decided text, not a change to it; quote the before and after in the PR body so the owner can see it.

## (C) Two causes, typed apart

The check's refusal says which: a shell whose volume is resolved and has the wrong sign, or a shell whose volume is not resolved above its rounding (one sheet counted twice). The door's error carries δ and the cause; its text says a finer δ is the lever for a body thinner than δ and does not promise one. A row each.

## The count

As you have it; `sweep`'s rows and the tour's exports go in the final report, and the stop condition stands (a body admesh passes today that the door would refuse).
