## For Ev

**Recommendation (likely): the clause stands, and the defect is repaired at the log.** The leaf measured is not a decided leaf that parted. It is an undecided leaf whose undecided reading was thrown away before the driver could see it. The repair is that the unlogged door drops a reading's verdicts but never its escalation. Then this leaf bisects as undecided, which is what E6 already says, and "a decided leaf that parts is refused at once" stays true.

**Terms.**
- *Escalation*: a reading that came back undecided over the box; it is the driver's cue to split.
- *Unlogged door*: `k_stats::unlogged` / `check_unlogged`. A reading taken through it reaches no log, each use justified by a row of the audit ledger.
- *Decided leaf*: one on which no reading taken over it came back undecided, whether logged or not.
- *Parting*: the records differ with no decision turned.

**1. Where it starts (sure, read on main).**
- `solid_contain::turned_inside` reads a ray's winding, `(|turn| − π)·reach`, through `check_unlogged(.., "F23")`.
- The F23 row justifies that door by saying the margin is "±π·reach, definite by construction: it can never escalate". That holds at a point, where the turn is ±2π or 0 to rounding. Over a box the turn's enclosure widens, and it does escalate.
- The `Err` it returns does not fail the node. `side_reader::aimed_ray` maps `RayFault::InBand` to a set-aside ray, and `cast_aims` tries the next aim. So an undecided reading chose which ray was read.
- The door then discarded its escalation with its frame, so `classify_replay` saw a complete, "decided" leaf with another route.
- The gate is right to call that a difference. The reader is right to try another ray. What is wrong is the door: it may hide a verdict, but an escalation is a fact about the box, and hiding it is what made an undecided leaf look decided.

**2. Is this leaf decided? No (sure).**
- "Decided" has to mean that no reading over the leaf, logged or not, came back undecided.
- With that meaning the PR's sentence "no decided leaf parts from a same-lane replay" is true on everything measured, this leaf included, since it is undecided.
- Today the code cannot tell, because the door drops the evidence. After the repair it can, and it uses its existing machinery: an escalation on the log, so bisect.

**3. The clause: it stands, re-worded so it states what "decided" means.** PR 7700's diff and body should carry, in place of the present sentence:
> "A leaf is decided when no reading taken over it came back undecided, logged or not: the unlogged door drops a reading's verdicts, never its escalation. A decided leaf whose record parts from the witness's with no decision turned is refused at once as `Parted`, naming the node and step; an undecided leaf bisects (E6)."

What the unit builds:
- `unlogged` forwards the scope's escalations to the caller's frame and drops only its verdicts.
- The F23 row is corrected to say "definite at a point; over a box its escalation is forwarded".
- A row on `m19_tilted_cut`: a 0.025 leaf, with `bool_join_nearest` decided, bisects on `side_at_infinity_winding` instead of parting.

**Until the repair lands,** a parted leaf may be an undecided leaf in disguise. Refusing it at once is then a wrong refusal: mass lost and named. It is never a false certificate. That is the cost of not having fixed the door yet, and no reason to bisect every parting.

**4. The class (likely).**
- About 20 `unlogged` / `check_unlogged` sites are on main: `topo` (held, clearance, census, props, solid_contain), `profile` (seg, gate), `geom-brep` (pcurve_cache, ssi certify), `geom-core` period, and the mate solver.
- Sweep each site for two answers: can it escalate at a box scalar, and is its `Err` caught and turned into a path (set aside, fallback, another branch) rather than propagated?
- **Caught and steering** is this shape, and forwarding fixes it.
- **Propagated** already fails the node, which bisects today.
- **Any whose escalation no split can answer** (the door's other stated use) must be re-posed, not hidden, or forwarding will bisect it to the budget. The sweep should list those.
- The answer to 3 does not depend on the count. The rule is general; the count prices the work.

**5. The fixed ray (sure):** it removes this instance at its source, and changes nothing else. Every other unlogged reading whose undecided outcome steers still makes the same false "decided" leaf until the door forwards escalations.

**Confidence.**
- Recommendation: likely.
- F23's premise is false over a box: sure, from the margin's form and the lane's measured escalation.
- Forwarding makes this leaf bisect: likely, not run.

## For the orchestrator

- I read `turned_inside`, the F23 row and the `unlogged` door doc on `origin/main`, and the `aimed_ray` mapping. I ran nothing.
- **The sweep in 4 is a measurement lane's first job.** Its one possible reversal is a site whose forwarded escalation no split answers. Such a site must be re-posed, never left unlogged.
- **The `unlogged` doc's own test** ("a reading belongs here when logging it would … hand the driver a cue that refining cannot answer") should be narrowed to verdicts. As written it licensed F23. That is a ledger and doc change that lands with the unit, not Ev's.
- **PR 7700's body:** replace the clause with the quoted text. The owner's reading of it then needs no caveat.
