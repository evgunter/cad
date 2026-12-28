# PR 11960 (touching loops): the orchestrator's decisions, and the report

Reviewed at 61036aa1f428b8311c6d8d6de2eec37f1da50b58. One MAJOR, five MINOR. The same reviewer reads the delta after the fix pass.

## Decisions

- **M1, TAKEN.** The cure as you sent it at 02:00Z. The style point under it too: the touch is tried once, and the tried body is adopted. An abandoned try leaves on the node what it left open and nothing else (E6: an attempt's verdicts are not the op's).
- **m1, TAKEN.** A lump that touches itself, cut out as a document, is the commonest thing a user does with it. So: whether main has it is RUN and not judged by likeness; the row is P1, unless the cause is a line in this PR's own ground, and then it is cured here. The title sentence and the closed row say what is not named.
- **m2, TAKEN.** The doc sentence is corrected, and a P1 row with *Not yet* stands beside the README's rule: the check at rest lets out a face of two regions where one loop touches itself with a record.
- **m3, TAKEN** (the body).
- **m4, TAKEN for the ring arm.** Of the five others: for each, the row that holds it, by name, or one new row, or the code goes. A line whose fault nothing can show is either not needed or not tested: `stands` never cleared and "records of a divided face not read again" in particular. n3 says why the copies' contacts may not matter (a stored point is a tie); if that is so, say it at the site and drop the choice.
- **m5, TAKEN.** The second half goes; the box row that I asked for on 12-28 at 02:02Z takes its place.
- **n1**: into the body's list of what stays refused. **n2, n4**: nothing.
- **Style, TAKEN**: `faces_at`; the README names the step; the doubled bullet; `overlap`'s refusal used as a value; `link` against `close_strut`'s one-loop arm: one function if the difference is only which loops it admits, else one sentence. "A face divided off" in two places that three readers chain by hand: one method that chains them, asked by all three.
- `along_the_halves`' own classes of vertices at one point: use `Fusions` or `ConeCopies` if they are at hand there, else leave it.
- About a quarter to a half of the reviewer's lumps refuse `SharedVertexCrossings` in their own union, before this step: look for its row, and add the count to it.

## The report

# Review of PR 11960 at 61036aa1f42

**Verdict: NOT-MERGEABLE-AS-IS**, for one MAJOR that is local. The central rule held under every attack that I made: no wrong volume, no face of two regions let out by the step where it ran, and no box certified over members that differ.

"Base" is the merge tree c8734cd6d2f, built beside the head.

## MAJOR

**M1. A connected lump that built on the base now refuses.** DEMONSTRATED, sure.
- **Where:** `divide_at_touches` calls `rest_on_boundary` on the clone (`loop_touch.rs`, `let (mut tried, mut read)`) before it knows whether the touch comes to anything. Its error leaves through `?`, so the whole boolean refuses `EdgeInFace { gap: AtACrossing }`. The module doc says that such a touch "stands with its record".
- **When:** a face's outline touches itself where two of its own corners meet one point inside one edge.
- **Body**, all over z in [1, 2]: `[-3,2]×[1,2]`, `[-3,2]×[-2,-1]`, `[-3,-2]×[-1.5,1.5]`, and two prongs `(-1.5,-1.5),(-0.9,-1.5),(0,1)` and `(0.9,-1.5),(1.5,-1.5),(0,1)`.
- **Result:** in four union orders, the head refuses at the last part.
- **On the base:** all four build and are valid on their own records. So do a far block, a notch, a cut across, and the lump on a plate in both operand orders. Cut from a plate, it refuses there too.
- With one prong, both build.
- **Class:** every refusal of a tentative reading. By inspection, likely:
- `EndOnBoundary`, where two of the face's edges carry the vertex;
- `Unplaced`, or an escalated place on the edge;
- an escalated corner in `overlap`. A band turn stands, but a band corner refuses the operation.
- This contradicts "Nothing that was measured there is lost".

## MINOR

