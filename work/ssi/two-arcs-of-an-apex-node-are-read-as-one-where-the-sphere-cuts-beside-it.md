---
id: two-arcs-of-an-apex-node-are-read-as-one-where-the-sphere-cuts-beside-it
kind: issue
title: "A cone pair whose apex is a node a little inside the region's ball desyncs in some poses, two of its four arcs read as one"
status: open
opened: 2027-01-02
---

Found beside PR 12424, which did not cause it and does not cure it: main gives
the same answers.

A cone's apex lies on its partner (a cylinder, or another cone) and 5e-5 m to
8e-2 m inside the region's ball, on surfaces of about half a metre. The section
lists four arcs that end at the apex. In some poses the carry desyncs: "the
march found one loop of the section twice", or "a listed component's witness
lies on two of the march's branches". Of 600 random pairs, 125 of them with the apex
inside, 15, 2 and 4 desync at 1e-9, 1e-6 and 1.37e-12, in both operand orders.

One: a cylinder of radius 0.5 m about z; a cone with its apex at (0.5, 0, 0), axis
(0.2, 1, 0.4) and half angle 0.5; the ball about (0.2, 0.3, 0.3) that reaches
1 mm past the apex; ε 1e-9. What is not known is whether one arc is marched from
two seeds, each leaving the apex's cube on the same side, or whether two
arcs that leave the apex close together lie within each other's pads.

**One more, with the apex outside the ball**, at ε 1e-6 alone and in one order of the
operands of one random pair: the sphere passes 1e-4 m, a hundred ε, short of the
apex, and the carry answers "a listed cut end lies on no branch the march
found". The other order refuses typed. Main desyncs on both, and for another reason.
The listed cut ends stand up to 1e-5 m off the sphere, and an arc that meets the
sphere at a low angle leaves them farther from its own end than its pad.

## Done when

Each of these poses is carried, or refuses with a reason that names what is not
told apart.
