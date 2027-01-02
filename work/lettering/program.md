---
id: lettering
kind: program
title: LETTERING — a word is set in the font that a person chose, curves and all
status: ready
opened: 2027-01-02
group: kernel/sweep/verbs
prefix: lettering/
tag: (LETTERING orchestrator)
paths: [crates/text-outlines/*, font-readers/*]
keep_out: [opened 2027-01-02 by splitting NEWVERBS per work/README.md Track size - it held 162 points against 30 - every row moved by git mv with its id unchanged - NEWVERBS keeps what its lanes had already begun and lands it - its open pull requests still edit some of these rows and a merge of main carries the edit over the move]
---

**A word in any real font has curves.** The design is settled
(`docs/DESIGN.md` `[variables.text]`), and the font reader runs. NEWVERBS
lands the sketch's text in a font of straight strokes. This track brings the
curves, a font of the person's own, and text in the viewer.

Slate: `work/lettering/plan.md`; narrative in `work/lettering/log.md`.
