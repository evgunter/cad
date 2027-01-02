---
id: a-word-cannot-be-engraved-or-embossed
kind: issue
title: no text: a word cannot be engraved or embossed from a font
status: parked
opened: 2026-12-23
priority: P0
cost: H
refs: [a-word-sketched-as-one-profile-refuses-multiple-outer-loops, a-profile-segment-is-a-rational-spline-and-the-nurbs-legs-lower-to-it]
blocked_on: [a-letter-of-curves-is-drawn-as-its-font-states-it, the-viewer-writes-text-in-a-sketch]
---

There is no text verb. A label is made by drawing each letter's outline
by hand, as the tour's tilted cut does for C, U and T
(`demos/tour/src/curvedcut.rs`), though the word is one profile, extruded
once and cut once.

The design is settled (PR 10202): `docs/DESIGN.md` `[variables.text]` and
`[variables.elsewhere]`, and the profile README's V4.

## The units

| unit | waits on |
|---|---|
| `a-word-sketched-as-one-profile-refuses-multiple-outer-loops` | |
| `a-published-font-reader-runs-in-the-kernel-and-answers-alike-everywhere` | |
| `a-sketch-holds-text-in-a-font-that-the-document-carries` | both |
| `the-viewer-writes-text-in-a-sketch` | the sketch's text |
| `a-document-reads-a-font-from-another-document-that-it-pins` | the sketch's text |
| `a-letter-of-curves-is-drawn-as-its-font-states-it` | the sketch's text and the next two |
| `a-persons-own-font-comes-in-cut-down-to-its-characters` | a letter of curves |
| `a-profile-holds-a-spline-segment-and-validates-it` | PLANAR's pair reader |
| `a-spline-segment-extrudes-to-its-exact-wall` | the segment |

## Done when

A word set in a font can be engraved into a flat face and embossed on
one, from Python and the viewer, and replays the same on a machine
without the font.
