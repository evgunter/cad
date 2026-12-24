**Designer A, round 3: what a selection means**

I hold on `⊔`, move on the drafted body and on families, and correct a round 2 error about the guard. All runs asked for are done, including the coordinator's four extra cases.

## What I ran

Main at `ddbcec5b843`, in my worktree `/home/user/lanes/whatsel-a`. The probe is `crates/editor-core/tests/probe_origin_names.rs`; output is in `probe_origin_names_round3.out`. It evaluates with today's code, then rewrites every name. "Shared" means one name on two entities.

**Corpus: 35 documents, 18,038 rows, 12,813 of which carry a `From` today**

| Rewrite | Shared | Rows still with a `From` |
|---|---|---|
| All reads dropped, no copy mark | 1,494 | 0 |
| Only `⊔` keeps its read, no copy mark | 1,480 | 879 |
| Copy marks, all reads dropped | **0** | 0 |
| **Copy marks, and `⊔` keeps its read** | **0** | 879 |

So if `⊔` alone keeps its read, 11,934 rows lose their wrappers. The corpus cannot decide point 1, because it has no `⊔` of two bodies that share a maker.

**Resolution.** For every face and edge name in a gather's member (cut, ∪, ∩, `⊔`), I checked whether its rewritten form is a row of the result:
- All 5,921 names that hold today resolve to exactly one row. None is lost, and 8 more resolve.
- 78 are there only inside a `Merged`. None of those holds today either.
- One read by index was skipped.

**Names with no mark inferred.** One kind only: a `Member` name read at the family placement that minted it (10,520 hits summed over all passes). It already carries that placement's node, so nothing is missing.

**Built cases, with copy marks**

| Case | Shared if `⊔` drops its read | Shared if `⊔` keeps it |
|---|---|---|
| Part whose ids equal its host's: ∪, `⊔`, cut, two cuts, cut of the instance | 0 | 0 |
| Row less a member and similar, 6 shapes at 2 pitches | 0 | 0 |
| Two cuts of one plate under `⊔`, 6 pairs | 4 to 26 | 0 |
| Split halves, `⊔` in place | 9 | 0 |
| Split halves, ∪ | 0 | 0 |
| One half's section rim chamfered, ∪ | 4 | 4 |
| The same, `⊔` | 5 | 0 |
| Body and its drafted self, `⊔` | 26 | 0 |
| The same, ∪ or ∩, neutral plane mid-height | 4 | 4 |
| Body − its drafted self | 12 | 12 |

"A family less one member" as a spelling (`…xs less xs[k]`) is marked *Not yet* in DM4, so I ran `row[0], row[2]` and cuts by members instead.

## 1. Assemble: hold

**Serve it.** Cutting one blank into a lid and a base, or splitting a part and assembling the halves, is ordinary work. Main names both pieces today.

- **Nothing in the body can replace the mark.** For two plates with different pockets, the four outer walls have identical neighbours on both pieces (run). Only "which member" separates them.
- **It has to be in the name, not beside it.** `(p ⊔ q) − t` is one body with one table, so names must stay distinct after the assembly.
- **The key is an id minted when the member is listed.** Re-pointing a member, or inserting an operation before the assembly, then leaves the names alone. Listing a member anew mints a new id, and its selections fail loudly.
- `VarDef::Pick` names pieces by read, so it should use the same id.

This changes DM4's "the key is the read", at `⊔` only.

## 2. A drafted body: I drop the rim, and do not adopt "made by the draft"

**The rim fails.** In body − drafted body with the neutral plane at the base, all four wall pairs have identical neighbours (run).

**B's rule separates every case I ran (0 shared), but it costs too much.** An author who painted a wall, or filleted its edge, and then drafts it by 2° still means that wall. Ending those selections contradicts DR5 ("a drafted face is a survivor"). It also sits badly with Ev's answers on trimmed faces and shortened edges.

**Third answer:** the draft passes names on. Where one body holds both the drafted and the undrafted face, both take a qualifier: as drafted by node `d`, or not. The bare name then refuses and offers both, as a divided face does (likely; not built). The document-only walks use the same qualifier to know which plane is meant.

## 3. A family's member: DM3 already says it

DM3 says names carry `Member` "where the family is read whole, **or where an operation carries an entity on from a member**". Main does this: a cut of `row[0]` names its faces with `Member{k:0}` (run). So a cut by `xs[0]` and then by `xs[1]` does not collide.

- **No change to DM3.** Unit 3 must still write `Member` where an operation reads a member.
- **B's "always, also alone" cannot be stored inside a binder.** There the index is `k`, not a value.
- **Coordinator's case 4:** an edge filleted on `row[0]` by its source's name builds. The same name on a cut of `row[0]` refuses (run). It is loud, hits only direct readers, and is what main does today.

## 4. Sheets left apart: do not ship the tie

Main tells them apart, so a tie would be a regression. The rim rule comes in the same unit that drops the read. Rims differed for every pair of sheets left apart (run). What the rim cannot tell still ties loudly.

Two more rules belong in that unit:
- **A split's made cells say which half.** Otherwise the chamfered half gives four shared names. This reverses the code comment "no split role says which half".
- **A set holding one face and pieces of that same face is that face.** Otherwise it reads as grown though nothing grew. This is B's divided-plate row. It occurs 4 times in the corpus and up to 24 times in a built case.

## 5. The guard in PR 10510: not as written

**I was wrong in round 2 that the gap hits only direct readers.** The wrapper's own `node` is the operation that first read the instance (run: `node: 91` is the first cut). An operation inserted between the instance and its first reader becomes the first reader. So *every* later name on that part changes, which is what the PR sets out to prevent.

- **First unit:** same wrapper, but its `node` is the instance's. Later names then hold, and only a selection sited directly on the instance fails, loudly.
- **Second unit:** the mark goes on at the copy itself, which closes that too. It changes `ASSEMBLY.md`'s "A copy keeps its source's names", so it waits for point 6.

If Ev answers point 6 before the build starts, put the mark at the instance straight away.

## 6. The question to Ev

> A name says what made a face or edge, and which copy or which piece of an assembly it is on. It never says which operations it passed through, so an edit that leaves a face alone leaves its name alone. Should unions, intersections, assemblies and a cut's tools follow this too?

Recommended: yes. On no, PR 10510 still stands alone, and an inserted boss goes on renaming what follows it.

## Limits

- The probe rewrites finished names. It does not show that the emitters can mint them, nor that the coincidence and mate walks can answer without the read.
- Resolution was not checked for members read by index in my built cases.
- The draft qualifier, the split-half mark and the self-merge rule are proposals and were not run. The rim was only compared, not minted as a qualifier.

**State left:** nothing pushed or commented. The worktree holds the probe, a changed `tests/all.rs` and both rounds' output, all uncommitted. Build files are removed.
