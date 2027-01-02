//! **How a screw's wall meets the face beside it**, read off its flat
//! section and not along its turns.

use geom_core::k_stats::{Magnitude, prove};
use geom_core::{
    Band, Bounds, Decide, Held, Indeterminate, Interval, Margin, NonzeroSign, Sign, Vec3,
};

use crate::contact::{Contact, ContactArms, ContactRead, Crossed, aside, crosses, touch};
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
/// Both lengths are decided at `arms`, as any face pair's are: a touch at
/// its reach, and how far the faces part, by the most that the sine is
/// anywhere along the edge, at the crossing's arm. The sign is that of `(n × n')·τ`, `n` the first face's chart
/// normal and `τ` the edge's way, proved over the whole column or row of
/// the net and so over every part of it, and refused where that does not
/// prove it: no search along the turns would read more. `None` where
/// neither face is a screw's wall, and where the edge is not such a one:
/// the reader that then goes the general way is reported.
pub(crate) fn contact<T: Decide>(
    faces: [(&Surface<T>, Option<&Pcurve<T>>); 2],
    arms: ContactArms<'_, T>,
    band: Band,
) -> Option<Result<Contact<T>, Indeterminate>> {
    if faces.iter().all(|(s, _)| s.screw().is_none()) {
        return None;
    }
    let read = proved(faces, arms, band);
    if read.is_none() {
        for (wall, _) in faces {
            geom::surfaces::screw::screw_took_general_route(wall, "the contact along an edge");
        }
    }
    read
}

fn proved<T: Decide>(
    faces: [(&Surface<T>, Option<&Pcurve<T>>); 2],
    arms: ContactArms<'_, T>,
    band: Band,
) -> Option<Result<Contact<T>, Indeterminate>> {
    let line = |k: usize| match faces[k].1? {
        Pcurve::IsoLine { line, rate, .. } => Some((line.axis, line.value.point_value()?, *rate)),
        _ => None,
    };
    let net = |k: usize| faces[k].0.approx().and_then(|a| a.screw_net());
    let (turned, (least, most), rate) = match [net(0), net(1)] {
        [Some(plus), Some(minus)] => {
            let ((a, u, rate), (b, w, _)) = (line(0)?, line(1)?);
            if a != ChartAxis::U || b != ChartAxis::U {
                return None;
            }
            let strut = plus.along_strut(&minus, (u, w))?;
            // from_f64: owed(a-screw-walls-certified-bounds-enter-as-t) — a bound:
            // the most that the sine is over the whole strut, certified
            match touch(T::from_f64(strut.sine_sup), None, arms.touching, band) {
                Ok(Magnitude::Zero) => return Some(Ok(Contact::Touching)),
                Ok(Magnitude::Positive) => {}
                Err(cause) => return Some(Err(cause)),
            }
            (strut.turned, (strut.sine_inf, strut.sine_inf), rate)
        }
        [Some(wall), None] | [None, Some(wall)] => {
            let k = usize::from(faces[0].0.screw().is_none());
            let (axis, at, rate) = line(k)?;
            let bracket = |x: T| x.structure_ends().map(Interval::from);
            let met = match (faces[1 - k].0, axis) {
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
            let turned = if k == 0 { met.turned } else { -met.turned };
            (turned, met.sine_inf, rate)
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
    let Some(arm) = arms.crossing.get() else {
        let cause = crate::dihedral_side::unread(ContactRead::Crossing, band);
        return Some(Err(cause));
    };
    // from_f64: owed(a-screw-walls-certified-bounds-enter-as-t) — a bound:
    // the least that the sine is, over the whole edge or where it is most
    let length = |sine: f64| Held::read(T::from_f64(sine)) * arm.length();
    let parted = length(most);
    Some(match crosses(parted, band) {
        Ok(true) => Ok(Contact::Crossing(Crossed {
            sign,
            parted,
            short: !matches!(aside(|| crosses(length(least), band)), Ok(true)),
        })),
        Ok(false) => Err(crate::dihedral_side::unread(ContactRead::Crossing, band)),
        Err(cause) => Err(cause),
    })
}
