DESIGNER REPORT, round 8 (label C): a parting that a narrower box removes

## For Ev

**Recommendation (likely): the clause changes, and I move.** The measured leaf was never decided: a reading came back undecided over the box, chose which ray the build read, and left nothing on the leaf's record. A leaf like that is undecided and E6 already says what to do with it: split it. "Refused at once" stays only for a leaf that parts with every reading definite, and the code must be made able to tell the two apart. Until it can, a parted leaf is split, not refused.

**Terms.** *Witness*: the nominal run at `f64`. *Leaf*: a sub-box replayed in interval arithmetic. *Record*: every definite decision a node logged, in order. *Parting*: the leaf's record differs from the witness's with no question answered the other way. *Reading*: any margin the kernel classifies. *Unlogged reading*: one taken through a door that discards both its verdict and, if it is undecided, its escalation (`k_stats::unlogged`, `check_unlogged`, `choose`); each use cites a row of the audit ledger arguing why. *Steers*: its outcome changes which decisions the build takes next.

**1. Where the defect starts: at the unlogged door, and at one false ledger row** (sure, read on `origin/main`). `solid_contain::turned_inside` reads a ray's winding through `check_unlogged(.., "F23")`. Ledger row F23 justifies that by "definite by construction: it can never escalate". Over a box it does. Its `Err` becomes a set-aside ray in `side_reader::aimed_ray`, and the reader moves to the next aim. Because the door drops escalations as well as verdicts, the driver sees a leaf with nothing undecided and a different record. The gate did what it was told; it was told a falsehood. The reader is not at fault either: setting a ray aside and aiming again is its design.

**2. Is the leaf decided? No.** For "no decided leaf parts from a same-lane replay" to be true, *decided* has to mean: every reading whose outcome can change what the record holds came back definite, logged or not. Today the code cannot tell, since an undecided unlogged reading leaves no trace. That is the thing to build.

**3. The clause.** In place of "A parting is refused at once, not bisected", PR 7700 should carry:

> A leaf is decided only when every reading that could steer its build came back definite, whether or not the reading is logged. A leaf whose record differs from the witness's with no decision turned, and which holds an undecided reading, is undecided: it bisects like any indeterminate leaf, on the node that holds that reading, and names it. A leaf that parts with every reading definite is refused at once as `Parted`, naming the node and step: not proven either way, never a flip.

What the unit builds: the unlogged door keeps what it discards today as a separate note on the node (the reading's name and ledger row, "undecided"), distinct from the escalation log so that it is no cue on its own; `classify_replay`, on a parting, looks for such a note at or before the first differing node, and bisects if there is one. A leaf whose record equals the witness's still certifies whatever the notes say: an undecided reading that changed nothing changed nothing. **Until that exists, a parted leaf bisects and is named at the floor.** A driver that cannot tell whether a leaf is decided must not refuse it as decided; the measured cost of refusing is a box main certifies whole going to zero, where the cost of splitting a parting no box cures is leaf budget.

**4. The class** (likely). The same shape is any reading that is unlogged, can be undecided at the box scalar, and steers. To count it: every call of the three doors (the ledger's F rows, about thirty), each answered on two points: can it be undecided over a box, and does its undecided outcome change what is logged afterwards. `choose` is a candidate throughout: undecided it returns a tie, and the caller's tie rule can pick another candidate than the witness's definite pick. Each row whose argument is "cannot escalate" should be re-read as a claim about `f64` only. A second kind leaves no trace the note can catch: a plain box-overlap test that decides nothing and hands on other pairs over a wide box. None has been measured parting a leaf. My answer to 3 does not depend on the count; it depends on whether that second kind is ever seen, and then that kind bisects too.

**5. The fixed ray** changes this document only. It removes one site where F23's reading steers; the door still discards undecided outcomes, and the next site parts the next document. I would land both.

**What moved me.** In round 7 I held "refused at once" because bisecting had no measured beneficiary and E6 splits only an undecided leaf. The first reason is gone. The second now argues the other way: this leaf is undecided, and only looked decided.

**Confidence.** The defect's origin: sure. The replacement clause: likely. That the note is enough for the whole class: unsure until the sweep. Splitting as the rule until the note exists: likely.

## For the orchestrator

- **Read on `origin/main`:** `solid_contain.rs` `turned_inside` (the `check_unlogged` call and its `map_err` to `RayFault::InBand`), `side_reader.rs` `aimed_ray` (`InBand` to `Aimed::SetAside(SetAsideWhy::Crossing)`), ledger row F23 in `docs/predicate-dimension-audit.md` ("it can never escalate"), and `k_stats::unlogged`'s doc ("the caller's frame receives neither"). Nothing run; the widths and counts are M19a's.
- **Rows:** F23's ledger text is false at the box scalar and should say so whatever is built. The sweep of the three doors is a measurement-lane task: a probe that counts, per ledger row, undecided outcomes inside the door over the driven documents' leaves, would turn question 4 into a table.
- **A note on asymmetry worth a line in the PR body:** a logged undecided ray decision bisects the leaf at once even though the reader could go on to another aim, and an unlogged one lets the leaf finish. The fixed ray may make this moot; if not, it is the same question from the other side.
- **For the plates' kind** (the two arithmetics logging differently at zero width): unchanged. Every reading is definite, so it is `Parted`, refused at once, and held by the parity test.
- **Process:** the replacement paragraph is the only change to what the three of us agreed in round 7; the E6 clause in the diff needs the same three sentences.
