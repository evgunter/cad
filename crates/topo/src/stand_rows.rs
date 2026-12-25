//! **What the rows of edges that stand off their face share**
//! (`crest_leg_rows`, `cone_stand_rows`, `sphere_stand_rows`,
//! `leg_over_edge_rows`): a tally of readings against the side known, a
//! region's parts at `Interval`, and the door and the parallel legs read
//! at a station.

use crate::region::{
    LegFamily, Path, Paths, QueryFoot, RegionEdge, fixture_turn_interval, read_path,
};
use geom_brep::curve_pair::on_surface::Charted;
use geom_core::{Band, Interval, Point2, Point3, Real};

/// Readings that name the right side, the wrong one, and none.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Tally {
    pub(crate) right: usize,
    pub(crate) wrong: usize,
    pub(crate) unread: usize,
}

impl Tally {
    pub(crate) fn note(&mut self, got: Option<bool>, want: bool) {
        match got {
            Some(got) if got == want => self.right += 1,
            Some(_) => self.wrong += 1,
            None => self.unread += 1,
        }
    }
}

/// A region's surface and edges at `Interval`, every number a point. The
/// region's sense bit is its caller's to carry.
pub(crate) fn enclosed(
    charted: &Charted<f64>,
    edges: &[RegionEdge<f64>],
) -> (Charted<Interval>, Vec<RegionEdge<Interval>>) {
    let edges = edges.iter().map(|e| RegionEdge {
        edge: e.edge,
        r#loop: e.r#loop,
        cycle: e.cycle,
        carrier: e.carrier.fixture_at(geom_core::lift::Embed),
        t0: Interval::from_f64(e.t0),
        t1: Interval::from_f64(e.t1),
        turn: e
            .turn
            .as_ref()
            .and_then(|_| fixture_turn_interval(e.t0, e.t1)),
        forward: e.forward,
        slit: e.slit,
        covered: Default::default(),
    });
    let surface = charted.surface().fixture_at(geom_core::lift::Embed);
    (Charted::record(charted.key(), &surface), edges.collect())
}

/// One region's stations, each its chart coordinates and whether it is in
/// the face, read by the door `contains`, and by each of the two parallel
/// legs alone.
pub(crate) fn read<T: geom_brep::ScalarLanes, D: Paths<T>>(
    region: &D,
    contains: impl Fn(Point3<T>) -> Option<bool>,
    stations: &[((f64, f64), bool)],
    band: Band,
) -> [Tally; 2] {
    let [mut door, mut legs] = [Tally::default(); 2];
    let surface = region.charted().surface();
    for &((u, v), want) in stations {
        let uv = Point2::new(T::from_f64(u), T::from_f64(v));
        door.note(contains(surface.eval(uv.x, uv.y)), want);
        let foot = QueryFoot::of_chart(surface, uv);
        for forward in [true, false] {
            let path = Path::Single {
                family: LegFamily::Parallels,
                forward,
            };
            legs.note(read_path(region, foot, path, band).ok(), want);
        }
    }
    [door, legs]
}
