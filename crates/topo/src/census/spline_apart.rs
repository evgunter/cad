//! **Whether two faces, one or both on a spline, stand apart in space**
//! ([`spline_faces_apart`]): the reading of [`mod@super::one_carrier`] for two
//! faces of one spline carrier, and of [`super::joined_rest`] for a pair that
//! Door 1 has no reading of.
//!
//! A face's cover there is its whole carrier's control net, so two parts of
//! one wall have one cover and no direction parts them. Here each face is
//! read by the part of its wall that it covers: the net restricted to a
//! chart window that holds its region ([`Part`]). Two such nets that a
//! direction parts, past what each may be off by, part the two faces. A face
//! on any other kind of carrier is read by its cover ([`Hull::Cover`]).
//!
//! **It reads where the faces are in space, and nothing of where they lie in
//! the chart**, so a carrier that crosses itself is read as any other: two
//! faces far apart in its chart may meet.
//!
//! *Not yet*: two faces that no plane parts are not shown apart, nor one
//! whose loop goes round a closed wall or is not read.

use geom_core::k_stats::{AttemptEnd, Ended, Unanswered, answered, read_in_turn};
use geom_core::scalar_map::Reads;
use geom_core::{Band, Bounds, Certifies, Interval, Margin, Point3, Real, Sign, Vec3, mid_param};

use super::one_carrier::OneCarrierRead;
use crate::body::Body;
use crate::entity::FaceKey;
use crate::live::BoundaryMember;
use crate::validate::decide;

/// How many planes across each face's edges are tried as directions.
// work-bound: cap — two faces that only a further plane parts are not shown apart, and the
// caller's reading of the pair stands
const PLANES: usize = 4;

/// The middle of `x`, which only aims a direction; `None` where it has no
/// ends.
fn middle(x: Interval) -> Option<f64> {
    let ends = x.ends()?;
    Some(mid_param(ends.lo(), ends.hi()))
}

/// The part of its wall a face covers: the wall's net restricted to a window
/// that holds the face's region, and how far the face may lie off its hull.
struct Part {
    net: geom::surfaces::Pieces,
    allowance: Interval,
    /// How far from none the sheet's truest edge is ([`true_edge`]).
    edge: Interval,
}

impl Part {
    /// `face`'s part, or `None` where its region is not shown to lie in the
    /// window of its loops.
    ///
    /// **The window holds the region** where every loop closes in the chart,
    /// every stored image is read, and at least one side of the sheet is a
    /// true edge ([`Self::edge`], which [`spline_faces_apart`] decides with
    /// the gap). Without a true side the wall is closed
    /// both ways, and a loop that closes in the chart could bound what is
    /// outside it as well as what is inside. With one, the region is bounded
    /// by its loops within the sheet, so it lies in the hull of their images,
    /// a complement's outer loop being one of them.
    ///
    /// The allowance is the zero width of `band`, within which each stored
    /// image was decided to lie on its edge ([`crate::cover::RowAllowance`]'s
    /// width, on the same terms), and the way from the sheet's end to where
    /// an image runs past it, at a bound on the sheet's speed. An image runs
    /// past by its rounding, and there the loosest bound will do: past by
    /// more, the allowance is too wide and the face is not shown apart.
    fn of<T: geom_brep::ScalarLanes + Certifies>(
        body: &Body<T>,
        face: FaceKey,
        band: Band,
    ) -> Option<Self> {
        let view = body.proven_face(face);
        let net = (view.surface().ok()?.spline_chart()?).structure_brackets()?;
        let loops = crate::cover::closed_loops(body, face)?;
        let edge = true_edge(&net);
        let mut window: Option<geom_brep::ChartWindow<Interval>> = None;
        for step in loops.iter().flat_map(|lp| &lp.steps) {
            let ((t0, t1), image, _) = step.as_ref()?;
            let read = match image.structure_brackets()? {
                Some(own) => own,
                None => geom_brep::Pcurve::General(image.net()?.structure_brackets()?),
            };
            let (t0, t1) = (t0.structure_brackets()?, t1.structure_brackets()?);
            let own = read.chart_box(t0, t1);
            window = Some(window.map_or(own, |held| held.hull(own)));
        }
        let window = window?;
        // The window's meet with the sheet along one axis, and how far past
        // the sheet's ends the window runs, in chart units.
        let clip = |(lo, hi): (Interval, Interval), (d0, d1): (Interval, Interval)| {
            let (lo, hi) = (lo.ends()?.lo(), hi.ends()?.hi());
            let (d0, d1) = (d0.ends()?.hi(), d1.ends()?.lo());
            let at = |x: f64| Interval::from_bounds(x, x);
            let past = (at(d0) - at(lo)).max(at(hi) - at(d1)).max(Interval::zero());
            let kept = (lo.max(d0), hi.min(d1));
            (kept.0 <= kept.1).then_some((kept, past))
        };
        let (u, past_u) = clip((window.u_min, window.u_max), net.knot_values_u().domain())?;
        let (v, past_v) = clip((window.v_min, window.v_max), net.knot_values_v().domain())?;
        let (su, sv) = net.stretch_sup_of_net();
        Some(Self {
            net: net.rect_pieces(u, v)?,
            allowance: band.zero_width().at::<Interval>() + past_u * su.get() + past_v * sv.get(),
            edge,
        })
    }
}

