---
id: whether-a-smaller-box-may-settle-what-is-open-has-many-answers
kind: issue
title: Whether a smaller box may settle what is open is answered in many places, and differently
status: open
opened: 2026-12-28
priority: P2
cost: M
design: true
---

**The rule** (ERROR-DESIGN E6): one question left undecided bisects a leaf, and the leaf is refused as
a sliver only where no smaller leaf could decide it. So where a record leaves something open, a reader
asks a second thing: may a smaller box settle it? What is open has one reading
(`Recorded::left_open`). This has none, and the readers below differ.

**What wants a ruling:**

- **What the caller holds.** A node's record is a sequence: the first thing open speaks. What a search
  or a ladder set aside are alternatives: it is final only where every one is. The caller has to say
  which (5).
- **What a candidate left unread and a question ended on no margin count as.** They have no margin. The
  proposal is that a smaller box may settle both.

E, U and A below are an escalation, a search's candidate with no answer, and a question that ended on
no margin. The findings are of main `4af55431ce0`, and so are the lines cited; "seen" is a scratch row
that put one record to each reader.

## Who asks whether a smaller box may settle it

| reader | which escalations | what it calls final |
|---|---|---|
| `indeterminate` over `log_read` (`drive.rs:2569`) | the first | `terminal_sliver` |
| `Wanting::may_settle` (`k_stats.rs:4524`) | any | `terminal_sliver`, or a point margin |
| `Wanting::rests` (`:4537`), `read_in_turn_with`'s `all_final` (`:2199`) | all | `terminal_sliver` |
| `Run::passed` (`ladder.rs:908`) | all | `terminal_sliver`; at a point scalar, everything |
| `speaks` (`census.rs:5667`) | by height | `terminal_sliver` |
| `EngineRefusal`'s `terminal` (`topo/src/clearance.rs:3999`) | one | `terminal_sliver`, or poisoned |
| `refinable` (`geom-brep/src/props/quad/run.rs:885`) | one | anything but an enclosure that is no sliver |
| the recourse sentences (`geom-brep/src/recourse.rs:499`, `certify.rs:1516`, `topo/src/validate.rs:4103`) | one | not `over_a_box`, or not an enclosure; a sliver over a box is told that a narrower box decides it |
| rows: `ray_walk.rs:2112`, `loops_meet_rows.rs:373`, `either_way_rows.rs:164`, `reduce.rs:13199` | all, or any | `terminal_sliver` |

## Where they differ, with the record

The numbers are those of `a-records-open-questions-are-worked-out-in-many-places-that-differ`, where 1 to 3 were cured.

**4. A sliver beside U or A** (seen). `log_read` refuses the leaf for good, as the sliver speaks,
though a smaller box may read the candidate
(`work/attempts/a-question-unanswered-over-an-unread-candidate-counts-as-final.md`). For the leaf it
depends on which came first, and the record cannot say: a mark is placed among the verdicts
(`Mark::before`) and an escalation is not placed. An agreeing ladder no longer passes a rung kept so
(`Run::passed`).

**5. A sliver, then a straddle** (seen). The drive refuses for good; `Wanting`, `ask` and a
ladder say that a smaller box may settle it. *Both are right, of two questions.* A node's
record is a sequence: every smaller leaf meets the same sliver first, so the first speaks. A
`Wanting`, an `ask` that ended and a ladder hold alternatives: any one settled may answer, so
it is final only where all are. A caller has to say which it holds.

**6. A poisoned margin** (seen). The drive and `may_settle` say a smaller box may settle it;
`refinable` and clearance's `terminal` say none may. *Right over a parameter box:* it may, as
a divisor's enclosure can leave zero behind. The other two cut a face's own cells, and each
says why at its site.

**7. A point scalar** (seen). At `f64` nothing narrows, and `may_settle`'s own doc says so, but
it answers yes for a poisoned margin and for two bounds that `straddle` joins. For the second
the margin itself says `over_a_box`
(`work/attempts/a-point-ladder-over-boxes-is-not-caught-where-a-rung-only-straddles.md`).
*Right:* no.

**8. A decided sign that a gate rejects** (seen). It is minted with `terminal_sliver: false`,
so every reader says a smaller box may settle it, and none can
(`work/certread/a-gate-rejection-of-a-decided-enclosure-bisects-to-budget.md`).

**9. `read_in_turn` that ends `Unrecorded`** (seen) leaves none of the three: `ask` adds the A
by hand, and so do two callers. No reader of the record can see one that does not.

**No leaf is known** that is refused at once and should be split, or the reverse. One would make this a P1.

## The one form

`LeftOpen` (`k_stats`) answers one of two, so that the caller says what it holds (5):

- `in_turn()`: the first speaks, for a node's record;
- `either()`: final only where every one is, for alternatives. This is `Wanting`'s fold.

Whether one escalation may be settled is one method of `Indeterminate`, which 6, 7 and 8 are cured in,
and which the drive, `Wanting`, the ladder and `speaks` share.

**Not known:** which was first, a mark or an escalation (4), until an escalation has a place.

**Done when** no reader outside `k_stats` works it out from a record's channels, the rows' copies among
them, and a row puts each record of 4 to 9 to the one reading.
