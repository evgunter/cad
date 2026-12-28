//! **Two corners a small angle apart at a vertex they share alone**
//! ([`leaner_corner`], [`lean_between`]): two sectors of one plane about the
//! origin `V`, each between a straight edge and an arc of a unit circle, the
//! two arcs side by side, `gap` radians apart. The planes that part them
//! hold no face, so what the quadrants lean past the arcs is all that stands
//! in the way.

use super::*;

/// The arc of a unit circle leaving `V` at the angle `at`, its centre on the
/// left (`1`) or the right (`-1`), a radian long, moved by `off` to its left.
fn arc(at: f64, side: f64, off: f64) -> (Curve3<Interval>, (Interval, Interval)) {
    let left = Vec3::new(-at.sin(), at.cos(), 0.0);
    let centre = Point3::origin() + left * (side + off);
    let circle = Curve3::Circle(geom::Circle::new(
        geom::Frame::new(centre, Vec3::new(0.0, 0.0, side), left * -side),
        geom_core::Size::fixture(1.0),
    ));
    let circle = circle.fixture_at(geom_core::lift::Embed);
    (circle, (iv0(0.0), iv0(1.0)))
}

/// Two sectors whose arcs leave `V` at `80°` and `gap` past it.
#[derive(Clone, Copy, Debug)]
struct Pair {
    gap: f64,
    /// Whether each arc bends into its own sector, away from the other's.
    apart: bool,
    /// How far each arc is moved toward the other's sector.
    over: f64,
    /// Half the width of the cells about `V`.
    reach: f64,
}

impl Pair {
    fn sectors(self) -> [Piece<'static>; 2] {
        let first = 80.0_f64.to_radians();
        let bend = if self.apart { -1.0 } else { 1.0 };
        let sector = |keys: [u64; 2], line: f64, arc, before: bool| {
            let (c, (_, t)): &(Curve3<Interval>, (Interval, Interval)) = &arc;
            let far = pmid(c.eval(*t));
            let end = (line.cos(), line.sin());
            let edges = vec![
                rim(keys[0], [11, 13], segment((0.0, 0.0), end), before),
                rim(keys[1], [11, 12], arc.clone(), !before),
            ];
            let cell = (-self.reach, self.reach);
            let ends = [(11, (0.0, 0.0)), (12, (far.x, far.y)), (13, end)];
            Piece {
                ball: Ball::holding(xy((0.0, 0.0)), xy((self.reach, self.reach))),
                ..plane_piece(edges, &ends, Vec::new(), (cell, cell))
            }
        };
        [
            sector([1, 2], 0.0, arc(first, bend, self.over), true),
            sector(
                [3, 4],
                160.0_f64.to_radians(),
                arc(first + self.gap, -bend, -self.over),
                false,
            ),
        ]
    }

    fn parted(self) -> bool {
        let [x, y] = self.sectors();
        coplanar_at_v(&x, &y)
    }
}

/// The two apart by `gap`, in cells an arc bends a fortieth of it over.
fn apart(gap: f64) -> Pair {
    Pair {
        gap,
        apart: true,
        over: 0.0,
        reach: gap.abs().min(0.2) / 40.0,
    }
}

/// **They are parted however small the angle between them is**: from half a
/// radian, which the first leans clear, to one that opens past the ends' error
/// over the cell by a factor under two. Red (from a twentieth down) if the
/// corner is not read leaning less.
#[test]
fn two_corners_a_small_angle_apart_are_parted() {
    let least = (100.0 * band().zero()).sqrt();
    for gap in [0.5, 0.05, 0.01, least] {
        assert!(apart(gap).parted(), "{gap} apart");
    }
}

/// **Two that meet are not parted, at any angle they are read at**: one over
/// the other by two of the band's zeros at the cell's reach, and by a
/// hundredth of a radian; the two arcs along one ray; arcs that leave apart
/// and bend into one another inside the cell; and each arc off the vertex by
/// more than the band, toward the other. Red if the leaner quadrant is taken
/// for the face without its arc being read inside it.
///
/// Off the vertex by less than the band, each is conceded, as it is by the
/// first lean at a wide angle; so an angle that opens over the cell by less
/// than the two ends may be off is not read either, the arcs through the
/// vertex or short of it. Red if it is.
#[test]
fn two_corners_that_meet_are_not_parted_leaning_less() {
    let reach = 0.01 / 40.0;
    let crossed = -2.0 * band().zero() / reach;
    let posed = [
        (
            "crossed",
            Pair {
                gap: crossed,
                reach,
                ..apart(0.01)
            },
        ),
        (
            "on one ray",
            Pair {
                gap: 0.0,
                reach,
                ..apart(0.01)
            },
        ),
        (
            "meeting further on",
            Pair {
                apart: false,
                reach: 0.04,
                ..apart(0.01)
            },
        ),
        (
            "overlapping",
            Pair {
                gap: -0.01,
                ..apart(0.01)
            },
        ),
    ];
    let off = Pair {
        over: 1.1 * band().zero(),
        ..apart(0.01)
    };
    let decided_by_ends = apart((40.0 * band().zero()).sqrt());
    let ends = [
        ("off the vertex", off),
        ("opening by less than the ends' error", decided_by_ends),
        (
            "the same, crossed by the ends' error",
            Pair {
                over: 0.6 * band().zero(),
                ..decided_by_ends
            },
        ),
    ];
    for (what, pair) in posed.into_iter().chain(ends) {
        assert!(!pair.parted(), "{what}: {pair:?}");
    }
}
