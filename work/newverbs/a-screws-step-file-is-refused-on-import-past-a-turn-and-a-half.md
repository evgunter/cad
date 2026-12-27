---
id: a-screws-step-file-is-refused-on-import-past-a-turn-and-a-half
kind: issue
title: The kernel refuses its own STEP file of a screw sweep past about a turn and a half
status: open
opened: 2026-12-26
priority: P1
cost: M
---

`step_export::step_string` writes a screw sweep's body, and
`step_import::import_step` refuses the same text from 2 turns on: two
verdicts, each "a face's boundary could not be mapped onto its surface: the
stored boundary does not match the face". Up to 1.6 turns it imports, and
slowly. In release, at ε = 1e-9:

| turns | M6 rod | spring (r 5 mm, 1 mm square, climb 2 mm) |
|---|---|---|
| 0.5 | 15 s | 22 s |
| 1 | 14 s | 22 s |
| 1.4 | 40 s | 60 s |
| 1.6 | 78 s | 78 s |
| 2 | refused after 18 s | refused after 36 s |
| 3 | refused after 25 s | refused after 57 s |

**It is the screw's file, and not spline bodies of that size.** A bar lofted
through 144 square sections a turn, on its axis or 5 mm out from it, writes
as long a file (0.43 MB at 2 turns, 0.64 MB at 3) and imports in 8 s and
16 s.

STEP has no screw, so an imported wall is a plain spline face
(`[sweep.screw]`): nothing that reads a wall's one section reaches it, and
each edge is certified over all of its cells. Which reading refuses, and
what the time goes to, is not known yet.

## Done when

A 20-turn rod and a 20-turn spring go out and come back, in a time that is
no worse than a loft's of that size, with a test of the round trip.
