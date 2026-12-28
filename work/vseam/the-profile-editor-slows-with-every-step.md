---
id: the-profile-editor-slows-with-every-step
kind: issue
title: The profile editor slows with every step: 40 steps cost 80 ms a frame
status: open
opened: 2026-12-24
refs: [10160, 10292]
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
