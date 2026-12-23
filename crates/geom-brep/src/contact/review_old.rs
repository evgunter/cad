//! Review probes of the knot-span placing (never-merge): main's reader
//! (`96df2b587`) copied beside the branch's, and a search over both.
#![allow(
    clippy::unwrap_used,
    clippy::panic,
    clippy::pedantic,
    clippy::print_stdout,
    dead_code,
    clippy::expect_used
)]

use super::*;

pub(super) fn old_net_cover<T: Decide>(
    [(plus, image_plus), (minus, image_minus)]: [(&geom::NurbsSurface<T>, &crate::Pcurve<T>); 2],
    (t0, t1): (T, T),
    band: Band,
) -> Option<Result<Vec<Piece<T>>, Indeterminate>> {
    let affine = |image: &crate::Pcurve<T>| match *image {
        crate::Pcurve::IsoLine { at0, rate, .. } => Some((at0, rate)),
        _ => None,
    };
    let ((at0, rate), _) = (affine(image_plus)?, affine(image_minus)?);
    // One chart on one side of its domain for both faces is a face against
    // itself across its own seam: each side's material lies past a
    // different end of the chart, which no one row's net holds.
    if core::ptr::eq(plus, minus)
        && crate::description::domain_side(plus, image_plus)
            == crate::description::domain_side(minus, image_minus)
    {
        return None;
    }
    let posed_plus = Posed::of(plus, image_plus)?;
    let mut posed_minus = Posed::of(minus, image_minus)?;
    if !posed_plus.same_row(&posed_minus) {
        posed_minus = Posed {
            chart: posed_minus.chart.reversed_u(),
            flips: !posed_minus.flips,
        };
        if !posed_plus.same_row(&posed_minus) {
            return None;
        }
    }
    Some(old_net_pieces(
        &posed_plus,
        Partner::Row(&posed_minus),
        (at0, rate),
        (t0, t1),
        band,
    ))
}
pub(super) fn old_plane_cover<T: Decide>(
    (chart, image): (&geom::NurbsSurface<T>, &crate::Pcurve<T>),
    (normal, origin): (Vec3<T>, geom_core::Point3<T>),
    plane_plus: bool,
    span: (T, T),
    band: Band,
) -> Option<Result<Vec<Piece<T>>, Indeterminate>> {
    let crate::Pcurve::IsoLine { at0, rate, .. } = *image else {
        return None;
    };
    let posed = Posed::of(chart, image)?;
    Some(old_net_pieces(
        &posed,
        Partner::Plane {
            normal,
            origin: Vec3::new(origin.x, origin.y, origin.z),
            plus: plane_plus,
        },
        (at0, rate),
        span,
        band,
    ))
}

