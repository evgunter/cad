//! Rows of what a pair concedes at an edge, one distance within ε
//! ([`read_apart`], [`beside_contact_and`]): two half-planes of `z = 0` on
//! either side of the `x` axis, the plane `y = 0` between them, their shared
//! edge held on it only to the band, so each face's side is read where it lies.

use super::{
    Along, Banded, Cache, Map, On, Presented, Psi, Side, Zero, at, beside_contact_and, read_apart,
};
use crate::EdgeKey;
use geom::Surface;
use geom_core::{Band, Interval, Point3, Tol, Vec3};
use slotmap::KeyData;

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

fn vec(x: f64, y: f64, z: f64) -> Vec3<Interval> {
    Vec3::new(at(x), at(y), at(z))
}

/// One face of the pair: its side at `y = side`, dipping `dip` past it, both
/// in the band's zeros.
#[derive(Clone, Copy)]
struct Half {
    side: f64,
    dip: f64,
}

fn half(side: f64, dip: f64) -> Half {
    Half { side, dip }
}

/// Whether the face above the line and the one below it are read apart, alike
/// either way round.
fn apart(above: Half, below: Half) -> bool {
    let floor = Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), vec(0.0, 0.0, 1.0), vec(1.0, 0.0, 0.0)),
    };
    let edge = EdgeKey::from(KeyData::from_ffi(1));
    let zero = band().zero();
    let face = |h: Half, up: bool| {
        let y = h.side * zero;
        Presented {
            surface: &floor,
            map: Map::Chart,
            x: (-1.0, 1.0),
            y: if up { (y, 1.0) } else { (-1.0, y) },
            zero: Zero::Side(
                if up { Side::YLo } else { Side::YHi },
                Along {
                    edges: vec![edge],
                    vertex: None,
                    whole: false,
                    params: None,
                    on_edges: true,
                    stops: Vec::new(),
                    open: false,
                    side: None,
                    wedge: None,
                },
            ),
            corner: false,
            dip: at(h.dip * zero),
            cache: Cache::default(),
            origin: None,
        }
    };
    let (x, y) = (face(above, true), face(below, false));
    let between = || {
        let psi = Psi::Linear {
            n: vec(0.0, 1.0, 0.0),
            q: Point3::origin(),
        };
        let on = On {
            edges: Vec::new(),
            vertices: Vec::new(),
            whole: false,
            run: None,
            banded: Banded {
                edges: vec![edge],
                vertices: Vec::new(),
            },
        };
        (psi, on)
    };
    let [one, other] = [(&x, &y), (&y, &x)].map(|(p, q)| read_apart(p, q, between(), band()));
    assert_eq!(one, other, "either face first");
    one
}

/// **Two faces that dip past their shared line toward one another concede one
/// distance**: 0.4 ε each is within it, and 0.6 ε each is not, though each
/// alone is. Red if a face's dip is held within ε for itself.
#[test]
fn two_dips_are_within_eps_together() {
    assert!(apart(half(0.0, 0.0), half(0.0, 0.0)), "no dip");
    assert!(apart(half(0.0, 0.4), half(0.0, 0.4)), "0.4 ε each");
    assert!(!apart(half(0.0, 0.6), half(0.0, 0.6)), "0.6 ε each");
    assert!(apart(half(0.0, 0.6), half(0.0, 0.0)), "0.6 ε above");
    assert!(apart(half(0.0, 0.0), half(0.0, 0.6)), "0.6 ε below");
}

/// **A dip counts with how far the sides already lie past each other**: 0.6 ε
/// of the one with 0.6 ε of the other refuses, and 0.4 ε with 0.4 ε does not.
/// Red if the sides' own error is held beside the dip.
#[test]
fn a_dip_and_an_overlap_of_the_sides_are_within_eps_together() {
    for (above, below) in [
        (half(-0.6, 0.6), half(0.0, 0.0)),
        (half(-0.6, 0.0), half(0.0, 0.6)),
        (half(0.0, 0.6), half(0.6, 0.0)),
        (half(-0.3, 0.3), half(0.3, 0.3)),
    ] {
        assert!(!apart(above, below), "1.2 ε");
    }
    assert!(apart(half(-0.4, 0.4), half(0.0, 0.0)), "0.8 ε above");
    assert!(
        apart(half(-0.2, 0.2), half(0.2, 0.2)),
        "0.8 ε, a quarter each"
    );
}

/// **What counts of two sides is how far they lie past each other, and not how
/// far each lies off the plane**: 0.9 ε each toward the other face's side is
/// 1.8 ε, and refuses; both 0.9 ε up, or 0.9 ε apart, overlap nowhere, and the
/// gap between two sides is taken from what their dips overlap. Red if the
/// sides are added by size, or each is held within ε for itself.
#[test]
fn two_sides_off_the_plane_concede_what_they_overlap() {
    // One overlap of 0.9 ε, whichever side makes it, is within ε.
    for (above, below) in [(-0.9, 0.0), (0.0, 0.9), (-0.45, 0.45)] {
        assert!(apart(half(above, 0.0), half(below, 0.0)), "0.9 ε in all");
    }
    assert!(!apart(half(-0.9, 0.0), half(0.9, 0.0)), "0.9 ε each");
    assert!(apart(half(0.9, 0.0), half(0.9, 0.0)), "both up");
    assert!(apart(half(0.9, 0.9), half(0.9, 0.0)), "both up, and a dip");
    assert!(
        !apart(half(0.9, 0.9), half(0.9, 0.9)),
        "both up, and two dips"
    );
    assert!(
        apart(half(0.9, 0.9), half(-0.9, 0.9)),
        "1.8 ε apart, and two dips"
    );
}

/// **A contact's depth and a dip beside it are one distance**: a rate of
/// `√(2·κ·d)` against a curvature `κ` is a depth of `d`. Red if the two are
/// decided apart.
#[test]
fn a_contacts_depth_and_a_dip_are_within_eps_together() {
    let (kappa, zero) = (0.5, band().zero());
    let read = |depth: f64, dip: f64| {
        let rate = (2.0 * kappa * depth * zero).sqrt();
        beside_contact_and(at(dip * zero), at(kappa), at(rate), band(), None).is_ok()
    };
    assert!(read(0.6, 0.0) && read(0.4, 0.4), "within");
    assert!(!read(0.6, 0.6) && !read(1.1, 0.0), "past");
}
