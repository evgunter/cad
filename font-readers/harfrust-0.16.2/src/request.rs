//! A request's record, read.

use crate::answer::Refusal;

const FONT: u32 = 1;
const TEXT: u32 = 2;

pub(crate) struct Request<'a> {
    pub(crate) font: &'a [u8],
    pub(crate) text: &'a str,
}

pub(crate) fn parse(bytes: &[u8]) -> Result<Request<'_>, Refusal> {
    let (mut font, mut text) = (None, None);
    let (mut rest, mut last) = (bytes, None);
    while !rest.is_empty() {
        let (tag, tail) = number(rest)?;
        let (len, tail) = number(tail)?;
        let (field, tail) = tail
            .split_at_checked(len as usize)
            .ok_or(Refusal::Malformed)?;
        if last.is_some_and(|last| tag <= last) {
            return Err(Refusal::Malformed);
        }
        match tag {
            FONT => font = Some(field),
            TEXT => text = Some(std::str::from_utf8(field).map_err(|_| Refusal::Malformed)?),
            tag => return Err(Refusal::UnknownField { tag }),
        }
        (rest, last) = (tail, Some(tag));
    }
    match (font, text) {
        (Some(font), Some(text)) => Ok(Request { font, text }),
        _ => Err(Refusal::Malformed),
    }
}

fn number(bytes: &[u8]) -> Result<(u32, &[u8]), Refusal> {
    let (number, rest) = bytes.split_first_chunk().ok_or(Refusal::Malformed)?;
    Ok((u32::from_le_bytes(*number), rest))
}
