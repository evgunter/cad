---
id: does-a-length-asked-only-whether-it-is-past-the-band-re-open-k
kind: issue
title: does a length asked only whether it is past the band re-open K?
status: open
opened: 2026-12-24
priority: P3
cost: E
design: true
---


## The question

ERROR-DESIGN E6 says that a margin in band, in what the driver samples,
re-opens the question of K. `k_stats::decide_past` answers on such a
margin: a length in the sliver band is within the band, and no refusal
stood there. Is it still a margin in band in E6's sense?

`tools/k-lint` says yes today, as E6 reads: rule 1 takes every such
length (`Reason::LengthInBand`), and rule 1 is the one the driver row
cannot demote.

- **For keeping it**: K·ε is the threshold that the length was read
  against, and another K moves one near it to the other answer.
- **For a clause that takes it out**: the answer is the same for every
  length up to K·ε, so only one near K·ε says anything of K, and rule 1
  takes them all. Rule 2's own measure of near, a factor of 100, takes
  them all too, since the sliver runs from ε to K·ε and K is 10. So
  "near" would need a narrower measure of its own.

Nothing waits on it. A clause in E6 is Ev's.
