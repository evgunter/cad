# Review of PR 11528, "shell: open a face that a wall stands up beside, as an L's inner side"

Frozen head 3e85daa9d1c, merge base 8334dcad524. Letter H, full: claims and style.

## Verdict: NOT-MERGEABLE-AS-IS

The construction is right wherever the opened face's outline crosses only its own partner in the hollow: thousands of random openings agree with independent references. Two things block. A body with two rim faces lying over each other is handed out in silence, on a shape that the PR lists as opening (M1). A crossing on an edge that is not read turns main's typed refusal into a panic (M2).

## Findings

### MAJOR

**M1. Two rim faces that overlap are handed out as a finished body.** `rim_is_inside` and the rim stage of `shell_open` (`crates/topo/src/shell.rs`), `crossings` (`shell/outline.rs`). DEMONSTRATED, sure.
- Input: a plate 60 × 40 × 10 with an arm that comes back to its side, whose foot stands `d` from the plate's edge. The arm is the boxes ([40,d,5],[50,30,30]), ([40,d,20],[80,30,30]), ([70,d,2],[80,30,30]), ([55,d,2],[80,30,8]). Open the top, z = 10.
- With d < t it opens, and two rim faces cover one place of the plane z = 10. I counted the mesh's faces over a grid of places: 2 at (d, t) = (1.5, 2), (1, 2), (0.5, 1), (0.5, 2), and 1 at each d ≥ t. It is the same with the operand read from STEP.
- Volume, tier 3, the mesher and a STEP round trip all accept the body, so nothing tells the caller.
- Joining a box there fails afterwards: `ResultInvalid … LaminaWedge` at d = 1, t = 2.
- Main refuses all of these with `OpenFaceRimNotExpressible` ("the designated face's hole does not sit inside the cavity counterpart's").
- Cause: only the pairs (opened outer, hollow outer) and (opened hole, hollow round it) are compared. The hollow's outer outline passes through the opened face's hole, and no code looks at that pair.
- The same omission at equality: at d = t = 1, and at a counterbore whose shoulder is exactly t wide (r 5, R 7, t 2, native and from STEP), two rim faces meet along a line or a circle and the body opens. The PR says that outlines which meet without crossing refuse. Joining a box to the d = t = 1 body gives `UnrecordedContact EdgeEdgeOverlap`.
- The mirror case, a drilled hole nearer than t to a rising wall, is refused by tier 3 (untrue wording, m1).

**M2. A panic where main refuses with a type.** `splice` (`shell/outline.rs:383-386`), from `loop_crossings` (`validate.rs`). DEMONSTRATED, sure.
- Input: an L of [0,2]² × 1 whose top cap is stored on a planar NURBS chart, opened at an inner side at t = 0.05 and 0.1. It panics: "FaceKey(5v1) is a part of the opened face and of the hollow's (kernel bug)".
- Main answers the same call with `OpenFaceRimNotExpressible`.
- Cause: `loop_crossings` leaves out an edge whose carrier is a NURBS, spiric or periodic curve (`RingEdge::of` gives `None`, dropped by `filter_map`). One of the two crossings is lost, and the odd cut leaves a face that is both kinds.
- A channel with such a top comes out as `NotValid` "a face's boundary crosses itself", where main gave the typed rim refusal. An L or channel with both caps so is `NotValid` on both sides.
- Limits: the fixture is built through the test doors. The STEP import turns a planar spline into a plane, and the body read back opens rightly. I tried for a public route with an L cut from a torus (a spiric edge), and that stops earlier, at the wall move. So I have not shown the panic from public doors only. Whether an unread edge is dropped or refused does not depend on the route.

### MINOR

**m1. An untrue refusal where the opened face is narrower than the wall.** DEMONSTRATED, sure. Not new.
- When the two outlines lie side by side, neither round the other, one is still made a ring of the other. Tier 3 then answers "a hole in a face reaches outside the face's outline. Recourse: move the hole so it lies strictly inside the outline".
- Seen at: a step narrower than t; a counterbore shoulder < t (1.99, 1.5, 1, 0.5 at t 2); a drilled hole nearer than t to a rising wall; 9 of 400 and 17 of 700 random prisms. On cylinders the text is "a curved face is inside-out" (12 of 300 part turns).
- The part may have no hole at all, and the way out is a thinner wall. Main says the same for the counterbore, and for the prisms and part turns where I compared case by case (6 of 400 and 6 of 300). The PR now reads which outline is round the other, and has no answer for "neither"; it does not name this case.

