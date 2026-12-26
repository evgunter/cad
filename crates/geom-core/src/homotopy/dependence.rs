//! **Which equations are to be named where the way ends**: words for a
//! refusal, and never what refuses. Nothing here has a unit or a scale.
//!
//! An unknown's or an equation's unit scales a column or a row of the
//! Jacobian, so no size of an entry says that solutions meet: a lever of a
//! micrometre and one of a kilometre look as they would with other units.
//! What does say it is *movement*. Where solutions meet, the entries of the
//! Jacobian's inverse that join the equations meeting there to the unknowns
//! that they lose hold of grow past any bound, and every other one stays as
//! it is. The same holds of the derivative of a root or a quotient whose
//! equation is losing its value. So the last place proved is compared with
//! one just before it. At the witness there is none before it, and there
//! the arithmetic's own error is what an entry is compared with
//! ([`singular`]).

use super::Cause;

type Matrix = Vec<Vec<f64>>;

/// How many times larger an entry has to be than it was just before to
/// count as growing without bound. What is regular moves by about that
/// short stretch of the way, and what meets, by at least the cube root of
/// how much nearer it is.
pub(super) const GROWN: f64 = 8.0;

/// Whether `now` has grown from `before`.
pub(super) fn grown(before: f64, now: f64) -> bool {
    now.abs() > GROWN * before.abs()
}

/// What to say of a place from the inverses of the stated equations'
/// Jacobian `jacobian`, `now` there and `before` it, and from the
/// equations that are losing their value. An inverse has a row for each
/// unknown and a column for each equation. An equation that is losing its
/// value takes the unknowns that it reads along, which says nothing more
/// of the others that read them.
pub(super) fn cause(lost: Vec<usize>, jacobian: &Matrix, before: &Matrix, now: &Matrix) -> Cause {
    let n = now.len();
    // About what rounding leaves in each entry of the inverse, by entry.
    let doubt = |i: usize, k: usize| {
        let row = |j: usize| (0..n).fold(0.0, |s, l| s + (now[i][l] * jacobian[l][j]).abs());
        let sum = (0..n).fold(0.0, |s, j| s + row(j) * now[j][k].abs());
        n as f64 * 4.0 * f64::EPSILON * sum
    };
    // The equations that one unknown's entries grow for are one set, and so
    // are sets that share an equation.
    let mut dependent: Vec<Vec<usize>> = Vec::new();
    for i in 0..n {
        if lost.iter().any(|k| jacobian[*k][i] != 0.0) {
            continue;
        }
        let mut set: Vec<usize> = (0..n)
            .filter(|k| grown(before[i][*k], now[i][*k]) && now[i][*k].abs() > doubt(i, *k))
            .collect();
        if set.is_empty() {
            continue;
        }
        dependent.retain(|old| {
            let apart = old.iter().all(|k| !set.contains(k));
            if !apart {
                set.extend(old);
            }
            apart
        });
        set.sort_unstable();
        set.dedup();
        dependent.push(set);
    }
    dependent.sort_unstable();
    if lost.is_empty() && dependent.is_empty() {
        Cause::Unclear
    } else {
        Cause::Found { lost, dependent }
    }
}

/// An entry and a bound on how far it is off.
pub(super) type Known = (f64, f64);

/// `x − f·y`, with rounding in the bound.
fn less(x: Known, f: Known, y: Known) -> Known {
    let product = f.0 * y.0;
    let off = x.1 + f.0.abs() * y.1 + f.1 * (y.0.abs() + y.1);
    let rounding = 2.0 * f64::EPSILON * (x.0.abs() + product.abs() + off);
    (x.0 - product, off + rounding)
}

