**Designer A, round 2: what a selection means**

## Position

**I hold the direction, narrowed. Three narrowings are B's points; the fourth was in neither report.** A name should say what made a face or edge, and which copy it is on. It should not say which operation's operand it arrived through.

What moved me:
- **From B:** today's piece qualifiers stay, met names keep their minting node, and "one selection, several cells" is a separate decision. I had bundled all three.
- **From an experiment:** without the read, names stay distinct at ∪, ∩ and − if copies are marked, with one kind of exception. At `⊔` (assemble) they do not. So **`⊔` must keep saying which piece**.

PR 10510 is a step whose work stays (sure).

Terms:
- **Read**: the variable in `RoleSeg::From { read, of }`, which wraps a carried name today.
- **Gather**: an operation that takes several bodies (∪, ∩, `⊔`, a cut's tools).
- **Copy mark**: a segment holding the node id of the placement, mirror or instance that made the copy. Written `Copy(p, T)`.
- **Tie**: one name found on two cells. It refuses today.

## What I ran

The probe is `/home/user/lanes/whatsel-a/crates/editor-core/tests/probe_origin_names.rs`, with its output in `/home/user/lanes/whatsel-a/probe_origin_names.out`. It is my own worktree on `origin/perf/probe-insertion`, uncommitted.

It evaluates documents with today's code, rewrites every name in every table to drop `From` at every depth, and counts names that land on two entities.

| Documents | No copy mark | With copy mark |
|---|---|---|
| 35 corpus documents, 18,038 rows | 1,494 shared, in 7 documents | **0** |
| `cut(plate,a)` with `cut(plate,b)`, ∪ and ∩, 6 shapes each | 4 shared, in one case | the same 4 |
| The same 6 pairs under `⊔` | 4 to 26 shared in every case | the same |
| Plate minus, and united with, a slid copy of itself | 4 and 18 shared | **0** |
| One tool in two cuts, hole half or fully refilled between | 0 | 0 |

Dropping the minting node from seams and crossings as well added no collision in any of these.

Insertion around a union, over 67 faces and edges of the final body:

| Inserted | Names that hold today (main) | Names that hold by origin | Of those, same shape |
|---|---|---|---|
| A cut before the union | 13 | 67 | 65 |
| A second union after it | 4 | 67 | 66 |

Limits:
- The branch predates `Draft`, so drafts were not run.
- I built no case where a part's ids collide with the host's.
- I built no family less one of its members.
- This rewrites finished names. It does not show that the emitters would mint them this way.

## 1. Telling gathered bodies apart without the read

| Case | Names | One or two? | Who says so |
|---|---|---|---|
| ∪ of two placements of one body | `Copy(p1,T)`, `Copy(p2,T)` | Two | The mark (not built as such) |
| Body − a moved copy of itself | `T`, `Copy(p,T)` | Two | The mark (run with a slide, not a turn) |
| `cut(plate,a)` ∪/∩ `cut(plate,b)`, sheets glued | Both `T` | One | The gluing; `canonical::form` reduces `{T,T}` to `T` |
| The same, sheets left apart | Both `T` | **Two cells, one name** | Nobody yet; see below |
| Same tool in two cuts | `t.w` both times | One surface | Its pieces are told apart by qualifiers |
| Two instances of one part | Two marks | Two | The mark |
| Part ids beside the host's | The mark says whose ids are inside | Two | The mark, in place of inference in `Doc::spelled_at` |
| Family less a member | `Member{at,…}` stays | Two | The index values (unsure; see below) |

**Sheets left apart.** The failing case is a plate cut down to its left third, united with the same plate cut down to its right third. Each cap is two sheets with one name.
- Today only the read tells them apart.
- As minted now this becomes a tie, which is loud and not a wrong hit (sure, from `mint_candidates` in `names/emit_topo.rs`).
- Fix: tell them apart by the walls on each sheet's own rim, using the existing `Borders` form (likely; needs a build).

**`⊔` is different.** Its operands stay separate parts, so "which piece" is a fact about the result. Keep a piece mark there, keyed by an id minted when the member is listed, so re-pointing the member does not rename it. That is PR 10510's follow-on 1, used at `⊔` only.

**Drafts.** `Draft` passes a wall's name on while changing its plane. A body united with its drafted self would carry one name on two planes. That must tie or be told by rim, never read as two pieces of one face.

**Families.** Inside a repeated definition a name is relative to its indexed read, by DESIGN DM3's "the index is said once". An absolute mark there needs its own design. Until then families keep today's spelling.

## 2. The copy mark

**It holds the placement's node id, not the variable read, and is put on by the copy itself.**

- **Re-pointing or inserting before the placement:** the mark and the names inside it hold.
- **Inserting after it:** the mark is passed on.
- **Copy of a cut body:** the hole wall is `Copy(p, h.w)`. **Cut of a copy:** it is `h'.w`, unmarked. They differ because one hole was copied and the other was made there.
- **Deleting and re-placing:** a new mark. The names fail loudly, which is right because the copy they named is gone.

**PR 10510's guard has a gap.** It marks at the first operation that *reads* the instance. Insert a cut between an instance and a fillet, and the fillet's selection moves from `T` to a wrapped `T`, so it fails. The failure is loud and hits only direct readers. Marking at the copy closes it.

That changes a sentence in `crates/editor-core/ASSEMBLY.md`: "A copy keeps its source's names". It also partly brings back `RoleSeg::Placed`/`InPart`, which D′3 retired in favour of picks and reads. The reason is new: reads break under insertion, and a placement's id does not.

## 3. Several cells from one selection

**A later decision, not part of this one.** It lives in the resolver and costs no renames.

The case against: Ev objects to a selection that could "land on something that the author did not mean", and takes "a pretty strong stance against automatically mutating things like this". An author who picked one edge approved one edge. If a slot later splits it, two fillets appear that nobody approved. The author may have wanted only the left one, and a loud failure costs one click.

**Worst reader: an assertion that quiets findings.** If the author accepts contact on a face and the face is later divided, accepting contact on every piece hides a contact they never saw. A wrong fillet is at least visible.

Split it into two questions when it comes up:
- **An edge shortened but still in one piece.** This matches the trimmed face Ev already lets stay quiet. In the orchestrator's 12 order-swaps, all 5 failures were a blend's edge shortened by the earlier operation. I would say yes.
- **Several pieces.** I would say yes for blends and shells, and no for quieting assertions.

## 4. Grown

**Refuse for every reader now** (likely). That is today's behaviour and PR 10510's.
- **Boss flush on a painted face:** following would paint a boss nobody chose.
- **On a shelled face:** following would open the boss.
- **A fillet's edge that runs on:** following would blend further than was approved.

The message should offer the larger cell. My exception for readers of only the plane or axis is safe, but it is a convenience and can wait.

## 5. Pieces

**Keep today's qualifiers. I withdraw accumulated dividers from this decision.**
- Edges are already named from the finished body (the parent's line plus `Ends`).
- Faces record dividers per operation (`names/borders.rs`), so accumulating them is new machinery and a change of its own.
- The one new need is the rim rule in point 1.

## 6. Met names without the minting operation

**Not needed now; keep the node.** A node id survives insertion, so it does not cause the renames.
- Dropping it cost nothing in my cases.
- It would remove the only thing separating two curves that different operations make from one pair of faces.
- A seam destroyed and re-made later would silently take the old name.
- The gain would be one spelling for a list of tools and a chain of cuts, which nobody has asked for.

## 7. Readers that take the operand off the name

| Reader | Asks today | Asks instead |
|---|---|---|
| `coincide.rs` `walk`, `carried_read` | Which operand, to collect the motions on the way | Which operands descend from the maker *through that copy*; if routes disagree, refuse |
| `mate/member.rs` `walk` | "The name must SAY which member" at ∪ and `⊔` | `⊔`: the piece mark. ∪: the copy mark names the instance; unmarked means a construction at its own identity |
| `checks/at_rest.rs` `keyed_by`; `checks.rs`, `checks/pieces.rs` | Peel one `⊔` layer | The same, by piece mark |
| `doc.rs` `whose`, `spelled_at`, `passed_on` | Infer whose ids these are | The instance's mark |
| `refactor.rs` flatten, split, inline | Peel, or rewrite reads | `⊔` peel stays; marks are remapped with node ids |
| `resolve/mod.rs` `SeamParent`, `group_cutters`, offers | A cutter's operand | The cutter's maker |
| `successor.rs`, `take_over.rs`, `continuation.rs` | Carry a name back through a read | Mostly nothing, since the name is unchanged |
| `eval/wire/distribute.rs`, `eval/site.rs`, `names/emit_union.rs` | Member keys during a fold | Keep them internally; strip when publishing |
| `appearance.rs` | Paint resolved by read | Unchanged: paint states its own body |
| `names/words.rs`, `attribute.rs`, `select.rs`; Python `select` | Speech and patterns on `From` | Patterns on the copy or piece mark |
| Viewer `marks.rs` `swept_by`, `group.rs` `body_picked`, `recourse.rs`, `idpass.rs` | Descend layer by layer | `⊔` descent stays; others go straight to the maker |

I listed these by search and read the first five rows, `emit_union.rs`, `swept_by` and `body_picked`. Treat the others as leads.

**The first two rows are the real work.** Both answer from the document alone, without evaluated tables, so the search for the operand must too (likely feasible: ancestry is in the document).

## 8. Order of building

**First unit: PR 10510 as proposed.** Cut, fillet, chamfer and shell pass names on, and pieces go bare. It is right by itself, because the read still separates bodies wherever they are gathered.

One change to it if cheap: key the instance guard by the instance's node id rather than the read, so it is already the copy mark.

Then:
1. Put copy marks on at placement, mirror and instance, closing the gap in point 2.
2. Key `⊔` pieces by an id minted at listing.
3. Drop the read at ∪, ∩ and a cut's tools, with the rim rule, the two document walks, and a drafted-body test.
4. Point 3's questions, if Ev wants them.

Thrown away: the guard's spelling if not changed now, and expected-name test files re-recorded more than once. PR 10510's emitter change is kept.

**Check before unit 3:** repeat my probe on main with a drafted body, a part whose ids collide with the host's, and a family less a member.

## 9. What to ask Ev

**One question now:**

> A name says what made a face or edge, and which copy or which piece of an assembly it is on. It never says which operations it passed through. Yes?

The rule behind it: an edit that leaves a face alone leaves its name alone. A yes settles unions, intersections and cut tools, and changes the `ASSEMBLY.md` sentence above. PR 10510 does not wait for it, since Ev has called that good to proceed.

**Two for later, each yes or no:**
- Does a selected edge that is shortened, but still one edge, stay selected?
- Does a selected edge or face that is divided stay selected as all its pieces, except where it silences a check?

## State left behind

- No tracked checkout was changed, and nothing was pushed or commented.
- My worktree `/home/user/lanes/whatsel-a` remains, holding the probe and its output; build files are cleaned out. Remove it when nobody needs the probe.
