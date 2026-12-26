//! **How a screw's wall meets the face beside it**, read off its flat
//! section and not along its turns.

use geom_core::k_stats::{Magnitude, prove};
use geom_core::{Band, Bounds, Decide, Indeterminate, Interval, Margin, NonzeroSign, Sign, Vec3};

use crate::contact::{Contact, ContactRead, Crossed, touch};
use crate::{ChartAxis, Pcurve};
use geom::Surface;

/// **The contact along an edge of a screw's wall**: along a strut the two
/// walls of one screw meet at the angle that their sections make at the
/// shared corner, and touch where the sections run smoothly on
/// ([`geom::surfaces::screw_fit::ScrewNet::along_strut`]). Along a rim a
/// wall meets the plane square to the axis at the angle that the screw's
/// climb sets, at every point of the section
/// ([`geom::surfaces::screw_fit::ScrewNet::along_row`]). Along a column it
/// meets a cylinder about the axis at the angle that its section climbs from
/// the axis at there
/// ([`geom::surfaces::screw_fit::ScrewNet::along_column`]).
///
/// A touch is decided at the reach `touching`, as any face pair's is. A
/// crossing's sign is that of `(n × n')·τ`, `n` the first face's chart
/// normal and `τ` the edge's way, proved over the whole column or row of
/// the net and so over every part of it, and refused where that does not
/// prove it: no search along the turns would read more. `None` where
/// neither face is a screw's wall, and where the edge is not such a one:
/// the reader that then goes the general way is reported.
pub(crate) fn contact<T: Decide>(
    faces: [(&Surface<T>, Option<&Pcurve<T>>); 2],
    touching: crate::ReachBounds<'_, T>,
    band: Band,
) -> Option<Result<Contact<T>, Indeterminate>> {
    if faces.iter().all(|(s, _)| s.screw().is_none()) {
        return None;
    }
    let read = proved(faces, touching, band);
    if read.is_none() {
        for (wall, _) in faces {
            geom::surfaces::screw::screw_took_general_route(wall, "the contact along an edge");
        }
    }
    read
}

fn proved<T: Decide>(
    faces: [(&Surface<T>, Option<&Pcurve<T>>); 2],
    touching: crate::ReachBounds<'_, T>,
    band: Band,
) -> Option<Result<Contact<T>, Indeterminate>> {
    let line = |k: usize| match faces[k].1? {
        Pcurve::IsoLine { line, rate, .. } => Some((line.axis, line.value.point_value()?, *rate)),
        _ => None,
    };
    let net = |k: usize| faces[k].0.approx().and_then(|a| a.screw_net());
    let (turned, rate) = match [net(0), net(1)] {
        [Some(plus), Some(minus)] => {
            let ((a, u, rate), (b, w, _)) = (line(0)?, line(1)?);
            if a != ChartAxis::U || b != ChartAxis::U {
                return None;
            }
            let strut = plus.along_strut(&minus, (u, w))?;
            // from_f64: owed(bounds-re-enter-t-through-from-computed-with-no-row) — a bound:
            // the most that the sine is over the whole strut, certified
            match touch(T::from_f64(strut.sine_sup), touching, band) {
                Ok(Magnitude::Zero) => return Some(Ok(Contact::Touching)),
                Ok(Magnitude::Positive) => {}
                Err(cause) => return Some(Err(cause)),
            }
            (strut.turned, rate)
        }
        [Some(wall), None] | [None, Some(wall)] => {
            let k = usize::from(faces[0].0.screw().is_none());
            let (axis, at, rate) = line(k)?;
            let bracket = |x: T| x.structure_ends().map(Interval::from);
            let turned = match (faces[1 - k].0, axis) {
                (Surface::Plane { frame }, ChartAxis::V) => {
                    let n = frame.axis();
                    wall.along_row(Vec3::new(bracket(n.x)?, bracket(n.y)?, bracket(n.z)?))?
                }
                (Surface::Cylinder { frame, .. }, ChartAxis::U) => {
                    let apart = crate::screw_stand::axes_apart(faces[k].0.screw()?, frame);
                    wall.along_column(at, bracket(apart)?.ends()?.hi())?
                }
                _ => return None,
            };
            (if k == 0 { turned } else { -turned }, rate)
        }
        [None, None] => return None,
    };
    let signs = prove(ContactRead::ScrewCrossing, Margin::sign_of(turned))
        .and_then(|sign| Ok((sign, prove(ContactRead::ScrewWay, Margin::sign_of(rate))?)));
    let sign = match signs {
        Err(cause) => return Some(Err(cause.erased())),
        Ok((Sign::Zero, _) | (_, Sign::Zero)) => return None,
        Ok((a, b)) if a == b => NonzeroSign::Positive,
        Ok(_) => NonzeroSign::Negative,
    };
    Some(Ok(Contact::Crossing(Crossed::everywhere(sign))))
}
