---
id: closure-escapes-weekly-count
kind: issue
title: nothing counts closure.yml reds on merged PRs per week against the re-open threshold of about two escapes a day
status: open
opened: 2026-12-05
priority: P3
cost: E
---


The tiered gate (`tiered-closure-gate`) was taken on an estimated
~0.5–1 extra main red a day, to be re-opened above about two a day.
Nothing counts them yet. Two readings would: `closure.yml` runs
concluded `failure` whose PR had merged (the jobs API plus the PR's
`merged_at`), and `work/green/main-red-closure-yml-is-red-after-pr-*`
items opened per week. A weekly line in the nightly's `ci-latency` job's
summary, with no red attached, is enough.
