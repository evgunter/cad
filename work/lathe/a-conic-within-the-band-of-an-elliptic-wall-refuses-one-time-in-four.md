---
id: a-conic-within-the-band-of-an-elliptic-wall-refuses-one-time-in-four
kind: issue
title: A circle or an ellipse that lies within ε of an elliptic cylinder's wall refuses as unread about one time in four
status: open
opened: 2026-12-25
priority: P3
cost: M
---

Found by the delta review of PR 10976 (`review-report.md` on
`lathe/review-10976`, `review_10976_delta conic`), 2026-12-25.

`conic_elliptic::rides` (`crates/geom-brep/src/curve_face/conic_elliptic.rs`)
gives a span with no point shown off the wall to the within-band reader
(`pose::within`). Of 11,800 conics, among them the wall's own sections moved,
swollen and tilted by up to a thousand ε, about a quarter of those that do lie
within ε come back `KernelLimit`, which `slit` answers `CarrierUnread`. None is
read on or off wrongly.

**No body is known to meet it.** A round edge that lies on an elliptic wall
bounds a curved face that touches the wall, and the operand gate refuses that
pair of faces before the edge is read. It is live once two curved faces that
touch have an arm
(`an-elliptic-cylinder-has-no-section-with-a-curved-surface`). Which limit of
the reader answers, and at which poses, is not looked into.

## Done when

The conics of that campaign that lie within ε of the wall are read as lying on
it, or the reader's limit is named with the poses that meet it.
