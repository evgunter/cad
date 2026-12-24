---
id: part-per-node-logs-dropped-with-nested-evaluation
kind: issue
title: A part's per-node verdict and escalation logs are dropped with its nested Evaluation
status: open
opened: 2026-09-05
refs: [1969]
priority: P2
cost: M
design: true
---

## What

An instantiated part evaluates as its own nested `Evaluation`
(`crates/editor-core/src/eval/parts.rs`, `resolve_and_evaluate`), and
every node of that evaluation records its own verdict and escalation
frame. `PartValue` keeps `body`, `names` and `contacts` only, so the
nested evaluation — and with it the part's per-node logs — is dropped
at the end of the part cache's miss path. Measured (PR #1969's nesting
row): the part evaluated directly records 724 verdicts on its nodes;
the instantiate node records the placing op's own 466; nothing
surfaces the 724 through the instantiator.

## Consequence

`resolve::vdiff` cannot attribute a flip INSIDE an instantiated part
to anything — the assembly's per-node logs hold only placement and
validation decisions — so a NAMING-DESIGN N5 diagnosis of a part-level
predicate flip is unreachable from the assembly document.

## Shape to decide

Which node owns a part's decisions. Options: `PartValue` retains the
nested evaluation's per-node logs and the instantiate node's value
exposes them keyed by (instance, inner node); or the part's own
document is the place to diff (the assembly points at it); or the
instantiator's frame is defined as the flattened union. PR #1969 chose
none of these on purpose — its rule is "a node's log is its own op's
decisions, the same on a hit and a miss" — and this is the question
that rule leaves open.

## A reference that outlived its program (2026-10-03)

`k-stats-escalation-channel-and-redo` was PROPS' and was deleted with `work/props/` when that program closed.
It is dropped from this row's `refs:` because `refs` names live items; the
finding is unchanged and readable at `git show 63df2069c:work/props/<id>.md`,
and PROPS' done-state of record is `docs/doc-ledger/props-leaves-the-tracker.md`.

- 2026-12-23 — moved from VERDICT to DOCTAIL by `git mv` when VERDICT closed (`docs/doc-ledger/verdict-leaves-the-tracker.md`), id and body unchanged.
