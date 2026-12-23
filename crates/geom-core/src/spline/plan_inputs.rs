//! A carrier's held knots and weights as the knot algebra's plan
//! constructors read them (C6 S5b): the held constructors, through which
//! a carrier's knot operation decides its plans at every scalar.
//!
//! The constructors in [`super::algebra`] decide a plan's structure on an
//! `f64` vector. At point knots and weights that is their own vector, so
//! the plans are today's bit for bit. Where a run or a weight is wider
//! than a point, the plan is decided against a stand-in
//! (`Knots::plan_proxy`: each wide run at its bracket's midpoint, unit
//! weights), after every decision that reads a value has been certified
//! for every member against the held brackets: a parameter the operation
//! inserts or removes is a breakpoint, or lies in one span, for all of
//! them, or the operation refuses undecided
//! ([`KnotAlgebraError::ParameterUndecided`]). Such a plan carries the
//! right schedule and structure, its steps naming the input runs by
//! index, so the appliers at a scalar run it over the held values; its
//! `f64` reference values are the stand-in's, so it is marked
//! ([`CurvePlan::is_reference`]) and the `f64` appliers refuse it. A
//! weight it writes is certified by the carrier's door.

use std::borrow::Cow;

use super::algebra::{self, CurvePlan, KnotAlgebraError, RemovalStep};
use super::knot_values::Knots;
use super::knots::{KnotVector, SplineError};
use super::locate::SpanLocate;
use super::weights::Weights;

/// The held knots and weights as the plan constructors read them: the
/// vector the plans are decided against (`Knots::plan_proxy`, the
/// knots' own where every breakpoint is a point), the weights' own where
/// every knot and weight is a point and unit weights otherwise (module
/// docs), and whether they are the inputs' own. Borrowed where they are,
/// so the point path copies nothing.
#[allow(clippy::type_complexity)]
fn inputs<'a, T: SpanLocate>(
    knots: &'a Knots<T>,
    weights: &'a Weights<T>,
) -> Result<(Cow<'a, KnotVector>, Cow<'a, [f64]>, bool), KnotAlgebraError> {
    let kv = knots.plan_proxy().map_err(KnotAlgebraError::Structure)?;
    if knots.is_point() && weights.is_point() {
        return Ok((kv, Cow::Borrowed(weights.weights_f64_interim()), true));
    }
    Ok((kv, Cow::Owned(vec![1.0; weights.len()]), false))
}

/// That `u` is a breakpoint, or lies apart from every breakpoint, for
/// every member of the held knots: a point run equal to `u` is the one
/// breakpoint, and a wide run whose bracket holds `u`, its ends
/// included, leaves undecided whether `u` is in it, beside it, or in
/// which span. Where the domain's first or last breakpoint is wide, a
/// `u` at or past its bracket's outer end is outside every member's
/// domain, which `outside` names: no narrower knots would decide it.
///
/// # Errors
///
/// [`KnotAlgebraError::ParameterUndecided`] at the first such run, with
/// `u`'s distance to its bracket, rounded outward, as the margin;
/// `outside(u)` past a wide end.
fn certify_parameter<T: SpanLocate>(
    knots: &Knots<T>,
    u: f64,
    outside: impl Fn(f64) -> KnotAlgebraError,
) -> Result<(), KnotAlgebraError> {
    if knots.is_point() {
        return Ok(());
    }
    let last = knots.runs().count() - 1;
    for (run, (value, _)) in knots.runs().enumerate() {
        if value.point_value().is_some() {
            continue;
        }
        let Some((lo, hi)) = value.structure_ends().map(crate::Ends::pair) else {
            return Err(KnotAlgebraError::Structure(SplineError::KnotIsPoison {
                index: run,
            }));
        };
        if (run == 0 && u <= lo) || (run == last && u >= hi) {
            return Err(outside(u));
        }
        if lo <= u && u <= hi {
            return Err(KnotAlgebraError::ParameterUndecided {
                u,
                run,
                margin: crate::MarginDiag::enclosure((lo - u).next_down(), (hi - u).next_up()),
            });
        }
    }
    Ok(())
}

fn outside_domain(u: f64) -> KnotAlgebraError {
    KnotAlgebraError::ParameterOutsideDomain { u }
}

fn marked(plans: Vec<CurvePlan>, reference: bool) -> Vec<CurvePlan> {
    if reference {
        plans
    } else {
        plans
            .into_iter()
            .map(CurvePlan::without_reference)
            .collect()
    }
}

/// [`algebra::insert_knot_plan`] over held knots and weights.
///
/// # Errors
///
/// [`KnotAlgebraError::ParameterUndecided`] where `u`'s place is not one
/// for every member; otherwise [`algebra::insert_knot_plan`]'s.
pub fn insert_knot_plan<T: SpanLocate>(
    knots: &Knots<T>,
    weights: &Weights<T>,
    u: f64,
    times: usize,
) -> Result<Vec<CurvePlan>, KnotAlgebraError> {
    certify_parameter(knots, u, outside_domain)?;
    let (kv, w, reference) = inputs(knots, weights)?;
    Ok(marked(
        algebra::insert_knot_plan(&kv, &w, u, times)?,
        reference,
    ))
}

/// [`algebra::refine_plan`] over held knots and weights.
///
/// # Errors
///
/// As [`insert_knot_plan`], for each value of `add`.
pub fn refine_plan<T: SpanLocate>(
    knots: &Knots<T>,
    weights: &Weights<T>,
    add: &[f64],
) -> Result<Vec<CurvePlan>, KnotAlgebraError> {
    for &u in add {
        certify_parameter(knots, u, outside_domain)?;
    }
    let (kv, w, reference) = inputs(knots, weights)?;
    Ok(marked(algebra::refine_plan(&kv, &w, add)?, reference))
}

