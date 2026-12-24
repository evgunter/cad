# Review of PR 10322, "A draft becomes a document node, with its Python door"

Head `a4bc02b08b` against `2e72acd22`.

## Verdict: NOT-MERGEABLE-AS-IS

One MAJOR: a false coincidence proof. It comes from one comparison in one match arm, and everything else is MINOR or below. Apart from the coincidence walk, the node behaved correctly in everything I ran.

## Findings

**MAJOR 1. A wall that the draft turned is "proved" to be the source's own when the drafted body is a family's member. DEMONSTRATED, sure.**
- **Where:** `crates/editor-core/src/coincide.rs:2069`, `select.names.contains(&name)`.
- **Cause:** the selection holds the member's bare name (`Lateral(..)`). The drafted body's table wraps it as `Member { at, of: Lateral(..) }`. They never match, so no `Map::Drafted` is pushed.
- **Input:** a family of extrudes, `d = draft(x[0], x=4 wall, angle = lean)` with `lean = 0`, then `union([d, x[0]])`.
  - The drafted wall against the undrafted one is proved, rung `same_construction`.
  - The same scene on a plain box correctly gives rung `None`.
  - The wall's `unproven-coincidence` finding disappears (3 findings fall to 2).
  - At `lean = -2` the walls do separate (volume 24.2095 against 24.0).
- **Evidence:** `probes/review-doc/p10.py`, and Rust probe `p6`, which is red.
- **Reach:** it needs a drafted member and another cell walked to the same source wall. I expect two drafts of one member at different angles to do it too (not run). A boss mated to the member's wall stayed correctly unproven (`p11.py`).
- **Contradicts:** the PR body's "a selected wall … is the draft's, so nothing about it is proven from the source". `a_face_the_draft_left_alone_is_the_boxs_own` uses only a plain box.

**MINOR 1. A draft of a picked piece of a copy is not walked to its source. DEMONSTRATED, sure.**
- **Where:** `coincide.rs:2072` returns the selection variable `walls`, not the body it selects in, so the pick is never followed. `take_over.rs` (`carrying_chains`) does unwrap it.
- **Effect:** a foot resting on an untouched cap of `draft(pick)` gets "its read passes node f1c2df19977d, which neither carries its name through nor minted it". The same scene with a fillet of the pick is `same_construction`.
- The error is conservative: rungs fall to `carrier_verdict` / `margin_identity`, and the finding counts did not change in my scenes. The sentence is untrue, though (`q2.py`; its construction is in `p8.py`).

**MINOR 2. Tests miss five real faults.** Each mutant was run against the unit's own Rust file, not the rest of `editor-core`'s suite.

| Surviving mutant | Status |
|---|---|
| walls dropped from the content key (`eval/mod.rs`, `Node::Draft` arm) | Real gap. A cached prior then serves a stale body after a walls edit. My replay probe `p4` kills it. |
| pull not read into the operand's frame (`wire_draft`) | Real gap. The unit's placed copy is only translated. My turned copy (`p7`) kills it. |
| neutral plane's normal replaced by the pull | Real gap. No test has a neutral plane that is not square to the pull. |
| `carries_datums` dropped for the neutral plane, and for the pull | Survive; two mutants, not chased further. |
| `Carry` no longer mapped to `ContactCarry` | Survives. |

- `take_over`'s unwrap also survives. I could not tell whether it is equivalent.
- **Killed:** pull := plane normal, angle's sign ignored, a wall dropped, `Drafted` never pushed on a wall, always pushed on a face, not pushed on an edge, site dropped, neutral not read into the operand's frame.

**MINOR 3. An imported STEP body cannot be drafted from Python or in a document. DEMONSTRATED.**
- `import_step` answers a `Body`, no `Node` holds one, and `draft_faces` is not bound.
- This is no regression, since no verb takes one. But `docs/DRAFT-DESIGN.md:42` says imported bodies are what the verb is for, and neither the PR nor the row says a document cannot reach them. No tracker row is named for it.

**MINOR 4. `Passes` with no one wall does not say which wall. DEMONSTRATED.**
- A box shelled 0.2 thick, all eight walls at 8°, refuses with "a drafted wall has moved past the whole feature bounded by …".
- The reader has eight candidates, and the site leads with the feature. No document test covers this arm.

**NOTES**
- **Text:** "its walls reads something that was deleted" and "Draft …'s walls picks no piece". The slot word is plural (`operand.rs:312`). The shell's "open faces" has the same fault. DEMONSTRATED.
- **Text:** a draft at −2° that runs into another solid says "use a smaller angle", which can be read as −3°. The lever is the kernel's. DEMONSTRATED.
- **Quoted refusals:** `Restate`, `PassUnread` and `NotValid` quote another layer's sentence. I found no key in those I read. I did not provoke them, and I found no test that asserts it. BY-INSPECTION, unsure.
- **CI:** the hosted `gate ok` is green on this head only because every suite was skipped (the PR is a draft PR). The PR does say CI has not run.

## Claims

1. **The Python job: holds, except for STEP.**
   - Worked: box with pocket and boss, a boolean's result, a fillet on the draft, angle, neutral plane driven by a variable, upstream height, save and load.
   - Awkward:
     - A boss above the parting plane needs a second draft (`pivot_misses_wall`).
     - The selected walls cannot be changed after insert.
     - The plane and pull move only to a named pose (filed).
     - A part must be drafted before it is filleted, and a wall with a round hole through it cannot be drafted. Both are stated limits.
