---
id: the-composite-walk-reads-an-end-in-the-bands-gap-as-the-ends-meeting
kind: issue
title: The composite walk drops a crossing where the span's end reads in the band's gap of the surface
status: closed
closed: 2026-12-02
opened: 2026-11-24
---


Found by the crossing-parameter unit, 2026-11-25, on the composite arm as it then stood: its walk settled a monotone piece whose end at the span's own end read `Reading::Near` as that end's meeting and reported nothing, a reading decided zero and one in the band's gap alike.

## Closed

Fixed on main by the walk's rebuild (`curve_face/composite/walk.rs`, `near_end` and `past_the_end`): a span end within the band is read by `f`'s sign there against the piece's far side, a crossing between is located, and an end whose point reads in the band's gap is a window at the end (`MeetFault::Escalated`), never the end's meeting. BY-INSPECTION of `past_the_end`; the unit's row that pinned the old answer went with the arm.
