# Two circle arcs that cross 15ε past their corner, and validate

ε = 1.37e-12 (`CAD_TOLERANCE_EPS=1.37e-12`). Read at `3ac4a54be2`: VALID at `f64`, at
`Interval` from the same numbers as points, and at `f64` with the loop started at its second
vertex. It was not run on main. It is one of 10,000 draws at this ε.

One loop of three segments. The numbers are the `f64`s' shortest round-trip forms, so they are exact.

| | Stored start | Centre | Radius | Sweep |
|---|---|---|---|---|
| 0, arc | (2.3522825565556524, 0.3327093350701922) | (1.6907018647958494, 0.4677280707437408) | 0.6752177950056287 | -0.4957935984734093 |
| 1, arc | (2.208390141698261, 0.034233066563939006) | (1.701382551623324, 0.47915303715053353) | 0.6745446439050173 | 4.221086490186856 |
| 2, line | (1.0698947414686026, 0.2420167424865974) | | | |

As `RawLoop::new`'s table, each `Arc2 { centre, radius, sweep }`:

```rust
[
    (Point2::new(2.3522825565556524, 0.3327093350701922), Segment::Arc(Arc2 {
        centre: Point2::new(1.6907018647958494, 0.4677280707437408),
        radius: 0.6752177950056287, sweep: -0.4957935984734093 })),
    (Point2::new(2.208390141698261, 0.034233066563939006), Segment::Arc(Arc2 {
        centre: Point2::new(1.701382551623324, 0.47915303715053353),
        radius: 0.6745446439050173, sweep: 4.221086490186856 })),
    (Point2::new(1.0698947414686026, 0.2420167424865974), Segment::Line),
]
```

What `judge.py` (240 bits) finds, from the stated centres and radii:

- The corner is vertex 1. It stands 0.664ε inside arc 0's circle and 0.311ε inside arc 1's.
- The circles meet at (2.208390141712363034, 0.034233066569362507), **15.254ε from the
  corner**. That is inside both spans: 6.2e-11 of arc 0's before its end, and 7.3e-12 of
  arc 1's after its start.
- Their other root is 9.8e11ε away, on arc 1 and off arc 0.
- The circles cross there at 0.02315 rad (1.33°). Arc 1's start is 0.353ε inside arc 0's circle, and
  0.353 / 0.02315 = 15.25.
- Past the crossing arc 1 runs 48,000ε outside by 1e-6 of its span, and 1.1e10ε at the most.

I have not looked for the cause.

Rerun: `r27_from_file` in `review2_10614.rs`, with `IN` naming a file of this one line, or
`r20_corner_draws` with `HOST=c N=10000`:

```
C 2.3e-2|C 2.3522825565556524e0 3.327093350701922e-1 1.6907018647958494e0 4.677280707437408e-1 6.752177950056287e-1 -4.957935984734093e-1;C 2.208390141698261e0 3.4233066563939006e-2 1.701382551623324e0 4.7915303715053353e-1 6.745446439050173e-1 4.221086490186856e0;L 1.0698947414686026e0 2.420167424865974e-1;
```
