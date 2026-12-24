---
id: rule-a-offs-decision-costs-five-times-mains-in-lowest-terms
kind: issue
title: rule_a_off's decision costs five times main's in lowest terms, and the root substitution is not why
status: open
opened: 2026-12-11
priority: P4
cost: E
---

`sym::tests::a_decision_that_closes_only_with_rule_a_off`
(`crates/geom-core/src/sym.rs`'s tests) is in the slow set
(`.config/nextest.toml`). It took 0.49 s on main before lowest terms.
In PR 8960's own run (48742954090) it read 5.03 s, in the slow-set job.

It was thought to share `rule_g_off`'s cause: a root substitution that
builds the whole product the work bound refuses
(`a-root-square-substitution-forms-the-product-the-work-bound-refuses`).
It does not. `form::reduce_roots` now refuses a pass on its term pairs
(branch `sym/rootsub`). With that gate, `rule_g_off` fell to 0.158 s
(run 48837902022).

`rule_a_off` measured like for like, both in parallel geom-core probe
passes on `sym/rootsub`'s review:

- 3.05 s with the gate (run 48846750973);
- 3.19 s without it (run 48846846063).

Its cost lies elsewhere and is not measured.

Done when the cause is named, and the test is either back under the
per-test bar or stays in the slow set with that cause given as the
reason.

**2026-12-24 (tracker clean-up):** P4: the cost of one slow-set test row, which is suite cost by the README's bands.
