---
id: an-image-shown-off-its-charts-rectangle-is-left-undecided
kind: issue
title: An image's reach past its chart's knot rectangle is a bound alone, so an image shown off it is left undecided
status: open
opened: 2026-12-25
priority: P3
cost: M
---


`chart_domain_limb` (`crates/geom-brep/src/ssi/certify.rs`) holds a fitted
image to its spline chart's knot rectangle by one number, the most that the
image leaves it (`ChartEscape::reach`). That is an upper bound, so past the
band it shows nothing, and the row is undecided. An image that follows an
arc 30 ε past the wall's rim is wrong at a point anyone can evaluate, and at
an enclosure a drive that splits on the answer is not ended by it.

## Way through

`k_stats::decide_measured` takes the bound and a distance measured at one
place, asked for only where the bound has not answered. The distance here is
in metres, and the reach is metered at the chart's greatest speed, so the
place's own needs the chart point it stands on: the extension's point at the
image's farthest sample, against the rectangle's edge. A piece of
`image_escape` that lies wholly past the edge names the sample.

## Done when

`a_general_row_whose_image_leaves_the_knot_rectangle_is_not_certified`
(`crates/geom-brep/src/pair_section/spline_implicit/rest_rows.rs`) holds the
followed image's 30 ε dip to a shown miss.
