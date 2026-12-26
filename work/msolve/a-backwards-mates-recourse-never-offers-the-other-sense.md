---
id: a-backwards-mates-recourse-never-offers-the-other-sense
kind: issue
title: A backwards mate's refusal offers an orientation and never the other sense, which can stand a bolt upside down
status: open
opened: 2026-12-25
priority: P2
---

A mate that turns its copy's direction opposite to where the orientation
puts it refuses `mate_backwards` (`MateFault::Backwards`,
`crates/editor-core/src/mate.rs`), and the only recourse it names is an
orientation to write. The other answer, the other sense, is never
offered, and it is often the one the author wants.

**The case** (found in the review of PR 10782): a bolt's two rim edges
have their axes the opposite way round, and which way is not shown to the
author. Read a pivot (or an axis) off the other rim, keep
`MateSense.Same` and the identity orientation, and the mate refuses. The
orientation that it names stands the bolt upside down in its hole. Writing
`MateSense.Opposed` would stand it as meant.

**What is wanted.** The refusal names both answers and what each does:
the orientation turns the copy over, and the other sense keeps it as it
stands. A row holds each, on a bolt read off either rim.
