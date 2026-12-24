//! **How a screw's wall crosses the face beside it**, read off its flat
//! section and not along its turns.

use geom_core::k_stats::prove;
use geom_core::{Decide, Interval, Margin, NonzeroSign, Sign, Vec3};

use crate::contact::ContactRead;
use crate::{ChartAxis, Pcurve};
use geom::Surface;

/// **The crossing along an edge of a screw's wall**: along a strut the two
/// walls of one screw meet at the angle that their sections make at the
/// shared corner, and along a rim a wall meets the plane square to the axis
/// at the angle that the screw's climb sets, at every point of the section
/// ([`geom::surfaces::screw_fit::ScrewNet::along_strut`],
/// [`geom::surfaces::screw_fit::ScrewNet::along_row`]).
///
/// The sign is that of `(n × n')·τ`, `n` the first face's chart normal and
/// `τ` the edge's way, proved over the whole column or row of the net and so
/// over every part of it. `None` where neither face is a screw's wall, and
/// where the edge is not such a one or the sign is not proved: the reader
/// that then goes the general way is reported.
pub(crate) fn crossing<T: Decide>(
    faces: [(&Surface<T>, Option<&Pcurve<T>>); 2],
) -> Option<NonzeroSign> {
    if faces.iter().all(|(s, _)| s.screw().is_none()) {
        return None;
    }
    let read = proved(faces);
    if read.is_none() {
        for (wall, _) in faces {
            geom::surfaces::screw::screw_took_general_route(wall, "the contact along an edge");
        }
    }
    read
}

fn proved<T: Decide>(faces: [(&Surface<T>, Option<&Pcurve<T>>); 2]) -> Option<NonzeroSign> {
    let line = |k: usize| match faces[k].1? {
        Pcurve::IsoLine { line, rate, .. } => {
            let way = prove(ContactRead::ScrewWay, Margin::sign_of(*rate)).ok()?;
            Some((line.axis, line.value.point_value()?, way))
        }
        _ => None,
    };
    let net = |k: usize| faces[k].0.approx().and_then(|a| a.screw_net());
    let (turned, way) = match [net(0), net(1)] {
        [Some(plus), Some(minus)] => {
            let ((a, u, way), (b, w, _)) = (line(0)?, line(1)?);
            if a != ChartAxis::U || b != ChartAxis::U {
                return None;
            }
            (plus.along_strut(&minus, (u, w))?, way)
        }
        [Some(wall), None] | [None, Some(wall)] => {
            let k = usize::from(faces[0].0.screw().is_none());
            let (axis, _, way) = line(k)?;
            let Surface::Plane { frame } = faces[1 - k].0 else {
                return None;
            };
            if axis != ChartAxis::V {
                return None;
            }
            let bracket = |x: T| x.structure_ends().map(Interval::from);
            let n = frame.axis();
            let turned = wall.along_row(Vec3::new(bracket(n.x)?, bracket(n.y)?, bracket(n.z)?))?;
            (if k == 0 { turned } else { -turned }, way)
        }
        [None, None] => return None,
    };
    let sign = prove(ContactRead::ScrewCrossing, Margin::sign_of(turned)).ok()?;
    match (sign, way) {
        (Sign::Zero, _) | (_, Sign::Zero) => None,
        (a, b) if a == b => Some(NonzeroSign::Positive),
        _ => Some(NonzeroSign::Negative),
    }
}
