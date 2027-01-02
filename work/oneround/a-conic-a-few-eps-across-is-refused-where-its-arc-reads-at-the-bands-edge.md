---
id: a-conic-a-few-eps-across-is-refused-where-its-arc-reads-at-the-bands-edge
kind: issue
title: An arc of a conic a few ε across is refused where its farthest point, or its own middle, reads at the band's edge
status: open
opened: 2027-01-02
priority: P3
cost: E
---

**A few arcs, nearly all of conics 5 to 30 ε across, are refused beside a sphere or a round wall
where the first harmonic of the squared distance named one touch.** The distance
pose (`geom_brep::conic_distance`) answers hundreds of times as many that the
harmonic refused, so this is what is left, and not a step back. In 216,000 draws
beside walls and spheres, at the three ε, they are 19, one of them of a conic 420 ε
across and one of a 0.7 mm circle at the least ε.

Two causes, each read on the poses:

- **The arc's farthest point stands at ε.** `curve_face::pose`'s `conic_round` asks
  whether the whole arc lies on the surface (`unless_lies`), and that reader stops
  on a kernel limit: the arc's far end stands 1.00 to 1.25 ε off, and the bound
  can't say to which side of ε. Twelve of the 19. `conic_round` hands the walk an arc that reads in the
  band's gap, and not one that stops so.
- **The touch's side reads in the gap** (`ConicQuadricRead::SubSide`, at 2.5 to
  5.3 ε), most on a conic whose farthest point stands 10 ε off. Seven of the 19.

Two poses, as `f64`:

- ε 1e-9, a circle beside a wall. Centre `[-0.08641796707708324, 0.7907320943294429,
  -0.27974283380383025]`, normal `[-0.8672182776129067, -0.2700641977579112,
  0.41832736948887234]`, u `[-0.46424395415713643, 0.7422934120689773,
  -0.48319565543115395]`, radius `1.789303396439213e-8`, arc `(5.642172534337547,
  5.718661669560131)`. The wall: origin `[-0.037436496360161, 0.8903652520423782,
  -0.31209974588497746]`, axis `[-0.0337790115558978, 0.3236872692262149,
  0.9455609605515566]`, radius `0.11564133013885049`. The arc runs from 1.0006 to
  0.991 ε off.
- ε 1e-6, an ellipse beside a sphere. Centre `[-0.005702731061317793,
  0.17753962489738662, 0.043625165730763894]`, normal `[0.9185557723483346,
  -0.2136746838557279, 0.3325634113439261]`, u `[0.03607360363066322,
  -0.7924894336719184, -0.6088178649148362]`, semi-axes `1.5548015786092523e-5` and
  `5.00862749980007e-6`, a full turn from `0.6843404892301701`. The sphere: centre
  `[0.02811906360169325, 0.20654474062570483, -0.007169513604939004]`, radius
  `0.06756239905424952`.

**To try for the first**: an arc whose reader stops on a kernel limit goes to the
walk, as one that reads in the gap does.

**Done when** the first pose reads a touch or lies, in a row, and the second is
explained, and answers or is a row that says why it can't.
