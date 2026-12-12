---
id: projected-and-general-chart-box-past-a-nets-domain-boxes-only-the-domain
kind: issue
title: chart_box of a net image (projected or general) asked past the net's domain boxes only the part on the domain, where frame_box_clipped's doc says an end piece is stretched
status: open
opened: 2026-12-07
priority: P3
cost: E
---


## Finding

Filed by `embedchart/speed-rate-one-spelling`'s sweep (2026-12-07),
by inspection, not run. It is the sibling of the defect that unit fixed
in `ProjectedImage::rate_box`.

`Pcurve::chart_box` promises a box holding the image over `[t₀, t₁]`.
For an image of a net, a span past the net's knot domain is boxed only
on the domain:

- **Projected** (`pcurve_cache/projected.rs`): `ProjectedImage::chart_box`
  reads each overlapped piece through `frame_box_clipped`. That
  function's net arm clips the part to the piece's knots
  (`ParamRange::new(k_lo.max(a), k_hi.min(b))`), while its doc says "An
  end piece is stretched to `t0` or `t1` past the partition's end". The
  conic and line arms do stretch (`self.clip(.., (first, last), ..)`).
  The net arm does not, and it has no domain test.
- **General / fitted** (`pcurve_cache.rs`, `Pcurve::chart_box`): where
  `net_span_box` reads no restriction, the arm falls back to the whole
  net's control hull. That hull holds the image on the domain only;
  past it, `eval` extends the end span's polynomial.

`chart_box` is infallible, so the fix is either a poison window past the
domain (as a poison end already gets) or a stated precondition, with
the doc of `frame_box_clipped` corrected either way.

**Exposure.** The injectivity certificate reads `chart_box` through
`Lap::raw` (`crates/topo/src/injective.rs`, `raw` and `reduced`):
`reduced` hands on `t` itself only within the edge's span (a net image
does not extend past it, `Pcurve::extends_past_span`), and otherwise
laps clipped to `[s0, s1]`. A net image's edge span lies on the net's
domain, so the certificate is not exposed. Other `chart_box` readers
were not swept.