fn old_net_pieces<T: Decide>(
    plus: &Posed<T>,
    partner: Partner<'_, T>,
    (at0, rate): (T, T),
    (t0, t1): (T, T),
    band: Band,
) -> Result<Vec<Piece<T>>, Indeterminate> {
    use geom_core::Sign;
    let way = crate::dihedral::decide_nonzero("contact_row_way", Margin::of(rate), band)?;
    // The sine is read as `(N₊ × N₋)·C′`: the posed charts' normals
    // turned back to the faces' own, and `C′` along the carrier. A plane
    // that is the plus face swaps the order.
    let negated = match &partner {
        Partner::Row(minus) => plus.flips != minus.flips,
        Partner::Plane { plus: first, .. } => plus.flips != *first,
    };
    let flip = matches!(way, NonzeroSign::Negative) != negated;
    let (ua, ub) = {
        let (a, b) = (at0 + rate * t0, at0 + rate * t1);
        match way {
            NonzeroSign::Positive => (a, b),
            NonzeroSign::Negative => (b, a),
        }
    };
    let t_of = |u: T| (u - at0) / rate;
    let knots = plus.chart.knot_values_u();
    let p = knots.degree();
    let values = knots.values();
    /// The partner as each span reads it.
    enum Across<T: Real> {
        /// The other chart's two rows.
        Rows([Vec<[T; 4]>; 2]),
        Normal(Vec3<T>, Vec3<T>),
    }
    let rows = |posed: &Posed<T>| [posed.row(0), posed.row(1)];
    let plus_rows = rows(plus);
    let across_side = match &partner {
        Partner::Row(minus) => Across::Rows(rows(minus)),
        Partner::Plane { normal, origin, .. } => Across::Normal(*normal, *origin),
    };
    let breaks: Vec<(T, usize)> = knots.runs().collect();
    let mut last = 0_usize;
    let mut pieces = Vec::new();
    let place = |x: T| crate::dihedral::decide("contact_row_span", Margin::of(x), band);
    for (j, w) in breaks.windows(2).enumerate() {
        last += w[0].1;
        let ((b0, _), (b1, _)) = (w[0], w[1]);
        // Whether the span reaches into the edge past the band, and where
        // the edge's ends fall inside it. A span the edge enters only
        // within the band of its far knot is read by its neighbour, whose
        // piece starts at the edge's end itself, a sliver before its own
        // knot included.
        if place(b1 - ua)? != Sign::Positive || place(ub - b0)? != Sign::Positive {
            continue;
        }
        let span = b1 - b0;
        let xa = if place(ua - b0)? == Sign::Negative {
            T::zero()
        } else {
            (ua - b0) / span
        };
        let xb = if place(b1 - ub)? == Sign::Negative {
            T::one()
        } else {
            (ub - b0) / span
        };
        let k = last - 1;
        let restrict = |b: &Bern<T>| b.split_at(xb).0.split_at(xa / xb).1;
        // The span's homogeneous point and weight in Bernstein form, by the
        // blossom (`geom_core::spline::pieces::span_row`), restricted to
        // the edge.
        let read = |net: &[[T; 4]]| -> Result<(BVec<T>, Bern<T>), Indeterminate> {
            let channel = |c: usize| {
                let active: Vec<T> = net[k - p..=k].iter().map(|q| q[c]).collect();
                geom_core::spline::pieces::span_row(
                    &active,
                    values,
                    k - p,
                    (values[k], values[k + 1]),
                )
                .map(|row| restrict(&Bern(row)))
                .ok_or_else(|| crate::dihedral_side::unread(CONTACT_CROSSING, band))
            };
            Ok(([channel(0)?, channel(1)?, channel(2)?], channel(3)?))
        };
        let ((a0, w0), (a1, w1)) = (read(&plus_rows[0])?, read(&plus_rows[1])?);
        let minus_rows = match &across_side {
            Across::Rows([r0, r1]) => Some((read(r0)?, read(r1)?)),
            Across::Normal(..) => None,
        };
        if let Across::Normal(normal, origin) = &across_side {
            // The row on the plane: its distance `(a − w·o)·n / w`,
            // bounded over the span by its numerator's hull over the
            // least weight.
            let off = bvec_dot_const(&bvec_minus(&a0, &bvec_along(*origin, &w0)), *normal);
            let ((lo, hi), (least, _)) = (off.hull(), w0.hull());
            let gap = lo.abs().max(hi.abs()) / least;
            // question-mark: not-a-search — every span of the row must lie on the plane.
            if crate::dihedral::decide_magnitude(CONTACT_ROW_ON_PLANE, Margin::of(gap), band)?
                != geom_core::k_stats::Magnitude::Zero
            {
                return Err(crate::dihedral_side::unread(CONTACT_ROW_ON_PLANE, band));
            }
        }
        // The span's forms, `None` past the degree a product is exact at.
        let formed = || -> Option<Forms<T>> {
            let bn = bvec_minus(
                &bvec_times(&a0.clone().map(|c| c.derivative()), &w0)?,
                &bvec_times(&a0, &w0.derivative())?,
            );
            let across = |row0: &BVec<T>, wt0: &Bern<T>, row1: &BVec<T>, wt1: &Bern<T>| {
                Some(bvec_minus(&bvec_times(row1, wt0)?, &bvec_times(row0, wt1)?))
            };
            let dp = across(&a0, &w0, &a1, &w1)?;
            let cp = bvec_cross(&bn, &dp)?;
            Some(match (&across_side, &minus_rows) {
                (Across::Rows(_), Some(((m0, v0), (m1, v1)))) => {
                    let dm = across(m0, v0, m1, v1)?;
                    let cm = bvec_cross(&bn, &dm)?;
                    (
                        bvec_dot(&bn, &bvec_cross(&dp, &dm)?)?,
                        vec![bvec_dot(&bn, &bn)?],
                        vec![bvec_dot(&cp, &cp)?, bvec_dot(&cm, &cm)?],
                    )
                }
                // `(N × n)·B′` with `N = B′ × D` the row's chart normal and
                // `n` the plane's unit normal, over `|N|·|B′|`.
                (Across::Rows(_), None) => unreachable!("a row partner's rows are read"),
                (Across::Normal(normal, _), _) => (
                    bvec_dot(&bvec_cross(&cp, &bvec_const(*normal))?, &bn)?,
                    Vec::new(),
                    vec![bvec_dot(&cp, &cp)?, bvec_dot(&bn, &bn)?],
                ),
            })
        };
        let (raw, up, down) =
            formed().ok_or_else(|| crate::dihedral_side::unread(CONTACT_CROSSING, band))?;
        let sine = if flip { raw.scaled(-T::one()) } else { raw };
        let (s, e) = (b0 + span * xa, b0 + span * xb);
        pieces.push(Piece::first(
            u32::try_from(j).unwrap_or(u32::MAX),
            ParamMap::Affine(t_of(s), t_of(e)),
            sine,
            (up, down),
        ));
    }
    Ok(pieces)
}
