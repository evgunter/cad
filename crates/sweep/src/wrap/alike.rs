//! **What agrees, agrees with all of it.**
//!
//! `wrap` takes several things as one where the band says they are:
//! directions that sides face, points along an arc, vertices along straight
//! runs. Which are one must not turn on which was read first, or the match
//! would change under another written start, a mirror, or another order of
//! the sections. So it is never settled by comparing a thing with the last
//! one met. [`alike`] reads every pair that could be one and holds them to
//! this, and is the only place where `wrap` puts two things together:
//!
//! **Two things in one group are read as one, and two in different groups
//! as apart, whichever two they are. Where a reading is undecided, or the
//! readings do not agree so, there are no groups and the match refuses.**

/// How a later thing stands to an earlier one, both in order.
pub(super) enum Told {
    /// They are one.
    Same,
    /// They are two.
    Apart,
    /// They are two, and so is everything after the later one.
    Past,
}

/// The groups of `n` things in order, each group in that order, by
/// [`Told`] of each pair. `round` says that the last is followed by the
/// first; the groups then start where one does, which may be past the
/// first thing.
///
/// # Errors
///
/// What `read` refuses, and `clash` of two things that no group holds
/// apart or together: each is read as one with a third, and not with the
/// other.
pub(super) fn alike<E>(
    n: usize,
    round: bool,
    mut read: impl FnMut(usize, usize) -> Result<Told, E>,
    clash: impl Fn(usize, usize) -> E,
) -> Result<Vec<Vec<usize>>, E> {
    if n == 0 {
        return Ok(Vec::new());
    }
    // By thing, how many steps on each one is that it is one with.
    let mut ones: Vec<Vec<usize>> = vec![Vec::new(); n];
    for (i, ones) in ones.iter_mut().enumerate() {
        for step in 1..if round { n } else { n - i } {
            match read(i, (i + step) % n)? {
                Told::Same => ones.push(step),
                Told::Apart => {}
                Told::Past => break,
            }
        }
    }
    let with_next = |i: usize| ones[i].first() == Some(&1);
    let first = if round {
        match (0..n).find(|&i| !with_next((i + n - 1) % n)) {
            Some(first) => first,
            // Every one is one with the next: one group all round, if each
            // is one with every other.
            None => match (0..n).find(|&i| ones[i].len() != n - 1) {
                None => return Ok(vec![(0..n).collect()]),
                Some(i) => return Err(clash(i, (i + n / 2) % n)),
            },
        }
    } else {
        0
    };
    let mut groups: Vec<Vec<usize>> = Vec::new();
    for step in 0..n {
        let i = (first + step) % n;
        match groups.last_mut() {
            Some(open) if with_next(open[open.len() - 1]) => open.push(i),
            _ => groups.push(vec![i]),
        }
    }
    for group in &groups {
        for (at, &i) in group.iter().enumerate() {
            let rest = group.len() - 1 - at;
            // One with each after it in the group, and with none past it.
            let odd = (1..=rest)
                .find(|step| !ones[i].contains(step))
                .or_else(|| ones[i].iter().copied().find(|&step| step > rest));
            if let Some(step) = odd {
                return Err(clash(i, (i + step) % n));
            }
        }
    }
    Ok(groups)
}

#[cfg(test)]
mod tests {
    use super::{Told, alike};

    /// Groups of places on a line or a circle, one where within `near`.
    fn grouped(
        at: &[f64],
        turn: Option<f64>,
        near: f64,
    ) -> Result<Vec<Vec<usize>>, (usize, usize)> {
        alike(
            at.len(),
            turn.is_some(),
            |i, j| {
                let mut on = at[j] - at[i];
                if let Some(turn) = turn {
                    on = (on + turn / 2.0).rem_euclid(turn) - turn / 2.0;
                }
                Ok(if on.abs() <= near {
                    Told::Same
                } else {
                    Told::Past
                })
            },
            |i, j| (i, j),
        )
    }

    #[test]
    fn what_agrees_is_grouped_and_a_chain_refuses() {
        assert_eq!(grouped(&[], None, 1.0), Ok(vec![]));
        assert_eq!(
            grouped(&[0.0, 0.5, 3.0, 9.0, 9.9], None, 1.0),
            Ok(vec![vec![0, 1], vec![2], vec![3, 4]])
        );
        // Each is near the next, and the ends are not near.
        assert!(grouped(&[0.0, 0.8, 1.6], None, 1.0).is_err());
        // Round a circle of 10, wherever the walk starts.
        assert_eq!(
            grouped(&[0.1, 5.0, 9.8], Some(10.0), 1.0),
            Ok(vec![vec![1], vec![2, 0]])
        );
        for from in 0..3 {
            let mut at = [0.1, 0.9, 9.4];
            at.rotate_left(from);
            assert!(grouped(&at, Some(10.0), 1.0).is_err(), "from {from}");
        }
        assert_eq!(grouped(&[2.0, 2.1], Some(10.0), 1.0), Ok(vec![vec![0, 1]]));
    }
}