**m1. "Cut out of one" does not build as a document.** DEMONSTRATED, sure.
- `Subtract { from: plate, tool: union(frame, plug) }` refuses `Naming(SharedRim { found: NotAdjacent })` at 1, 2, 3 and 4 touches, as a pocket and through. The bodies build; the names do not. With 0 touches it is named.
- `Subtract` of the frame and then of the plug is named at every count.
- The same lump cut as a closed void refuses the same way. Its body does not need this step, so the gap in naming is probably older than the PR (likely; I did not run documents on the base).
- The PR's document row only stands the parts on a plate. The title sentence of the body, and the closed row, need the exception. I found no tracker row for it.

**m2. A touch left standing is not always caught by the gate.** DEMONSTRATED, sure.
- The module doc says it is left "for the gate to refuse where it is no body".
- With the `(Some(false), Some(true))` ring arm disabled, the one-prong lump on a plate is returned valid, with a floor of two regions and 18 faces. The base does the same.
- So wherever the step declines (a turn in the band, a curved face, no two corners read to overlap), a face of two regions can get out where the loop only touches itself with a record. Two loops that meet are refused.
- The sentence is wrong, and the gap wants a *Not yet* with a row.

**m3. "One face changes that built before" is not so.** DEMONSTRATED, sure. The one-prong lump on a plate built on the base with 18 faces and 3 records. It now has 19 faces and 2 records, in both operand orders. The new answer is right, but the body should list this class: one connected lump that closes on itself.

**m4. Rows that would catch planted faults are missing.** DEMONSTRATED, sure. Each fault below was planted alone and leaves all 5 `sweep` rows green:

| fault | what shows it |
|---|---|
| ring arm of the rule off | my one-prong lump on a plate |
| `is_a_slit` always false | nothing that I drew |
| `keep` inverted | only which copy keeps which edges |
| `stands` never cleared | nothing |
| records of a divided face not read again | nothing |
| a copy takes the contacts of one half, either one | nothing |

- In `ops.rs`, dropping `seam_edges.divided`, the touches in `CameFrom::of`, or those in `divisions_of` changed none of my names documents. I did not run the author's `editor-core` row against these three.
- Red as they should be: `noshared`, `nomovefac`, `firstpair` (sweep rows), and `along_the_halves` off (my names documents).
- The ring arm is the one to pin first, since it decides a face.

**m5. The box row's second half does not test this step.** DEMONSTRATED, sure. `whole.is_none()` is `None` for any refusal or escalation. In my like box, where a corner leaves a side, the union of the lump alone escalates, before the plate is there. So the row passes with the step absent.

## NOTE

- **n1. Curved frames**: refusals not in the body's list. DEMONSTRATED, sure. Where a corner touches a side that is an arc, or the parts have arcs, some refuse `JoinedTouchUnsettled` or `RingHomingAmbiguous`. In the 150 seeds compared, all of these refused on the base too, and many that refused there now build.
- **n2. Claim 4** holds, by argument and on what I built (likely). The vertices are the orbits of the edges once each face's corners are right, so `link` has no freedom to get them wrong. The two copies of a parted vertex share one stored point, which the README counts as a tie.
- A lid put on a leaning lump's cut leaves two vertices at one point with no record between them. The next cuts read it correctly.
- **n3. Claim 6**: I found no body where the copy's contacts matter. A shared stored point is a tie, so a missing vertex-vertex record is not asked for. That may be why the fault is silent (unsure).
- **n4. Claim 5**: I found no false slit. Only arcs that touch tangentially could make one, and those refuse earlier (by inspection, unsure).

## The claims

1. **Volumes and validity: hold.** No wrong volume, no panic, and no face that my own check by position faults. `CensusUndecidable` appeared on lumps whose parts only touch, on curved results of several solids, and on a lump less a plate. With flat parts, no result on, in or through a plate had it. So the filter in `made` is wider than the PR's rows need.
2. **The rule for one cycle: holds** where it runs; m2 is about where it declines.
3. **Which corners: holds.** Shuffled records gave the same faces, records and counts on every flat body tried.
4. See n2.
5. See n4.
6. See n3.
7. **Boxes: hold.** A corner on a side, two corners, and three corners at one point: verdicts, records, faces and vertices are the members' at widths 1e-3 to 1e-7. Three loops at one point of a side stay open over a box, by `ShellWitnessRead::Side` and `SeparatingRead::Apart`, not by this step. Boxes over which a touch begins escalate or refuse, except where the whole box lies well inside the band, and there the members agree.
8. **Cost: acceptable.** One run each, opt 1, on a shared machine:

 | body on a plate | head | base |
 |---|---|---|
 | 200 touches | 21.0 s | 15.4 s, then refuses |
 | 50 touches | 0.63 s | 0.44 s, then refuses |
 | 200, with as many contacts off the floor | 20.9 s | 20.6 s |

 My "contacts" body has floor touches too, joined to its bar through one comb, so it is not the no-touch case that the brief asked for. I did not time that.