/// **[`refine_plan`]'s insertions run in place on a homogeneous row**
/// held at `T`, for point knots: each value of `add`, ascending (ties
/// consecutive), inserted once by Boehm's single insertion
/// (`algebra::insert_once`'s schedule), each new control
/// `step(x, y, t)` of the two below it at `t = (u − U[j])/(U[j+p] − U[j])`
/// formed in `T`, as [`CurvePlan::apply_homogeneous`] forms a blend. So
/// the row is the plan chain's applied with `step` as its `affine`, bit
/// for bit, and the refusals are [`refine_plan`]'s.
///
/// A knot's value is its run's breakpoint, and a value of `add` that is
/// no breakpoint is `fresh(u)`, the caller's entry of it (the plan
/// appliers' `fresh`). A run's copies may differ from its breakpoint in
/// a zero's sign (`Knots`' `values`), which reaches no result: every
/// ratio operand is a difference of two distinct breakpoints.
///
/// The row is a gap buffer at the run being raised (controls below it in
/// one vector, those above it reversed in another), so an insertion
/// costs `O(p)` where a plan costs a whole vector.
///
/// `Ok(None)` where it does not run in place: knots wider than a point,
/// or a row that is not one entry per control. The plan chain serves
/// those.
///
/// # Errors
///
/// As [`refine_plan`]: [`KnotAlgebraError::ParameterOutsideDomain`] for a
/// value not strictly inside the domain, and
/// [`KnotAlgebraError::MultiplicityOverflow`] past the degree.
pub fn refine_in_place<T: SpanLocate, V: Copy>(
    knots: &Knots<T>,
    row: &[V],
    add: &[f64],
    fresh: &dyn Fn(f64) -> T,
    step: impl Fn(V, V, T) -> V,
) -> Result<Option<Vec<V>>, KnotAlgebraError> {
    let p = knots.degree();
    if !knots.is_point() || row.len() + p + 1 != knots.values().len() {
        return Ok(None);
    }
    if let Some(&u) = add.iter().find(|u| !u.is_finite()) {
        return Err(KnotAlgebraError::ParameterOutsideDomain { u });
    }
    let mut sorted = add.to_vec();
    sorted.sort_by(f64::total_cmp);
    // Every run, the original breakpoints and the values `add` brings in,
    // ascending: its value, channel, multiplicity and the multiplicity
    // the insertions leave it at.
    let held: Vec<(T, f64, usize)> = knots
        .runs()
        .map(|(v, m)| (v, v.value_channel(), m))
        .collect();
    let (Some(&(_, lo, _)), Some(&(_, hi, _))) = (held.first(), held.last()) else {
        return Ok(None);
    };
    let mut runs: Vec<(T, usize, usize)> = Vec::with_capacity(held.len() + sorted.len());
    let mut at = 0;
    for (i, &u) in sorted.iter().enumerate() {
        if !(u > lo && u < hi) {
            return Err(KnotAlgebraError::ParameterOutsideDomain { u });
        }
        while held.get(at).is_some_and(|r| r.1 < u) {
            runs.push((held[at].0, held[at].2, held[at].2));
            at += 1;
        }
        if !(i > 0 && sorted[i - 1] == u) {
            match held.get(at) {
                Some(r) if r.1 == u => {
                    runs.push((r.0, r.2, r.2));
                    at += 1;
                }
                _ => runs.push((fresh(u), 0, 0)),
            }
        }
        let Some(run) = runs.last_mut() else {
            return Ok(None);
        };
        if run.2 + 1 > p {
            return Err(KnotAlgebraError::MultiplicityOverflow {
                u,
                have: run.2,
                budget: p,
            });
        }
        run.2 += 1;
    }
    runs.extend(held[at..].iter().map(|r| (r.0, r.2, r.2)));

    let mut mult: Vec<usize> = runs.iter().map(|r| r.1).collect();
    // The value of knot `i`, walking out from run `r`, whose first knot
    // is at `first`.
    let value = |mult: &[usize], r: usize, first: usize, i: usize| -> Option<T> {
        let (mut q, mut lo) = (r, first);
        while i < lo {
            q = q.checked_sub(1)?;
            lo = lo.checked_sub(*mult.get(q)?)?;
        }
        while i >= lo + *mult.get(q)? {
            lo += mult[q];
            q += 1;
        }
        runs.get(q).map(|x| x.0)
    };
    let mut front = Vec::with_capacity(row.len() + sorted.len());
    let mut back: Vec<V> = row.iter().rev().copied().collect();
    let mut first = 0;
    for (r, &(u, _, target)) in runs.iter().enumerate() {
        while mult[r] < target {
            let s = mult[r];
            // The gap to `first`; a clamped vector's first run holds it
            // inside the row.
            while front.len() < first {
                let Some(x) = back.pop() else { return Ok(None) };
                front.push(x);
            }
            while front.len() > first {
                let Some(x) = front.pop() else {
                    return Ok(None);
                };
                back.push(x);
            }
            // Past the band every control moves up one: the new one at
            // `first` is the old one below it.
            let below = first.checked_sub(1).and_then(|i| front.get(i).copied());
            let Some(below) = below else { return Ok(None) };
            front.push(below);
            for j in ((first + s).saturating_sub(p)..first).rev() {
                let (Some(lo), Some(hi)) =
                    (value(&mult, r, first, j), value(&mult, r, first, j + p))
                else {
                    return Ok(None);
                };
                let (Some(&x), Some(&y)) =
                    (j.checked_sub(1).and_then(|i| front.get(i)), front.get(j))
                else {
                    return Ok(None);
                };
                front[j] = step(x, y, (u - lo) / (hi - lo));
            }
            mult[r] += 1;
        }
        first += mult[r];
    }
    front.extend(back.into_iter().rev());
    Ok(Some(front))
}

/// [`algebra::remove_knot_plan`] over held knots and weights: `u` names
/// a breakpoint by its value, so it must be a point one.
///
/// # Errors
///
/// As [`insert_knot_plan`], [`KnotAlgebraError::KnotNotPresent`] past a
/// wide end; otherwise [`algebra::remove_knot_plan`]'s.
pub fn remove_knot_plan<T: SpanLocate>(
    knots: &Knots<T>,
    weights: &Weights<T>,
    u: f64,
    times: usize,
) -> Result<Vec<RemovalStep>, KnotAlgebraError> {
    certify_parameter(knots, u, |u| KnotAlgebraError::KnotNotPresent { u })?;
    let (kv, w, reference) = inputs(knots, weights)?;
    let steps = algebra::remove_knot_plan(&kv, &w, u, times)?;
    Ok(if reference {
        steps
    } else {
        steps
            .into_iter()
            .map(|step| RemovalStep {
                plan: step.plan.without_reference(),
                reinsert: step.reinsert.without_reference(),
            })
            .collect()
    })
}

/// [`algebra::elevate_plan`] over held knots and weights, decided on
/// the plan proxy ([`inputs`]). Its structural decisions read the
/// structure alone; its one value-reading decision, each recomposition
/// pass's forward/backward split, reads the proxy's knot values, and
/// any split is exact in ℝ for every member of the held knots, so it
/// chooses only rounding. No parameter is certified.
///
/// # Errors
///
/// [`algebra::elevate_plan`]'s.
pub fn elevate_plan<T: SpanLocate>(
    knots: &Knots<T>,
    weights: &Weights<T>,
) -> Result<Vec<CurvePlan>, KnotAlgebraError> {
    let (kv, w, reference) = inputs(knots, weights)?;
    Ok(marked(algebra::elevate_plan(&kv, &w)?, reference))
}