**m2. `Rim(face)` can name the rising walls' end.** `emit_shell.rs`, the arm `(true, ..) => Some(rim.rim)`. DEMONSTRATED in a document, sure of the behaviour, likely of its weight.
- For a pocket's floor the outlines do not cross, `pieces` is empty, and `Rim(floor)` is the end of the walls. It is outside the opened face and faces into the hollow.
- The same recipe with the pocket's sketch moved until it breaks out through a side: `Rim(floor)` is a strip 2 × 0.125 of the opened face, facing the other way, and the walls' end is a `RimPiece`.
- So a selection held across that edit moves to the other kind of face without a word. (I recorded the two states as two documents, and did not run the edit and resolve on one.)
- The PR and `docs/GUIDE.md:1567-1569` say that `Rim` is the part of the opened face. `RoleSeg::Rim`'s own doc still says "The annular rim".

**m3. The names' contents are not gated by the row that covers them.** `lib_g17_shell_node.rs`, `an_opening_beside_a_risen_wall_names_each_of_its_rims_faces`. DEMONSTRATED, sure for this file.
- The row counts segments by kind. With the hollow's edges left out of every `RimPiece`, and separately with `RimCrossing.enters` always true, the names differ from the right ones and all 17 rows of the file stay green.
- I did not run the other naming suites against these two mutants.

**m4. A T or cross read back from STEP does not open at its undersides, and the way out is a dead end.** DEMONSTRATED, sure. Not new.
- One underside: "designate every face of that chart, or none". Both: "do not merge into one region … no way through yet". A T joined from two bars does the same without STEP.
- Main answers alike. The PR's table says that a T opens at one underside and at both, and does not say that this holds only for a T whose two undersides are stored as separate surfaces.

**m5. The opened L and channel cannot be shelled again.** DEMONSTRATED, sure. At 0.2 mm both refuse with `ChartSenseMixed`, "There is no way through yet", because the two kinds of rim face lie on one surface with opposite senses. A pocket shells again. The refusal is true, and the PR does not mention it.

### NOTE

- **n1.** One part turn of 300 (outline (4.0836,0) (25.2954,0) (25.2954,2.9231) (18.2805,2.9231) (18.2805,5.2288) (4.0836,5.2288), turn 3.0908, t 1.459) opens and its mesh fails with `ChordLensUncut`. A part turn of the same kind (turn 2.8536) opens on main too and fails to mesh there alike, so I take it for the mesher's own limit. DEMONSTRATED, likely.
- **n2.** In the first bosses survey, 2 of 400 opened bodies were refused by the STEP import's at-rest gate, though they are valid as built; in a second, 1. The verdict that I read was "how an edge and a face of the body lie against each other is undecided", so a near case at the file's precision. The operand of the one I checked imports. I did not look for the same on main's bodies.
- **n3.** `RimPiece` is already the name of an unrelated enum in `crates/sweep/src/strut.rs`.
- **n4.** `rim_is_inside`'s doc rests on "the whole of that outline lies on one side". That holds only if every crossing was found, so M2's dropped edges void it. BY-INSPECTION, sure.

## The claims

1. **Bodies right against an independent reference: fell, by M1.** Everywhere else it held:
   - random prisms at an inner side, against my own polygon offset: 339 of 400, then 595 of 700 opened, right in volume, 1500-point membership, tier 3, mesh;
   - random unions and cuts of boxes, against a voxel erosion: 1,648, 973, 2,556 and 1,253 opened with a rising wall, none wrong in volume, membership or overlap;
   - part turns: 247 of 250, 283 of 300 and 268 of 300 opened, volumes right;
   - plates with one to three bosses standing across the edge, polygons and discs. My first reference (a union of insets) called 23 of these wrong. It was the reference that was wrong at re-entrant corners. An exact offset of the union's outline agrees with the kernel on all 23, to 2e-6 or better.