9. **Names**: stable as the touch slides by ±0.3 and ±0.01, standing and cut one part at a time. See m1 for the rest.
10. **Tolerances**: the 5 sweep rows and 25 of my seeds are green at 1e-6 and 1.37e-12.

**A correction to the brief:** it says the gate refuses a face whose cycles meet. That holds for two cycles, not for one that touches itself with a record (m2).

## Style

Exercised: Q1 to Q5, Q7, Q8. Q6 only through the "What stays refused" list. The two that matter most are first.

- **Q7, `loop_touch.rs:234`, sure.** Trying `rest_on_boundary` on a clone of the whole body and records, then doing it again on the body, rests on a comment ("key for key"). It copies the body for each vertex-on-edge touch that is read, takes each decision twice, and is where M1 comes from. An abandoned try also leaves its readings on the node, which sits badly with E6's rule on attempts (unsure that E6 covers it).
- **Q1, `faces_at` (`loop_touch.rs:398`), sure.** `Body::faces_of_vertex` already answers this by walking the vertex's fan. This one scans every half-edge of the body, for each record, on every call of `next_touch`.
- **Q1, `link`'s chord arm (`:327`), likely.** `kemr_minting` then `mfkrh_piece_minting` is `close_strut`'s one-loop arm written again, differing in which loops it admits. `link` as a whole is close to a second spelling of `slit::part`.
- **Q1, `ops.rs`, likely.** "A face divided off" now lives in `Parted::divided` and `Touches::divided`, and `name_parted`, `divisions_of` and `CameFrom::of` each chain the two by hand. A fourth reader can forget one.
- **Q1, `along_the_halves` (`:126`), unsure.** It builds its own classes of vertices at one point, though `Fusions` and `ConeCopies` hold them.
- **Q3**: m5, and `found.retain` in `made` (`:89` of the sweep row), which drops `CensusUndecidable` for every result.
- **Q5**: m2's sentence, repeated at the `Err(_)` arm in `comes_to` ("Left as it stands, for the gate").
- **Q7, `overlap`, likely.** It passes a closure that builds `EdgeInFace` only to match that variant and turn it into "no overlap". A refusal is used as a value.
- **Q8, likely.** `crates/topo/README.md` says nothing of the step, though it states the rule that the step serves.
- **Off-target, sure.** The README's bullet "A cut copies a cell that lies on it once…" stands twice (lines 897 and 899), on the base too.

## What I ran, and what I only read

**Ran**, at 1e-9 unless said, each result to `validate_pseudomanifold` and to a volume oracle:
- Lumps drawn as triangles of a random triangulation: tilted poses, sloped floors, plates, lids, pockets, voids, through cuts, then two more cuts. About 280 lumps that built in the reported runs, roughly 150 of them with a drawn touch.
- 330 seeds of curved frames, 150 of them also on the base.
- Hand bodies on both trees: two heights, a clamp, plate edges and corners at the touch, leaning parts, knife edges, voids in a region.
- Boxes, cost, names documents, 14 planted faults.

**Not done:** 1e-6 and 1.37e-12 beyond the above; a frame in a frame, and intersections as an operation under test; the author's `editor-core` and `topo` rows; any whole suite. About a quarter to a half of my drawn lumps refused in their own union (`SharedVertexCrossings`), before this step. I did not check whether that is filed.

**Read only:** `fate::rehome`, `fuse.rs`, the tracker files.

Probes are committed in `/home/user/rv-11960` at 79f6802e29f (`probe/rv11960/`, with `mutants.patch`; `crates/editor-core/tests/rv_names.rs`). Nothing was pushed or posted. I removed my two target directories and the base worktree.
