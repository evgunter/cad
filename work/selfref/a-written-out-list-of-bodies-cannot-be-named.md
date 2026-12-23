---
id: a-written-out-list-of-bodies-cannot-be-named
kind: issue
title: A written-out list of bodies cannot be named, so two readers each spell it
status: open
opened: 2026-12-23
priority: P3
cost: M
---

## What

Disclosed at `crates/editor-core/REFERENCES.md:122`. `Bodies::Spelled`
(`crates/editor-core/src/operand.rs:486`) lives at the slot that reads
it. A family has a name and a written-out list does not, so two verbs
over one list hold two copies, and an edit to one leaves the other
behind.

Nobody is known to need it yet, which is why this ranks below P1.

## Done when

A list written once can be read by several slots, and one edit changes
it for all of them.
