---
id: the-bottom-of-a-part-is-picked-only-by-orbiting-under-it
kind: issue
title: The bottom of a part, which the first mate usually needs, can be picked only by orbiting under it
status: open
opened: 2026-12-26
priority: P2
cost: M
---

## What

The first mate of most parts is a rest: the copy's bottom on the target's
top. The view opens from above, so the bottom is never in sight, and a pick
reaches only what is (`crates/viewer/src/pickindex.rs`). A person has to know
to orbit under the part, pick, and orbit back for the top. Nothing in the
editor's prompt says so. Seen by both reviewers of PR 11297.

## Done when

- The bottom can be picked from the view the editor opens in (a pick that
  goes on through what it is on, a hold that lists what is under the
  pointer), or the prompt says to orbit.