/// The held value of the point breakpoint `u` names, or `None` where
/// none does, decided for every member: a removal's reinsertion puts
/// back the knot it took out as the curve's own value.
///
/// # Errors
///
/// As [`remove_knot_plan`]'s certification of `u`.
pub fn breakpoint_at<T: SpanLocate>(
    knots: &Knots<T>,
    u: f64,
) -> Result<Option<T>, KnotAlgebraError> {
    certify_parameter(knots, u, |u| KnotAlgebraError::KnotNotPresent { u })?;
    // Certified apart from every wide bracket, so only a point run can
    // be `u`, for every member.
    Ok(knots
        .breakpoints()
        .find(|value| value.point_value().map(f64::to_bits) == Some(u.to_bits())))
}

/// Where a split at `u` falls in the held knots: how many copies of `u`
/// they hold, decided for every member, `u` strictly inside the domain.
///
/// # Errors
///
/// [`KnotAlgebraError::ParameterOutsideDomain`] where `u` is not inside
/// every member's domain; as [`insert_knot_plan`] where its place is
/// not one for every member.
pub fn split_multiplicity<T: SpanLocate>(
    knots: &Knots<T>,
    u: f64,
) -> Result<usize, KnotAlgebraError> {
    certify_parameter(knots, u, outside_domain)?;
    // `u` is certified apart from every wide bracket, so the stand-in's
    // ends place it as every member's do.
    let proxy = knots.plan_proxy().map_err(KnotAlgebraError::Structure)?;
    let (d0, d1) = proxy.domain();
    if !u.is_finite() || !(u > d0 && u < d1) {
        return Err(outside_domain(u));
    }
    Ok(proxy.multiplicity_of(u).map_or(0, |(m, _)| m))
}

/// The two children's knots of a split at `u`, over knots saturated
/// there (`u` at full interior multiplicity, the degree): the first
/// holds every knot below `u` and `degree + 1` copies of `u`, the second
/// one copy of `u` and every knot from `u` on. With them, `f`, the first
/// index of `u`, at which the control points part: the first child takes
/// `0..f`, the second `f − 1..`. Each child's breakpoints are the
/// saturated knots' own, so each keeps its held value
/// ([`Knots::restructure`]); `fresh` is the carrier's entry of a value,
/// which no breakpoint here needs. The children's structure is decided
/// against the stand-in, which does not leave this module.
///
/// # Errors
///
/// As [`split_multiplicity`] where `u`'s place is not one for every
/// member; [`KnotAlgebraError::KnotNotPresent`] where `u` is not a
/// breakpoint of `saturated`; [`KnotAlgebraError::Structure`] where a
/// child is no clamped vector.
#[allow(clippy::type_complexity)]
pub fn split_knots<T: SpanLocate>(
    saturated: &Knots<T>,
    u: f64,
    fresh: impl Fn(f64) -> T,
) -> Result<(usize, Knots<T>, Knots<T>), KnotAlgebraError> {
    certify_parameter(saturated, u, outside_domain)?;
    let p = saturated.degree();
    let proxy = saturated
        .plan_proxy()
        .map_err(KnotAlgebraError::Structure)?;
    let knots = proxy.knots();
    let f = knots
        .iter()
        .position(|k| *k == u)
        .ok_or(KnotAlgebraError::KnotNotPresent { u })?;
    let mut k1: Vec<f64> = knots[..f + p].to_vec();
    k1.push(u);
    let mut k2: Vec<f64> = vec![u];
    k2.extend_from_slice(&knots[f..]);
    let k1 = KnotVector::clamped(k1, p).map_err(KnotAlgebraError::Structure)?;
    let k2 = KnotVector::clamped(k2, p).map_err(KnotAlgebraError::Structure)?;
    Ok((
        f,
        saturated.restructure(k1, &fresh),
        saturated.restructure(k2, &fresh),
    ))
}

