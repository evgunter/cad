---
id: census-lever-fixture-count-retires
kind: unit
title: lever-fixtures.counts is retired: the fixture doors are test-only by cfg
status: closed
opened: 2026-12-11
priority: P4
cost: E
refs: [8965]
closed: 2026-12-11
---

Ev approved on PR 8965 (Q2, 2026-12-11). `scripts/gates/lever-sources.sh` drops its fixture half and `scripts/gates/lever-fixtures.counts` is deleted. The fixture doors (`test_support::fixture_lever`, `Reach::fixture`, `ExtentBall::fixture`) are `#[cfg(any(test, feature = "test-support"))]`, and `test-features-dev-only.sh` keeps that feature off every non-dev edge, so production cannot reach them; the count measured test volume and raced (main red, 2026-12-10).

## Closed

2026-12-11, branch `census/lever-fixtures-retire`: the fixture half of `lever-sources.sh` and `lever-fixtures.counts` are gone.
