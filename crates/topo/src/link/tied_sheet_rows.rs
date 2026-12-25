//! **Two sheets a corner ties are one, however long the probe**
//! ([`Picture::as_far_as`]): corners that lie within the band of each other,
//! read by directions far longer than either.

#![allow(clippy::expect_used)]

use super::{Cone, Dir, Fan, Material};
use geom_core::{Band, Point3, Tol, Vec3};

type Rays = [Vec3<f64>; 3];

/// The cone of the two corners, its sectors taken from the `first` on: each
/// is a parity reference's in turn.
fn cone(corners: [Rays; 2], first: usize) -> Cone<f64, Dir<f64>> {
    let o = Point3::origin();
    let ray = |r: Vec3<f64>| super::point_ray(o, o + r);
    let mut fans: Vec<_> = corners
        .iter()
        .flat_map(|&[a, b, c]| [(a, b), (b, c), (c, a)])
        .map(|(a, b)| Fan {
            outward: b.cross(a).normalize(),
            apex: o,
            rays: vec![ray(b), ray(a)],
        })
        .collect();
    fans.rotate_left(first);
    Cone::gathered(o, fans, Vec::new()).expect("a cone of two corners")
}

/// Whether the unit `q` is inside the corner, and how far off its planes.
fn inside([a, b, c]: Rays, q: Vec3<f64>) -> (bool, f64) {
    let off = [(a, b), (b, c), (c, a)].map(|(a, b)| a.cross(b).normalize().dot(q));
    let within = off.iter().all(|&s| s > 0.0);
    (within, off.iter().fold(1.0, |m, s| s.abs().min(m)))
}

/// **A direction clear of every sheet reads the material it is in, whichever
/// sheet the parity is taken from and however long it is.** Two corners
/// stand either side of one plane, the second apart from the first or past
/// it by a share of ε at its rays' reach, as two solids within the band may.
/// At the reach of a longer probe that share is past the band. Red where a
/// reference's side of the other sheet is read at the probe's distance.
#[test]
fn a_long_probe_reads_two_tied_sheets_as_one() {
    let zero = Band::linear(Tol::witness())
        .expect("the witness band")
        .zero();
    let v = Vec3::new;
    let mut state = 0x1234_5678_9abc_u64;
    let mut draw = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        f64::from(u32::try_from(state >> 33).expect("31 bits")) / f64::from(1_u32 << 30) - 1.0
    };
    for depth in [-0.95, 0.1, 0.95] {
        let past = depth * zero;
        let corners = [
            [v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0), v(0.0, 0.0, 1.0)],
            [v(past, 1.0, 0.25), v(-1.0, 0.0, 0.0), v(past, 0.25, 1.0)],
        ];
        for reach in [0.1, 1.0, 30.0, 1000.0] {
            let mut read = 0;
            while read < 24 {
                let q = v(draw(), draw(), draw()).normalize();
                let lies = corners.map(|corner| inside(corner, q));
                if lies.iter().any(|&(_, off)| off < 0.03) {
                    continue;
                }
                let want = if lies.iter().any(|&(within, _)| within) {
                    Material::In
                } else {
                    Material::Out
                };
                let at = super::point_ray(Point3::origin(), Point3::origin() + q * reach);
                let got = cone(corners, read % 6).material_tied(
                    at,
                    &[],
                    Band::linear(Tol::witness()).expect("the witness band"),
                );
                assert_eq!(got.ok(), Some(want), "{depth} ε, a probe of {reach}: {q:?}");
                read += 1;
            }
        }
    }
}
