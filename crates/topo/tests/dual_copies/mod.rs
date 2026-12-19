//! A dual's body against its plain build, compared by what their copies
//! at the base store: the helper the integration rows that build a body
//! at a dual and at its base share.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::Tol;
use topo::AtRestPolicy;
use topo::Body;

/// **A dual's body copied out stores what its plain build's copy
/// stores** (`copy_out::stored_differences` of the two copies), else
/// panics naming `what` and the fields that differ.
///
/// # Panics
///
/// Where either copy refuses or the copies differ.
pub(crate) fn assert_copies_alike<T: AtRestPolicy>(
    what: &str,
    dual: &Body<T>,
    plain: &Body<T::Value>,
    tol: Tol,
) where
    T::Value: AtRestPolicy + geom_core::CertifiedEnclosure,
{
    let copy = match topo::copy_out::copied_out(dual, tol) {
        Ok(copy) => copy,
        Err(e) => panic!("{what}: the dual body copies out: {e:?}"),
    };
    let own = match topo::copy_out::copied_out(plain, tol) {
        Ok(own) => own,
        Err(e) => panic!("{what}: the plain body copies out: {e:?}"),
    };
    let differ = topo::copy_out::stored_differences(&copy, &own);
    assert!(
        differ.is_empty(),
        "{what}: the dual's copy stores the plain build's: {differ:?}"
    );
}