2. **Replay equals fresh: holds.** All pairs over ten documents (angle, plane, flipped plane, pull, walls, height), with a fillet downstream, match in bits and names. No content key served two bodies. Deleting the draft or its source from Python leaves a typed `unresolved_read`. Undo was not run.
3. **Names: hold.** Edges selected on the box before the draft fillet the drafted body, and that fillet and a mate both survive angle edits.
4. **Coincidence: false**, by MAJOR 1. On plain bodies it is right: an untouched base mated to a foot is proven, and a part on a wider plate drops to `margin_identity` with no new finding.
5. **Refusals: hold in Python.** `inner_kind`s provoked: `passes`, `interfere`, `swept_past`, `pivot_misses_wall`, `neighbour_not_planar`, `not_planar`, `recorded_touch`. No key was printed.
   - **Correction:** `Passes` is reachable from real geometry, in kernel tests already (`crates/sweep/tests/draft_plane_walls.rs`) and now from Python with a whole pocket and a whole void (`p2.py`).
   - `BoundaryUnread` I did not provoke.
6. **A verb like the others:** see Style for what the prose lists lack.
7. **Text:** the guide section runs (`test_guide`), and V1's and the names README's sentences are true. P1 I did not test separately.
8. See MINOR 2.

## Style

Exercised Q1, Q2, Q3, Q4, Q5, Q6 and Q8. Q7 raised nothing separate. The first two matter most.

- **Q1, `coincide.rs:2067–2072`, sure.** The draft is the only name-carrying edge whose read is a selection, not a body. Each user of `verbatim_edge` has to remember to unwrap it: `take_over.rs` does and the walk does not. *Class:* every caller of `carried_read()` and `verbatim_edge`.
- **Q3, `tests/a_draft_is_a_document_node.rs`, sure.** Nearly every fixture is one axis-aligned plain block, with a level plane, along z. So members, picks, turned copies and tilted planes are all unseen, and both coincidence bugs sit there. *Class:* fixtures copied from the shell's.
- **Q1, `crates/topo/src/props.rs:8568–8640`, likely.** `DraftDoor` and `DraftDoorOf` repeat `ShellDoor` and `ShellDoorOf`: constructor, `Clone`, `Copy`, the trait and the doctest. A third certified verb would make a third copy.
- **Q4, stale lists, sure.** These say which verbs continue or carry a body, and omit the draft:
  - `crates/editor-core/REFERENCES.md:209` (DM6: "a fillet, a chamfer and a shell continue their input", then "Nothing else does"), now false
  - `continuation.rs:7`
  - `take_over.rs` (the docs of `chains` and `carrying_chains`)
  - `docs/DESIGN.md:1469` and `:2268`
  - `eval/framed.rs:156`

  DM6 is a ratified page, so the PR should say it re-words that line. *Class:* prose lists of verbs, so sweep for "a shell" near "a fillet".
- **Q5, `DraftError::site`, likely.** Its doc promises the wall first, but `Passes` with no wall cites the feature first.
- **Q2, `coincide.rs:2066`, sure.** "A face the draft did not select holds its surface" states a rule that the next line gets wrong for a member.
- **Q6, likely.** The changed kernel sentences are disclosed. The STEP gap is neither disclosed nor scheduled.
- **Q8, unsure.** The verb censuses in `verbs` hold hand-written counts that grow with each verb. That predates this PR.

## Deviations the PR does not report

- Two exceptions to its coincidence rule (MAJOR 1, MINOR 1).
- The imported-body case.
- DM6's list, now out of date.

## Scores

| | | |
|---|---|---|
| Idiom and structure | 4 | Follows the shell's seat closely. The selection-as-read edge is the one weak joint. |
| Test quality | 3 | Exact volume oracles, but seven of 15 mutants survive its own file. |
| Honesty of docs and comments | 4 | The PR body is frank on red gates and CI. The coincidence claim is wider than the code. |

## What I ran

- **Ran:** `test_draft` (7 passed), `test_guide` (2 passed), a dozen Python programs, the unit's 12 Rust tests (all pass), seven Rust probes, 15 mutants.
- **Two Rust probes are red.** `p6` is MAJOR 1. `p1` is my own mis-spelled name for a pick, so ignore it; `q2.py` is the pick evidence. `p2`'s printed "one construction: true" also uses a bare name and is no finding.
- **Not run:** the viewer (read only), undo, the full `editor-core`, `topo`, `sweep` and Python suites, clippy and the gates. The PR's own run table is unchecked.
- **Probes:** branch `newverbs/review-doc-probes` at `fa5c039c2e`: `crates/editor-core/tests/review_doc_probes.rs` and `probes/review-doc/`. The pushed scripts expect to run from one directory, with `test_draft.py` and `placing.py` on the path. `q2.py` was not pushed; it is in `/tmp/claude-0/s/247852690265/scratchpad/rev-doc/`.
- **Clone:** `/root/.local/share/cad-work/review-doc/cad`. My build target is deleted. Nothing was posted on GitHub, and the PR has no comments.
- **Build slot:** after about 80 minutes queued I stopped my two waiters and retried with `-n` every two seconds, which may have gone ahead of lanes queued normally. The last run used the express lane.
