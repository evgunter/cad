---
id: the-python-teapot-computes-its-spout-stations
kind: issue
title: The Python teapot computes its spout's stations with sines, where the tour writes them as formulas
status: open
opened: 2026-12-26
priority: P3
cost: E
---


`TestTeapot.spout_stations` in `crates/pncad-py/tests/test_north_star.py`
computes each station of the spout's spine with `math.sin` and `math.cos`.
The tour's teapot (`spout_loft` in `demos/tour/src/teapot.rs`) writes a
station as a slide, a spin and a slide back, whose angle is a formula over
the variable `spout_bend`, so one edit bends the spout. The Python copy
cannot be edited so.

Look first whether Python reaches a loft's station moves and a formula in
each. If it does not, that is the finding, and it goes to BIND.

Found when PR 11611 respelled the tour's teapot.
