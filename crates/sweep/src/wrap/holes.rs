//! Whether two holes of a wrapped loft keep clear of each other.

use geom_core::decision::Escalation;
use geom_core::k_stats::{ShownBy, Wanting, one_sided, prove_one_sided};
use geom_core::{Band, Decide, Indeterminate, Margin, Real, Sign, Vec2};

use super::WrapRead;
use super::outline::{Facing, Item, Outline, merged};
use crate::strut::MatchError;
use crate::swept::{SweptKind, decide};

/// **An outline as its reach in a direction is read**: each piece a point,
/// or the arc of a circle about it whose radials are within `half` of
/// `mid`.
struct Reach<T: Real> {
    centre: Vec2<T>,
    arc: Option<ReachArc<T>>,
}

struct ReachArc<T: Real> {
    radius: T,
    mid: Vec2<T>,
    half: T,
}

/// The furthest of the pieces along the unit direction `n`.
fn reach<T: Real>(pieces: &[Reach<T>], n: Vec2<T>) -> T {
    let one = T::one();
    let of = |p: &Reach<T>| {
        let at = p.centre.dot(n);
        p.arc.as_ref().map_or(at, |arc| {
            // Past the arc's last radial its end is the furthest.
            let off = arc.mid.dot(n).max(-one).min(one).acos() - arc.half;
            at + arc.radius * off.max(T::zero()).cos()
        })
    };
    let first = of(&pieces[0]);
    pieces[1..].iter().fold(first, |most, p| most.max(of(p)))
}

/// The pieces of a hole.
fn pieces<T: Decide>(hole: &Outline<'_, T>) -> Vec<Reach<T>> {
    let corners = hole.sides.iter().map(|side| Reach {
        centre: hole.point(side.a),
        arc: None,
    });
    let arcs = hole.sides.iter().filter_map(|side| match side.kind.get() {
        SweptKind::Line { .. } => None,
        SweptKind::Arc { arc, turn, radials } => {
            let half = T::from_f64(0.5);
            Some(Reach {
                centre: hole.point(arc.centre),
                arc: Some(ReachArc {
                    radius: arc.radius,
                    mid: hole.direction(arc.radial_from(radials[0], half).get()),
                    half: arc.angle_swept(turn) * half,
                }),
            })
        }
    });
    corners.chain(arcs).collect()
}

/// The centre and radius of what is furthest where a hole faces `facing`.
fn furthest<T: Decide>(hole: &Outline<'_, T>, facing: Facing) -> (Vec2<T>, T) {
    match facing {
        Facing::Vertex(v) => (hole.point(hole.sides[v].a), T::zero()),
        Facing::Arc { side, .. } => match hole.sides[side].kind.get() {
            SweptKind::Arc { arc, .. } => (hole.point(arc.centre), arc.radius),
            SweptKind::Line { .. } => unreachable!("only an arc is walked in steps"),
        },
    }
}

/// The directions a hole's straight sides face, away from it.
fn normals<'a, T: Decide>(hole: &'a Outline<'_, T>) -> impl Iterator<Item = Vec2<T>> + 'a {
    hole.sides.iter().filter_map(|side| match side.kind.get() {
        // A hole is walked clockwise, so what it encloses is on the right
        // and away from it is on the left.
        SweptKind::Line { stride } => Some(hole.direction(stride.director().quarter_turn().get())),
        SweptKind::Arc { .. } => None,
    })
}

/// The mean of a hole's vertices.
fn middle<T: Decide>(hole: &Outline<'_, T>) -> Vec2<T> {
    let sum = hole.sides[1..]
        .iter()
        .fold(hole.point(hole.sides[0].a), |sum, side| {
            sum + hole.point(side.a)
        });
    sum / T::integer(hole.len())
}

/// Two holes on one section, and the difference of the two: the vectors
/// from a point of the second to a point of the first. They are apart
/// where it does not hold zero.
struct Pair<T: Real> {
    pieces: [Vec<Reach<T>>; 2],
    /// The difference's own corners and arcs, each by centre and radius.
    difference: Vec<(Vec2<T>, T)>,
    /// The directions its straight sides face.
    normals: Vec<Vec2<T>>,
    /// From the middle of the first hole to the second's.
    between: Vec2<T>,
}

impl<T: Decide> Pair<T> {
    fn of(a: &Outline<'_, T>, b: &Outline<'_, T>) -> Self {
        // The second hole turned half round faces the other way, and the
        // two walked together meet the difference's pieces in turn. Two
        // sides that face alike are one of its sides, whose two corners are
        // met in either order; the point between them is on that side.
        let turned: Vec<Item<T>> = (b.items.iter())
            .map(|i| Item { dir: -i.dir, ..*i })
            .collect();
        let whole = |f: Facing| match f {
            Facing::Arc { side, .. } => Facing::Arc { side, step: 0 },
            Facing::Vertex(_) => f,
        };
        let mut faces: [Option<Facing>; 2] = [None, None];
        let mut met: Vec<[Facing; 2]> = Vec::new();
        let walk = merged(&[&a.items, &turned]);
        // Round twice, the first time to where each faces at the start.
        for &(w, i) in walk.iter().chain(&walk) {
            faces[w] = Some(whole([a, b][w].past(i)));
            if let [Some(f), Some(g)] = faces
                && !met.contains(&[f, g])
            {
                met.push([f, g]);
            }
        }
        Self {
            pieces: [pieces(a), pieces(b)],
            difference: (met.iter())
                .map(|&[f, g]| {
                    let ((p, r), (q, t)) = (furthest(a, f), furthest(b, g));
                    (p - q, r + t)
                })
                .collect(),
            normals: normals(a).chain(normals(b).map(|n| -n)).collect(),
            between: middle(b) - middle(a),
        }
    }

