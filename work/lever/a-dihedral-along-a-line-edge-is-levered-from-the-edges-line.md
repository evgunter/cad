---
id: a-dihedral-along-a-line-edge-is-levered-from-the-edges-line
kind: unit
title: A definite sign of a datum that turns about a known line is levered from that line: the line site with the curve read, and PR 7619's text
status: dispatched
opened: 2026-12-05
priority: P1
cost: H
refs: [7619, 7262, 8239]
branch: lever/line-hinge-2
---


Step 2 of the build Ev approved on PR 7619 (2026-11-24; the order is in the closed row `a-turns-lever-is-read-from-below-for-every-caller`, "Ev's answer"). Step 1 landed with PR 7262 on 2026-12-05: every levered reading the turn-lever doors feed is decided against both bounds through one door. It changed no README text and moved no verdict at finite bounds.

**Wanted.** (B) of that answer: a definite sign of a datum that turns about a known line is levered from that line, a dihedral along a line edge from the edge's line. The line site and the curve read land together, with the README text of `oneround/ev-lever-two-sided` (PR 7619's branch), which merges with the code that makes it true. Step 3 (curved edges, the joint turn) stays open behind it, with the parked row `a-curved-edges-definite-sign-is-levered-at-a-chord-off-the-tangent-ray`.

**Why it waits on PR 8239.** Since step 1 was specified, Ev approved what a definite sign over an extent is (PR 7948) and its three claim types by name (PR 8214), and the types' shape in code is with Ev (PR 8239: two doors in `geom_brep::claim`, every other deciding door answering a `Sign`). A sign levered from a known line is a claim about a known point's stand-off under that design, so this unit is cut with the definite-sign units (the scoping on the row `a-definite-sign-over-a-face-is-levered-past-its-displacement-arm`), once PR 8239 is answered, and builds on the first of them. Built before that, it would mint the sign through a door the next unit removes.

**What step 1 left for it** (from its reviews): the strip on a body at the dihedral wedge (both reviews of PR 7262, on the definite-sign row); the two doors that read a bound from below off a boundary not yet on its face (`two-doors-read-a-bound-from-below-off-a-boundary-that-is-not-yet-on-its-face`); the two edge reaches and both-bounds doors now on main beside `oneround/sector-departure`'s (`two-both-bounds-doors-and-two-edge-reaches-are-in-flight-on-two-units`).

## Added 2026-12-11 (ONEROUND, `oneround/claim-types` fix pass)

`geom_brep::claim` built no line form: an `Against::Line { line, normal }`
was the plane through the line spanned by its direction and the normal,
a second spelling of a plane carrier, and went in review (PR 9004). A
stand-off that is a distance from a line (a corner's point against a
direction out of it) comes with the unit that needs one: this one.

**Re-scoped 2026-12-18** (`oneround/dsu-rescope` @ `9eaf9633ce`, `scoping/definite-sign-2026-12-18.md` §2, U3): it waits on PR 9514 (the embed-smooth contact reader), which rewrites `edge_wedge`'s `WedgeWalk` (`after_positive` included) and `must_carry_over_edge`, and on PR 9374's question 2. It needs no line form: a line hinge between plane faces reads a vertex against the other face's plane, so the sentence above that a stand-off from a line comes with this unit is wrong; the corners unit needs one.

## Un-parked (2026-12-22)

Both waits of the 2026-12-18 re-scoping are over: PR 9514 merged on
2026-12-20, and Ev answered PR 9374's question 2 on 2026-12-17 (it merged
on 2026-12-20). PR 7619 stays open on purpose: its text merges with the
code this row builds.

- 2026-12-22: moved from ONEROUND (`work/oneround/`) to LEVER by `git mv`, id unchanged, when ONEROUND split along its question (Ev, in chat, 2026-12-22).

## Re-scoped (2026-12-23): PR 9727's meter, for the readers it leaves

Ev's answer on PR 9727 (2026-12-22) is later than PR 7619's and settles
the lever: a wedge along an edge is read by the faces' greatest parting
over the NARROWER face's run (`crates/topo/README.md`, tier 3), so
"the farther face" above is superseded. RESTFRONT's
`restfront/check4-meter` builds that meter and moves check 4 and the
readers that ask its question. This unit stacks on that branch and
moves the rest, so that every reader of a wedge along an edge shares
one meter, curved edges included:

- edges not yet stored (`topo::wedge_reach` with a carrier) and their
  callers, `euler::certify_edge_spec`, `boolean/ops::describe_edges`,
  `finish`'s seam reading;
- the edge's own wedge read at a vertex (`splitting/rules`,
  `boolean/edge_join`), as far as check4-meter leaves it;
- `slit.rs`'s rider wall;
- certification's parallelism check, capped by the same run: the row
  `a-declared-tangencys-parallelism-check-is-levered-at-a-curvature-arm-the-reach-never-caps`,
  claimed from HONEONE.

Not here: a joint turn at a pole or apex, `rim_routing`, the slit's
closed disc, and the two doors in
`two-doors-read-a-bound-from-below-off-a-boundary-that-is-not-yet-on-its-face`.

## Re-scoped (2027-01-02): what main left of it

PR 10486 built this at every door that writes an edge, and is not merged: Ev
ruled on PR 10745 that an edge is legal where its two faces part, and that
only an operation that needs to know whether it is a crease asks. PR 10868
built that. On main's rule, with a profile of a line 0.05 into an arc of
radius 1 at φ from 0 to 19 ε, every extrusion and revolution builds and stands
at rest at ε = 1e-9, 1e-6 and 1.37e-12. Of PR 10486's two families that
refused by operand order, each pose whose profile stands builds in both orders
(the first family at those three ε, the second at 1e-9).

**Built on `lever/line-hinge-2`:** two writers still asked an edge's class
only to choose how to store it, and refused where it was undecided or where a
tangency's certificate did not hold: the split's section and the Boolean's
smooth seam. Both state the row that the two charts share, as the sweeps do.
PR 7619's text lands with it, as one text with PR 7948's.

A blend still writes its contact edge as a `TangentIntersection`
(`crates/sweep/src/blend/surgery.rs`), and a split, a join or an offset of an
edge keeps what the edge states. A blend touches its support by construction,
so its certificate reads no angle, and no refusal was found there.

**Left:** the readers that need a class or a side for their own decision lever
it at the farther face's reach, or at the wall's own, and not at the narrower
face's run from the edge's line:

- the split's rule B (`crates/topo/src/splitting/rules.rs`, `edge_wedge`);
- the slit's rider wall (`crates/topo/src/boolean/slit.rs`, `walls_inside`);
- an edge join's reading at its vertex (`crates/topo/src/edge_join.rs`,
  `joined_at`);
- a blend's battery and footing, the Boolean's convexity at a join, and a
  loop's joints, all through `topo::edge_wedge`.

They wait for that run, which PR 12084 builds (RESTFRONT). No body is known
that any of them answers wrongly. 60 joints of a line into an arc, 0 to 250 ε
off tangent, were each cut by planes through the joint at four angles, and none
refuses. In 378 operations on a narrow wall beside a floor, at ε = 1e-9, the
rider's side is never what refuses. The others were not probed.
