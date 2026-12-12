//! **The apex reader**: a link holding a cone's apex, read as the nappes
//! of its rulings ([`at_apex`]).

use super::*;

/// **A link holding a cone's apex**, read as the nappes of its rulings
/// ([`super::super::ApexLobe`]): the lobes make whole nappes ([`whole_nappes`]);
/// the link holds no horn; every sector's plane holds each nappe
/// strictly to one side, read at the axis point of the rulings' circle
/// at the arm with the circle's spread off the plane charged; each two
/// nappes read apart or nested ([`rulings_against`]); the rest of the
/// link reads one material ([`one_material`] over it); a nappe inside
/// no other reads its axis decidedly outside that material where the
/// cone's is inside it (a thorn), inside it where the cone's is round
/// it (a needle); and a nappe inside another is a needle where the
/// least nappe round it is a thorn, a thorn where it is a needle. A
/// whole plane about the point holding rulings decidedly on both
/// sides, two nappes with rulings of one decidedly on both sides of
/// the other, an axis read decidedly on the other side of the rest's
/// material, or a nappe nested in one of its own kind is a
/// [`TouchVerdict::Crossing`]; a side left in band is
/// [`TouchUnread::InBand`]; anything else is
/// [`crate::CurvedUnread::NoTangentPlane`], the apex refused. The
/// argument: `crates/topo/README.md`, beside the first-order one.
pub(super) fn at_apex<T: Decide>(
    link: &Link<T, Dir<T>>,
    band: Band,
    rd: Reading<T>,
) -> TouchVerdict {
    let p = link.cone.p;
    let (nappes, l) = match whole_nappes(link, rd) {
        Ok(nappes) => nappes,
        Err(why) => return why,
    };
    if !link.horns.is_empty() {
        return apex_unread();
    }
    if let Some(cut) = off_planes(link, &nappes, l, rd) {
        return cut;
    }
    let round = match nesting(l, &nappes, rd) {
        Ok(round) => round,
        Err(why) => return why,
    };
    let thorn = |k: usize| nappes[k].cone.material_inside();
    // A nappe nested in one of its own kind winds a third value.
    if (0..nappes.len()).any(|j| round[j].is_some_and(|i| thorn(i) == thorn(j))) {
        return TouchVerdict::Crossing;
    }
    let outer = || (0..nappes.len()).filter(|&j| round[j].is_none());
    let pieces: Vec<_> = (0..link.cone.sectors.len())
        .map(|k| {
            super::super::TangentPiece::Sector(super::super::FaceSector {
                sector: link.cone.sectors[k].clone(),
                face: link.faces[k].clone(),
            })
        })
        .collect();
    // No other sheet: thorns alone rest; a needle's void no material
    // round it decides.
    if pieces.is_empty() {
        return if outer().all(thorn) {
            TouchVerdict::Rest(Rest { _sealed: () })
        } else {
            apex_unread()
        };
    }
    let rest = match Link::of_tangent(p, pieces) {
        Ok(rest) => rest,
        Err(why) => return TouchVerdict::Unread(why),
    };
    match one_material_tangent(&rest, band) {
        TouchVerdict::Rest(_) => {}
        other => return other,
    }
    let mut refused: Option<TouchUnread> = None;
    for j in outer() {
        let want = if thorn(j) {
            super::super::Material::Out
        } else {
            super::super::Material::In
        };
        match nappes[j]
            .centre(l)
            .and_then(|c| rest.cone.material_round(c, rd))
        {
            Some(around) if around == want => {}
            // The nappe winds a third value beside the rest's two.
            Some(super::super::Material::In | super::super::Material::Out) => {
                return TouchVerdict::Crossing;
            }
            Some(super::super::Material::On(_) | super::super::Material::Boundary) => {
                refused = Some(TouchUnread::Curved(CurvedUnread::NoTangentPlane));
            }
            None => refused = refused.or(Some(TouchUnread::InBand)),
        }
    }
    refused.map_or(
        TouchVerdict::Rest(Rest { _sealed: () }),
        TouchVerdict::Unread,
    )
}

/// A ruling's side of a plane at the nappe's arm
/// ([`metric::rise_sign`]): every ruling a nappe reads is one
/// ([`at_apex`]).
fn rise_sign<T: Decide>(
    name: &'static str,
    arm: geom_brep::LeverBounds<T>,
    (u, n): (Vec3<T>, Vec3<T>),
    rd: Reading<T>,
) -> Option<Sign> {
    metric::rise_sign((name, super::super::LINK_NAPPE_STRADDLE), arm, (u, n), rd)
}

