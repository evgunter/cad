# Review of PRs 11897, 11899 and 11900

Read at the frozen heads 64abc748e16, 6af0e54625f and 914512df289, and run on one merge of the three with main at 82484eb79a. "Run" means that I saw it happen, "read" that I only read the code. No wrong value and no wrong body was found. The probes are in `probes/*.py` (run from the repository's root) and `crates/editor-core/tests/probe_*.rs`.

## 11897, a screw's axis: APPROVE-WITH-FIXES

- **MAJOR (run). A family of screws read whole by its node now panics.** `d.each(2, lambda k: d.insert(<a screw that reads k>))`, then `ev.all_faces(family)`, `ev.select(family, ..)` or `ev.resolve(family, name)` ends in "entered unreachable code: a family's port 2 past a split's two" (`crates/editor-core/src/eval/mod.rs:1307`; `gathered` has two slots, and the space is now port 2). `probes/family.py` shows it. A family of revolves panics today, so the hole is older. With the screw's third output taken away again (mutant A0) the same read answers. `resolve/mod.rs:2732` reads every node this way, so a rename or a repair in such a document looks exposed too (read).
- **MINOR (run). In Python the refusal says to do what cannot be written.** `(rod, name)` for a face or an edge of a screw's own body refuses with "name the port the reference 1 reads", and `(doc.output(rod, 0), name)` is a TypeError (`crates/pncad-py/src/py/measure.rs:80`, `CellAt` takes a node or a member). So `distance`, `angle`, `gap` and `diameter` reach a screw's cell only through a placed copy, which works. A revolve has the gap already; for a screw it is new. `probes/screw_refs.py`.
- **MINOR (run). A saved screw with the old outputs refuses and does not say what to do**: "#25 is stored as a space, and the axis port of Sweep .. defines an axis" (`persist/check.rs:2129`). The PR does not say that old files stop loading. Once 11899 is in too, a file from before both is caught earlier, by the unknown field `turns`, and is told to regenerate. `probes/old_file.py`.
- **MINOR (run). Nothing tests a section drawn on a frame.** Reading the axis in the wrong frame (A9), or dropping the section from what the reader sees (A8), leaves the document's screw tests green. The code is right: my probe of a frame turned and moved agrees to 3e-11 m.
- **MINOR (run). Nothing tests the new `Lateral, SubArc` arm** of `axis_of` (`coincide/stated.rs:509`): A6 survives. The PR calls it "a cut wall's name"; it is half of a wall whose one segment is its whole loop (`names/role.rs:1414`). A cut wall arrives as `Lateral`. No document I built mints the pair: a `circle` is two pieces and gives `Lateral` twice. Two more of `axis_of`'s limits have no test either: that caps get no axis (A4), and that a cell inside a part gets none (A5). These are the limits that claim 2 rests on.
- **NOTE (read). `docs/DESIGN.md:1758`** says that a node's ports are "set by its variant" and lists "a revolve its body and its axis". A sweep's ports now follow its motion.
- **NOTE, older than the three (run). Asking the coincidence door whether that rod and its image share an axis, at the union that joins them, runs out of memory** (13.8 GB). It does the same with the new arm taken out (A3). The memory goes in the symbolic replay of the union against the screw's spline wall (`geom-brep/src/curve_face/line_patch.rs:965`), which no unit touches. My row was written by hand; I did not see a user's action ask it. `p9_mirror_reduced`, with `BLOCK=1`.
- **What held.** The axis agrees with the built body, by turning its cap corners about it, to 3e-17 m: `beside`, `around` and `across`, either hand, leaning and 40 mm off, on both sides, outlines run either way. It held after edits over a prior run and a load, in an instanced part and for a mirrored rod. **No false "same axis" (run):** two rods a millimetre apart, two members of a row, a repeated screw whose axis moves with its index (members 0 and 1), and a rod and its mirror image 14 mm off are not proved coaxial, while two walls of one member are. With the cell's maps dropped (A7) the last two come out falsely proved, so the maps are what holds this. Extrudes, path sweeps, revolves' caps and an instance's cells get no axis (some by reading, see the end).

## 11899, a screw by its length: APPROVE-WITH-FIXES

- **MINOR (run). The test that "the form is in the key" cannot fail for that.** It compares two screws whose numbers differ too (`a_document_sweeps_along_a_screw.rs`, `a_screw_is_written_by_its_length_along_the_axis`), so it stays green with one tag for both forms (L2). The tag is needed: slots are keyed by position and value, and with one tag my probe's two screws, one number read as turns and as metres, share a key.
- **MINOR (run). The kernel's test of "to the last bit" cannot fail for that either.** `a_screw_is_as_long_as_it_is_written` (`crates/sweep/tests/sections_swept_along_a_screw.rs`) says that it uses climbs "that no number of turns multiplies back to" the length. Both of its pairs do multiply back exactly, so working the length out from the turns (L1) stays green. About one random pair in ten would catch it, 1.25 mm with 7 mm for one.
- **MINOR (run). A length too long is told to "sweep fewer turns"** (`crates/geom/src/surfaces/screw_fit.rs:242,252`): 0.69 m at 1 mm a turn, and 5 m. The PR says so, and no file under `work/` schedules it.
- **NOTE (run). Just above the tolerance the words leave the length.** 3e-9 m says "move the geometry", and 1e-8 m says that two edges stay too near each other; neither names the length.
- **What held.** The far end is exactly the length written, to the last bit: 40 random screws, all three stances, both hands, from 0.05 to 30 mm, and at ε 1e-6, 1e-9 and 1.37e-12. An edit of either number keeps the other. A formula over a variable works. Zero, negative and tiny lengths refuse as `no_length`; NaN and infinity refuse at the literal. Rods of 0.5, 1.5, 2 and 3 mm written either way gave equal volumes and areas, equal cuts where cut, and the same STEP and STL where exported (STEP but for its file header).

## 11900, a diameter: APPROVE-WITH-FIXES

- **MINOR (run). Spheres, cones and tori have no test.** Refusing a sphere (D2) and giving a torus its tube's radius (D6) both leave `m10_2_measure` green. The code is right for all three.
- **MINOR (read). `crates/pncad-py/src/py/measure.rs:52`** still says "Four verbs" and leaves `diameter` out; the stub says five.
- **NOTE (run). An ellipse or a spline edge is refused as "a curved edge"**, and a circle is a curved edge as well. A thread's wall is "a free-form face". Cone, torus, plane and line are named.
- **NOTE (read). GUIDE does not mention the measure.**
- **What held.** Twice the radius for pins, holes, D-shaped pins, a hole with a slot through its wall, a ball whole and with an octant gone, fillets, a shell, a mirror and an instanced part, faces and edges alike. A document has no scaled copy. Monte-Carlo gave a mean of 6.092 mm for a radius of 2.9 to 3.2 mm, and E6's driver certified and refuted over a box as it should. Bodies, vertices, axes and several faces refuse at the door. No other measure's key tag moved (read).

## A second way to write one state (claim 11)

Turns and length are two forms of one screw. `[recipe.forms]` allows that, and `crates/sweep/README.md` names both. A form cannot be changed in place: it takes a new node, as for a stance. I found no second way for the axis or the diameter.

## Mutants

"Nothing" means that editor-core's whole fast set stays green (L1: the kernel's length test too). The Python tests were not run on mutants.

