---
id: the-round-0-continuations-partial-resume-has-no-fixture-since-pr-7884
kind: issue
title: The round-0 sign walk's continuation resumes none of the far region at 1e-12 since PR 7884, so no row reads a continuation that resumes part of a region
status: open
opened: 2026-12-18
priority: P2
cost: E
---

Found by GREEN lane B on 2026-12-18, sorting an untracked 1e-12 red in `crates/sweep/tests/a_spiric_cut_far_off_and_turned_reads_as_at_home.rs`.

## What

`every_door_reads_a_carried_region_about_its_own_point` (`crates/sweep/tests/a_spiric_cut_far_off_and_turned_reads_as_at_home.rs:793`) reads each door of `topo::test_support::every_door` on the two tori on a bar. Its premise is that a continuation resumes some of the far region's faces and not others, so that a continuation reading only the faces it resumed as the door's whole would hold part of the region and carry none. Only the 1e-12 row exercised that: round 0 left two of the far region's three faces open there, and the test asserted the continuation resumed exactly those two.

Since PR 7884 merged (93f574113e, QUAD widest-first), round 0 meets the target on every face of the far region at 1e-12 too, so the continuation resumes none of it (`Some(0)`, where the row asserted `Some(2)`). At its first parent, aca4416afc, the row passes at 1e-12; at its merge it fails (both built locally at opt-level 1, as CI). The nightly shows it red at 1e-12 from 2026-12-07 on and green on 2026-11-26. PR 7884 reads the pinned resolution over the whole measured surface, so on this 900 m bar the far region's faces close in round 0; that is the merge's deliberate reading, and the row is re-blessed at `Some(0)` at 1e-12. What is lost is the fixture: no row now reads a continuation that resumes part of a region.

## Fix

Find a body, or a resolution, on which round 0 leaves part of a carried region open, so that the sign walk's continuation resumes some of the region's faces and not others, and assert that count there again (the `whole`/`about` reads of the continuation stay as they are). The resume count on the two tori is then free to be any value.

Reproduce: `CAD_TOLERANCE_EPS=1e-12 cargo nextest run -p sweep --ignore-default-filter -E 'test(=a_spiric_cut_far_off_and_turned_reads_as_at_home::every_door_reads_a_carried_region_about_its_own_point)'` passes with the count at `Some(0)`; at aca4416afc it reads `Some(2)`.