/// An apex its nappes do not decide ([`at_apex`]).
fn apex_unread() -> TouchVerdict {
    TouchVerdict::Unread(TouchUnread::Curved(CurvedUnread::NoTangentPlane))
}

/// An apex a reading of its nappes leaves in band ([`at_apex`]).
fn apex_in_band() -> TouchVerdict {
    TouchVerdict::Unread(TouchUnread::InBand)
}

/// **Every nappe held off every sector's plane** ([`at_apex`]): `None`
/// where each plane holds each nappe strictly to one side, read at the
/// axis point of the rulings' circle at the arm `l` with the circle's
/// spread off the plane charged. Otherwise the verdict: a whole plane
/// with rulings decidedly on both sides is a crossing, a half-plane so
/// cut is not read, and a side left in band refuses in band.
fn off_planes<T: Decide>(
    link: &Link<T, Dir<T>>,
    nappes: &[WholeNappe<T>],
    l: geom_brep::LeverBounds<T>,
    rd: Reading<T>,
) -> Option<TouchVerdict> {
    let plain = Reading::plain(rd.band);
    for n in nappes {
        let axis = n.axis;
        let (cos, sin) = (n.cone.half_angle.cos(), n.cone.half_angle.sin());
        for t in &link.cone.sectors {
            let m = t.outward;
            // The rulings' heights off the plane are the circle's
            // centre's, give or take its spread off the plane.
            let circle = |at| {
                Distance::circle_off(
                    UnitVec3::squared(axis),
                    n.cone.half_angle,
                    UnitVec3::squared(m),
                    at,
                )
            };
            if matches!(
                metric::settle_charged_at_arm(
                    (LINK_PLANE, super::super::LINK_NAPPE_STRADDLE),
                    l,
                    rd.band,
                    |at| {
                        let [centre, spread] = circle(at);
                        (centre, rd.charged(spread))
                    },
                )
                .map(|d| d.sign),
                Ok(Sign::Positive | Sign::Negative)
            ) {
                continue;
            }
            // The two rulings farthest off the plane either way, read
            // only for a straddle (both on one side is the charged
            // reading above), and only where the spread is decided:
            // the direction toward them is the plane's normal off the
            // axis, normalized.
            let spread = metric::settle_at_arm(
                (super::super::LINK_TIE, super::super::LINK_NAPPE_STRADDLE),
                l,
                |at| circle(at)[1],
                plain,
            );
            if spread.map(|d| d.sign).ok() != Some(Sign::Positive) {
                return Some(apex_in_band());
            }
            let w = (m - axis * m.dot(axis)).normalize();
            let far = [T::one(), -T::one()]
                .map(|k| rise_sign(LINK_PLANE, l, (axis * cos + w * (sin * k), m), rd));
            return match far {
                [Some(Sign::Positive), Some(Sign::Negative)]
                | [Some(Sign::Negative), Some(Sign::Positive)] => {
                    if t.closed {
                        Some(TouchVerdict::Crossing)
                    } else {
                        Some(apex_unread())
                    }
                }
                _ => Some(apex_in_band()),
            };
        }
    }
    None
}

/// **How the nappes nest** ([`at_apex`]): for each, the least nappe
/// round it, `None` for one inside no other. Each two must read apart
/// or nested ([`rulings_against`], each against the other); two with
/// rulings of one on both sides of the other are a
/// [`TouchVerdict::Crossing`], and any other reading refuses in band.
fn nesting<T: Decide>(
    l: geom_brep::LeverBounds<T>,
    nappes: &[WholeNappe<T>],
    rd: Reading<T>,
) -> Result<Vec<Option<usize>>, TouchVerdict> {
    // `inside[j]`: the nappes whose cones hold nappe `j`'s.
    let mut inside: Vec<Vec<usize>> = vec![Vec::new(); nappes.len()];
    for i in 0..nappes.len() {
        for j in i + 1..nappes.len() {
            let reads =
                [(i, j), (j, i)].map(|(a, b)| rulings_against(l, &nappes[a], &nappes[b], rd));
            match reads {
                [Some(Rulings::Across), _] | [_, Some(Rulings::Across)] => {
                    return Err(TouchVerdict::Crossing);
                }
                [Some(Rulings::Inside), Some(Rulings::Outside)] => inside[j].push(i),
                [Some(Rulings::Outside), Some(Rulings::Inside)] => inside[i].push(j),
                [Some(Rulings::Outside), Some(Rulings::Outside)] => {}
                _ => return Err(apex_in_band()),
            }
        }
    }
    // The nappes round one are nested in each other, so the least of
    // them is the one all the others hold. Decided readings make that
    // chain (two nappes holding a third are nested or across), so one
    // that is missing is refused, not guessed.
    inside
        .iter()
        .map(|round| {
            let least = round
                .iter()
                .copied()
                .find(|&i| inside[i].len() + 1 == round.len());
            if least.is_none() && !round.is_empty() {
                return Err(apex_unread());
            }
            Ok(least)
        })
        .collect()
}

