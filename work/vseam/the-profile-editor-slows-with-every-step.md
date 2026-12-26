---
id: the-profile-editor-slows-with-every-step
kind: issue
title: Investigate why the profile editor slows with every step (40 steps: 113 ms from Enter to rest), and what a cheap cure would be
status: open
opened: 2026-12-24
refs: [10160, 10292]
priority: P1
cost: M
---

With a profile selected, a pointer move costs a frame that grows with the
number of its steps. Measured in an unoptimised build at 1280×800, on a
closed polygon of straight steps, the pointer moving over the viewport:

| steps | a frame |
|---|---|
| 10 | 21 ms |
| 20 | 45 ms |
| 40 | 82 ms |

The same document with nothing selected draws in 4 ms at 100 steps and
5 ms at 300. An outline of 100 steps kept the driven app busy for over two
minutes before it was stopped: a stack taken then was in `step_rows_ui`
(`crates/viewer/src/pane/profile.rs:1460`), under it the path program's
replay (`profile::path::program::replay`), so each row asks the whole path
again.

**In a release build** the growth is there too. Measured for PR 10160, which
puts an outline's rows into the document from the first step, at 1280×800:
from Enter in a number's field until the app is at rest, the median of 30.

| steps | Enter to rest |
|---|---|
| 5 | 22 ms |
| 20 | 49 ms |
| 40 | 113 ms |

There the time is spread over the pane's rows: reading each slot, drawing
each field, and comparing the program as it is written.

An imported or generated outline of a few hundred steps is the case a
person meets. Rows out of view need no answer, and the answers that depend
only on the rows can be kept while the rows stand.

## 2026-12-26: P1, to investigate and not yet to fix

Ev, in chat: raise it, phrased as "investigate this" rather than "fix
this", because a fix that turns out really complicated should be
deferred. It was unbanded, under the title "The profile editor slows with every step: 40 steps cost 80 ms a frame". The cost is the investigation's (it was unpriced).

The row asks for the time to be measured again and traced to its cause,
and for the size of each cure to be known. Any fix named above is a
lead, and not the task.

- **A simple cure** is made, and closes this row.
- **A really complicated one is deferred**: what was found goes into a
  row of its own for the fix, which cites this section, and this row
  closes on it.
