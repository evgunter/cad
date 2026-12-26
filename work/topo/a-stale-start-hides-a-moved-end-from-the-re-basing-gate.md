---
id: a-stale-start-hides-a-moved-end-from-the-re-basing-gate
kind: issue
title: An edge that already misses its start is carried by the re-basing gate even where the move takes its end off the carrier
status: open
opened: 2026-12-24
priority: P3
---


## Finding

`Body::certify_rebased_run` (`crates/topo/src/euler.rs`) carries an edge
whose carrier already misses an endpoint where the re-certification fails
the same way at the ends it has now. The certification reads the start's
pin before the end's (`run_checks`, `crates/geom-brep/src/certify.rs`,
check 3) and answers with the first that refuses. So where the START is
the stale one and the run moves the END, the start's refusal answers both
times, the gate carries the edge, and nobody asked about the moved end.

Reproduced on the body of
`the_gate_carries_a_run_an_earlier_kev_had_already_made_stale`
(`crates/topo/src/euler.rs`): there the edge `s` misses its start, and
`body.certify_rebased_run(&[s's he_minus], (0, 0, 50), tol)` answers
`Ok(())` for an end 50 off its carrier.

It takes a body that arrives with such an edge: no re-basing door leaves
one, and tier 3 refuses it at rest. No operand of a verb is known to
reach it. Found while reading the checks' order for
`main-red-a-rim-near-a-node-answers-differently-by-operand-order-since-pr-9446`.

## Fix

Where the start's refusal is carried, ask again with the start at the
carrier's own (`carrier.eval(t₀)`), so the end's pin is read. Done when the
call above refuses on `EndpointEnd`.