/// Whether `face`'s carrier is a spline.
pub(super) fn on_spline<T: Real>(body: &Body<T>, face: FaceKey) -> bool {
    (body.proven_face(face).surface()).is_ok_and(|s| s.spline_chart().is_some())
}

/// What holds a face, to be read along a direction.
enum Hull<T: Real> {
    /// A spline face's part of its wall.
    Part(Box<Part>),
    /// Any other face's cover ([`crate::cover::face_cover`]), and how far the
    /// face may stand past what is read off it: its own error
    /// ([`super::face_pair::face_own_error`]), or the sweep's pad for a kind
    /// of which that is not derived.
    Cover(geom::cover::Cover<T>, f64),
}

impl<T: geom_brep::ScalarLanes + Certifies> Hull<T> {
    /// What holds `face`, or `None` where nothing is shown to.
    fn of(body: &Body<T>, face: FaceKey, band: Band) -> Option<Self> {
        if on_spline(body, face) {
            return Part::of(body, face, band).map(|part| Self::Part(Box::new(part)));
        }
        // cover-reader: refuses — the cover's range along a direction is taken from the gap to a spline face's net: a looser cover leaves the two faces not shown apart
        let cover = crate::cover::face_cover(body, face, band).ok()?;
        let own = super::face_pair::face_own_error(body, face, band);
        let pad = own.map_or_else(|| crate::boxes::sweep_pad(band), geom_core::BandWidth::get);
        Some(Self::Cover(cover, pad))
    }

    /// How far the face may lie off what holds it.
    fn allowance(&self) -> Interval {
        match self {
            Self::Part(part) => part.allowance,
            &Self::Cover(_, pad) => Interval::from_bounds(pad, pad),
        }
    }

    /// `gap`, or a part's true edge where that is the lesser: both are past
    /// the band where the least of them is.
    fn with_edge(&self, gap: Interval) -> Interval {
        match self {
            Self::Part(part) => gap.min(part.edge),
            Self::Cover(..) => gap,
        }
    }

