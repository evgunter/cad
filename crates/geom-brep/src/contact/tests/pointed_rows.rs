//! A row that ends where its wall comes to a point ([`PosedRow::ways`]): what
//! the edge reads there, on hand-made walls whose angle is stated.

use super::super::{
    Bern, Contact, ContactArms, ContactRead, End, HeldImage, LazyArm, Leaving, NonzeroSign,
    contact_over, sides_along,
};
use super::{Debug, band, bezier, floor, held, line, wall_of};
use geom::Surface;
use geom_core::{Decide, Indeterminate, Interval, Real};

/// The way a wall leaves the `x` axis, as `(y, z)`.
type Way = [f64; 2];

/// A wall on the `x` axis from `0` to `1` that comes to a point at the origin,
/// or at the axis's far end where `mirrored`: it leaves the axis in the
/// direction `limit` as the point is reached and `far` at the other end, and
/// linearly between them, up to its distance from the axis.
fn pointed<T: Decide>(limit: Way, far: Way, mirrored: bool) -> Surface<T> {
    beside([0.0; 2], limit, far, mirrored)
}

/// [`pointed`], its next row's first point `off` the point.
fn beside<T: Decide>(off: Way, limit: Way, far: Way, mirrored: bool) -> Surface<T> {
    let next = |x: f64, [y, z]: Way, k: f64| [x, y * k, z * k];
    let mut rows = [
        vec![[0.0; 3], [0.5, 0.0, 0.0], [1.0, 0.0, 0.0]],
        vec![
            next(0.0, off, 1.0),
            next(0.5, limit, 0.5),
            next(1.0, far, 1.0),
        ],
    ];
    if mirrored {
        for row in &mut rows {
            row.reverse();
            for q in row {
                q[0] = 1.0 - q[0];
            }
        }
    }
    wall_of(&[&rows[0], &rows[1]])
}

/// The contact of two walls, or of one and a plane, along the axis; the names
/// of the decisions kept; and which way the two leave it.
struct Read<T: Decide> {
    contact: Result<Contact<T>, Indeterminate>,
    kept: Vec<&'static str>,
    sides: Option<Result<Leaving, Indeterminate>>,
}

fn read<T: Decide>(faces: [&Surface<T>; 2]) -> Read<T> {
    let arm = geom_core::test_support::fixture_lever(T::one());
    let arms = ContactArms {
        crossing: LazyArm::known(arm),
        touching: crate::ReachBounds::exact(arm),
    };
    let ends = (T::zero(), T::one());
    let axis = line([0.0; 3], [1.0, 0.0, 0.0]);
    let image = crate::Pcurve::iso_row(T::zero(), ends, ends);
    let rows = faces.map(|f| f.spline_chart().map(|_| held(f, &axis, image.clone())));
    let images = [0, 1].map(|k| (faces[k], rows[k].as_ref()));
    let bracket = geom_core::k_stats::Bracket::open();
    let contact = contact_over(images, &axis, ends, arms, band()).expect("rows of charts");
    let log = bracket.finish();
    let sides = images.map(|(face, row)| (face, row.map(HeldImage::of)));
    Read {
        contact,
        kept: log.verdicts.iter().map(|v| v.predicate.name()).collect(),
        sides: sides_along(sides, &axis, ends, arm, band()),
    }
}

/// Whether the edge crosses with the reading of an end one order down among
/// what it rests on, `None` where it does not cross.
fn closes<T: Decide>(read: &Read<T>) -> Option<bool> {
    let one_down = ContactRead::EndOrder.erased().name();
    matches!(read.contact, Ok(Contact::Crossing(_))).then(|| read.kept.contains(&one_down))
}

/// Runs `$cases` at a point, at an enclosure and at an expression, with the
/// wall's point at either end of the edge.
macro_rules! at_every_scalar {
    ($cases:ident) => {
        for mirrored in [false, true] {
            $cases::<f64>(mirrored);
            $cases::<Interval>(mirrored);
            $cases::<geom_core::Sym<f64>>(mirrored);
        }
    };
}

