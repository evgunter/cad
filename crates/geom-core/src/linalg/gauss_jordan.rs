//! **The approximate inverse of a dense matrix**, for the interval
//! tests that precondition with one: a selection, since such a test needs
//! only *some* matrix and draws its soundness from the enclosures that it
//! multiplies.

/// Writes `m`'s inverse into `inv`, whatever `inv` held: Gauss–Jordan
/// elimination with partial pivoting (the last of equal rows). `m` leaves
/// as the identity. `false` where `m` is singular or something is not
/// finite, and then both hold what the elimination had reached. `m` is
/// square, and `inv` has its shape.
///
/// A row that has nothing to eliminate is skipped, which is most of them
/// in a sketch's Jacobian. Beside taking nothing from it, that can leave
/// another sign on a zero and changes nothing else.
#[must_use]
pub fn invert<R: AsRef<[f64]> + AsMut<[f64]>>(m: &mut [R], inv: &mut [R]) -> bool {
    let n = m.len();
    for (i, row) in inv.iter_mut().enumerate() {
        for (j, v) in row.as_mut().iter_mut().enumerate() {
            *v = if i == j { 1.0 } else { 0.0 };
        }
    }
    for col in 0..n {
        let size = |r: &usize| m[*r].as_ref()[col].abs();
        let mut pivot = col;
        for row in col + 1..n {
            if size(&row).total_cmp(&size(&pivot)).is_ge() {
                pivot = row;
            }
        }
        let p = m[pivot].as_ref()[col];
        if !p.is_finite() || p == 0.0 {
            return false;
        }
        m.swap(col, pivot);
        inv.swap(col, pivot);
        for half in [&mut *m, &mut *inv] {
            half[col].as_mut().iter_mut().for_each(|v| *v /= p);
        }
        for row in 0..n {
            let factor = m[row].as_ref()[col];
            if row == col || factor == 0.0 {
                continue;
            }
            for half in [&mut *m, &mut *inv] {
                let (from, to) = two_rows(half, col, row);
                for (t, f) in to.iter_mut().zip(from.iter()) {
                    *t -= factor * f;
                }
            }
        }
    }
    inv.iter()
        .flat_map(|r| r.as_ref())
        .all(|v: &f64| v.is_finite())
}

/// Row `a` and, to write, row `b`, which are two rows.
fn two_rows<R: AsRef<[f64]> + AsMut<[f64]>>(
    m: &mut [R],
    a: usize,
    b: usize,
) -> (&[f64], &mut [f64]) {
    if a < b {
        let (low, high) = m.split_at_mut(b);
        (low[a].as_ref(), high[0].as_mut())
    } else {
        let (low, high) = m.split_at_mut(a);
        (high[0].as_ref(), low[b].as_mut())
    }
}
