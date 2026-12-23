---
id: coincidence-booleans-still-keeps-by-a-key-rule-where-the-kept-record-reads-values
kind: issue
title: DESIGN [coincidence.booleans] still says the kept description is chosen by a rule that reads keys, never values; main's [topo.one-record.kept] keeps the first listed record that holds the class, which reads values
status: open
opened: 2026-12-11
priority: P3
cost: E
refs: [6511, 7926, 8925]
---


Found by the ONEROUND orchestrator on 2026-12-11 while moving PR 8221 onto main; filed from ONEROUND's last pass (PR 8986). A text finding: two sentences on main say opposite things about which description a glue keeps.

**DESIGN, `[coincidence.booleans]`** (`docs/DESIGN.md:2226`–`2229` at `origin/main`), wording written by `749de8f932` (2026-11-10, "the kept side is a fixed key rule", per Ev's review on PR 6511; merged by PR 6511):

> Where its verdicts decide Zero, a union, a cut or a meet glues where an arm exists for the carrier pair ([topology]'s frontier), keeping one fixed operand's description for a merged face (chosen by a fixed rule that reads keys, never values), and an assemble records the touch

The canonical-places table names this clause as the home of the question (`docs/DESIGN.md:330`: "Which description a glued pair keeps | decided once, at the glue | [coincidence.booleans]").

**topo's README, `[topo.one-record.kept]`** (`crates/topo/README.md:2128`), wording written by `ee9194960d` (2026-12-11, "the first listed holding record is kept, everywhere", PR 8925's review fixes):

> The kept record is the first of the records that hold the class in the order the act lists them (DESIGN `[operations.operators]`) ... One reading computes it for every act (`one_record::mint`, `one_record::mint_across`), in list order, stopping at the first record that holds.

Whether a record holds is a reading of values (the class reading, `[topo.one-record.token]`), so the kept description is no longer chosen by keys alone.

**What PR 7926's branch had.** `90b3c2212e` (2026-11-30, `oneround/ev-one-record-per-set`) re-worded the DESIGN sentence: "keeping one fixed operand's description for a merged face (the first written that holds every face moved onto it: values rule a description out, and between two that hold the written order chooses)". PR 7926 is still open, and main's build of the rule (PRs 8544 and 8925) did not carry that wording.

**Wanted.** `[coincidence.booleans]` is re-worded to what main's rule does (the first listed record that holds the class: values rule a record out, and the written order chooses between those that hold), or points at `[topo.one-record.kept]`. Whether that re-wording waits on Ev is the CLAUDE.md test. The sentence Ev reviewed on PR 6511 says "reads keys, never values"; the value-reading rule is PR 7926's approved text (Ev approved the rule there), and main's build of it is in place. So the re-wording plausibly follows an approved change rather than making a new decision. The orchestrator or the program that takes this row decides that. Not edited here.
