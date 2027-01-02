---
id: a-spheroids-latitude-is-read-at-the-central-projection-and-not-at-the-nearest-point
kind: issue
title: A spheroid's latitude is read at a point's central projection, not at its nearest point, so a rim within ε of a tall one can image past ε
status: open
opened: 2027-01-02
priority: P2
---

Found by the review of ONEROUND's PR 12488, which reads a parallel's image on a
ball at the rim's own point.

**What happens.** The image of a point off a spheroid of radii `a` and `c` is
its central projection in the squashed chart. That stands up to
`(a² + c²)/(2ac)` times the point's distance from the surface away from the
point: 1.25 at 2:1, 1.67 at 3:1, 2.6 at 5:1 and 5.05 at 10:1. So a rim within ε
of a tall spheroid can have an image past ε, and check 4 refuses it
(`Escalated`, `MapResidual`). One pose: radii 0.4423 and 2.2114, a rim of 0.8156
of the first, half an ε inside.

400 rims a line at ε 1e-9, off the surface along its normal, by what the image
at the rim's height (before PR 12488) and the image at its point accept:

| c/a | off | both | the point's only | the height's only | neither |
|---|---|---|---|---|---|
| 1 | 0.9 ε | 56 | 344 | 0 | 0 |
| 0.4 | 0.9 ε | 33 | 204 | 0 | 163 |
| 2 | 0.9 ε | 34 | 236 | 58 | 72 |
| 3 | 0.9 ε | 24 | 197 | 117 | 62 |
| 5 | 0.5 ε | 111 | 186 | 103 | 0 |
| 10 | 0.25 ε | 154 | 150 | 96 | 0 |
| 10 | 0.5 ε | 44 | 158 | 198 | 0 |

**Who meets it.** No whole body found so far: another check refuses the same
rims first (`a-rim-within-epsilon-of-a-spheroid-is-refused-as-a-kernel-limit`;
756 bodies cut flat, none refused by this alone). With that cured, this is next.

**The cure.** The latitude of the nearest point, read at one home. Today four
places write it, and nothing holds them to each other:
`pcurve_cache`'s `PoledChart::parallel_point`, `pcurve_cache/projected.rs` (the
projected image), `mesh/src/join.rs`, and the chart's inverse
(`geom/src/chart_point.rs`).

**Its row**, for `crates/geom-brep/src/pcurve_cache/sphere_parallel_rows.rs`,
red today on 12 of its 24 poses at each of the three ε:

```rust
/// **A rim half an ε off a tall spheroid, across its surface, is imaged
/// within ε of itself.** *Red today* past a ratio of `2 + √3` of the radii:
/// the image is the point's central projection, which stands up to
/// `(a² + c²)/(2ac)` times the point's distance away from it.
#[test]
fn a_rim_within_the_band_of_a_tall_spheroid_images_within_it() {
    let band = band();
    let mut off = Vec::new();
    for polar in [2.0_f64, 5.0, 10.0] {
        for cosine in [0.1_f64, 0.5, 0.7, 0.9] {
            for share in [0.5, -0.5] {
                let sine = ((1.0 - cosine) * (1.0 + cosine)).sqrt();
                let m = (polar * cosine).hypot(sine);
                let d = share * band.zero();
                let (rho, h) = (cosine + d * polar * cosine / m, polar * sine + d * sine / m);
                let frame = tilted();
                let surface = Surface::Spheroid {
                    frame,
                    radii: geom::SpheroidRadii::fixture(1.0, polar, Tol::witness()),
                };
                let circle = Curve3::circle(
                    frame.origin() + frame.axis() * h,
                    frame.axis(),
                    geom_core::Size::fixture(rho),
                    frame.u_ref(),
                );
                let image = chart_pcurve(&circle, &surface, band).unwrap();
                if let Err(e) = PcurveCache::certify(image, 0.0, TAU, &circle, &surface, band) {
                    off.push(format!("polar {polar}, cos {cosine}, {d:e} off: {e:?}"));
                }
            }
        }
    }
    assert!(off.is_empty(), "{} refused: {off:#?}", off.len());
}
```
