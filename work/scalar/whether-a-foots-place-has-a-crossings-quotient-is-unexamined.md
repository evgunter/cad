---
id: whether-a-foots-place-has-a-crossings-quotient-is-unexamined
kind: issue
title: Whether a foot's stored place at f64 has a crossing's quotient over a sine is unexamined, so feet keep the claim 9181 retired for crossings
status: open
opened: 2026-12-14
priority: P3
refs: [9181, 9203]
---


Filed by the SCALAR orchestrator from `[ev]` PR 9181's ruling (2026-12-14).

9181's text is scoped to crossings, at the designers' request ("a search for a crossing", "a crossing's root"), because nobody examined feet. A foot (PR 9203's `Curve3::foot`, the stored curve foot) keeps two things:
- main's claim that its `f64` place is trusted within its enclosure;
- its steep/shallow pose and band stretch, which is the "yes" form.

**Owed.** Decide whether a foot's stored place has the same quotient (its residual over a vanishing slope, here the curvature term at the foot). If it does, decide whether its readers, which take its reach (`readers-of-a-foots-place-along-do-not-take-its-reach`), re-pose as the crossings' did. If they do, that is a DL5.2 change for Ev.
