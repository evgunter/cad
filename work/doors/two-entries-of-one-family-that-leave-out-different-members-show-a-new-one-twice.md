---
id: two-entries-of-one-family-that-leave-out-different-members-show-a-new-one-twice
kind: issue
title: Two entries of one family that leave out different members both show a member that a larger count adds
status: open
opened: 2026-12-25
priority: P3
cost: M
---


The product lists `[xs less xs[0], xs less xs[1] and xs[2]]`, where `xs` is a
pattern. Raise the pattern's count: both entries show the new member, so it is
drawn twice, and the at-rest check meets a body that stands in itself.

Found by inspection (second review of PR 10573). No press in the viewer is known
to write that list, and a person can write it. That is why it is P3.

## Done when

The document refuses a list whose entries both take in what a family gains, or
the reading shows each member once.