2. **No silent wrong body from cutting the outlines: fell, by M1; the spline case by M2.** Held for many crossings, arcs, corners, shared stretches (typed refusal), curved opened faces, a hollow in two loops.
3. **`rim_is_inside`'s one point: held for the wrong guess, fell for its premise.** With the point left unread, pockets with sphere, cone and cylinder floors at t 0.5, 1, 2 all refuse, none hands out a body; the PR's row shows the plane and the cylinder. But one point cannot say that two outlines lie side by side (m1), nor see the pair of M1.
4. **The piece-side rule: held** on every surveyed body. The mutants of it all go red. It asserts, and so panics, when a crossing is lost (M2).
5. **Bodies that opened on main are unchanged: held.** 1,200 openings, same seed on both sides (holed and pocketed blocks, filleted boxes, turned bodies full and part, bulged prisms, cut balls; one or two faces): 596 opened on main and all are identical on head in census, volume, entity keys, rim, inner and retired records. 544 refusals are word for word the same, 58 open newly, 2 refuse in other words. In four more surveys (poly, voxel, part turns, bosses) nothing that opened on main refuses on head; those were compared by outcome only.
6. **Refusals true, ways out real: fell**, by m1 and m4. The floating boss and `OpenFacesDisconnect` are true: my reference also falls into two pieces.
7. **Names: held for names in use, fell for what `Rim` says it is (m2).** The records behind the names are identical in the 596 bodies above. The two roles are appended, with tags 75 and 76, by inspection. I read no stored document made on main.
8. **The body is usable: held, but for m5 and M1's bodies.** L, channel and pocket at 1 and 2 mm: moved 10 m and turned, before or after; cut, met and joined with a box across a rim crossing, volumes adding up; 26, 34 and 32 of their edges round, and the rest refuse with a type.
9. **Read back from STEP: held** for the L, prisms, voxel bodies and plates, as operand and as result, but for m4 and n2.
10. **Every reader takes several faces: held, by inspection.** A search of the crates outside `topo` and the names module found no reader left that takes one.
11. **Mutants: held for the geometry, fell for the names (m3).** Table below.
12. **Cost: held.** Release, median of my timed runs, main then head: box 1.9–2.3 ms and 1.7–2.0; top with a hole 6.4–6.6 and 4.8–9.6 (least 5.0–5.7 and 4.6–4.8); L at its foot's end 2.6–2.7 and 2.2–2.8. The L's inner side takes 3.0–3.4 ms where main refused in 0.6–0.8. The machine was shared, so only a large change would show, and there is none.

### Mutants against `shell_openings_beside_risen_walls` (17 rows)

| mutant | rows red |
|---|---|
| none | 0 |
| one crossing dropped | 10 |
| the two ways out swapped | 10 |
| `enters` reversed | 10 |
| a piece's sense reversed | 10 |
| `of` reversed | 10 |
| cuts on one edge in the wrong order | 1 (`a_channel_opens_at_its_floor`) |
| always inside the opened outline | 5 |
| always inside the hollow's | 4 |
| In and Out exchanged | 6 |
| a hole's side taken as given, never read | 1 (`a_plate_opens_round_the_foot_of_an_arm`) |

## Deviations from what the PR and its row say

- Silent: outlines of different pairs that cross or meet open (M1), against "Outlines that meet at a corner or along an edge without crossing" refuse.
- Silent: an edge on an unread carrier is dropped. The code says it in a doc comment ("check 9's residue"); the PR and the row do not.
- Silent: `Rim` on a pocket's floor (m2), and the narrow opened face (m1).
- Small: "No refusal's wording moved" is about the PR's own survey. In mine 2 of 1,200 refuse with another detail of the same rim refusal.
- Silent: a T or cross stored on one surface does not open (m4), and the L does not shell twice (m5).
- Reported, and as said: the floating boss, two openings that share an edge, more than one hole, the filleted inside corner, the mean radius left in the slit chart.
- Not checked: the PR's own counts (1,856, 1,622, 79 of 142) and its CI figures. My surveys are others.

## Rubric

1. **Idiom and structure: fair.** The cut–glue–splice split is clear and `outline.rs` opens with an account that a reader can check. The record it fills is less so (S2, S3).
2. **Test quality: good on geometry, thin at the edges.** Closed forms at two thicknesses, and every geometric mutant goes red. No row has an opened hole near the outer edge, a spline or spiric edge, or a face narrower than the wall, and the names row only counts.
3. **Doc and comment honesty: fair.** The refusals listed are mostly true, but the residue, `Rim`'s meaning and the meeting outlines are told wrongly or not at all.
4. **Fail-loud: poor at two places.** One wrong body passes in silence, and one unread edge is dropped and not refused.
5. **Scope: good.** The change stays on the rim, names in use are kept, and what it shares with #10930 is laid out.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q8. The ones that matter most are S1, S2 and S5.

**S1 (Q5, sure). A promise in a comment stands where the code should refuse.** `crates/topo/src/validate.rs`, doc of `loop_crossings` (above line 12883): an edge whose carrier is left out "is not read, which is check 9's residue". For check 9 a missed crossing is a missed finding. For the new caller it is a wrong cut list, so the same omission has another meaning, and the signature gives the caller no way to learn of it. The class is a reader written for a check and reused to build: `ring_outer_contact` is used in the same way by `crossings` (`shell/outline.rs:100`).

