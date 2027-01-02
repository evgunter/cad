//! The ε a child process at a K of its own runs at.
//!
//! It did NOT absorb `test_utils::least_eps`, the least ε at the default
//! K: the least at another K is the kernel's to say.

use geom_core::Tol;
use geom_core::tolerance::eps_min;

/// **The ε a row at ambiguity multiplier `k` runs at**: this run's own,
/// or the least the kernel admits at `k` where this run's lacks the
/// headroom there (`(k − 1)·ε` covers the admission floor). In `{:e}`,
/// which carries the value to the child bit for bit.
pub fn eps_at_k(k: &str) -> String {
    let k: f64 = k.parse().expect("the row's K is a number");
    format!("{:e}", Tol::witness().eps().max(eps_min(k)))
}
