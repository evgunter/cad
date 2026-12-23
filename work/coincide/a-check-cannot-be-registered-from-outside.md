---
id: a-check-cannot-be-registered-from-outside
kind: issue
title: A check cannot be registered from outside the tree: CheckId is a closed enum
status: open
opened: 2026-12-23
priority: P3
cost: H
---

## What

`crates/editor-core/CHECKS.md:136` holds what was ruled for registered
checks (Ev, 2026-08-25). `crates/editor-core/src/checks.rs:72` is a
closed enum, so a new check is a new variant in the tree.

Nobody is known to need it yet, which is why this ranks below P1.

## Done when

A caller in Rust, and one in Python, registers a check under its own
namespace, and its findings can be quieted as the tree's can. Each
recorded decision says who produced it first, as the ruling asks.
