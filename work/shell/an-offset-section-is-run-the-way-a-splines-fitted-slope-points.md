---
id: an-offset-section-is-run-the-way-a-splines-fitted-slope-points
kind: issue
title: An offset's section is run back or not by the slope of a spline edge's fit at its middle, which its certificate does not bound
status: open
opened: 2026-12-26
priority: P1
cost: E
---

Found by reading, 2026-12-26 (CENSUSREAD, `runs-cover-way`). **No body has been
built that shows it.**

A spline edge's certificate bounds where the fitted curve runs, within ε, and
says nothing of its slope. A bend back over less than ε is certified, inside the
edge as at its ends, and the slope there may point any way.

## What reads the slope

`crates/topo/src/offset_derive.rs`: an offset edge's new carrier is given the
old carrier's sense, or is run back to it, by the cosine between the two slopes
where the new one passes nearest the old one's middle
(`OffsetDeriveRead::SectionSense`):

- `running_with`, for a closed-form section, whose old carrier may be a spline;
- `running_as`, for a section with a spline wall (`WallSection`) and for two
  spline walls' (`pair_section`), where both carriers are fits.

Where the one or the other is bent back at that place, the section is held
running the wrong way, and its edge then runs from its stop to its start.
Whether a later certificate refuses such an edge has not been looked at: that is
the first step, and the row is P3 if one always does.

## What a fix takes

Read the sense off places: two of the old carrier, farther apart than the two
curves can stand off, and the order that the new one has them in, as
`runs_ahead` in `crates/topo/src/census/curved.rs` reads the way of a run.

A row: a spline edge bent back by less than ε at its middle, offset, whose
section runs as the edge does.