| mutant | killed by |
|---|---|
| A0 no axis port | `a_screws_second_output_is_the_line_it_turns_about`, the mated disc, the list of signatures |
| A1 `across` axis through the origin | `a_screws_second_output_is_the_line_it_turns_about` |
| A2 axis turned round | the same, and the mated disc |
| A3 no `Lateral` arm in `axis_of`; A7 the cell's maps dropped | `a_disc_is_mated_onto_a_rods_axis`; A7 also by my p7 and p8 |
| A4 caps get the axis; A5 no guard for a part; A6 no `SubArc` arm | nothing |
| A8 the section left out of the reads; A9 the frame ignored | nothing; my p4 |
| L1 length worked out from the turns | nothing |
| L2 one key tag for both forms | nothing; my probe of one number in both forms |
| L3 the turns' refusal for a length; L5 sign ignored | the document's length test and the kernel's |
| L6 length a millionth too long | the kernel's `a_screw_is_as_long_as_it_is_written` only |
| D1 the radius; D3 no edges | `a_diameter_is_read_off_a_round_face_or_a_circular_edge` |
| D2 no spheres; D6 a torus by its tube | nothing |
| D4 `distance`'s key tag | nothing; harmless as far as I can see, since the key also holds how many references there are |

## Style

Exercised: Q1 to Q8. The first three matter most.

