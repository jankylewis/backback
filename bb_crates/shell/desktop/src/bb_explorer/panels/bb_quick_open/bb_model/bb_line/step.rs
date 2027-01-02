//! Where the keys that move a text box's caret take it. A caret is a byte
//! offset on a char boundary of the text.

/// Where an arrow key moves the caret.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Move {
    /// One char left (Left).
    Left,
    /// One char right (Right).
    Right,
    /// To the start of the word before (Alt+Left).
    WordLeft,
    /// To the end of the word after (Alt+Right).
    WordRight,
    /// To the start (Home, Cmd+Left).
    Start,
    /// To the end (End, Cmd+Right).
    End,
}

/// The caret after `to` from `caret`.
pub(crate) fn step(text: &str, caret: usize, to: Move) -> usize {
    let caret: usize = caret.min(text.len());
    let head: &str = text.get(..caret).unwrap_or(text);
    let tail: &str = text.get(caret..).unwrap_or("");
    match to {
        Move::Left => head
            .char_indices()
            .next_back()
            .map_or(0, |(at, _): (usize, char)| at),
        Move::Right => tail
            .chars()
            .next()
            .map_or(caret, |ch: char| caret.saturating_add(ch.len_utf8())),
        Move::WordLeft => {
            let trimmed: &str = head.trim_end_matches(|ch: char| !ch.is_alphanumeric());
            trimmed
                .rfind(|ch: char| !ch.is_alphanumeric())
                .map_or(0, |at: usize| {
                    let skipped: usize = trimmed
                        .get(at..)
                        .and_then(|rest: &str| rest.chars().next())
                        .map_or(1, char::len_utf8);
                    at.saturating_add(skipped)
                })
        }
        Move::WordRight => {
            let gap: usize = tail.len().saturating_sub(
                tail.trim_start_matches(|ch: char| !ch.is_alphanumeric())
                    .len(),
            );
            let rest: &str = tail.get(gap..).unwrap_or("");
            let word: usize = rest
                .find(|ch: char| !ch.is_alphanumeric())
                .unwrap_or(rest.len());
            caret.saturating_add(gap).saturating_add(word)
        }
        Move::Start => 0,
        Move::End => text.len(),
    }
}
