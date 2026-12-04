---
id: a-cylinder-or-cone-reflex-line-corner-is-read-by-no-run
kind: issue
title: A reflex line corner on a cylinder or a cone (the shared line, the curve leaving onto its other side) is read by no run, where a plane's and a torus's are
status: open
opened: 2026-12-02
priority: P2
cost: E
---


## Finding

Found by `embedchart/torus-wall-corner`'s §5 sweep. `present_corner`
reads a corner from its shared line. Where the curve is not decided
onto the line's face side, it falls back to the two edges read as one
run by the curve (`run_from_line`, `Corner::run`). That fallback runs
on a plane (`Reading::PlaneLine`) and on a torus (`Reading::Line` with
a wall image). On a cylinder (`Reading::Line` with a harmonic image)
and on a cone (a focal image, which `Form::of` reads as no curve) it
does not: `present_corner`'s `Reading::Line` arm returns the line
reading's `Structural` for a reflex corner.

The run argument (`present_corner`, "one run through the vertex") is
written for any chart and any curve `present_curved` reads, so a
cylinder's harmonic curve is covered by it. The cylinder was not
opened in that unit because nothing measured needed it, and it would
move certificates on EMBEDCORNER's and EMBED's cylinder witnesses.
The unit row pinning the cylinder's reflex line corner as read by none
(`presentation_rows::…ruling_corner` reflex, "the reflex corner is
read by none") is the row to re-pin when it is opened.

The cone needs a focal image read as a curve first
(`work/embedcone/a-cones-section-arc-is-presented-as-a-curve-by-no-reading.md`).
