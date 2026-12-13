## For Ev

**`Parted` says which walk parted and where, and nothing about standings.** Today `RefusalReason::Parted { node, step }` holds a `step` with three meanings. It becomes `Parted { node, at }`, where `at` is one of two things:
- **the choices parted**: the parting along the choices and their marks, as the comparison holds it (a named query that handed on other candidates; two different steps; one record ending), with its step counted along that walk;
- **the checks parted**: the same, along the checks and their marks.

No arm for "the records agree and only the standings differ" and none for "one run holds no record". A leaf reaches `Parted` only after every failed node has either sent the leaf to bisection or been named as a turn, and the witness always builds, so at a `Parted` node both runs built it. Those two states cannot occur there, so the type should not be able to say them. If one ever arises it is a kernel defect and stops loudly at the one place `Parted` is built, as the "vectors differ and nothing differs" state already does.

Two things this buys the reader of a refusal. The step means one thing, and it is the same number the resolver gives for the same node (today one node can read 0 in one and 1711 in the other, because the drive counts along the whole record). And for the usual parting, a query that handed on other candidates, the refusal names the query, as the resolver's sentence for a vanished name already does.

E6's signature line `Parted { node, step }` is reworded to this shape; it came in through `[ev]` PR 7700, so it waits for Ev. (likely)

## For the orchestrator

**The fact checks out at the PR head** (`4d42488e6e`, `drive.rs`), read, not run:
- `classify_replay`'s loop: a `Failed` node returns on an escalation, returns `Bisect { Unsettled::Failed }`, pushes a structure flip, or is passed only where `turn_at` reads `Turned`. Structure flips and turns both make `difference` return `FlipCrossing` before `Parted` is considered. So `Parted` implies no failed node in the leaf, hence no poisoned one. A failed assertion with a turned record bisects (the guard). The witness side is `does_not_build`.
- `Parted` is built at one site (`difference`, line 2385).

**One path the author's argument does not close by reading, only by measurement:** a node absent from the leaf (`leaf.nodes` holds no result; `RunStatus::Absent`). `classify_replay`'s loop skips it by `filter_map`, its vector row differs from the witness's, and `turn_at` reads `compare_at(..).records == None` as `Parted { step: 0 }`. I believe the drive refuses a stopped run (`DriveRefusal::Stopped`) before a leaf is classified, which would close it, but I did not trace that door. `classify_replay` is also called by tests on hand-built evaluations (`verdict_on`), where it is reachable.

**What follows for the code.** `turn_at`'s `None => Parted { step: 0 }` and the "same record, another standing" fallback (`records.first.map_or(records.length, ..)`) are the two unreachable meanings; under the two-arm `at` they become the loud stop, not arms. `Reading::Parted` carries the comparison's `Parting` and which walk, not a recomputed whole-record step, so `records.first`/`records.length` have no reader in the drive. If the Absent path above is real through a public door, it wants its own refusal (the leaf did not finish), not a `Parted`.

**Moved from my last report:** I had four arms with the standings inside two of them. The fact removes both of those arms; what I conceded to C (no separate `standing` field) stands and goes further. PR 9088's text should drop the two arms, not choose where their standing lives.

**Render and tags:** `parted <node> choices|checks <kind> step=<k>` with the site's name for a mark; the goldened form and `pncad-py`'s tag follow. The viewer's sentence for a `Parted` floor can name the query through the site's words.
