---
id: a-dyadic-step-is-one-unit-of-the-rings-work-whatever-its-length
kind: issue
title: A dyadic step is one unit of the ring's work whatever its length, so the bound on an ask is ten times looser in time there
status: open
opened: 2026-12-27
priority: P3
cost: E
---

Found by the review of PR 11227 (2026-12-27).

## What is so

The ring attempt's work is counted where a coefficient is made (`Rat::from_parts`,
`crates/geom-core/src/sym/rational.rs`): the steps of the gcd that brings it to lowest terms, and one unit where
the denominator is one, whatever the numerator's length. Typed digits that are only added and multiplied are
dyadic all the way, so a long product of theirs is counted as a short one.

**Measured by the review**, at opt-level 1, against the bound of 8,388,608 units (`RING_WORK`):

| coefficients | units | with the ring | without |
|---|---|---|---|
| dyadic | 7,524,992 | 4.1 s | 0.2 s |
| thirds | 6,927,973 | 0.35 s | |

The work of an ask is bounded in both. It is the time that a unit stands for that differs, about tenfold.

## The question

Whether a dyadic step counts by its length, as the words of the product that it stands for. That moves which
asks are answered, so the constant has to be taken again on the two sets of draws of PR 11227, with the dearest
proof and the cheapest miss of each kind of coefficient.

**Done** when a unit takes the same time for both to within a factor of two or three, or this row says why the
looser bound stands.