/// **The form divided by the factor that vanishes at an end is that form's
/// quotient at every point**, so a direction divided so keeps its direction
/// between the ends. Red where a coefficient keeps the form's own scale.
#[test]
fn a_form_is_its_quotient_times_the_factor_divided_out() {
    let forms: [&[f64]; 4] = [
        &[0.0, 3.0],
        &[0.0, 1.0, -2.0],
        &[0.0, 5.0, 1.0, 4.0],
        &[0.0, 1.0, 0.0, -3.0, 2.0],
    ];
    for form in forms {
        let start = Bern::of(form.iter().copied());
        let finish = Bern::of(form.iter().rev().copied());
        for x in [0.125, 0.5, 0.75, 1.0] {
            let want = start.at(x);
            let ends = [
                x * start.over_end(End::Start).at(x),
                x * finish.over_end(End::Finish).at(1.0 - x),
            ];
            for got in ends {
                assert!(
                    (got - want).abs() < 1e-14,
                    "{form:?} at {x}: {got} for {want}"
                );
            }
        }
    }
}

/// **An edge whose faces make an angle at the point crosses there as anywhere
/// else on it**: read between two pointed walls, and between one and a plane,
/// it takes no reading one order down. Red where the factor that vanishes at
/// the point stays in the sine, which then closes there.
#[test]
fn an_angle_at_the_point_is_read_as_one_along_the_edge() {
    fn cases<T: Decide + Debug>(mirrored: bool) {
        let up = pointed::<T>([1.0, 1.0], [1.0, 0.25], mirrored);
        let across = pointed::<T>([-1.0, 0.25], [-1.0, 1.0], mirrored);
        for (what, faces) in [("a plane", [&up, &floor()]), ("a wall", [&up, &across])] {
            let got = read(faces);
            let name = T::NAME;
            assert_eq!(
                closes(&got),
                Some(false),
                "{name}, {what}: {:?}",
                got.contact
            );
        }
    }
    at_every_scalar!(cases);
}

/// **An edge whose faces lie flat within the band touches up to the point**,
/// though the sine is zero nowhere on it but at the point. Red where the norm
/// that it is over is unbounded there, as with the factor left in.
#[test]
fn faces_within_the_band_touch_up_to_the_point() {
    fn cases<T: Decide + Debug>(mirrored: bool) {
        let lean = 0.25 * band().zero();
        let wall = pointed::<T>([1.0, lean], [1.0, -lean], mirrored);
        let on = pointed::<T>([-1.0, lean], [-1.0, lean], mirrored);
        for (what, faces) in [("a plane", [&wall, &floor()]), ("a wall", [&wall, &on])] {
            let got = read(faces).contact;
            assert!(
                matches!(got, Ok(Contact::Touching)),
                "{}, {what}: {got:?}",
                T::NAME
            );
        }
    }
    at_every_scalar!(cases);
}

/// **Faces tangent only as the point is reached do not read as if they made an
/// angle there**: the crease closes at that end, and is read one order down.
/// Red where the division goes one order further, or where the end's value is
/// taken from beside it.
#[test]
fn a_tangency_at_the_point_alone_closes_the_crease_there() {
    fn cases<T: Decide + Debug>(mirrored: bool) {
        let wall = pointed::<T>([1.0, 0.0], [1.0, 1.0], mirrored);
        let got = read([&wall, &floor()]);
        assert_eq!(closes(&got), Some(true), "{}: {:?}", T::NAME, got.contact);
    }
    at_every_scalar!(cases);
}

/// **An angle in the band as the point is reached leaves the edge
/// undecided**, whatever it is further along.
#[test]
fn an_angle_in_the_band_at_the_point_is_undecided() {
    fn cases<T: Decide + Debug>(mirrored: bool) {
        let lean = (band().zero() * band().escalate()).sqrt();
        for far in [1.0, lean] {
            let wall = pointed::<T>([1.0, lean], [1.0, far], mirrored);
            let got = read([&wall, &floor()]).contact;
            assert!(got.is_err(), "{}, {far}: {got:?}", T::NAME);
        }
    }
    at_every_scalar!(cases);
}

