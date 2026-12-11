---
id: rule-a-offs-decision-costs-five-times-mains-in-lowest-terms
kind: issue
title: rule_a_off's decision costs five times main's in lowest terms, and the root substitution is not why
status: open
opened: 2026-12-11
priority: P3
cost: E
---

`sym::tests::a_decision_that_closes_only_with_rule_a_off`
(`crates/geom-core/src/sym.rs`'s tests) is in the slow set
(`.config/nextest.toml`). It took 0.49 s before lowest terms and 2.6 s
after PR 8960 (`sym/lowterms`).

It was thought to share `rule_g_off`'s cause, a root substitution that
builds the whole product the work bound refuses
(`a-root-square-substitution-forms-the-product-the-work-bound-refuses`).
It does not. With `form::reduce_roots` refusing a pass on its term
pairs (branch `sym/rootsub`, `e15ec778b4`), `rule_g_off` fell to 0.158 s
but `rule_a_off` took 2.97 s in the same parallel probe pass
(run 48837902022). Its cost lies elsewhere and is not measured.

Done when the cause is named, and the test is either back under the
per-test bar or stays in the slow set with that cause given as the
reason.
