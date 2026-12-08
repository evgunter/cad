# Design fork: a triangle past a rim's chord folds, and neither lane takes it apart (TESSLANE, fork 11)

Protocol: `ddd201f411f` (`docs/DESIGN-FORK-PROTOCOL.md`).

Rows: `work/tesslane/a-shallow-frustum-walks-into-a-fold.md` (P1), `work/tesslane/a-thin-torus-less-a-box-folds-past-its-rim-chord.md` (P2); owed before `how-few-pieces-a-turn-the-angular-cap-can-allow` moves N (`[ev]` PR 8752, fork 10).

## Draw (2026-12-08T02:17Z)

`od -An -tu1 -N2 /dev/urandom` → **181, 69**.
- First byte 181 ≥ 86 → two designers.
- Second byte 69, odd → Fable is A.

**Mapping: A = Fable 5.2, B = Opus 5.5.** Both dispatched concurrently as background subagents of the orchestrator's session with the identical statement (`...-problem.md`), reading checkout `tesslane-fork8` detached at main `d8a49d378ae`. Fresh agents, not fork 10's designers, who have seen each other's remarks on the cure.

Dispatched 2026-12-08T02:18Z: A = agent a022490e8f0915c44 (Fable 5.2), B = agent aa483df15466452af (Opus 5.5).

## First reports (recorded before any reconciliation; B delivered 2026-12-08T02:25Z, A 02:33Z; files `...-report-A.md`, `...-report-B.md`)

| | A | B |
|---|---|---|
| Answer | Two defects sharing one picture, each fixed at its cause. (1) A lane-placed point that the triangulation joins to a boundary chord it stands past is removed and the face rebuilt (after a fold, in `TrimmedFace::attempt`; never a point added). (2) The frustum's two rims' chords cross, so the chord pass owes the face a boundary that can be triangulated: (a) a cut at the offending point's azimuth (lean, `unsure` against b), (b) one count for both rims of a walked face, (c) refusal only. (3) What neither reaches refuses under its own name ("this face's chords cross at this δ"), not `FoldedTriangle`. | One missing idea, the *lens* of a boundary chord (the sliver between arc and chord), tested up front in two places. (1) The chord pass refines an edge until no boundary point of either face it bounds lies in a lens of its chords (a fixpoint). (2) The lattice lays no node in a lens. The walk is unchanged; the fold cure stays for pole folds; a fold over a boundary chord refuses at once. |
| One line of argument | The face the mesher fills is the one its chords bound, not the one its chart draws; a crossing boundary has no one-way triangulation, and the centre of a fold past a chord is past it too. | The chart counts the lens inside the face and the mesh's boundary puts it outside; neither the rim-chord rule nor the clearance reads the sag, so decide it before the first triangulation, as the clearance was ratified. |
| Confidence | likely (the (a)/(b) choice unsure) | likely (termination of the fixpoint near tangent corners unsure) |
| Framing rejected? | Yes: the frustum is not a lane's missing cure (the boundary crosses itself; the chart arm would refuse it too); the torus cure cannot converge at any budget; the torus node is not an accident of that box. | Yes: the frustum is not a defect of the walk (the boundary alone has winding −1; no lane can mesh it); the torus cure cannot converge by construction; the two refusals are one case (a chord's sag reaches across most of the face). |
| Ratified text challenged? | Extends, does not contradict: `[mesh.sizing]` "The lattice keeps clear of the boundary" (PR 6966) gains a sentence; the rim-chord rule gains the floor of (a) or (b). (b) would change PR 8752's input. | Extends, does not contradict: "Rim chords use the face's grid step" (S29) gains the lens clause; "The lattice keeps clear of the boundary" (PR 6966) gains the lens beside the clearance box. |
| Tokens / tool uses / seconds | 252,057 / 25 / 866 | 188,985 / 20 / 391 |

**Agreement on first reports** (orchestrator's reading, judged on the final state): they agree that the frustum is a matter for the chord pass and not for a lane, that the torus's cure cannot converge, that a fold over a boundary chord should not be handed to the centre cure, and that both README bullets gain a sentence, which is Ev's. They differ on (i) the lattice node: not laid in a lens, decided before the first triangulation (B), or removed after a fold and the face rebuilt (A; B's runner-up is close to it); (ii) the chord-pass rule's shape: refine an edge until no boundary point of either face lies in a lens, over every face (B), against a cut at the offending azimuth or one count for both rims, scoped to walked faces (A); (iii) A adds a refusal of its own name for what neither reaches, B refuses a fold over a boundary chord at once under the existing name. Not agreed: reconciliation opens.

## Round 1 (sent 2026-12-08T02:36Z; B replied 02:37Z, A 02:40Z)

Dispatched: both designers, resumed. Shown: each the other's first report whole, and the same seven questions (`...-round1-questions.md`). Replies: `...-round1-A.md`, `...-round1-B.md`. Tokens in total after the round: A 276,155, B 203,675.

What moved:
- **B moved to A's shape on both rules**: the lane's own point is taken out after a fold and the face triangulated again (the triangulation names the chord, and a face that meshes today is untouched), and the chord pass cuts at the offending point's azimuth instead of refining to a fixpoint. B withdrew the up-front lens test and the halving, and met A on the named refusal and on PR 8752's input (unchanged).
- **A moved** on the name (takes *lens* and B's one-line cause), on `FoldedTriangle`'s doc (it does not promise a rebuild; the promise is in `trimmed.rs`), on the test being the fold read and neither formula, and on the corner-brick row (now open; B moved the other way, to unsure).
- **Still crossed**: (i) what the chord pass's test reads: the face's own boundary points on every face (B) or a triangle the lane will write, so walked faces and the planar ring if measured (A, who computes that a half-tube's opposite rims read past each other's chords at any thickness, a tie at a chord's end); (ii) whether a point taken out is ever offered again (B: never; A: open).

Positions moved and did not meet: round 2.
