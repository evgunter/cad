//! **Which equations depend on one another at a place**, read at `f64`:
//! words for a refusal, and never what refuses.

/// A pivot this small against the largest leaves its row a combination of
/// the others. It is what a refusal names the sets by: rounding leaves
/// about `1e-15` where a row does depend, and a system that a proof fails
/// on through rounding alone is within about `1e-8` of one.
const NOTHING_LEFT: f64 = 1e-8;

/// A row takes part in a combination where its share is at least this much
/// of the largest. A way stops a little short of the place where solutions
/// meet, by a share of it whose root is about `1e-6`, and rows that take
/// no part show up by about that much.
const TAKES_PART: f64 = 1e-4;

/// The sets of rows of `jacobian` that depend on one another, or where
/// none quite does the one that comes nearest.
///
/// By elimination with full pivoting, each row first scaled to a largest
/// entry of 1, so that the equations' units do not decide it. Columns are
/// not: one that is nearly nothing says that its unknown moves freely,
/// which is what is looked for. The combination that each row has become is
/// kept beside it.
pub(super) fn dependent(mut jacobian: Vec<Vec<f64>>) -> Vec<Vec<usize>> {
    let n = jacobian.len();
    let largest = |it: &mut dyn Iterator<Item = f64>| it.fold(0.0f64, |m, v| m.max(v.abs()));
    for row in &mut jacobian {
        let m = largest(&mut row.iter().copied());
        if m > 0.0 {
            row.iter_mut().for_each(|v| *v /= m);
        }
    }
    let mut made: Vec<Vec<f64>> = (0..n)
        .map(|i| (0..n).map(|j| if i == j { 1.0 } else { 0.0 }).collect())
        .collect();
    let mut first = None;
    for k in 0..n {
        let (mut at, mut size) = ((k, k), -1.0);
        for (i, row) in jacobian.iter().enumerate().skip(k) {
            for (j, v) in row.iter().enumerate().skip(k) {
                if v.abs() > size {
                    (at, size) = ((i, j), v.abs());
                }
            }
        }
        let of = *first.get_or_insert(size);
        if size <= NOTHING_LEFT * of || k + 1 == n {
            return made[k..].iter().map(|row| parts(row)).collect();
        }
        jacobian.swap(k, at.0);
        made.swap(k, at.0);
        jacobian.iter_mut().for_each(|row| row.swap(k, at.1));
        let (pivot, from) = (jacobian[k].clone(), made[k].clone());
        for i in k + 1..n {
            let f = jacobian[i][k] / pivot[k];
            for j in 0..n {
                jacobian[i][j] -= f * pivot[j];
                made[i][j] -= f * from[j];
            }
        }
    }
    Vec::new()
}

/// The rows that a combination takes from.
fn parts(row: &[f64]) -> Vec<usize> {
    let most = row.iter().fold(0.0f64, |m, v| m.max(v.abs()));
    (0..row.len())
        .filter(|j| row[*j].abs() >= TAKES_PART * most)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::dependent;

    /// Two rows that say one thing, and a third in units that make it
    /// small: it depends on nothing.
    #[test]
    fn a_small_row_is_no_dependent_one() {
        let rows = vec![
            vec![1.0, 1.0, 0.0],
            vec![0.0, 0.0, 1e-12],
            vec![-2.0, -2.0, 0.0],
        ];
        assert_eq!(dependent(rows), [vec![0, 2]]);
    }
}
