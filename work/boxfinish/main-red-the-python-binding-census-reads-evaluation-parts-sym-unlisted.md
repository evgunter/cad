---
id: main-red-the-python-binding-census-reads-evaluation-parts-sym-unlisted
kind: issue
title: Main red: pncad-py's binding census fails on Evaluation::parts_sym, which 9a418e3843 added unspelled and unlisted
status: closed
opened: 2026-11-30
priority: P0
cost: E
closed: 2026-12-05
---


Filed by the TANG orchestrator (2026-11-30). Three TANG PRs (7870, 7875, 7880) hit it once their diffs selected the python suite.

## What

`crates/pncad-py` `test_binding_census::test_every_member_of_a_matched_type_is_spelled_or_listed` fails on `Evaluation::parts_sym`. The member came from BOXFINISH's session-state round 3 (commit 9a418e3843), which neither spells it in the binding nor lists it as unbound. The python suite runs only on PRs whose diff touches pncad-py or what it binds, so main's own CI does not show the red. Every such PR inherits it.

## Fix

Spell `parts_sym` in the binding, or list it with its reason, in the census's list (it is E).

## Closed

Fixed on main by `b392f201446` (2026-11-30, "binding census: Evaluation::parts_sym (main's new field) is interior"): the member is listed `INTERIOR` in `test_binding_census.py`. Read on main at `b3dc7dfb034`; ONEROUND's log records the python suite at 999 of 999 on a merge ref after it.
