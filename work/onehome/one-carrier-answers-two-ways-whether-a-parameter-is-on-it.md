---
id: one-carrier-answers-two-ways-whether-a-parameter-is-on-it
kind: issue
title: One carrier, two answers to whether a parameter is on it: NurbsCurve3's evaluators extend the end span past the domain, and the curve-pair polish iterates there, while a window refuses past its span
status: open
opened: 2026-11-16
priority: P2
cost: M
---

Found by the walk-stop fork's designers (2026-11-16); checked against main
`2c17deabf`.

One carrier answers "is this parameter on the curve" two ways:

- **Past the domain, the end span's polynomial.** `NurbsCurve3::ders1`
  (`crates/geom/src/curves/nurbs.rs:1700`) and `derivative_at`
  (`nurbs.rs:1726-1730`, "outside the domain, the end span, whose
  polynomial extension it returns as [`Self::ders1`] does") answer a
  parameter outside the domain with the end span's extension, which the
  module calls documented garbage-out (`nurbs.rs:52-58`).
- **The curve-pair polish iterates there where nothing holds it.**
  `polish::pair_held`
  (`crates/geom-brep/src/curve_pair/polish.rs:69`) takes Gauss–Newton
  steps held to each span's parameters where the span has ends, and with
  no hold on an endless span. The across-planes candidate calls it with
  `keep = |_| true` (`crates/geom-brep/src/curve_pair/pose.rs:999`), so on
  an endless span an iterate past the domain is read on the extension.
  (Before PR 7137 the pose's polish was the unheld `polish::pair`, which
  that PR deleted.)
- **A window refuses past its span.**
  `a_window_restricted_past_its_span_refuses_at_every_scalar`
  (`crates/geom-core/src/spline/blossom.rs:801`): "The piece's polynomial
  past its span is not the curve; at `f64` the default restriction answers
  NaN where the certification scalar refuses, rather than extrapolating."

- **An edge's certificate reads a span past the domain, and can call it on its
  chart.** (Found by the review of PR 10603, 2026-12-24.) A cubic on `[0, 1]`
  whose control points stand 0, 0, 0 and 0.9 ε off a plane, asked over
  `[0, 1.5]`, stands 3 ε off at its end. `read_net_bound`
  (`crates/geom-brep/src/pcurve_cache.rs:13508`) accepted it before that PR and
  does since: it bounds the net over the window, and the curve there is the end
  span's polynomial run on.
  - **Nothing asks whether the span lies in the domain.** Check 2
    (`decide_turn`, `crates/geom-brep/src/certify.rs:5938`; the spline arm at
    `:6065`) asks of a spline edge that its length is positive and its span runs
    forward.
  - **No producer was found.** A temporary probe in that arm recorded any span
    past its carrier's domain while the fast suites of `geom-brep`, `topo`,
    `step-import` and `sweep` ran at ε 1e-9 (13,774 tests): none. A control that
    also took spans ending on the domain recorded 478 in `geom-brep` alone. The
    slow rows and the other crates were not run. By reading, STEP import cuts an
    edge at a domain end or at a projected foot (`spline_end_param`,
    `crates/step-import/src/build.rs`), and the projection is clamped to the
    domain.
  - So check 2 could refuse such a span, on this evidence without turning away
    a body that is built today. PR 10603 leaves that to this row, and keeps its
    own new bound off such spans.

## Done when

A parameter past the domain reads one way at every door that evaluates the
carrier: refused, or held to the domain where a reader steps past it.

**Read the walk-stop fork first.** The open design fork `work/onehome/the-curve-pair-walks-stop-verdict-rests-on-which-heuristic-foot-it-polishes.md` may change
the fix; whoever takes this row reads that fork's outcome before writing
anything.

## Read 2026-12-26 (nothing run)

- The fork this row says to read first is closed (2026-11-21, "overtaken by
  PR 7048"): the stop reads its Gauss-Newton pair held to the spans. It no
  longer holds this row up.
- The across-planes polish still takes `|_| true`
  (`crates/geom-brep/src/curve_pair/pose.rs`), but now through
  `closest_pair` with each span's `search_run`
  (`crates/geom-brep/src/curve_pair/span.rs`). That is `None` for an endless
  span and for a whole turn of a periodic carrier, and the span's ends
  otherwise. So a spline read as an endless span is the case left there;
  whether any caller makes one was not looked at.
- Check 2 still does not ask it: the spline arm of `decide_turn`
  (`crates/geom-brep/src/certify.rs`) reads `n.knot_values().domain()` for
  the net's length only, and compares neither span end to `d0` or `d1`. The
  domain is in hand there, so the refusal could be asked at that place.
