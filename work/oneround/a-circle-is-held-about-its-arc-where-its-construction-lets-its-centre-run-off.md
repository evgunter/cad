---
id: a-circle-is-held-about-its-arc-where-its-construction-lets-its-centre-run-off
kind: unit
title: a circle is held about its arc where its construction lets its centre run off, as the ellipse is (Ev's scope call at proposal)
status: open
opened: 2026-12-19
priority: P3
cost: X
points: 24
---


From the reach-lengths design fork on `[ev]` PR 9580 (both designers agree on the state; whether to build it is Ev's scope call, asked when this unit is proposed).

**The class (N3).** A circle, sphere, cylinder or torus whose radius or centre passes the run's rounding reach: at the default ε, R over 2.53e6 m on a definitely curved piece (a chord of at least about 0.45 m, a sag under about 49 nm per square metre of chord); at the least ε, R over 3.47 km (a 50 mm mirror of radius 5 km). PR 9580 refuses it at the door, naming the ε that admits it.

**The state.** Re-posing already says "a conic is … held about its centre or about a point of the arc it serves; … a construction whose centre runs off at a pose it can reach holds the arc". The ellipse does this (`Held::Arc`, which lists only its anchor in `StoredLengths`); the circle, a conic, does not yet. A circle is held by its construction, the same at every size: a three-point, bulge or computed arc holds the arc, and import holds the arc from the edge's ends. A closed form that reads the centre as a point (the sphere–torus gap, coaxial tube, cone–sphere, pair sections) derives it, and refuses at that reading past the reach, so the refusal moves from the body to the one operation. A sphere, cylinder or torus made from a held arc is held about the same point. That is new text.

**The question for Ev**, drafted by a designer (`round-3/B.md` §4): "Hold a circle about a point of its arc wherever its construction's centre can run off, as the ellipse is held, so that near-flat arcs build and only a pair closed form through the far centre refuses? Yes: the arc unit follows the cone unit. No: such arcs stay refused at the door, with the admitting tolerance named, and Re-posing's sentence is narrowed from 'a conic' to 'an ellipse'."

The size (unchecked): about 3,200 source sites in about 700 files. XL.

**Priced by hand, 24 points:** about three hard units' worth, since the local form reaches about 3,200 sites in about 700 files, four carrier kinds, and the closed forms that read a centre. Re-price it when it is proposed.
