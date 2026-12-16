---
id: mesh-refusal-texts-are-not-swept-for-a-hand-written-set-or-an-unheld-cause
kind: issue
title: mesh's refusal texts are not swept for a surface set written by hand or a cause the raising site does not hold
status: open
opened: 2026-12-15
priority: P4
cost: M
refs: [9312]
---


Two findings of PR 9312's review were instances of classes, and the fix pass cured the instances only.

- **A set written by hand in a user-visible string.** The lens rule's surface list, "plane, cylinder or cone", stood in about nine places, one of them `TessellateError::ChordLensUncut`'s `Display` text, none checked against the code that decides it. The fix pass gave the list one home (`lens::reads`) and made the docs and the text point at the rule. The reviewer's class: any refusal text that names a set of surfaces, lanes or kinds; "I would look at the other `Display` arms".
- **A cause the raising site does not hold.** `ChordLensUncut`'s text said "so no triangulation of the chorded boundary is the face's", which the site (`lens::cut`, after its rounds are spent) does not know. It now says what the site knows. This is the shape `memories/refusal-text-is-not-cause.md` describes.

**Not done:** a read of the other arms of `TessellateError`'s `Display` (`crates/mesh/src/types.rs`) and of the STL errors' texts for either shape. A text search for surface names will find the first; the second needs each arm read beside its raising site, which no pattern does.
