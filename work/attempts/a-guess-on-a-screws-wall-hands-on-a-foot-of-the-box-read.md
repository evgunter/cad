---
id: a-guess-on-a-screws-wall-hands-on-a-foot-of-the-box-read
kind: issue
title: A point's reading on a screw's wall hands on a guessed foot, which is another place at another member, with nothing open
status: open
opened: 2026-12-29
priority: P3
cost: M
---

`spline_region::read` on a screw's wall first guesses the nearest point of the
query's own row (`nearest_on_row`), and where that guess is a foot in the trim it
hands it on. The guess is made of the values read, by comparing them, so over a box
it is the middle values' own, and each member's is a place of its own, within the
band's zero of the point. Its readers take the face's normal there
(`face_normal::spline_outward_normal_at`), and a leaf's record says nothing of the
difference. By reading, not run; main has it so.

A guess that is no foot does say so over a box (`Tried::foot`), and the walk after
it comes to one foot at every member.

**How much it may matter**: the normal turns by the wall's curvature times two
zeros between two such feet, which is under what a band decides. No leaf is known to
certify wrongly by it.

**Done** when the foot handed on is one place for all of a box, or its readers take
the normal over a patch that holds each member's.
