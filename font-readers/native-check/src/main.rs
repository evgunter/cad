//! `native-check FONT...`: every text in every font given.

use native_check::{TEXTS, Verdict, compare};

fn main() -> std::process::ExitCode {
    let (mut same, mut refused, mut differ) = (0, 0, 0);
    for path in std::env::args().skip(1) {
        let font = std::fs::read(&path).expect("a font file");
        for text in TEXTS {
            match compare(&font, text) {
                Ok(Verdict::Same) => same += 1,
                Ok(Verdict::RefusedRightly) => refused += 1,
                Ok(Verdict::LeavesNothing) => {
                    refused += 1;
                    println!("leaves nothing: {path} {text:?}");
                }
                Err(what) => {
                    differ += 1;
                    println!("{what}: {path} {text:?}");
                }
            }
        }
    }
    println!("{same} the same, {refused} refused rightly, {differ} differ");
    std::process::ExitCode::from(u8::from(differ > 0))
}
