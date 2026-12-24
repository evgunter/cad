---
id: the-gate-refuses-a-point-meeting-a-later-op-carries-as-undecided
kind: issue
title: The at-rest gate refuses an edge–edge point meeting that a later operation carries (EdgeMeetingUndecided), though D1 backs a carried record
status: open
opened: 2026-12-17
priority: P1
---

## Finding

The crossing unit (PR 9545) tied an edge–edge record's point meeting only where the record cited a decision of the operation that carries it (`Backing::Decided`; `census::ties::self_ties`, the `Lie::AtAPoint` arm). A record citing only what it carried in refused `SelfContactUnread { kind: EdgeMeetingUndecided }`.

The carry cites `Decided` only on a landing whose two cells it minted at a point (`boolean::records::landings`, `minted: at_a_point && both_minted`, `crates/topo/src/boolean/records.rs:1106`). So any later operation that carries a crossing without dividing both of its edges leaves the record `Carried { .. }` alone. That includes a union with a disjoint block. The next gate then refused the meeting, though D1 backs it: the ratified carry text (`crates/topo/README.md` ~95–102, D1 (ii)) backs a record by the producing operation's decisions or by a record of an input it carries in.

The README sentence the rule rested on, "where the record cites a decision of its own operation", was PR 9545's own text, not ratified (`git log -S` finds only 8d16c2d44a). HELDRECORDS measured the same chain for an edge–face point record: plate ∪ rod's record cites `Decided(1)`, and a later union carries it as `Carried`.

**No chain check is possible at rest.** A `Carried { input, record }` names a record of an operand, and a body holds its own records, not its operands'. So the gate cannot follow the chain to its decision. What D1 gives is the backing itself, and the gate's own reading of the meeting (`census::edges_meet`) checks it.

## Fix

Branch `embedgate/carried-meeting` (orchestrator ruling, 2026-12-17, no Ev question):
- the point meeting is named by the record, whatever backs it, and checked by the reading;
- the `EdgeMeetingUndecided` kind goes. `Cites` is never empty and `Backing` is `Decided` or `Carried`, so every record has a backing: "no backing at all" cannot be built;
- the README sentence says what D1 says;
- `kind_rows`' carried crossing is now a meeting tie.