/// One whole nappe of a link ([`whole_nappes`]): its face's cone, its
/// unit axis turned toward its rulings, and one of them.
struct WholeNappe<T: Decide> {
    cone: crate::sector_face::ConeApex<T>,
    axis: super::super::Vec3<T>,
    ruling: super::super::Vec3<T>,
}

impl<T: Decide> WholeNappe<T> {
    /// **The centre of the circle the nappe's rulings meet at the arm
    /// `l`**, drawn among its rulings: a ruling and the one opposite it
    /// across the axis, each at `l`, their sum along the axis read over
    /// the far side between them, `l·cos α` deep.
    fn centre(&self, l: geom_brep::LeverBounds<T>) -> Option<Dir<T>> {
        nappe_centre(self.axis, self.ruling, l)
    }
}

/// [`WholeNappe::centre`] of the nappe of axis `axis` with the ruling
/// `ruling`: that ruling and the one opposite it across the axis, each at
/// `l`, drawn together.
fn nappe_centre<T: Decide>(
    axis: super::super::Vec3<T>,
    ruling: super::super::Vec3<T>,
    l: geom_brep::LeverBounds<T>,
) -> Option<Dir<T>> {
    let r = UnitVec3::squared(ruling);
    let opposite = UnitVec3::squared(axis * (T::from_f64(2.0) * axis.dot(r.get())) - r.get());
    Dir::drawn(
        Dir::ruling(r, l),
        T::one(),
        Dir::ruling(opposite, l),
        T::one(),
    )
}

/// **A nappe's centre is drawn among its rulings, `l·cos α` deep**: a
/// nappe of half-angle 60° about `+z`, its rulings at `l = 2`, from below
/// and above `[2, 3]`: the centre runs along the axis at `2·cos 60° = 1`
/// and `1.5`. Red where the centre is the axis at `l` itself.
#[cfg(test)]
#[test]
#[allow(clippy::expect_used)]
fn a_nappes_centre_is_its_rulings_circle_centre() {
    use geom_core::test_support::fixture_lever;
    let axis = super::super::Vec3::new(0.0, 0.0, 1.0);
    let ruling = super::super::Vec3::new(3f64.sqrt() / 2.0, 0.0, 0.5);
    let l = geom_brep::LeverBounds::Between {
        below: fixture_lever(2.0),
        above: fixture_lever(3.0),
    };
    let c = nappe_centre(axis, ruling, l).expect("two rulings across the axis");
    assert!((c.unit().get() - axis).norm() < 1e-12, "along the axis");
    let arm = c.arm();
    assert!((arm.below().length() - 1.0).abs() < 1e-12, "{arm:?}");
    assert!((arm.above().length() - 1.5).abs() < 1e-12, "{arm:?}");
}

/// Where one nappe's rulings stand against another's cone
/// ([`rulings_against`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Rulings {
    /// Every one decidedly inside it.
    Inside,
    /// Every one decidedly outside it.
    Outside,
    /// Some decidedly inside it and some decidedly outside.
    Across,
}