    /// How far the second hole is past the first along `n`, less than zero
    /// where they overlap there.
    fn gap(&self, n: Vec2<T>) -> T {
        -(reach(&self.pieces[0], n) + reach(&self.pieces[1], -n))
    }
}

/// **Two holes keep clear of each other across a slab exactly where one
/// direction parts them on both of its sections**: every pair of `holes`,
/// `[hole][section]`, in every slab.
///
/// The slice at height `t` of a wrapped hole is the blend of its two
/// sections, so the difference of two holes' slices is the blend of their
/// differences there, `(1 − t)·D₀ + t·D₁`. Some slice's holds zero exactly
/// where the convex hull of `D₀` and `D₁` does, and where that does not, a
/// line parts it from zero. The gap is that hull's distance from zero, and
/// the direction that gives it is square to one of its sides, a side of
/// `D₀` or `D₁` or a line that touches both, or runs to a corner or an arc
/// of one: every one of them is tried, and any that parts them is proof.
///
/// # Errors
///
/// [`MatchError::HolesCross`] where they touch or cross, and
/// [`MatchError::HolesUndecided`] where the gap is in the band.
pub(super) fn keep_clear<T: Decide>(
    holes: &[Vec<Outline<'_, T>>],
    band: Band,
) -> Result<(), MatchError> {
    for a in 0..holes.len() {
        for b in a + 1..holes.len() {
            // A hole's loop is numbered after the outer one.
            let named = [a + 1, b + 1];
            let pairs: Vec<Pair<T>> = (holes[a].iter().zip(&holes[b]))
                .map(|(a, b)| Pair::of(a, b))
                .collect();
            for (slab, pairs) in pairs.windows(2).enumerate() {
                let sign = parted(&pairs[0], &pairs[1], band).map_err(|source| {
                    MatchError::HolesUndecided {
                        holes: named,
                        slab,
                        source,
                    }
                })?;
                if sign != Sign::Positive {
                    return Err(MatchError::HolesCross { holes: named, slab });
                }
            }
        }
    }
    Ok(())
}

/// The share of the way between two holes past which a gap is plainly
/// clear of rounding, so that no other direction need be tried. A smaller
/// share only tries more directions, and gives the same answer.
fn plainly_clear<T: Real>() -> T {
    T::from_f64(1e-3)
}

/// The sign of the widest gap that one direction leaves between two holes
/// on both sections of a slab ([`keep_clear`]).
///
/// # Errors
///
/// The gap's reading where it is in the band, or that of a length no
/// direction could be read off, where no other direction parts the holes.
fn parted<T: Decide>(low: &Pair<T>, high: &Pair<T>, band: Band) -> Result<Sign, Indeterminate> {
    let gap = |n: Vec2<T>| low.gap(n).min(high.gap(n));
    let read =
        |gap: T| decide(WrapRead::HolesApart, Margin::of(gap), band).map_err(Escalation::erased);
    // Most holes are parted square to the line between them.
    let (between, length) = (low.between + high.between).direction_and_length();
    let plain = gap(between);
    let plainly = one_sided(
        WrapRead::Plainly,
        Margin::of(plain - length * plainly_clear::<T>()),
        band,
        "the gap itself is decided, here or over every direction",
    );
    let tried = "a proof: the widest gap over every direction is no less than this one";
    if plainly.prunes(ShownBy::Positive, tried).is_some() {
        return read(plain);
    }
    let mut tried: Vec<T> = (low.normals.iter().chain(&high.normals))
        .map(|&n| gap(n))
        .collect();
    // The lengths that show no direction.
    let mut skipped = Wanting::default();
    let mut direction = |v: Vec2<T>| {
        let (unit, length) = v.direction_and_length();
        let shown = prove_one_sided(
            WrapRead::Length,
            Margin::of(length),
            "any direction that parts the holes is proof, and one not read is rested on below",
        );
        let noted = "a proof: a direction not read is one fewer tried, and holes none parts rest \
                     on it";
        if shown.prunes(ShownBy::Positive, noted).is_some() {
            return Some((unit, length));
        }
        skipped.note(&shown);
        None
    };
    // Away from a corner or an arc of a difference.
    for &(c, _) in low.difference.iter().chain(&high.difference) {
        tried.extend(direction(-c).map(|(n, _)| gap(n)));
    }
    // Square to a line that touches one of each from one side: where it
    // reaches as far along as the other, `c₀·n + r₀ = c₁·n + r₁`. Where one
    // holds the other there is none, and the direction tried is one more.
    let one = T::one();
    for &(c0, r0) in &low.difference {
        for &(c1, r1) in &high.difference {
            let Some((along, length)) = direction(c0 - c1) else {
                continue;
            };
            let cos = ((r1 - r0) / length).max(-one).min(one);
            let sin = (one - cos.powi(2)).max(T::zero()).sqrt();
            let across = Vec2::new(-along.y, along.x) * sin;
            tried.extend([along * cos + across, along * cos - across].map(gap));
        }
    }
    let mut tried = tried.into_iter();
    let first = tried
        .next()
        .unwrap_or_else(|| unreachable!("two holes differ by a corner or an arc"));
    let widest = tried.fold(first, T::max);
    let clear = one_sided(
        WrapRead::HolesApart,
        Margin::of(widest),
        band,
        "the gap is decided below, after what it rests on",
    );
    let decided = "a proof: the gap is decided on either road, first on what it rests on";
    if clear.prunes(ShownBy::Positive, decided).is_none() {
        // No direction read parts them, which rests on each not read.
        if let Some(source) = skipped.rests() {
            return Err(source);
        }
    }
    read(widest)
}
