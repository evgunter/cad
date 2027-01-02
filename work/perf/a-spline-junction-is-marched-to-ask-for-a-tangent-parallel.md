---
id: a-spline-junction-is-marched-to-ask-for-a-tangent-parallel
kind: issue
title: A glued junction on a spline wall is marched to ask whether it is a tangent parallel, which only two quadrics or tori can be
status: open
opened: 2026-12-31
priority: P3
cost: E
---

`fallback_section_pairs` (`crates/topo/src/boolean/ops.rs`) asks
`SectionTable::held` of every glued junction where a boolean finds no crossing,
and then `section_cert::lone_tangent_parallel`. Only cylinder × sphere,
sphere × torus, cylinder × torus and torus × torus poses can answer yes. A pair
with a spline wall is held unread, so the question marches it, and the answer is
always no.

`vtxfac::apex_line_pair` had the same order of questions, and there it cost a
cut loft's union 30 s (`speed/apex-asks-the-kinds-first`). How much it costs
here was not measured. Found by reading, in that branch's review.

`join::rides_carried` also marches a spline pair whose answer does not depend on
its section, but the join usually reads the same pair next.

**Done when** the kinds are asked before the section, with a row that a spline
junction's section is left unread by the question.
