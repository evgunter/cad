---
id: opening-a-document-slows-faster-than-it-grows
kind: issue
title: Opening a document slows faster than the document grows: 400 patterns take ten times as long as 100
status: closed
opened: 2026-12-24
priority: P2
closed: 2026-12-25
pr: 10879
---

Seen in the review of PR 10401 (2026-12-24), in the real app through
`crates/viewer/examples/drive.rs`, at `opt-level = 1` with nothing else
building. The time is from the open to the picture.

| document | 100 | 400 | ratio |
|---|---|---|---|
| patterns | 2.1 s | 21 s | 10 |
| body copies | 1.4 s | 7.3 s | 5 |

Four times the document would be about 8 s and 6 s. Single runs, so to
about a factor of two: the patterns are the finding, and the copies may
be in step.

The cause is not traced. A frame of the same documents is in step with
their size (12.7 ms at 400 copies), so it is in what an open does once:
the parse and its load checks, the evaluation, the gather, the at-rest
checks, or the pick index. Time those stages first, at 100, 200 and 400,
and give each its own row if more than one is a square.

## The stages, as measured before the change

Seconds, one run each, a release build at `opt-level = 1` on a cloud box
with nothing else building, on main of 2026-12-24. The evaluation of
patterns came first, then the gather.

| patterns | 100 | 200 | 400 | 400 over 100 |
|---|---|---|---|---|
| load | 0.0264 | 0.0382 | 0.0849 | 3.2 |
| evaluate | 2.22 | 7.62 | 30.2 | 13.6 |
| gather | 0.363 | 1.14 | 6.04 | 16.6 |
| checks | 0.0028 | 0.0057 | 0.0184 | 6.6 |
| fit | 0.0813 | 0.148 | 0.477 | 5.9 |
| pick index | 0.143 | 0.305 | 0.773 | 5.4 |
| open to rest | 2.93 | 9.98 | 34.1 | 11.6 |
| a frame | 0.0085 | 0.0176 | 0.0391 | 4.6 |

| bodies | 100 | 200 | 400 | 400 over 100 |
|---|---|---|---|---|
| load | 0.0186 | 0.0265 | 0.0518 | 2.8 |
| evaluate | 0.503 | 1.22 | 2.49 | 5.0 |
| gather | 0.0445 | 0.21 | 0.482 | 10.8 |
| checks | 0.0019 | 0.0044 | 0.008 | 4.2 |
| fit | 0.0198 | 0.0486 | 0.084 | 4.2 |
| pick index | 0.0398 | 0.112 | 0.259 | 6.5 |
| open to rest | 0.7 | 1.49 | 3.96 | 5.7 |
| a frame | 0.0061 | 0.013 | 0.0273 | 4.5 |

| copies | 100 | 200 | 400 | 400 over 100 |
|---|---|---|---|---|
| load | 0.0077 | 0.0145 | 0.0198 | 2.6 |
| evaluate | 0.21 | 0.48 | 1.92 | 9.2 |
| gather | 0.071 | 0.137 | 0.496 | 7.0 |
| checks | 0.0013 | 0.0016 | 0.0031 | 2.4 |
| fit | 0.0298 | 0.0408 | 0.0847 | 2.8 |
| pick index | 0.0272 | 0.0518 | 0.122 | 4.5 |
| open to rest | 0.36 | 0.923 | 2.21 | 6.1 |
| a frame | 0.003 | 0.0055 | 0.012 | 4.0 |

Four causes, each a read of the whole document or of the whole body asked
once for each part of it:

- **Each member of a family ordered every definition of the document**
  and walked what each reaches, to bind the few that its index reaches
  (`Doc::bind_member`): 42% of the evaluation at 200 patterns.
- **Each member copied the whole environment**, and each node compared
  its environment with the nominal one whole: about 20% of it at 400,
  once the first was gone.
- **A `⊔` swept tier 1 over all that it had grafted as each arrival
  joined it**: 88% of the gather, and 18% of the evaluation.
- **The ray that reads whether a solid is inside out read every edge of
  the body**, of whichever solid: 43% of the evaluation at 400, once the
  first was gone.

## Closed

Each of the four is asked once, and so is a fifth: the check of a family's
names walked the family's table for each member. An open of 400 patterns
takes about 3.7 s where it took 31 s, and four times the patterns, the
bodies or the copies take about four times as long, up to 400 of them.
PR 10879 has the table.

What still slows faster than it grows is one family of n copies, from a
few hundred on:
`work/ux/a-family-of-n-members-is-read-whole-for-each-member.md`.
