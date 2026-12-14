# Round 5, for designer A (2026-12-14T20:54Z)

Two things have happened since your answer on M-c and M-d.

**1. M-e and M-f are in: `addendum-5.md` and `addendum-6.md` beside this file.** M-f is the two-rim body, the last term of the strike test you both signed. As the implementer reports it: at r 0.1, c 0.85 the inner face refuses on main, refuses under the signed removal, refuses under the columns hack with removal off, and MESHES under the columns hack with the signed removal on (one removal round, two nodes). At r 0.05 nothing measured meshes it. The hack takes its columns from both rims' points, and the two rims carry 7 and 9 points. Addendum 6 ends with what I have asked the implementer for next.

**2. The other designer's answer on M-c and M-d is below, verbatim.** You agree on the branch M-d selects and on the README text; you differ on which outstanding measurements must come back before the question goes to Ev.

## What I ask of you

One message, at most 120 lines.

(a) Your signed answer did two things with a face whose two rims along one axis are chorded differently: it set the case aside as a separate row, and it named the two-rim body in the strike test. M-f makes those pull apart. What is the final state now: of the rim sentence, of the removal paragraph, and of that face? Say what moved you, and whether the argument you gave before is answered. If the measurement does not yet let you say, name exactly the result that would, among those I have asked for or one I have not.
(b) Read the other designer's list of what blocks. Where it differs from yours, say whether you now hold yours or take theirs, and why.
(c) Your `## For Ev` section again only if (a) changes it; otherwise say "unchanged but for" and give the changed passages.
(d) `## For the orchestrator`, only what is new.

Read no other `analysis/` branch. Name no lane, session or model in anything meant for Ev.

---

## The other designer's answer on M-c and M-d, verbatim

TESSLANE fork 12, designer, on M-c and M-d. (Read addendum-4.md; nothing run.)

**1. M-d against the strike test: it selects STRIKE on everything measured so far.**
- ci set: with columns aligned no torus face takes a removal round, and no face of any kind takes one with or without the hack. Nothing needs it.
- Pole map: removal fires on 30 sphere-face meshings and the map is 39/9 with it off, the same cells. It fires and no outcome needs it. That the hack is torus-only does not weaken this: the test is need, and the map is measured with removal off.
- The cells: all mesh with removal on and off, no round (M-b).
- *Still unmeasured, and named in the test we signed:* the two-rim body (M-f). Until it is in, the branch is "strike, unless M-f shows a face that meshes with removal and refuses without".
- M-c adds two facts for the strike: on today's columns no spelling of removal meshes tube 0.05 above δ 0.2, and every spelling refuses c 0.8, 0.85, 0.95 at δ 0.3. Aligned columns mesh all of those. The any-node spelling is measured identical to W everywhere, so if the branch were keep, its wording costs nothing.

**2. What blocks, strictly.**
- **M-f blocks.** It is the last term of the strike test. One result (meshes with removal, refuses without, columns aligned) flips the branch to keep. I predict it refuses or meshes the same both ways.
- **M-h blocks the sentence's scope, unless the sentence is scoped to the torus now.** Its result picks between "a rim along a chart axis" and "on a torus face". If you would rather not wait, the text below with "On a torus face" at its head is what is measured today and can go to Ev as it is; widening it later is a second, smaller question. I would wait for M-h: it needs the hack extended to the other arms, and Ev should be asked once.
- **Does not block** (none of its results changes the text or the branch; each can follow as a row or a line in the PR body):
  - the corrected predicate over 130 cells (confirms the explanation; the cure is already measured on the cells);
  - M-e third corners (same);
  - M-g tubes 0.09 and 0.095 (strength of an argument M-c already carries at tube 0.05 and δ 0.3);
  - thinner tubes under the hack (a fold there would be in the overhang past the rim's ends: its own row);
  - an overhang over one step (decides what the unit must lay, not the sentence: "keeps its step" is the existing cap);
  - the odd cell on the row's commit (corrects the row's table).

**3.**

## For Ev

**Decision asked: two changes to `[mesh.sizing]`, the second of which strikes a rule you signed on PR 8761 on 2026-12-14.** Both designers recommend both (likely).

**Terms.** A *rim* is a circular edge of a face that runs along one axis of the face's chart. Its *chords* are the straight pieces the mesh draws it with. The *lattice* is the grid of interior points the mesher lays on a face; its *columns* are its lines across the axis the rim runs along. A *fold* is a triangle wound against its face. The *removal* is the rule signed on PR 8761: a lattice node that a fold joins to two boundary points is taken out and the face meshed again.

**What was found.** Built as signed, the removal meshes two of the eight refusing thin-torus cells. All of them have one cause, and it is upstream of any fold: the rim's chord points and the lattice's columns are laid independently, so a column can stand inside a chord's span. On the inner half of a thin torus a node there is past the chord's straight line, and every triangle from that chord to it is a fold. Usually this is a rim cut into one fewer chord than the face has columns (measured: 129 of 130 swept cells refuse exactly when the two counts differ); on a very thin tube a column 3° inside a chord's end is enough (the one other cell, tube 0.02).

