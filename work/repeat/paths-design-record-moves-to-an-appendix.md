---
id: paths-design-record-moves-to-an-appendix
kind: unit
title: PATHS-DESIGN's rulings record moves to an appendix, leaving the rules as the document
status: closed
opened: 2026-12-09
priority: P2
cost: M
pr: 8801
closed: 2026-12-10
---


From the second full read of `docs/PATHS-DESIGN.md` on `[ev]` PR 8631 (2026-12-09). About 40% of the document is record rather than rule: §2b, most of §2c's rounds and amendments, the second half of §4 (from the #433 note on, the BOOL history), and much of §6's PQ4 entry. Those passages restate rules in older wording, and a newcomer reads them as current. Ev agreed to move them (2026-12-09). It goes as an `[ev]` PR so he can take a last pass over the shorter document; it blocks nothing.

## Spec
1. The document keeps §1–§3, §4 items 1–4, §5, §7 and the PQ4 rule statement.
2. A new "Appendix A: rulings record" holds §2b, §2c's rounds and amendments, §4's BOOL record and §6's PQ4 rationale, each under its present heading and clause id. Each old location keeps a one-line redirect, so citations like "§2c dissolution amendment" still resolve. Grep the repo for `PATHS-DESIGN §` and `PATHS §` citations, and check each one still lands.
3. §2c's "Shipped form" transition table is current, so it moves into §5.
4. No sentence changes meaning. Wording changes only where a moved passage's reference would otherwise dangle.

**Done when:** the diff is moves plus redirects, and the PR lists each moved block with its old and new location. Opened after `[ev]` PRs 8631 and 8561 merge (Ev, 2026-12-09), since they rewrite the same text.

## Closed
2026-12-10, PR 8801 merged (Ev).