/// **Where the rulings of the nappe `b` stand against the cone of the
/// nappe `a`**, both about `p`, at the arm `l`; `None` where the band
/// leaves it undecided. With `θ` the angle between the axes, `b`'s
/// rulings stand between `|θ − α_b|` (the near one) and `θ + α_b` (the
/// far one) off `a`'s axis, and a point at the arm an angle `ψ` off it
/// stands `l·sin(α_a − ψ)` inside `a`'s cone. Each of the two is read
/// turned about `a`'s axis into the meridian plane of `a`'s own
/// ruling, against the cone's tangent plane along that ruling; the far
/// one also against the plane through `p` square to the axis, ahead of
/// which `θ + α_b` is under a quarter turn. The argument:
/// `crates/topo/README.md`, beside [`at_apex`]'s.
fn rulings_against<T: Decide>(
    l: geom_brep::LeverBounds<T>,
    a: &WholeNappe<T>,
    b: &WholeNappe<T>,
    rd: Reading<T>,
) -> Option<Rulings> {
    let (ca, sa) = (a.cone.half_angle.cos(), a.cone.half_angle.sin());
    let (cb, sb) = (b.cone.half_angle.cos(), b.cone.half_angle.sin());
    let (cos, sin) = (a.axis.dot(b.axis), a.axis.cross(b.axis).norm());
    // The unit toward `a`'s ruling square to its axis, and the inward
    // unit normal of the cone's tangent plane along that ruling.
    let d = a.ruling;
    let e = (d - a.axis * d.dot(a.axis)).normalize();
    let inward = a.axis * sa - e * ca;
    let at = |c: T, s: T| a.axis * c + e * s;
    let near = at(cos * cb + sin * sb, (sin * cb - cos * sb).abs());
    let far = at(cos * cb - sin * sb, sin * cb + cos * sb);
    // `near` and `far` are unit directions: `axis·c + e·s` with `(c, s)`
    // one angle's cosine and sine and `e` a unit square to the axis.
    let within = |q: Vec3<T>| rise_sign(LINK_PLANE, l, (q, inward), rd);
    let ahead = rise_sign(LINK_PLANE, l, (far, a.axis), rd);
    match (within(near), ahead) {
        (Some(Sign::Negative), _) => Some(Rulings::Outside),
        (Some(Sign::Positive), Some(Sign::Negative)) => Some(Rulings::Across),
        (near, Some(Sign::Positive)) => match (near, within(far)) {
            (_, Some(Sign::Positive)) => Some(Rulings::Inside),
            (Some(Sign::Positive), Some(Sign::Negative)) => Some(Rulings::Across),
            _ => None,
        },
        _ => None,
    }
}

/// **The link's lobes as whole nappes** ([`at_apex`]): each a spur
/// corner, or two corners of one carrier and sense, each bounded by
/// the other's two edges, their rulings decidedly apart; and every
/// ruling of a nappe's lobes at the arm (all the lobes' least reach)
/// decidedly ahead of the plane through `p` square to the nappe's
/// axis, the cone's turned toward its first ruling. The nappes and the
/// arm's length; a ruling in band of that plane, or rulings in band of
/// each other, is [`TouchUnread::InBand`], anything else no nappe
/// ([`crate::CurvedUnread::NoTangentPlane`]).
fn whole_nappes<T: Decide>(
    link: &Link<T, Dir<T>>,
    rd: Reading<T>,
) -> Result<(Vec<WholeNappe<T>>, geom_brep::LeverBounds<T>), TouchVerdict> {
    let lobes = link.lobes.as_slice();
    let Some(first) = lobes.first() else {
        return Err(apex_unread());
    };
    let l = lobes
        .iter()
        .flat_map(|a| a.ends.map(|(d, _)| d.arm()))
        .fold(first.ends[0].0.arm(), geom_brep::LeverBounds::min);
    let mut taken = vec![false; lobes.len()];
    let mut nappes = Vec::new();
    for (k, a) in lobes.iter().enumerate() {
        if taken[k] {
            continue;
        }
        taken[k] = true;
        let mut halves = vec![a];
        if !a.spur {
            let other = (k + 1..lobes.len()).find(|&j| {
                let b = &lobes[j];
                !taken[j]
                    && !b.spur
                    && a.carrier == b.carrier
                    && a.cone.sense == b.cone.sense
                    && a.ends[0].1 == b.ends[1].1
                    && a.ends[1].1 == b.ends[0].1
            });
            let Some(j) = other else {
                return Err(apex_unread());
            };
            taken[j] = true;
            halves.push(&lobes[j]);
            let [(d0, _), (d1, _)] = a.ends;
            let apart = metric::settle_at_arm(
                (super::super::LINK_TIE, super::super::LINK_NAPPE_STRADDLE),
                l,
                |at| Distance::apart_at(d0.unit(), d1.unit(), at),
                Reading::plain(rd.band),
            )
            .ok()
            .map(|d| d.sign);
            match apart {
                Some(Sign::Positive) => {}
                Some(Sign::Zero | Sign::Negative) => return Err(apex_unread()),
                None => return Err(apex_in_band()),
            }
        }
        let ruling = a.ends[0].0.unit().get();
        let axis = a.cone.nappe_axis(ruling);
        let sides: Vec<Option<Sign>> = halves
            .iter()
            .flat_map(|h| h.ends)
            .map(|(d, _)| {
                rise_sign(
                    LINK_PLANE,
                    l,
                    (d.unit().get(), axis.get()),
                    Reading::plain(rd.band),
                )
            })
            .collect();
        if sides.contains(&Some(Sign::Negative)) {
            return Err(apex_unread());
        }
        if sides.iter().any(|s| *s != Some(Sign::Positive)) {
            return Err(apex_in_band());
        }
        nappes.push(WholeNappe {
            cone: a.cone,
            axis: axis.get(),
            ruling,
        });
    }
    Ok((nappes, l))
}
