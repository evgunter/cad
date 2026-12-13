## For Ev

**Recommendation (likely).** Compare a node's two records once, in one function, and have the drive, the resolver and the parity test each read the part their question needs. The certificate stays as E6 has it: decisions compared exactly, marks not compared.

Terms:
- A *choice* is a decision whose other sign can change what the node builds.
- A *check* is asked of what was built and can only make the node refuse.
- A *mark* records which candidates a pruning query handed on, or how an unlogged shortcut test answered.
- A *parting* is a difference that is not one decision answered with the other sign.

**The comparison**, over one record per node (a failed node keeps what it recorded before failing):
- **Branch**: the first difference along the choices and their marks. It is agreement, a choice answered with the other sign, or a parting.
- **Checks**: the first difference along the checks and their marks, over the stretch before the branch's first difference (the whole record where the branch agrees). It has the same type and the same rule as the branch: read to the first difference and no further.
- **Standings**: each run's outcome for the node.

**Why the checks stop at their first difference.** A check cannot change what is built, but it can change which checks follow. The side reader is the plainest case. It aims rays at one face after another, all recorded as checks. A ray that grazes or meets a corner is set aside and the next face is tried; a ray that reads stops the ladder. If one ray reads in one run and is set aside in the other, the checks that follow are about another face's ray in one run and absent or different in the other, recorded under the same predicate names. Read past the first difference, that shift looks like more turned checks, and naming them would tell the user that questions were answered otherwise when they were never the same questions.

**What each reader says:**

| case | drive (a refused leaf's evidence) | resolver (why a name vanished) |
|---|---|---|
| choices agree, one check has the other sign | `FlipCrossing`, the check (as today) | nothing at this node |
| a check turns, a choice turns later | the choice first, then that check (today: the check only) | the choice |
| decisions agree, a mark differs | certifies (as today) | parting at the query, for a choice's mark |
| one record ends, the other goes on | `Parted` | nothing named |
| failed after a turned decision | `FlipCrossing` naming it, standing built→failed | the turned choice (today dropped) |
| failed, nothing turned | bisected as a failure (as today) | the standing |

The parity test passes on equal decision vectors (E6) and names a difference through the same comparison.

Worked example. Witness `[a+ choice, r+ check, b− choice]`; leaf `[a+, r−, b+]`. Today the drive names `r` alone. Recommended: `b`, then `r`. The resolver names `b`, so the first decision named is the same in both.

**`Parted` says what parted.** Today its `step` has three meanings. It becomes `Parted { node, at }`, where `at` is one of:
- the branch's parting, of a stated kind;
- the checks' parting;
- the standings alone, carrying both standings;
- no record in one run.

**Same-named skip.** One run logs `[p+, p−, …]` and the other `[p−, …]`, because a filter skipped a decision without marking it. Fix it at the filter, which must mark (open row: hand-written box filters). No subject field on decisions.

**Ratified text: one line.** E6's `Parted { node, step }` becomes the shape above. It came in through your `[ev]` PR 7700, so it waits for you. The no-flips clause stays word for word.

Confidence: sure on one comparison of two parts, the choice named first, and the resolver reading choices only. Likely on the first check only, `Parted`'s shape, and marks staying out. Reversible: the comparison is a pure function of two records and stores nothing.

## For the orchestrator

**I move to the first check difference only.** The argument is the one in round-3.md, which I checked in the tree; the move is not because C holds it.

**Code read:**
- `k_stats::checking`'s doc: a decision inside a check "only feeds that check".
- `Role::Check`'s doc: rays change "whether the side is read, never which side".
- `topo/src/side_reader.rs`: `side_at_infinity` runs `cast_aims` and `volume` under `checking`. `cast_aims` climbs the faces with `climb(Answering::Any, …)`. `Aimed::Side` answers and stops the climb; `Aimed::SetAside` (graze, corner, wedge, a crossing gap in band) returns `Rung::Passes`, and the next face's ray is cast. Whether a ray reads or is set aside rests on check verdicts it decided, `side_at_infinity_order` among them.
- `checking`'s callers: `finish.rs` (`validate_closed`, `asked_again`), `validate.rs` (two sites), `side_reader.rs`. I read only the side reader in depth.

1. **Are the checks after a turned check the same questions in both runs?** Not in general. They are the same only while every earlier check agrees, and the record cannot say where a check's caller branched on it. The side reader's ladder shows the general case: one turned verdict inside ray k decides whether ray k+1 is cast at all.
2. **What does naming an entry past the first difference claim, and is it true?** It claims "this same question was answered with the other sign on the build both runs share". The build is shared (`Role::Check` holds that), but "the same question" is false in the ladder above. A later `side_at_infinity_order` "turn" can be face 2's ray in one run against face 1's in the other, or against whatever followed in the other. My round-2 sentence, "a check steers nothing, so a later check is asked of the same partial build", answered the build and not the question. That is the claim that fails.
3. **What the checks' part holds:** the first difference only, as for the branch. The drive names the branch's turned choice first, then the checks' first difference if it is a turn. My round-2 "each distinct (predicate, from, to) once" does not rescue the list: dropping repeats does not make the later entries the same questions.

**Still stands:**
- The first check difference has an identical prefix behind it, which is why it is the one entry that is true evidence.
- The choices past a turned check stay aligned, because `Role::Check` promises a check cannot change what is built. So the branch is unaffected.

**Answered, of B's round 2:** "where a turned check changes which checks follow, the sequences fall out of step and the list stops". It does not hold: the rays share predicate names, so the shift reads as turns, not as the sequences falling out of step. B's other point, that first-only discards a later parting (the only trace of a same-named skip among checks), is true but recommends no action now. It is better served by marking the filter than by a list of entries that are not true evidence.

**`Parted`:** I concede C's `Parted { node, at }`, with the standings inside the standings-alone arm. Two reasons:
- A failed node with no turn bisects and never reaches `Parted`, so a differing standing reaches `Parted` only in the standings-alone arm, as far as I can see in `classify_replay`'s failure arm and `difference`.
- A separate field would hold that fact twice. If the implementer finds another path where standings differ under a branch parting, the field returns.

**Not checked:** the two `validate.rs` `checking` sites and `finish.rs` `asked_again`, to see whether they branch on inner signs. The side reader is enough to make "always" false.
