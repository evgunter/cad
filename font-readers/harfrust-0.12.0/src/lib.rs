//! The same reader over older libraries. It is not published: it is there
//! to run beside a published one. Only `library` is its own.

#[path = "../../harfrust-0.16.2/src/answer.rs"]
mod answer;
mod library;
#[path = "../../harfrust-0.16.2/src/outline.rs"]
mod outline;
#[path = "../../harfrust-0.16.2/src/read.rs"]
mod read;
#[path = "../../harfrust-0.16.2/src/request.rs"]
mod request;
#[path = "../../harfrust-0.16.2/src/text.rs"]
mod text;

/// The answer to one request, as the bytes that the call gives.
#[must_use]
pub fn answer(request: &[u8]) -> Vec<u8> {
    match request::parse(request).and_then(read::read) {
        Ok(line) => answer::line(&line),
        Err(refusal) => answer::refusal(refusal),
    }
}

#[cfg(target_family = "wasm")]
mod exports {
    /// Room for `len` bytes, which is never given back: an instance serves
    /// one request.
    #[unsafe(no_mangle)]
    extern "C" fn space(len: usize) -> *mut u8 {
        Box::leak(vec![0; len].into_boxed_slice()).as_mut_ptr()
    }

    /// # Safety
    ///
    /// `at` is what `space(len)` gave, with the request written there.
    #[unsafe(no_mangle)]
    unsafe extern "C" fn outlines_1(at: *const u8, len: usize) -> u64 {
        // SAFETY: the caller's, above.
        let request = unsafe { std::slice::from_raw_parts(at, len) };
        let answer = Box::leak(super::answer(request).into_boxed_slice());
        (answer.as_ptr() as u64) << 32 | answer.len() as u64
    }
}