    /// How far it reaches from `from` along `n`, whatever `n`'s length;
    /// `None` where a reading has no ends.
    fn reach(&self, from: Point3<f64>, n: Vec3<f64>) -> Option<Far<'_>> {
        match self {
            Self::Part(part) => {
                let at = |x: f64| Interval::from_bounds(x, x);
                let from = Point3::new(at(from.x), at(from.y), at(from.z));
                let n = Vec3::new(at(n.x), at(n.y), at(n.z));
                part.net.reach(from, n).map(Far::Part)
            }
            Self::Cover(cover, _) => {
                // from_f64: owed(a-place-entered-through-from-f64-reads-as-a-constant-at-sym) — a
                //   place: a direction and a point chosen at f64 to read the cover along
                let at = T::from_f64;
                let (_, hi) = cover.range_along(
                    Point3::new(at(from.x), at(from.y), at(from.z)),
                    Vec3::new(at(n.x), at(n.y), at(n.z)),
                );
                Some(Far::Cover(hi.structure_ends()?.hi()))
            }
        }
    }

    /// About the middle of it, which only aims a direction.
    fn centre(&self) -> Option<Point3<f64>> {
        let along = |x: f64, y: f64, z: f64| {
            let far = |n| self.reach(Point3::origin(), n);
            let mut ends = [far(Vec3::new(-x, -y, -z))?, far(Vec3::new(x, y, z))?];
            // To a thirty-second of its width at either end: a coarser aim
            // parts fewer pairs, and past this each end of a thread's wall
            // is a cell or more a turn.
            let search = geom_core::work::Search::open();
            while let [lo, hi] = &ends
                && let Some(wide) = [lo, hi]
                    .iter()
                    .position(|end| 32.0 * end.slack() > lo.most() + hi.most())
            {
                search.round();
                ends[wide].narrow()?;
            }
            let middle = mid_param(-ends[0].most(), ends[1].most());
            middle.is_finite().then_some(middle)
        };
        Some(Point3::new(
            along(1.0, 0.0, 0.0)?,
            along(0.0, 1.0, 0.0)?,
            along(0.0, 0.0, 1.0)?,
        ))
    }
}

/// How far what holds a face reaches along a direction ([`Hull::reach`]).
enum Far<'a> {
    /// A spline face's part, narrowed as far as a reading asks.
    Part(geom::surfaces::Reach<'a>),
    /// Any other face's cover, read whole.
    Cover(f64),
}

impl Far<'_> {
    /// It reaches no farther.
    fn most(&self) -> f64 {
        match self {
            Self::Part(part) => part.most(),
            &Self::Cover(far) => far,
        }
    }

    /// No narrowing brings [`Self::most`] under it.
    fn least(&self) -> f64 {
        match self {
            Self::Part(part) => part.least(),
            &Self::Cover(far) => far,
        }
    }

    /// How much [`Self::most`] may still come in: none once it is exact.
    fn slack(&self) -> f64 {
        let (most, least) = (self.most(), self.least());
        if most > least { most - least } else { 0.0 }
    }

    fn narrow(&mut self) -> Option<()> {
        match self {
            Self::Part(part) => part.narrow(),
            Self::Cover(_) => Some(()),
        }
    }
}

/// **How far the sheet is from having no side that is a true edge**: the most
/// over its sides of the lesser of two lengths, past none where the side is no
/// point and the side across from it is another curve. A side is no point
/// where two of its control points differ, and two sides are not one curve run
/// alike where a corner of one is not the other's. A wall whose sides differ
/// elsewhere alone is answered as one with no edge. A side that is the one
/// across run the other way is a true edge: a sheet glued along the two holds
/// a Möbius strip, whose normal turns over, so no face of a solid runs across
/// them.
fn true_edge(net: &geom::NurbsSurface<Interval>) -> Interval {
    let (nu, nv) = net.control_counts();
    let at = |iu: usize, iv: usize| net.control()[iu * nv + iv];
    let widest =
        |reads: &mut dyn Iterator<Item = Interval>| reads.fold(Interval::zero(), |x, y| x.max(y));
    // How far a side's control points spread from its first.
    let row = |iv: usize| widest(&mut (1..nu).map(|iu| (at(iu, iv) - at(0, iv)).norm()));
    let column = |iu: usize| widest(&mut (1..nv).map(|iv| (at(iu, iv) - at(iu, 0)).norm()));
    let across_v = widest(
        &mut [0, nu - 1]
            .into_iter()
            .map(|iu| (at(iu, 0) - at(iu, nv - 1)).norm()),
    );
    let across_u = widest(
        &mut [0, nv - 1]
            .into_iter()
            .map(|iv| (at(0, iv) - at(nu - 1, iv)).norm()),
    );
    (across_v.min(row(0).max(row(nv - 1)))).max(across_u.min(column(0).max(column(nu - 1))))
}