/// **The sets of rows that depend on one another as far as the entries are
/// known**, by elimination that keeps a bound on the error of each entry.
/// Each pivot is the entry known to the most digits, and where no entry
/// left is known from zero, each row left is a combination of others.
/// Empty for a matrix that is regular within what is known.
pub(super) fn singular(mut rows: Vec<Vec<Known>>) -> Vec<Vec<usize>> {
    let n = rows.len();
    let finite = |x: &Known| x.0.is_finite() && x.1.is_finite();
    let mut made: Vec<Vec<Known>> = (0..n)
        .map(|i| {
            (0..n)
                .map(|j| (if i == j { 1.0 } else { 0.0 }, 0.0))
                .collect()
        })
        .collect();
    for k in 0..n {
        if !rows.iter().flatten().all(finite) {
            return Vec::new();
        }
        let mut best: Option<((usize, usize), f64)> = None;
        for (i, row) in rows.iter().enumerate().skip(k) {
            for (j, (x, off)) in row.iter().enumerate().skip(k) {
                let digits = x.abs() / off;
                if x.abs() > *off && best.is_none_or(|b| digits > b.1) {
                    best = Some(((i, j), digits));
                }
            }
        }
        let Some(((i, j), _)) = best else {
            let takes_part = |row: &Vec<Known>| -> Vec<usize> {
                (0..n).filter(|j| row[*j].0.abs() > row[*j].1).collect()
            };
            return made[k..].iter().map(takes_part).collect();
        };
        rows.swap(k, i);
        made.swap(k, i);
        rows.iter_mut().for_each(|row| row.swap(k, j));
        let (pivot, from) = (rows[k].clone(), made[k].clone());
        let (p, off) = pivot[k];
        for i in k + 1..n {
            let x = rows[i][k];
            if x == (0.0, 0.0) {
                continue;
            }
            let f = x.0 / p;
            let f = (
                f,
                (x.1 + f.abs() * off) / (p.abs() - off) + 2.0 * f64::EPSILON * f.abs(),
            );
            for j in 0..n {
                if pivot[j] != (0.0, 0.0) {
                    rows[i][j] = less(rows[i][j], f, pivot[j]);
                }
                if from[j] != (0.0, 0.0) {
                    made[i][j] = less(made[i][j], f, from[j]);
                }
            }
            rows[i][k] = (0.0, 0.0);
        }
    }
    Vec::new()
}

/// A term takes part where it is at least this share of the largest that
/// it has to cancel against.
const TAKES_PART: f64 = 1.0 / 16.0;

/// **The equations that the error in one unknown comes through**, `row`
/// being the unknown's row of the inverse of `jacobian` and `off` how far
/// each equation may be off zero: the one that the most of it comes
/// through, and those whose terms cancel against its own in some unknown.
/// Where the unknown is loose, those nearly depend on one another.
pub(super) fn loosened(jacobian: &Matrix, row: &[f64], off: &[f64]) -> Vec<usize> {
    let n = row.len();
    let mut first = (0, 0.0);
    for k in 0..n {
        let share = (row[k] * off[k]).abs();
        if share > first.1 {
            first = (k, share);
        }
    }
    let term = |k: usize, j: usize| (row[k] * jacobian[k][j]).abs();
    let (mut set, mut next) = (vec![first.0], 0);
    while next < set.len() {
        let k = set[next];
        next += 1;
        for j in 0..n {
            let least = TAKES_PART * term(k, j);
            if least == 0.0 {
                continue;
            }
            for other in 0..n {
                if term(other, j) >= least && !set.contains(&other) {
                    set.push(other);
                }
            }
        }
    }
    set.sort_unstable();
    set
}

#[cfg(test)]
mod tests {
    use super::{loosened, singular};

    /// Two rows that say one thing, in units far apart, and a third that is
    /// small and depends on nothing.
    #[test]
    fn what_depends_is_told_by_what_is_known_and_not_by_size() {
        let known = |rows: [[f64; 3]; 3]| -> Vec<Vec<(f64, f64)>> {
            let one = |x: f64| (x, 1e-15 * x.abs());
            rows.iter()
                .map(|r| r.iter().map(|x| one(*x)).collect())
                .collect()
        };
        let twice = [[1.0, 1.0, 0.0], [0.0, 0.0, 1e-200], [-2e90, -2e90, 0.0]];
        assert_eq!(singular(known(twice)), [vec![0, 2]]);
        let small = [[1.0, 1.0, 0.0], [0.0, 0.0, 1e-200], [-2e90, -2.1e90, 0.0]];
        assert!(singular(known(small)).is_empty());
        // Twice over, each its own set.
        let none = [[1.0, 0.0, 0.0], [3.0, 0.0, 0.0], [0.0, 0.0, 0.0]];
        assert_eq!(singular(known(none)), [vec![0, 1], vec![2]]);
    }

    /// Of three equations in a row, the two that nearly repeat each other
    /// are named, and not the one that they hang from.
    #[test]
    fn what_is_loose_is_traced_to_what_nearly_repeats() {
        let e = 1e-6;
        // x₀; x₁ + x₂ − x₀; x₁ + (1 + e)·x₂ − x₀.
        let j = vec![
            vec![1.0, 0.0, 0.0],
            vec![-1.0, 1.0, 1.0],
            vec![-1.0, 1.0, 1.0 + e],
        ];
        // x₁ = x₀ + (1 + 1/e)·h₁ − h₂/e.
        let row = [1.0, 1.0 + 1.0 / e, -1.0 / e];
        assert_eq!(loosened(&j, &row, &[1e-16; 3]), [1, 2]);
    }
}
