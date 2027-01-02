---
id: a-flat-spline-walls-section-refuses-against-the-closed-form-it-is-read-as
kind: issue
title: An edge printed within ε of both its surfaces refuses against their closed-form section where they cross at a small angle
status: closed
opened: 2026-12-27
priority: P1
cost: M
closed: 2027-01-02
---

Found by the draw of PR 11743 (2026-12-27): one body of 18 at ε 1e-6, of 51 at
1e-9 none. A loft's wall between two straight sides, drilled at a small angle.

The wall is a bilinear spline whose four corners lie in one plane, so import
reads it as a plane, and its section with the drill is the exact ellipse. The
kernel cut the edge on the spline wall, so its curve was marched, and was
certified within ε of both surfaces. The two cross at a sine of 0.296, so a
curve that near to both may stand some 3 ε from their section. This one stands
1.093e-6 m off, past the band's zero, and refuses:

> entity #484: the file's statements miss each other by at least
> 1.0929553441810854e-6 m (step_import::Reading::EdgeOnDescription), in the band

The same question was cured for a wall that stays a spline
(`an-honest-printed-section-refuses-against-the-imports-own-second-fit`,
`beside_a_wall` in `crates/step-import/src/build.rs`) and between two round
walls (`own_piece`). The branch that builds a closed form (`analytic_pair`,
its `read_section`) still asks `on_description` alone.

In files of few digits it is commoner: 4 of 90 sound files, our own bodies cut to
7, 8 and 9 digits with the last digit as their uncertainty, refuse for it at
ε 1e-9 (body 57 at 8 digits, body 66 at all three). Body 61 at 7 digits refuses
with the same words, and rightly: its print is 1.1 uncertainties off the
cylinder itself.

At ε 1e-9 it is no matter of few digits either: a loft's flat wall against a
drill, its printed edge bent 0.5e-9 m off the wall and written with every digit,
refuses as 1.04e-9 m off (the review's false-statement draw, seed 3).
Seeds 7 and 28 of that draw, flat walls with a print bent at its middle, are
this too. So is a wall that the file states as a plane: seed 24 at 9 digits, a
plane against a cylinder.

## The rule

**What the file states.** The edge's curve lies on both of its surfaces, each to
within ε_in. It does not state how far the curve is from the surfaces'
exact section. Two surfaces that cross at a sine of s let a curve within ε_in of
both stand about ε_in / s from that section.

**The sentence of DESIGN.** `[import]`, step 2: an edge recovers the description
a native edge would hold, "having verified that the file's curve lies within
ε_in of it". The description (`[edges]`) is the two surfaces and which curve of
their section. `own_piece` already reads the sentence so for two round walls, and
`beside_a_wall` for a spline wall: near the description is near both surfaces and
on the piece named. This is the same reading where the section is a closed
form, so **no new sentence is needed**. DESIGN does not spell the reading out: it is
in `own_piece`'s doc alone, and a stricter reader could take "of it" for the
distance from the curve.

**The rule.** Where a printed spline fails `on_description` against the
closed-form section in `analytic_pair`, it is the edge in its own right if:

1. the whole printed trim is certified within ε_in of both surfaces, and one arc
   of their section runs beside it from end to end in a tube of proved radius r
   (`analytic_tube_radius`, as in `own_piece`);
2. it is certified within a distance d of the built curve, with d below r and
   below the escalation of the file's band (10 ε_in today). The built curve is the
   section itself, so its points within r are on that one arc. `own_piece` needs a
   second tube there, because its built curve is a fit;
3. `cover_each_other` then holds at d: neither curve runs on past the other's ends
   or leaves out a stretch of it. It compares the two as sets of points, so a print
   that goes back along its own arc and on again is read, as on main, and the edge
   built is the arc.

The built edge stays the exact closed form, certified at ε. The move d is reported.

**"Both surfaces" are the ones that import reads.** A flat spline wall is read as a
plane that it lies within ε_in of, and the edge is held to that plane. So an edge can
stand up to 2 ε_in from the spline wall that the file states. Main holds an edge near
its closed form so too.

**What wrong body it could let in, and what stops it.**

| wrong body | stopped by |
|---|---|
| the edge on another branch of the section near by | the tube: one arc, and d < r |
| the other arc between the same ends | the finished body's check |
| an edge run round again or three times | 3 |
| a print off a surface by more than ε_in | 1 |
| an edge moved far, where the surfaces nearly touch | the cap on d, so below a sine of about 0.1 it may still refuse |

**Tried**, in a throwaway build at ε 1e-9:

- Of the 90 files at 7, 8 and 9 digits, it brings back **4** (57-n8, 66-n7, 66-n8,
  66-n9), with native counts and with volumes as near the native one as the digits
  give. d was 1.1 to 1.4 ε_in, r above 9e-3 m. Of the 36 coarse files of one
  countersunk family it brings back none.
- It brings back the body at ε 1e-6 above (d = 1.36 ε, r = 4.9e-3 m).
- False statements on an edge of bodies 3, 57 and 66: a print bent by 0.5 or 0.9
  uncertainties imports, and most of those refused before. By 1.5 or more,
  repeated or with a stretch skipped, it refuses, and so does an end moved by 1.5 or
  more. One stepped back refuses where the step is at its middle, where its sense is
  read, and elsewhere it can be read, with the right body.

Two branches of a conic nearer than 10 ε_in are never told by d: no tube can
certify under about 8 ε_in (`SSI_TUBE_RUNGS`' floor), so 8 ε_in apart the edge is
taken for neither, and says why. A hyperbola does not come here at all: import
marches it, and `own_piece` reads it as it reads two round walls.

## Closed

Built as written, in `own_piece`: one reader for a section that is fitted and one
that is known in closed form. What keeps its tube from an answer is now the
refusal, in the certificate's words. The unit row
(`a_curve_near_a_plane_and_a_cylinder_is_their_ellipse_within_the_escalation`)
is red with each guard off, and `a_flat_wall_drilled_at_a_small_angle_reads_back`
is red without the rule.

**What stops such a file next is its vertex.** Of 48 files of a flat loft wall
drilled at 0.12 to 0.3 rad, cut to 7 to 10 digits, 30 had an edge that needed this
rule. 4 of those import, and 26 refuse at
`a-vertex-near-every-surface-refuses-past-the-files-band-from-their-corner`.

Left as it was: a whole ellipse printed twice round comes in as the ellipse, with
this rule and, for an exact print, without it
(`a-whole-loop-printed-twice-round-comes-in-once-round`).