**S2 (Q1, sure). One idea has two names and a value that means nothing in half its cases.** `RimNaming::around` (`shell.rs:1744`) and `HoleRim::of` (`shell.rs:1834`) both say which outline the region is inside. Both docs add that where the outlines cross the field "is what the shell gives", so it must not be read when `pieces` is filled. `rim`, `ring` and the ring rows depend on that condition too. The type lets every reader forget it, and m2 is what comes of reading `rim.rim` under one name in both cases.

**S3 (Q1, likely). A hole's parts are kept in two places.** Its pieces are on `HoleRim::pieces` (`shell.rs:1867`) and its crossings are pooled with the outer boundary's on `RimNaming::crossings` (`shell.rs:1808`). A reader of one hole's rim has its faces but has to search for its vertices. Nothing beside the fields says why they differ.

**S4 (Q5, sure). An error type wider than its errors, narrowed by prose.** `loop_crossings` (`validate.rs:12883`) returns `Result<Option<Vec<_>>, RingOuterVerdict>`, and its doc says the error is never `Disjoint` or `Contact`. `None` stands for a contact of another sort. So one question's answers are spread over three layers, two of which the compiler believes can say things that they never do.

**S5 (Q6, sure). A hook in the production path for one test.** `RIM_SIDES_UNREAD`, `rim_sides_unread` and `with_rim_sides_unread` (`shell.rs:4894-4919`) are there so that `a_rim_taken_the_wrong_way_round_refuses` can make the kernel guess wrongly, and `rim_is_inside` calls the hook in its own filter. The discipline page's §8 says to change or drop a check that needs a hook the code would not otherwise have. The PR describes the row but not that it needed this. I found the hook useful, and that is not the question the page asks.

**S6 (Q4, sure). Docs left behind by the new meaning.** `RoleSeg::Rim` (`crates/editor-core/src/names/role.rs:1775-1778`) still says "The annular rim a designated chart became … the face the chart's members merged onto". Beside a rising wall it is neither annular nor always the merged face, and for a pocket the merged face is the one that dies. `docs/GUIDE.md:1567-1569` has the fresh wording and is wrong for the pocket too.

**S7 (Q3, sure). A row that counts where it could compare.** `an_opening_beside_a_risen_wall_names_each_of_its_rims_faces` (`lib_g17_shell_node.rs:1003`) promises in its doc that each face is "named for the edges that bound it", and asserts only how many names of each kind there are. m3 shows two wrong namings that pass.

**S8 (Q2, likely). Pairs packed into tuples to keep a signature short.** `(body, designated)` and `(out, hollow)` in `rim_is_inside` (`shell.rs:4869`), and `(host, ways)` in `splice` (`outline.rs:300`). The first two put the operand and the result, bodies of one type, side by side, told apart by a sentence of the doc and by position. The tuple groups what goes together without saying what the group is.

**S9 (Q2, unsure). Times written by hand.** `.config/nextest.toml:4382-4403` adds twenty measured times, and the filter near line 6195 one very long line. The file does this throughout, so the PR follows its idiom. The class is that no gate notices when such a number goes stale.

Q7: I would have compared all pairs of outlines at one place before cutting any, since the rim is a statement about the whole of both regions and not about a boundary at a time. Q8: I had the context, but for #10930's code, which I did not read.

## What I ran

All geometry in release, on head, and on main where a comparison is given. Probes are on this branch: `crates/step-import/examples/r2_probe.rs`, `r2_spline.rs`, `r2_head.rs`, `crates/editor-core/tests/r2_names.rs`, and the mutants' script `crates/step-import/r2_mutants.py` (applied for the mutant runs, reverted after). Two `[[test]]` stanzas in `sweep` and `editor-core` are mine too, for building one file alone.

The first voxel survey on both sides printed a few "BAD" rows (6 on head, 3 on main). My sample points lay on the diagonals of square faces. With the points moved there are none in 6,000 openings a side.

Not run: the crates' own suites, clippy, fmt and the gates, `topo`'s test crate, other ε, the Python binding, a debug build, documents stored by main, one document taken through m2's edit.

Isolation: the build slot's status and `ps` showed me the other reviewer's command lines, so the names of some examples and tests (r1_rims, r1_spec, r1_risen, r1_names) and their paths. A listing of the transcripts' directory showed me the name and size of a second transcript. I opened none of it.

Start 15:39 UTC, end 18:18 UTC, 2026-12-26. Much of it was waiting for the one build slot.
Tokens, from my own transcript, each message id once, up to the writing of this line: input 174, output 121,148, cache write 3,274,654, cache read 17,549,385.
