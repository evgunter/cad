---
id: a-ring-about-a-mated-axis-writes-the-identity-orientation
kind: issue
title: pncad::pattern::circular_pattern's RingAxis::Mated writes the identity orientation for its axis mate, which the seat would read off the copy
status: open
opened: 2026-12-06
priority: P3
cost: E
---


Filed by PYDOOR's seat lane (the fix pass on PR 8503), from its review.

**What it does.** `circular_pattern` (`crates/pncad/src/pattern.rs`) writes its axis mate under `RingAxis::Mated { on, to, slide }` with `orient: editor_core::Orientation::IDENTITY`, through `Placed::of`. That mate fixes a direction, so it is the bundle's chart mate (`mate::pin::chart_mate`). Where the copy's axis stands reversed against the target's under the identity, the ring refuses `MateFault::Backwards` at evaluation.

**Why it matters.** This is the defect class that `Recording::constrain` and `Recording::place_mated` closed in PR 8503: a gesture writing the identity for an orientation it never read. There, the seat (`mate::seat::seat`) reads the orientation where the copy stands, and refuses `EditError::SeatUnread` where it reads none.

**Owed.** The ring gesture takes the seat's orientation for its axis mate (an `Option<Orientation>` on `RingAxis::Mated`, unwritten read off the copy), or says it writes the identity on purpose and why.