/// A carrier's held knots as a reader of their `f64` vector takes them:
/// a knot-vector merge, which decides which breakpoints of two vectors
/// are one, and the surface's column builds. At a wide run that is a
/// decision across carriers this module does not make (C6 S5).
///
/// # Errors
///
/// [`KnotAlgebraError::Structure`] carrying
/// [`SplineError::CarrierKnotNotAPoint`] at the first run whose value is
/// wider than a point.
pub fn point_knots<T: SpanLocate>(knots: &Knots<T>) -> Result<&KnotVector, KnotAlgebraError> {
    if let Some(index) = knots.first_wide_run() {
        return Err(KnotAlgebraError::Structure(
            SplineError::CarrierKnotNotAPoint { index },
        ));
    }
    Ok(knots.structure_f64_interim())
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use core::num::NonZeroUsize;

    use super::{
        breakpoint_at, elevate_plan, insert_knot_plan, refine_plan, remove_knot_plan, split_knots,
        split_multiplicity,
    };
    use crate::interval::Interval;
    use crate::real::{Bounds, Real};
    use crate::test_support::RawEnds as _;
    use crate::spline::algebra::{self, CurvePlan, KnotAlgebraError};
    use crate::spline::{KnotVector, Knots, SpanLocate, Weights};

    fn m(n: usize) -> NonZeroUsize {
        NonZeroUsize::new(n).unwrap()
    }

    /// A quadratic whose one interior breakpoint is `mid` (a point or an
    /// enclosure), at `Interval`, with weights `w`.
    fn held(mid: Interval, w: &[f64]) -> (Knots<Interval>, Weights<Interval>) {
        let i = Interval::from_f64;
        let knots = Knots::new(vec![(i(0.0), m(3)), (mid, m(1)), (i(1.0), m(3))], 2).unwrap();
        let weights = Weights::new(w.iter().map(|x| i(*x)).collect()).unwrap();
        (knots, weights)
    }

    /// The homogeneous chain over held knots (a carrier's enclosure arm),
    /// on one coordinate channel.
    fn run(
        plans: &[CurvePlan],
        knots: &Knots<Interval>,
        xw: &[(Interval, Interval)],
    ) -> Vec<(Interval, Interval)> {
        let mut held = knots.clone();
        let mut net = xw.to_vec();
        let poison = (Interval::from_f64(f64::NAN), Interval::from_f64(f64::NAN));
        for plan in plans {
            net = plan.apply_homogeneous(
                held.values(),
                &net,
                (poison, &Interval::from_f64),
                Interval::homogeneous_step,
            );
            held = held.restructure(plan.knots().clone(), Interval::from_f64);
        }
        net
    }

    /// **At point held inputs the held constructors are the `f64` ones,
    /// bit for bit (C6 S5b).** An insertion, a refinement, a removal and
    /// an elevation over held point knots and weights give the plans the
    /// `f64` constructors give over the same vectors: the same knot
    /// vector and the same point-applier answer, every bit, and each is a
    /// reference plan.
    #[test]
    fn at_point_inputs_the_held_constructors_are_the_f64_ones() {
        let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.4, 1.0, 1.0, 1.0], 2).unwrap();
        let w = [1.0, 2.0, 0.5, 1.0];
        let x = [0.0, 1.0, 4.0, 2.0];
        let knots = Knots::from(kv.clone()).fixture_at(Interval::from_f64);
        let weights = Weights::new(w.iter().map(|v| Interval::from_f64(*v)).collect()).unwrap();
        let same = |tag: &str, got: Vec<CurvePlan>, want: Vec<CurvePlan>| {
            assert_eq!(got.len(), want.len(), "{tag}: chain length");
            for (g, f) in got.iter().zip(&want) {
                assert!(g.is_reference(), "{tag}: a point plan is a reference plan");
                assert_eq!(g.knots().knots(), f.knots().knots(), "{tag}: knots");
                let bits = |p: &CurvePlan| -> Vec<u64> {
                    p.apply_points(
                        &x[..x.len().min(p.knots().control_count())],
                        f64::NAN,
                        |a, b, l| a + (b - a) * l,
                    )
                    .iter()
                    .map(|v| v.to_bits())
                    .collect()
                };
                assert_eq!(bits(g), bits(f), "{tag}: point applier");
            }
        };
        same(
            "insert",
            insert_knot_plan(&knots, &weights, 0.7, 1).unwrap(),
            algebra::insert_knot_plan(&kv, &w, 0.7, 1).unwrap(),
        );
        same(
            "refine",
            refine_plan(&knots, &weights, &[0.2, 0.7]).unwrap(),
            algebra::refine_plan(&kv, &w, &[0.2, 0.7]).unwrap(),
        );
        same(
            "elevate",
            elevate_plan(&knots, &weights).unwrap(),
            algebra::elevate_plan(&kv, &w).unwrap(),
        );
        let r = remove_knot_plan(&knots, &weights, 0.4, 1).unwrap();
        let f = algebra::remove_knot_plan(&kv, &w, 0.4, 1).unwrap();
        same(
            "remove",
            r.into_iter().map(|s| s.plan).collect(),
            f.into_iter().map(|s| s.plan).collect(),
        );
    }

    /// **Over a wide breakpoint, a parameter's place is decided for every
    /// member.** With the interior breakpoint `[0.4, 0.45]`: inserting at
    /// `0.42`, which some members' breakpoint equals and others' lies on
    /// either side of, refuses `ParameterUndecided` at run 1 with a margin
    /// that straddles zero; inserting at `0.3` or `0.5`, clear of the
    /// bracket, decides; a multiplicity read and a removal at `0.42`
    /// refuse the same way. Red where a parameter is placed against the
    /// stand-in alone.
    #[test]
    fn over_a_wide_breakpoint_a_parameters_place_is_decided_for_every_member() {
        let (knots, weights) = held(Interval::from_bounds(0.4, 0.45), &[1.0; 4]);
        for result in [
            insert_knot_plan(&knots, &weights, 0.42, 1).map(|_| ()),
            refine_plan(&knots, &weights, &[0.1, 0.42]).map(|_| ()),
            split_multiplicity(&knots, 0.42).map(|_| ()),
            remove_knot_plan(&knots, &weights, 0.42, 1).map(|_| ()),
        ] {
            match result {
                Err(KnotAlgebraError::ParameterUndecided { run: 1, margin, .. }) => {
                    let crate::ErrorTextReading::Enclosure { lo, hi } =
                        margin.diagnostic_f64_for_error_text()
                    else {
                        panic!("an enclosure margin");
                    };
                    assert!(lo <= 0.0 && 0.0 <= hi, "margin [{lo}, {hi}] straddles");
                    // Rounded outward past the nearest-rounded distances.
                    assert!(
                        lo < 0.4 - 0.42 && 0.45 - 0.42 < hi,
                        "margin [{lo}, {hi}] outward"
                    );
                }
                other => panic!("a parameter inside a wide breakpoint: {other:?}"),
            }
        }
        for u in [0.3, 0.5] {
            let plans = insert_knot_plan(&knots, &weights, u, 1).unwrap();
            assert!(
                plans.iter().all(|p| !p.is_reference()),
                "a plan over a wide breakpoint is no reference"
            );
        }
        assert_eq!(split_multiplicity(&knots, 0.5).unwrap(), 0);
    }

    /// **A plan over a wide breakpoint, applied over the held knots,
    /// encloses every member's.** Inserting at `0.3` and elevating, over
    /// the interior breakpoint `[0.4, 0.45]`: at the members `0.4`,
    /// `0.425` and `0.45`, each member's own `f64` result lies in the
    /// homogeneous result over the held knots. And the `f64` appliers
    /// refuse such a plan rather than read its stand-in values. Red where
    /// the plan's steps read the stand-in instead of the held values.
    #[test]
    fn a_plan_over_a_wide_breakpoint_encloses_every_members() {
        let mid = Interval::from_bounds(0.4, 0.45);
        let w = [1.0, 2.0, 0.5, 1.0];
        let x = [0.0, 1.0, 4.0, 2.0];
        let (knots, weights) = held(mid, &w);
        let i = Interval::from_f64;
        let xw: Vec<(Interval, Interval)> = x
            .iter()
            .zip(&w)
            .map(|(x, w)| (i(*x) * i(*w), i(*w)))
            .collect();
        for (tag, plans) in [
            (
                "insert 0.3",
                insert_knot_plan(&knots, &weights, 0.3, 1).unwrap(),
            ),
            ("elevate", elevate_plan(&knots, &weights).unwrap()),
        ] {
            let got = run(&plans, &knots, &xw);
            for member in [0.4, 0.425, 0.45] {
                // The member's own chain on its homogeneous channels, which
                // refine as polynomial ones: the schedule at unit weights.
                let kv =
                    KnotVector::clamped(vec![0.0, 0.0, 0.0, member, 1.0, 1.0, 1.0], 2).unwrap();
                let unit = vec![1.0; kv.control_count()];
                let poly = match tag {
                    "insert 0.3" => algebra::insert_knot_plan(&kv, &unit, 0.3, 1).unwrap(),
                    _ => algebra::elevate_plan(&kv, &unit).unwrap(),
                };
                let mut fx: Vec<f64> = x.iter().zip(&w).map(|(x, w)| x * w).collect();
                let mut fw: Vec<f64> = w.to_vec();
                for p in &poly {
                    fx = p.apply_points(&fx, f64::NAN, |a, b, l| a + (b - a) * l);
                    fw = p.apply_points(&fw, f64::NAN, |a, b, l| a + (b - a) * l);
                }
                assert_eq!(got.len(), fx.len(), "{tag} at {member}: extent");
                for (k, ((gx, gw), (wx, ww))) in got.iter().zip(fx.iter().zip(&fw)).enumerate() {
                    let near = |g: Interval, f: f64| g.lo() - 1e-12 <= f && f <= g.hi() + 1e-12;
                    assert!(
                        near(*gx, *wx) && near(*gw, *ww),
                        "{tag} at {member}: slot {k}"
                    );
                }
            }
            for plan in &plans {
                assert!(
                    plan.apply_points(
                        &[0.0; 8][..plan.knots().control_count().min(8)],
                        f64::NAN,
                        |a, b, l| a + (b - a) * l
                    )
                    .iter()
                    .all(|v| v.is_nan()),
                    "{tag}: the point applier refuses"
                );
                assert!(
                    plan.apply_certified(&[i(0.0); 8][..plan.knots().control_count().min(8)])
                        .iter()
                        .all(|v| !v.is_certified()),
                    "{tag}: the ring applier refuses"
                );
            }
        }
    }

    fn next_up(x: f64) -> f64 {
        f64::from_bits(x.to_bits() + 1)
    }

    fn next_down(x: f64) -> f64 {
        f64::from_bits(x.to_bits() - 1)
    }

    /// **A bracket's ends are inside it, and past a wide domain end every
    /// member is outside.** Over the interior breakpoint `[0.4, 0.45]`,
    /// `u` at either end refuses `ParameterUndecided` (the member at that
    /// end has `u` as its breakpoint, the others do not), and the next
    /// float outside either end decides. Over a last breakpoint
    /// `[0.99, 1.0]`, `u` inside it refuses undecided, but `u` at its
    /// outer end is past every member's domain: an insertion and a split
    /// refuse `ParameterOutsideDomain`, a removal `KnotNotPresent`, and no
    /// narrowing would change that; at a wide first breakpoint
    /// `[0.0, 0.01]` the same holds at its outer end `0.0`. A split's
    /// children refuse a `u` inside a bracket, the stand-in's own value
    /// included. Red where the bracket test is open, where an end
    /// bracket's outer side asks for narrower knots, or where a split
    /// cuts the stand-in.
    #[test]
    fn a_brackets_ends_are_in_it_and_past_a_wide_domain_end_is_outside() {
        let (knots, weights) = held(Interval::from_bounds(0.4, 0.45), &[1.0; 4]);
        for u in [0.4, 0.45] {
            assert!(
                matches!(
                    insert_knot_plan(&knots, &weights, u, 1),
                    Err(KnotAlgebraError::ParameterUndecided { run: 1, .. })
                ),
                "u = {u}, a bracket end"
            );
            assert!(matches!(
                split_multiplicity(&knots, u),
                Err(KnotAlgebraError::ParameterUndecided { run: 1, .. })
            ));
        }
        for u in [next_down(0.4), next_up(0.45)] {
            assert!(
                insert_knot_plan(&knots, &weights, u, 1).is_ok(),
                "u = {u}, the next float outside"
            );
        }
        let i = Interval::from_f64;
        let end = Knots::new(
            vec![
                (i(0.0), m(3)),
                (i(0.5), m(1)),
                (Interval::from_bounds(0.99, 1.0), m(3)),
            ],
            2,
        )
        .unwrap();
        let w = Weights::new(vec![i(1.0); 4]).unwrap();
        for u in [0.99, 0.995] {
            assert!(
                matches!(
                    insert_knot_plan(&end, &w, u, 1),
                    Err(KnotAlgebraError::ParameterUndecided { run: 2, .. })
                ),
                "u = {u}, inside the end bracket"
            );
        }
        for u in [1.0, 1.5] {
            assert_eq!(
                insert_knot_plan(&end, &w, u, 1).unwrap_err(),
                KnotAlgebraError::ParameterOutsideDomain { u }
            );
            assert_eq!(
                split_multiplicity(&end, u).unwrap_err(),
                KnotAlgebraError::ParameterOutsideDomain { u }
            );
            assert_eq!(
                remove_knot_plan(&end, &w, u, 1).unwrap_err(),
                KnotAlgebraError::KnotNotPresent { u }
            );
        }
        let start = Knots::new(
            vec![
                (Interval::from_bounds(0.0, 0.01), m(3)),
                (i(0.5), m(1)),
                (i(1.0), m(3)),
            ],
            2,
        )
        .unwrap();
        assert!(matches!(
            insert_knot_plan(&start, &w, 0.005, 1),
            Err(KnotAlgebraError::ParameterUndecided { run: 0, .. })
        ));
        assert_eq!(
            insert_knot_plan(&start, &w, 0.0, 1).unwrap_err(),
            KnotAlgebraError::ParameterOutsideDomain { u: 0.0 }
        );
        assert_eq!(
            split_multiplicity(&start, 0.0).unwrap_err(),
            KnotAlgebraError::ParameterOutsideDomain { u: 0.0 }
        );
        // A split's children are decided for every member too: at the
        // stand-in's own value inside the bracket it refuses, rather than
        // cut the knots at a value no member has.
        let proxy = f64::midpoint(0.4, 0.45);
        assert!(matches!(
            split_knots(&knots, proxy, Interval::from_f64),
            Err(KnotAlgebraError::ParameterUndecided { run: 1, .. })
        ));
    }

    /// **A restructured wide carrier keeps no `f64` vector.** Inserting at
    /// `0.7` over the interior breakpoint `[0.4, 0.45]`, the restructured
    /// knots hold the wide run's value still, so they are not points and
    /// keep no `f64` vector: the plan's vector there is the stand-in's
    /// midpoint, no value of the knots. Over point knots the restructured
    /// ones are points and their vector is the plan's; and with a weight
    /// wider than a point the plan is marked all the same. Red where
    /// `restructure` keeps the plan's vector as the knots' own, or where a
    /// plan over wide weights passes for a reference.
    #[test]
    fn a_restructured_wide_carrier_keeps_no_f64_vector() {
        let (knots, weights) = held(Interval::from_bounds(0.4, 0.45), &[1.0; 4]);
        let plans = insert_knot_plan(&knots, &weights, 0.7, 1).unwrap();
        let after = knots.restructure(plans[0].knots().clone(), Interval::from_f64);
        assert!(!after.is_point(), "a wide run keeps no f64 vector");
        assert_eq!(after.first_wide_run(), Some(1));
        let wide = after.values()[3];
        assert_eq!((wide.lo(), wide.hi()), (0.4, 0.45), "the run's held value");
        let (knots, weights) = held(Interval::from_f64(0.4), &[1.0; 4]);
        let plans = insert_knot_plan(&knots, &weights, 0.7, 1).unwrap();
        let after = knots.restructure(plans[0].knots().clone(), Interval::from_f64);
        assert!(after.is_point());
        assert_eq!(
            after.structure_f64_interim().knots(),
            plans[0].knots().knots()
        );
        // Over point knots with a wide weight, the plan is decided at the
        // stand-in's unit weights, so it is marked too.
        let (knots, _) = held(Interval::from_f64(0.4), &[1.0; 4]);
        let weights = Weights::new(vec![
            Interval::from_f64(1.0),
            Interval::from_bounds(1.0, 1.1),
            Interval::from_f64(1.0),
            Interval::from_f64(1.0),
        ])
        .unwrap();
        let plans = insert_knot_plan(&knots, &weights, 0.7, 1).unwrap();
        assert!(
            plans.iter().all(|p| !p.is_reference()),
            "a wide weight marks the plan"
        );
    }

    /// **A removal's reinsertion reads the curve's own breakpoint.** Over
    /// a cubic with the wide run `[0.4, 0.41]` beside the point
    /// breakpoints `0.2` and `0.7`: `0.2` names the held `0.2`, `0.3`
    /// names none, and `0.405` is undecided. Red where the reinsertion
    /// still asks the knots for an `f64` vector they do not have.
    #[test]
    fn a_removals_reinsertion_reads_the_curves_own_breakpoint() {
        let (knots, _) = cubic_with_a_wide_double_run();
        let at = breakpoint_at(&knots, 0.2).unwrap().unwrap();
        assert_eq!((at.lo(), at.hi()), (0.2, 0.2));
        assert!(breakpoint_at(&knots, 0.3).unwrap().is_none());
        assert!(matches!(
            breakpoint_at(&knots, 0.405),
            Err(KnotAlgebraError::ParameterUndecided { run: 2, .. })
        ));
    }

    type Runs = Vec<(f64, usize)>;

    /// A cubic whose breakpoints are `0.2`, the wide `[0.4, 0.41]` twice,
    /// and `0.7`, at `Interval`, unit weights; and its members' runs.
    fn cubic_with_a_wide_double_run() -> (Knots<Interval>, Vec<Runs>) {
        let i = Interval::from_f64;
        let knots = Knots::new(
            vec![
                (i(0.0), m(4)),
                (i(0.2), m(1)),
                (Interval::from_bounds(0.4, 0.41), m(2)),
                (i(0.7), m(1)),
                (i(1.0), m(4)),
            ],
            3,
        )
        .unwrap();
        let members = [0.4, 0.405, 0.41]
            .iter()
            .map(|e| vec![(0.0, 4), (0.2, 1), (*e, 2), (0.7, 1), (1.0, 4)])
            .collect();
        (knots, members)
    }

    type Held<'a> = &'a dyn Fn(
        &Knots<Interval>,
        &Weights<Interval>,
    ) -> Result<Vec<CurvePlan>, KnotAlgebraError>;
    type Member<'a> = &'a dyn Fn(&KnotVector, &[f64]) -> Vec<CurvePlan>;

    /// That the held plans, applied over the held knots, enclose each
    /// member's own `f64` chain, step for step on the same structure.
    fn encloses(tag: &str, knots: &Knots<Interval>, members: &[Runs], held: Held, member: Member) {
        let p = knots.degree();
        let n = knots.structure().control_count();
        let w: Vec<f64> = (0..n).map(|k| 1.0 + 0.3 * k as f64).collect();
        let x: Vec<f64> = (0..n).map(|k| ((k * 7) % 5) as f64).collect();
        let i = Interval::from_f64;
        let weights = Weights::new(w.iter().map(|v| i(*v)).collect()).unwrap();
        let plans = held(knots, &weights).unwrap();
        assert!(plans.iter().all(|q| !q.is_reference()), "{tag}: marked");
        let xw: Vec<(Interval, Interval)> = x
            .iter()
            .zip(&w)
            .map(|(x, w)| (i(*x) * i(*w), i(*w)))
            .collect();
        let got = run(&plans, knots, &xw);
        for runs in members {
            let kv = KnotVector::clamped(
                runs.iter()
                    .flat_map(|(v, k)| core::iter::repeat_n(*v, *k))
                    .collect(),
                p,
            )
            .unwrap();
            let poly = member(&kv, &vec![1.0; kv.control_count()]);
            assert_eq!(poly.len(), plans.len(), "{tag} at {runs:?}: chain length");
            for (a, b) in poly.iter().zip(&plans) {
                assert_eq!(
                    a.knots().structure(),
                    b.knots().structure(),
                    "{tag} at {runs:?}: structure"
                );
            }
            let mut fx: Vec<f64> = x.iter().zip(&w).map(|(x, w)| x * w).collect();
            let mut fw = w.clone();
            for q in &poly {
                fx = q.apply_points(&fx, f64::NAN, |a, b, l| a + (b - a) * l);
                fw = q.apply_points(&fw, f64::NAN, |a, b, l| a + (b - a) * l);
            }
            assert_eq!(got.len(), fx.len(), "{tag} at {runs:?}: extent");
            for (k, ((gx, gw), (wx, ww))) in got.iter().zip(fx.iter().zip(&fw)).enumerate() {
                let near = |g: Interval, f: f64| g.lo() - 1e-12 <= f && f <= g.hi() + 1e-12;
                assert!(
                    near(*gx, *wx) && near(*gw, *ww),
                    "{tag} at {runs:?}: slot {k}"
                );
            }
        }
    }

    fn removal_plans(steps: Vec<algebra::RemovalStep>) -> Vec<CurvePlan> {
        steps.into_iter().map(|s| s.plan).collect()
    }

    /// **The enclosure holds at a wide domain end, at a wide run of
    /// multiplicity two, and through removal.** Over a quadratic whose
    /// last breakpoint is `[0.99, 1.0]`: an insertion, an elevation and a
    /// removal of the point breakpoint beside it. Over a cubic with the
    /// wide run `[0.4, 0.41]` twice: an elevation, a double insertion, a
    /// refinement with values beside the bracket and a tie, and removals
    /// on either side of it. In each, at members across the bracket, the
    /// held plans over the held knots enclose the member's own chain, on
    /// its structure step for step. Red where a step reads the stand-in
    /// rather than the held values, or a decision differs by member.
    #[test]
    fn the_enclosure_holds_at_a_wide_end_at_multiplicity_and_through_removal() {
        let i = Interval::from_f64;
        let end = Knots::new(
            vec![
                (i(0.0), m(3)),
                (i(0.5), m(1)),
                (Interval::from_bounds(0.99, 1.0), m(3)),
            ],
            2,
        )
        .unwrap();
        let members: Vec<Runs> = [0.99, 0.995, 1.0]
            .iter()
            .map(|e| vec![(0.0, 3), (0.5, 1), (*e, 3)])
            .collect();
        encloses(
            "end: insert 0.7 twice",
            &end,
            &members,
            &|k, w| insert_knot_plan(k, w, 0.7, 2),
            &|kv, w| algebra::insert_knot_plan(kv, w, 0.7, 2).unwrap(),
        );
        encloses(
            "end: elevate",
            &end,
            &members,
            &|k, w| elevate_plan(k, w),
            &|kv, w| algebra::elevate_plan(kv, w).unwrap(),
        );
        encloses(
            "end: remove 0.5",
            &end,
            &members,
            &|k, w| remove_knot_plan(k, w, 0.5, 1).map(removal_plans),
            &|kv, w| removal_plans(algebra::remove_knot_plan(kv, w, 0.5, 1).unwrap()),
        );
        let (cubic, members) = cubic_with_a_wide_double_run();
        let add = [0.3, 0.39, 0.42, 0.42, 0.9];
        encloses(
            "double: elevate",
            &cubic,
            &members,
            &|k, w| elevate_plan(k, w),
            &|kv, w| algebra::elevate_plan(kv, w).unwrap(),
        );
        encloses(
            "double: insert 0.5 twice",
            &cubic,
            &members,
            &|k, w| insert_knot_plan(k, w, 0.5, 2),
            &|kv, w| algebra::insert_knot_plan(kv, w, 0.5, 2).unwrap(),
        );
        encloses(
            "double: refine",
            &cubic,
            &members,
            &|k, w| refine_plan(k, w, &add),
            &|kv, w| algebra::refine_plan(kv, w, &add).unwrap(),
        );
        for u in [0.2, 0.7] {
            encloses(
                &format!("double: remove {u}"),
                &cubic,
                &members,
                &|k, w| remove_knot_plan(k, w, u, 1).map(removal_plans),
                &|kv, w| removal_plans(algebra::remove_knot_plan(kv, w, u, 1).unwrap()),
            );
        }
    }

    /// [`super::refine_in_place`]'s spelling: the plan chain
    /// ([`refine_plan`], [`CurvePlan::apply_homogeneous`]) over one
    /// channel, each knot's value its run's breakpoint where its channel
    /// is one and `fresh` otherwise.
    fn refined_by_plans<T: SpanLocate>(
        knots: &Knots<T>,
        row: &[T],
        add: &[f64],
        fresh: &dyn Fn(f64) -> T,
    ) -> Result<Vec<T>, KnotAlgebraError> {
        let runs: Vec<(T, usize)> = knots.runs().collect();
        let held = |v: f64| {
            runs.iter()
                .find(|(x, _)| x.value_channel() == v)
                .map_or_else(|| fresh(v), |(x, _)| *x)
        };
        let unit = Weights::new(vec![T::one(); row.len()]).unwrap();
        let plans = refine_plan(knots, &unit, add)?;
        let nan = T::from_f64(f64::NAN);
        let mut values = knots.values().to_vec();
        let mut row = row.to_vec();
        for plan in &plans {
            let pairs: Vec<(T, T)> = row.iter().map(|&c| (c, T::one())).collect();
            row = plan
                .apply_homogeneous(&values, &pairs, ((nan, nan), &held), T::homogeneous_step)
                .into_iter()
                .map(|(c, _)| c)
                .collect();
            values = plan.knots().knots().iter().map(|&v| held(v)).collect();
        }
        Ok(row)
    }

    /// Whether the in-place refinement and the plan chain agree on one
    /// row: the same refusal, or the same row with every channel bit for
    /// bit (`Debug` spells each `f64` to its last bit and a zero's sign).
    fn in_place_agrees<T: SpanLocate + core::fmt::Debug>(
        knots: &Knots<T>,
        row: &[T],
        add: &[f64],
        label: &str,
    ) -> bool {
        let fresh = |v: f64| T::from_computed(v);
        let ours = super::refine_in_place(knots, row, add, &fresh, T::homogeneous_step)
            .map(|r| r.expect("point knots run in place"));
        let theirs = refined_by_plans(knots, row, add, &fresh);
        assert_eq!(format!("{ours:?}"), format!("{theirs:?}"), "{label}");
        ours.is_ok()
    }

    /// **The in-place refinement is the plan chain's, bit for bit, and
    /// refuses as it does**, at `f64`, `Interval`, `Dual<f64>` and
    /// `Dual<Interval>`: Bézier cuts (every interior run raised to the
    /// degree), insertions of values no knot holds (some twice, some at a
    /// breakpoint), a breakpoint held as `+0` with a copy at `−0`, and
    /// the refusals (a value outside the domain or not finite, a run past
    /// the degree). Rows are wide enclosures at `Interval`, and a `Dual`
    /// carries a derivative in every knot and control.
    ///
    /// *Breaks if* an insertion lands a place off, reads a knot from a
    /// neighbouring run, enters a new value other than by `fresh`, or
    /// combines other operands than the plans' step does.
    #[test]
    fn refining_in_place_is_the_plan_chain_bit_for_bit() {
        use crate::dual::Dual;
        let mut rng = test_utils::fuzz::start("plan-inputs-refine-in-place");
        let replay = test_utils::fuzz::replay();
        let mut answered = 0;
        let mut refused = 0;
        // A row and its four lifts, checked at each scalar.
        let mut check =
            |rng: &mut test_utils::fuzz::Rng, knots: &Knots<f64>, add: &[f64], label: &str| {
                let n = knots.values().len() - knots.degree() - 1;
                let row: Vec<f64> = (0..n).map(|_| rng.range(-3.0, 3.0)).collect();
                let wide: Vec<f64> = (0..n).map(|_| rng.range(0.0, 1e-9)).collect();
                let slope: Vec<f64> = (0..n).map(|_| rng.range(-2.0, 2.0)).collect();
                let ok = in_place_agrees(knots, &row, add, &format!("{label}, f64"));
                let at_interval: Vec<Interval> = row
                    .iter()
                    .zip(&wide)
                    .map(|(&x, &w)| Interval::from_bounds(x, x + w))
                    .collect();
                in_place_agrees(
                    &knots.fixture_at(Interval::from_f64),
                    &at_interval,
                    add,
                    &format!("{label}, Interval"),
                );
                let lift_dual = |x: f64| Dual::new(x, 0.25 * x + 0.5);
                let at_dual: Vec<Dual<f64>> = row
                    .iter()
                    .zip(&slope)
                    .map(|(&x, &d)| Dual::new(x, d))
                    .collect();
                in_place_agrees(
                    &knots.fixture_at(lift_dual),
                    &at_dual,
                    add,
                    &format!("{label}, Dual<f64>"),
                );
                let lift_both =
                    |x: f64| Dual::new(Interval::from_f64(x), Interval::from_f64(0.25 * x + 0.5));
                let at_both: Vec<Dual<Interval>> = at_interval
                    .iter()
                    .zip(&slope)
                    .map(|(&x, &d)| Dual::new(x, Interval::from_f64(d)))
                    .collect();
                in_place_agrees(
                    &knots.fixture_at(lift_both),
                    &at_both,
                    add,
                    &format!("{label}, Dual<Interval>"),
                );
                if ok {
                    answered += 1;
                } else {
                    refused += 1;
                }
            };
        // The signed zero: a breakpoint whose copies differ in sign.
        let signed = Knots::from(
            KnotVector::clamped(vec![-1.0, -1.0, -1.0, 0.0, -0.0, 1.0, 1.0, 1.0], 2).unwrap(),
        );
        check(
            &mut rng,
            &signed,
            &[0.0],
            &format!("a zero held at both signs, {replay}"),
        );
        check(
            &mut rng,
            &signed,
            &[-0.0, 0.5],
            &format!("a zero entered at -0, {replay}"),
        );
        for case in 0..test_utils::fuzz::scaled(60) {
            let p = 1 + rng.below(5);
            let scale = [1e-3, 1.0, 1e3][rng.below(3)];
            let (lo, hi) = (-scale * rng.range(0.0, 1.0), scale * rng.range(0.5, 1.5));
            let mut breaks: Vec<f64> = (0..rng.below(30)).map(|_| rng.range(lo, hi)).collect();
            breaks.sort_by(f64::total_cmp);
            breaks.dedup();
            breaks.retain(|&v| v > lo && v < hi);
            let runs: Vec<(f64, NonZeroUsize)> = core::iter::once((lo, m(p + 1)))
                .chain(breaks.iter().map(|&v| (v, m(1 + rng.below(p)))))
                .chain(core::iter::once((hi, m(p + 1))))
                .collect();
            let knots = Knots::new(runs.clone(), p).unwrap();
            let cut: Vec<f64> = runs[1..runs.len() - 1]
                .iter()
                .flat_map(|&(v, k)| core::iter::repeat_n(v, p - k.get()))
                .collect();
            let label = format!(
                "case {case}, degree {p}, {} breakpoints, {replay}",
                breaks.len()
            );
            check(&mut rng, &knots, &cut, &format!("{label}: the Bézier cut"));
            // Values no knot holds, some twice, some at a breakpoint, in
            // no order.
            let mut add: Vec<f64> = (0..rng.below(6)).map(|_| rng.range(lo, hi)).collect();
            if let Some(&x) = add.first() {
                add.push(x);
            }
            if let Some(&b) = breaks.first() {
                add.push(b);
            }
            check(&mut rng, &knots, &add, &format!("{label}: fresh values"));
            // The refusals.
            let past = [lo, hi + 1.0, f64::NAN][rng.below(3)];
            check(
                &mut rng,
                &knots,
                &[0.5 * (lo + hi), past],
                &format!("{label}: outside"),
            );
            if let Some(&b) = breaks.first() {
                check(
                    &mut rng,
                    &knots,
                    &vec![b; p + 1],
                    &format!("{label}: past the degree"),
                );
            }
        }
        assert!(
            answered > 0 && refused > 0,
            "the search answered {answered} and refused {refused}"
        );
    }

    /// [`refining_in_place_is_the_plan_chain_bit_for_bit`] at `Sym<T>`,
    /// where an entered value is a fresh unknown (`Sym::from_computed`
    /// mints one per call): a value `add` brings in, raised to the
    /// degree, is **one** unknown in place, entered once, where the
    /// plan chain enters it again at every plan. So the in-place row is
    /// the chain's run with that one unknown held for the value: the
    /// same nodes, and with `from_computed` as both entries the same
    /// value channel bit for bit.
    fn one_unknown_per_entered_value<T>(label: &str)
    where
        T: Real,
        crate::Sym<T>: SpanLocate,
    {
        use crate::Sym;
        let knots =
            Knots::from(KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0], 2).unwrap())
                .fixture_at(<Sym<T> as Real>::from_f64);
        let row: Vec<Sym<T>> = [0.3, -1.2, 2.0, 0.7]
            .iter()
            .map(|&x| <Sym<T> as Real>::from_f64(x))
            .collect();
        let add = [0.25, 0.25];
        let step = <Sym<T> as SpanLocate>::homogeneous_step;
        let calls = core::cell::Cell::new(0);
        let minting = |v: f64| {
            calls.set(calls.get() + 1);
            <Sym<T> as Real>::from_computed(v)
        };
        let ours = super::refine_in_place(&knots, &row, &add, &minting, step)
            .unwrap()
            .unwrap();
        assert_eq!(calls.get(), 1, "{label}: the value is entered once");
        let theirs =
            refined_by_plans(&knots, &row, &add, &|v| <Sym<T> as Real>::from_computed(v)).unwrap();
        assert_eq!(
            format!("{:?}", ours.iter().map(|x| x.value()).collect::<Vec<_>>()),
            format!("{:?}", theirs.iter().map(|x| x.value()).collect::<Vec<_>>()),
            "{label}: the value channel is the plan chain's"
        );
        let one = <Sym<T> as Real>::from_computed(0.25);
        let ours = super::refine_in_place(&knots, &row, &add, &|_| one, step)
            .unwrap()
            .unwrap();
        let theirs = refined_by_plans(&knots, &row, &add, &|_| one).unwrap();
        assert_eq!(
            ours.iter().map(|x| x.node()).collect::<Vec<_>>(),
            theirs.iter().map(|x| x.node()).collect::<Vec<_>>(),
            "{label}: the row is the chain's with one unknown for the value"
        );
    }

    /// **An entered value raised to the degree is one unknown** at
    /// `Sym<f64>` and `Sym<Interval>` ([`one_unknown_per_entered_value`]).
    ///
    /// *Breaks if* the in-place refinement enters a value again per copy
    /// or per insertion, or its value channel leaves the chain's.
    #[test]
    fn an_entered_value_is_one_unknown_at_sym() {
        one_unknown_per_entered_value::<f64>("Sym<f64>");
        one_unknown_per_entered_value::<Interval>("Sym<Interval>");
    }
}