/// The normals of `face`'s own plane and of the planes across its edges, the
/// first [`PLANES`] of them: a cut's own among them, which is what most often
/// parts two pieces of one wall, or one of them from a cap.
fn normals<T: geom_brep::ScalarLanes + Certifies>(
    body: &Body<T>,
    face: FaceKey,
) -> impl Iterator<Item = Vec3<f64>> {
    let across = (body.proven_face(face).boundary_by_loop())
        .flat_map(|(_, members, _)| members)
        .filter_map(|member| {
            // loop-discard: audited — a lone vertex has no face across it, and a direction less is
            // tried
            let BoundaryMember::Edge { he, .. } = member else {
                return None;
            };
            body.face_of_half_edge(body.mate(he)?)
        });
    core::iter::once(face)
        .chain(across)
        .filter_map(|on| {
            let geom::Surface::Plane { frame } = body.proven_face(on).surface().ok()? else {
                return None;
            };
            let mid = |x: T| middle(x.structure_brackets()?);
            let n = frame.axis();
            Some(Vec3::new(mid(n.x)?, mid(n.y)?, mid(n.z)?))
        })
        .take(PLANES)
}

/// **Whether two faces, one or both on a spline, are shown apart**: what
/// holds each ([`Hull`]) is parted along a direction, by a gap decided
/// positive once both allowances are taken off it, with each part's true edge
/// ([`Part::edge`]) in the one margin. That is past the band's
/// escalation width, as every gap that parts two faces is
/// ([`crate::separating`]). Two faces with no spline between them are other
/// readings', and are not shown so here.
///
/// A direction is a candidate alone, and which are tried decides only what
/// is shown: the normals of up to [`PLANES`] planes on and beside each face,
/// and the line between the two middles. They are one question, tried in turn.
pub(crate) fn spline_faces_apart<T: geom_brep::ScalarLanes + Certifies>(
    a: &Body<T>,
    fa: FaceKey,
    b: &Body<T>,
    fb: FaceKey,
    band: Band,
) -> bool {
    if !on_spline(a, fa) && !on_spline(b, fb) {
        return false;
    }
    let (Some(p), Some(q)) = (Hull::of(a, fa, band), Hull::of(b, fb, band)) else {
        return false;
    };
    let (Some(from), Some(to)) = (p.centre(), q.centre()) else {
        return false;
    };
    let directions = normals(a, fa)
        .chain(normals(b, fb))
        .chain(core::iter::once(to - from));
    let at = |x: f64| Interval::from_bounds(x, x);
    // The gap that is left ahead of `p` along `n`, with `q` beyond it, by how
    // far the two reach toward each other.
    let left = |n: Vec3<f64>, reaches: [f64; 2]| {
        let n = Vec3::new(at(n.x), at(n.y), at(n.z));
        let between = -(at(reaches[0]) + at(reaches[1]));
        let gap = between / n.norm() - p.allowance() - q.allowance();
        q.with_edge(p.with_edge(gap))
    };
    let parts = |gap: Interval| gap.ends().is_some_and(|gap| gap.lo() >= band.escalate());
    // Each reach is narrowed until the gap parts the two, or until they cross
    // past the band however far they come in, or all the way: a gap that is
    // not definite either way is decided on the nets' own. A definite one is
    // answered, and recorded, where the narrowing stopped.
    let ahead = |n: Vec3<f64>| {
        let mut ends = [p.reach(from, n)?, q.reach(from, -n)?];
        let search = geom_core::work::Search::open();
        loop {
            search.round();
            let shown = left(n, [ends[0].most(), ends[1].most()]);
            let slacker = usize::from(ends[1].slack() > ends[0].slack());
            if parts(shown) || ends[slacker].slack() == 0.0 {
                return shown.ends().map(|_| shown);
            }
            let hoped = left(n, [ends[0].least(), ends[1].least()]);
            // While nothing of one is cut there is no hope to read: its least
            // is no number's.
            if hoped
                .ends()
                .is_some_and(|hoped| hoped.hi() <= -band.escalate())
            {
                return Some(hoped);
            }
            ends[slacker].narrow()?;
        }
    };
    let gap = |direction: Vec3<f64>| {
        let gap = ahead(direction)?;
        if parts(gap) {
            return Some(gap);
        }
        Some(gap.max(ahead(-direction)?))
    };
    let read = read_in_turn(OneCarrierRead::NetsApart, directions, |direction| {
        let ended = |ending| Ended { ending, report: () };
        let Some(gap) = gap(direction) else {
            return Ok(Err(ended(AttemptEnd::Unsettled)));
        };
        Ok::<_, core::convert::Infallible>(
            match decide(OneCarrierRead::NetGap, Margin::of(gap), band) {
                Ok(Sign::Positive) => Ok(Sign::Positive),
                Ok(Sign::Zero | Sign::Negative) => Err(ended(AttemptEnd::Unread)),
                Err(in_band) => Err(ended(in_band.into())),
            },
        )
    });
    match read {
        Ok(Ok(_)) => true,
        // reader_door: door — the question's own escalation is on the record, and the caller reads the pair on
        Ok(Err(Unanswered::Escalated { .. })) => false,
        // reader_door: door — no direction tried parts the two: that answer is recorded here
        Ok(Err(Unanswered::Unrecorded { .. })) => {
            answered(OneCarrierRead::NetsApart, Sign::Negative);
            false
        }
        Err(never) => match never {},
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod rows {
    use geom_core::k_stats::Bracket;
    use geom_core::{Band, Tol};

    use super::{OneCarrierRead, spline_faces_apart};
    use crate::spline_region::rows::{ruled, sheet};

    /// The part of `ruled(rows)` over `x` (in the chart, `0..=1`) by
    /// `v0..=v1`, with a corner at each knot its sides pass, so that every
    /// side is straight.
    #[allow(clippy::cast_precision_loss)]
    fn part(
        rows: &[(f64, f64)],
        x: (f64, f64),
        (v0, v1): (f64, f64),
    ) -> (crate::Body<f64>, crate::FaceKey) {
        let n = rows.len() - 1;
        let knots = (1..n)
            .map(|i| i as f64 / n as f64)
            .filter(|&k| v0 < k && k < v1);
        let up: Vec<f64> = core::iter::once(v0).chain(knots).chain([v1]).collect();
        let near = up.iter().map(|&v| (x.1, v));
        let far = up.iter().rev().map(|&v| (x.0, v));
        sheet(&ruled(rows), &near.chain(far).collect::<Vec<_>>())
    }

    /// **The first cell cut does not answer for the ones after it**: the
    /// cell whose window reaches farthest is cut by the part's edge to just
    /// under a flat face, and the next runs five units through that face.
    /// The pair is not shown apart, and is answered as crossing: nothing is
    /// left in band, which is where the first cell's own gap lies.
    #[test]
    fn a_part_is_read_past_its_first_cell_cut() {
        let band = Band::linear(Tol::witness()).unwrap();
        let wave = [(-1.0, 10.0), (-0.5, -5.0), (0.5, 5.0), (1.0, -5.0)];
        // The first side of the wave passes z = 0 at two thirds of its cell.
        let (a, wall) = part(&wave, (0.1, 0.9), (2.0 / 9.0, 0.9));
        let square = [(-2.0, -2.0), (2.0, -2.0), (2.0, 2.0), (-2.0, 2.0)];
        for gap in [30.0, 16.0, 5.0, 1.5, 0.0] {
            let foot = gap * band.zero();
            let block = crate::test_support::prism_z::<f64>(&square, foot, 1.0, Tol::witness());
            let (b, under) = (&block.body, block.bottom_face);
            for ((x, fx), (y, fy)) in [((&a, wall), (b, under)), ((b, under), (&a, wall))] {
                let frame = Bracket::open();
                assert!(!spline_faces_apart(x, fx, y, fy, band), "{gap} ε");
                let read = frame.finish();
                assert!(
                    read.escalations.is_empty(),
                    "{gap} ε: {:?}",
                    read.escalations
                );
                assert_eq!(read.verdicts.len(), 1, "{gap} ε");
                assert_eq!(
                    read.verdicts[0].predicate,
                    OneCarrierRead::NetsApart.erased(),
                    "{gap} ε"
                );
            }
        }
    }
}
