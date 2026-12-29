//! What an edge certificate's `limb_sup` says where a limb ran.

use geom_brep::Certificate;

/// **`certificate` records a limb's number, and it is `lanes`**: the
/// greatest of what the lane itself left on the same question. `0` is
/// what a certificate with no limb records, so `lanes` has to be positive
/// for the row to say that one ran.
pub(crate) fn assert_records(certificate: &Certificate<f64>, lanes: &[f64], what: &str) {
    let lane = lanes.iter().copied().fold(0.0, f64::max);
    assert!(
        lane > 0.0,
        "{what}: the lane's own number is not zero: {lanes:?}"
    );
    assert_eq!(
        certificate.limb_sup, lane,
        "{what}: limb_sup is the lane's own number, {lanes:?}"
    );
    assert!(
        lane <= super::tol::eps(),
        "{what}: the recorded bound is within ε: {lane:e}"
    );
}