1. **Q1, Q2. The axis port is found in three ways** (sure): by the literal `port == 1` (`eval/wire/pose.rs:441`, `eval/wire/reads.rs:304`), by the name `axis` (`coincide/stated.rs`, `axis_output`) and by `axis_section().is_some()` (`test_support.rs`, `body_of`). Nothing ties them to `Node::outputs`. The two-slot family gather that panics is the same class: a port count written by hand.
2. **Q2, Q3. The doc of `axis_of` claims a check that a screw does not have** (sure). `coincide/stated.rs:491` says the statement is "checked against the symbolic evaluation" by a pin of every corpus revolve. The sentence now covers screws, and the pin filters on `Node::Revolve`.
3. **Q1. `Node::axis_section` and `Node::turned_section` (`node.rs:3869,3910`) nearly coincide** (sure): the same match, differing by the seat and by `across`. `turned_about` likewise repeats `wire_screw`'s knowledge that an outline is on the xy plane and that `across` reads two slots, so body and axis agree only because both were written alike (likely).
4. **Q7. `MeasureUnsupported::b` as an `Option` stands for "this is a diameter"** (likely). `recourse` picks the diameter's words from `None` and never reads the verb (`eval/measure.rs`), so a second measure of one thing would get them too.
5. **Q7. Arms that cannot be reached** (likely): `checks/quieting.rs:322,424`, `checks/at_rest.rs:1241` and `viewer/recourse.rs:248` answer for a diameter that a quieting never holds, one of them by a comment that says so.
6. **Q4. "A revolve's axis" is left where a screw's is meant too** (sure): `pose.rs:6`, `eval/wire/reads.rs:387`, `mate/pin.rs:379`. Probably a class; `rg "revolve's .?axis"` lists more.
7. **Q7. Arguments are paired to fit a count** (unsure): `(stance, extent)` in `wire_screw`, `(seat, section)` in `turned_about`.
8. **Q7. The kind guard in `axis_of` is on `Lateral` and not on `Band`** (unsure), under a comment about extrudes, which `axis_output` already sorts out.
9. **Q2. Edited comments were not wrapped again** (sure): `coincide.rs:41,984`, `coincide/stated.rs:490`, `eval/measure.rs:146`, `sweep/src/screw.rs:8`, `docs/GUIDE.md:651`.
10. **Q5. The unreachable message in `reads.rs:283`**, "what turns a section stands on it", no longer names what broke (likely).
11. **Q5. `refs` in the stub** gives a diameter's one reference a type that allows a `PoseDef`, which its constructor's type does not (likely).
12. **Worth mentioning** (unsure): the slot word `length` is general, and only a screw has it.
13. **Off-target** (sure): 11897 adds a paragraph to a `work/green` row on a torus wall, which has nothing to do with the axis.

## What was run, and what was not

Editor-core's fast set, once: 3,302 of 3,303 pass, and the one red is the guard that lists suite files, set off by my own probe files. The Python suite: 1,218 pass, two skipped; it runs GUIDE's examples and the stub fixtures. Not done: the slow sets, the viewer's tests, clippy, the doc gate, either PR alone, a Dual or Interval run of the axis itself, and the fast sets at any ε but 1e-9. That `axis_of` gives nothing for an instance's cells was read.
