---
id: a-shell-at-a-branchs-own-radius-refuses-with-a-raw-certificate-reading
kind: issue
title: A shell whose wall comes within a tenth of a micron of the branch's radius refuses with a raw certificate reading
status: open
opened: 2026-12-24
priority: P2
cost: E
---

A review of PR 10381 found it. A pipe tee whose wall is within 0.1 µm of
the branch's radius refuses with the marcher's own certificate reading
("limb 3 (uniqueness tube) … enclosure [−2.25e6, 2.25e6]"). The refusal is
right, since the inset branch is about to vanish. The words do not say what
to change: a thinner wall, or a wider branch.