**Change 1. Lay the columns through the rim's chord points.** Add to "Rim chords use the face's grid step", after its first paragraph:

> ⟦scope, from the run on cylinder, cone and sphere rims: nothing, or "On a torus face,"⟧ A rim and the lattice divide the axis the rim runs along as one: the lattice lays a line through each chord point of such a rim, and keeps its step past the rim's ends. Today's means: a face's columns are read from its rims' chord points. With a column at each chord's end, no node stands under a chord's middle, where a triangle on that chord can be wound against the face.

Measured with the columns laid this way (a probe, not the final code):
- every refusing cell meshes: tube 0.1 at seven box positions, tube 0.05 at two, tube 0.02 at one, each at five tolerances from unbounded down to 0.1, with no fold, no removal and no correction round on any face;
- over the mesh crate's ci set, one test's torus face changes (still meshes, 46 → 52 and 48 → 60 triangles) and every count and digest pin passes;
- ⟦other surface kinds with a rim along an axis: outcomes changed⟧.

**Change 2. Strike the removal** (the second paragraph of "The lattice keeps clear of the boundary", and its code). This undoes a rule you approved a few hours ago, so plainly: the measurements show it cures nothing that Change 1 does not cure better, and nothing else needs it.
- *The thin torus, which it was signed for.* With columns aligned no torus face ever reaches a removal. On today's columns it meshes two of eight cells; widened to every lattice node of a fold it meshes six, by deleting up to 32 of a face's nodes; no wording of it meshes tube 0.05 at a coarse tolerance, and at tolerance 0.3 every wording refuses three of the cells. Change 1 meshes all of these.
- *The sphere faces near a pole, where it also fires.* It runs on 30 face meshings of the 48-cell pole map and the map's outcome is the same with it off: 39 mesh and pass their geometry check, 9 refuse, the same cells. The older cure (a point at the fold's centre) mends those folds as it did before PR 8761.
- *Everything else.* Over the ci set it never fires.
- ⟦a torus whose two rims are chorded at different points, columns aligned, removal on and off: outcome⟧. If that body meshes only with the removal, the removal stays, worded for every lattice node of a fold (its own reason, "the lattice node is the one corner the lane can give up", covers them all; measured to cost nothing against the signed wording).

After the strike every fold keeps the centre cure and its typed refusal, as before PR 8761. The other addition of PR 8761 (a chord cut where a boundary point stands in a chord's lens, on plane, cylinder and cone faces) is untouched.

**Left possible, each a tracker row and not part of this decision:** a face whose two rims along one axis are chorded at different points ⟦outcome, as above⟧; very thin tubes (under 0.02 of the ring) and a face that runs more than one lattice step past its rim's ends, both being measured.

**Confidence.** That Change 1 cures the row: sure on the cells measured. That it costs nothing on the ci set: sure (measured). The cause as stated: likely (measured in its count form; the general form computed on the one odd cell). Strike over keep: likely, ⟦sure if the two-rim body agrees⟧. Both changes are reversible. The text being changed is agent-written and was approved by you on PR 8761 ("this plan sounds good").

## For the orchestrator

**What the unit must do that the hack does not.**
- Read the rim's chord points from the edge's chords (through its pcurve on the face), not by `v == v0 or v1`: the lane saw one rim "one point fewer" from an end vertex a rounding off the row.
- No "deduplicated at 1e-9": `[mesh.sizing]` says nothing asks whether two points are the same. Where two rims run along one axis, one rule picks whose points the columns are (and the row for M-f says what becomes of the other rim).
- Lay columns past the rim's ends at the face's step, to the window's ends; the hack lays none there.
- Say what `nu` and the node's step mean once columns are a list: the hack feeds the metric `cols + 1` and the clearance box "the smallest column gap". Each needs a stated meaning (the clearance box is "of its own step each way", which for an uneven list is the gap on each side).
- Compose with `repeat_columns`' pole guard, which today searches a count, not a list.
- Every arm M-h shows clean, not the torus alone, or the scope clause.
- If the strike is taken: remove `Candidates::take_out`, the barred places, `MAX_REMOVAL_ROUNDS`, `correction::point`'s barred-side skip and the docs the lane added; re-bless `every_lane_reads_the_pieces_of_its_split`'s counts.

**Rows.**
- The torus row: its cure becomes the column change; its table gains r 0.02, c 0.95 (refuses on main), and the "r 0.02: none" line is corrected once the old-commit run says whether it was misread; pin all ten cells meshing with no round, and the corrected inequality as the "Why".
- New: two rims chorded differently (M-f's body and outcome).
- New: the boolean panics at r 0.1, c 0.9 and r 0.05, c 0.95 ("no face to read"); not a mesh matter, unread by anyone, and it should not ride on this fork.
- No row yet for a correction point past a chord: with columns aligned it was not reached at any δ on the cells.

**Not asked but worth one line in the PR body:** the 9 pole-map refusals are untouched by all of this (same cells under every variant).