/// **A wall that turns over beside the point is not read by how it goes on**:
/// one that dips below the plane there turns, and one folded back on its
/// neighbour there touches it all along but does not leave the edge one way.
#[test]
fn a_fold_beside_the_point_is_seen() {
    fn cases<T: Decide + Debug>(mirrored: bool) {
        for at in [0.25, 1e-2] {
            let dips = pointed::<T>([1.0, -at], [1.0, 1.0], mirrored);
            let got = read([&dips, &floor()]).contact;
            let turns = matches!(got, Ok(Contact::Mixed { sign: true, .. }));
            assert!(turns, "{}, {at}: {got:?}", T::NAME);

            let flat = pointed::<T>([1.0, 0.0], [1.0, 0.0], mirrored);
            let folds = pointed::<T>([1.0 * at, 0.0], [-1.0, 0.0], mirrored);
            let got = read([&flat, &folds]);
            assert!(
                matches!(got.contact, Ok(Contact::Touching)),
                "{:?}",
                got.contact
            );
            let sides = got.sides.expect("two rows");
            assert!(
                !matches!(sides, Ok(Leaving::OneWay(_))),
                "{}, {at}: {sides:?}",
                T::NAME
            );
        }
        // The two controls: one that goes on across the edge, and one that
        // lies on its neighbour all along.
        for (y, way) in [(-1.0, NonzeroSign::Negative), (1.0, NonzeroSign::Positive)] {
            let flat = pointed::<T>([1.0, 0.0], [1.0, 0.0], mirrored);
            let other = pointed::<T>([y, 0.0], [y, 0.0], mirrored);
            let sides = read([&flat, &other]).sides;
            assert_eq!(
                sides.expect("two rows"),
                Ok(Leaving::OneWay(way)),
                "{}",
                T::NAME
            );
        }
    }
    at_every_scalar!(cases);
}

/// **A side is a point only where its control points are one stored point**: a
/// wall whose next row starts the least number off the point is not divided,
/// and its tangency within the band stays undecided. *Not yet* read
/// (`work/embedsmooth/a-pinned-arcs-control-points-part-by-an-ulp-beside-its-corner.md`).
#[test]
fn a_side_whose_points_part_by_the_least_number_is_no_point() {
    let lean = 0.25 * band().zero();
    for mirrored in [false, true] {
        let off = [f64::MIN_POSITIVE, 0.0];
        let wall = beside::<f64>(off, [1.0, lean], [1.0, -lean], mirrored);
        let got = read([&wall, &floor()]).contact;
        assert!(got.is_err(), "{got:?}");
    }
}

/// **A dual has no reading of one stored point**
/// ([`one_stored_point`](geom_core::bit_identity::one_stored_point)), so a wall
/// is not divided at one: an angle at the point is read one order down there,
/// with the sign that it has at a point scalar.
#[test]
fn a_dual_reads_the_angle_at_the_point_one_order_down() {
    for mirrored in [false, true] {
        fn sign<T: Decide>(mirrored: bool) -> (Option<NonzeroSign>, Option<bool>) {
            let got = read([&pointed::<T>([1.0, 1.0], [1.0, 0.25], mirrored), &floor()]);
            let sign = match got.contact {
                Ok(Contact::Crossing(crossed)) => Some(crossed.sign),
                _ => None,
            };
            (sign, closes(&got))
        }
        let (at_a_point, divided) = sign::<f64>(mirrored);
        let (at_a_dual, whole) = sign::<geom_core::Dual64>(mirrored);
        assert!(at_a_point.is_some() && at_a_point == at_a_dual);
        assert_eq!((divided, whole), (Some(false), Some(true)));
    }
}

/// **A wide box written twice is no point**: the row's end and the next row's
/// may be two members of it, so the wall may leave the edge there by what the
/// box is wide, in any direction. The honest angle that the same wall reads
/// about one number is undecided about the box. Red where one stored point is
/// taken for one point.
#[test]
fn a_box_written_twice_is_no_point() {
    let read_about = |width: f64| {
        let wide = |c: f64| Interval::from_bounds(c - width, c + width);
        let at = |x: f64, y: f64, z: Interval| {
            geom_core::Point3::new(Interval::from_f64(x), Interval::from_f64(y), z)
        };
        let exact = Interval::from_f64;
        let control = vec![
            at(0.0, 0.0, wide(0.0)),
            at(0.0, 0.0, wide(0.0)),
            at(1.0, 0.0, exact(0.0)),
            at(1.0, 1.0, exact(1.0)),
        ];
        let weights = vec![exact(1.0); 4];
        let net = geom::NurbsSurface::new(bezier(2), bezier(2), control, weights);
        let wall = Surface::Nurbs(std::sync::Arc::new(net.unwrap()));
        read([&wall, &floor()])
    };
    assert_eq!(closes(&read_about(0.0)), Some(false));
    let wide = read_about(1e-3 * band().zero()).contact;
    assert!(wide.is_err(), "{wide:?}");
}
