//! **One subject, one thread, and its panic message kept.**
//!
//! A row whose subject can PANIC BY DESIGN — a guard being driven from
//! the failing side, a scalar whose contract says one lane aborts —
//! cannot simply call it: an unwind leaves whatever the subject
//! installed still installed on that thread, so the next case in the
//! same row runs against a dirty thread or refuses to start at all.
//! Running each case on a thread of its own is the fix, and it is the
//! same four lines wherever it is needed.
//!
//! **The message is kept**, through [`crate::panic_capture`]'s hook:
//! the payload is not downcast (a second bit channel
//! `scripts/gates/bit-identity-punning.sh` forbids outside
//! `geom-core/src/bit_identity.rs`), and an `Err` that says only "it
//! panicked" turns the row's diagnosis into a second debugging session.

/// Runs `f` on a thread of its own and returns what it produced, or the
/// message it panicked with.
///
/// # Errors
///
/// The panic message when `f` panicked, and a message of this module's
/// own when the thread could not be joined at all — the two are
/// distinguishable by the text, and a caller that only asks "did it
/// panic" reads the `Result`'s shape.
pub fn caught<R: Send + 'static>(f: impl FnOnce() -> R + Send + 'static) -> Result<R, String> {
    let joined = std::thread::spawn(move || {
        let mut out: Option<R> = None;
        let message = crate::panic_capture::caught(std::panic::AssertUnwindSafe(|| {
            out = Some(f());
        }));
        (message, out)
    })
    .join();
    match joined {
        Ok((None, Some(r))) => Ok(r),
        Ok((Some(message), _)) => Err(message),
        // Neither returned nor panicked: the only way out is a thread
        // that was killed under us, and saying so beats an `unwrap`
        // whose message is `None`.
        Ok((None, None)) => Err("the subject neither returned nor panicked".to_owned()),
        Err(_) => Err("the thread carrying the subject could not be joined".to_owned()),
    }
}

/// The wasm32 build's default thread stack, 1 MiB: the smallest stack
/// a kernel door runs on (the viewer's workers; a Rust test thread and a
/// Python `threading.Thread` both get more). A row that pins "this door
/// fits every stack it runs on" runs its subject on this one.
pub const WASM_STACK: usize = 1 << 20;

/// The optimisation level this crate's library code was built at, as
/// cargo names it (`"0"`, `"1"`, `"3"`, …). A library is built at one
/// level across the tree, whatever level a test binary has (the per-PR
/// gate builds test binaries at 0 and libraries at 1), so this is also
/// the level of the kernel code a row runs. A row that holds a door to a
/// stack budget measured at the levels the product ships at (1 and up)
/// reads it: at level 0 every frame is several times as large, and the
/// budget says nothing there.
pub const LIBRARY_OPT_LEVEL: &str = env!("CAD_TEST_UTILS_OPT_LEVEL");

/// Runs `f` on a thread of [`WASM_STACK`] and returns what it produced.
///
/// # Panics
///
/// As [`on_a_stack_of`].
pub fn on_the_smallest_stack<R: Send + 'static>(f: impl FnOnce() -> R + Send + 'static) -> R {
    on_a_stack_of(WASM_STACK, f)
}

/// Runs `f` on a thread whose stack is `bytes`, whatever
/// `RUST_MIN_STACK` says, and returns what it produced. A row that holds
/// a door to part of the smallest stack states that part here.
///
/// # Panics
///
/// When the thread cannot start, or when `f` panics: the row's own
/// assertion, carried out. A subject that overflows the stack aborts the
/// process rather than panicking, which a test runner reports as the
/// row's failure.
#[allow(clippy::expect_used)]
pub fn on_a_stack_of<R: Send + 'static>(bytes: usize, f: impl FnOnce() -> R + Send + 'static) -> R {
    std::thread::Builder::new()
        .stack_size(bytes)
        .spawn(f)
        .expect("a thread with the stated stack starts")
        .join()
        .unwrap_or_else(|payload| std::panic::resume_unwind(payload))
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::caught;

    #[test]
    fn a_value_comes_back_and_a_panic_comes_back_as_its_own_message() {
        assert_eq!(caught(|| 7_u32 + 1), Ok(8));
        let message = caught(|| panic!("the subject said this")).expect_err("it panicked");
        assert!(
            message.contains("the subject said this"),
            "the panic's OWN message is what a row diagnoses from, and this one is {message:?}"
        );
    }

    /// The thread is what makes a second case runnable after the first
    /// panicked: a thread-local the subject dirties is not this
    /// thread's.
    #[test]
    fn a_case_that_panicked_leaves_the_calling_thread_clean() {
        thread_local! {
            static INSTALLED: core::cell::Cell<bool> = const { core::cell::Cell::new(false) };
        }
        let _ = caught(|| {
            INSTALLED.with(|c| c.set(true));
            panic!("leaves it installed on ITS thread");
        });
        assert!(
            !INSTALLED.with(core::cell::Cell::get),
            "the subject's thread-local reached the caller's thread, which is the whole \
             thing this helper exists to prevent"
        );
    }
}
