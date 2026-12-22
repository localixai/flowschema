//! The patterns that need no automaton, checked by one comparison or one scan: one that every
//! text matches (`.*`, `a*`, `^`), words (`^x-`, `^(small|medium|large)$`, `foo`), and one class
//! counted over the whole text (`^[a-zA-Z0-9]+$`, `^\d{4}$`, `^.{1,255}$`), or over a run of it
//! where its anchors put one (`[a-zA-Z0-9_-]{162}`, `\d+`, `^[a-z]+`).

use std::slice;

use super::class::Class;
use super::parse::Node;
use super::shape::{Branch, nullable};
use crate::text::same_bytes;

/// The most words searched for in a text one after the other.
const SEARCHED: usize = 4;

/// A pattern checked without an automaton.
pub(super) enum Simple {
    /// Every text matches: an alternative matches the empty text where it may start or end.
    Always,
    /// Any of the words, each where its anchors put it.
    Words(Vec<Word>),
    /// A run of one class, its length in characters within the bounds: the whole text, or at
    /// least `min` characters where the anchors put it.
    Run(Run),
}

pub(super) struct Word {
    text: String,
    start: bool,
    end: bool,
}

pub(super) struct Run {
    /// The ASCII characters of the class, bit `c` for `c`, as four words, the last two empty: a
    /// byte's word is its two high bits, so a byte past ASCII is of none with nothing asked.
    ascii: [u64; 4],
    class: Class,
    min: u32,
    max: Option<u32>,
    start: bool,
    end: bool,
}

/// The simple form of a pattern of these alternatives, when it has one.
pub(super) fn simple(branches: &[Branch<'_>]) -> Option<Simple> {
    let always = branches
        .iter()
        .any(|branch| !(branch.start && branch.end) && branch.body.iter().all(nullable));
    if always {
        return Some(Simple::Always);
    }
    // One character not held at both ends is a word: looked for as one, it is a `memchr`.
    if let [branch] = branches
        && (branch.start && branch.end || literal(branch.body).is_none())
        && let Some(run) = run(branch)
    {
        return Some(Simple::Run(run));
    }
    let mut words = vec![];
    for branch in branches {
        // `^(small|medium|large)$`: a group of words between the anchors is a word each.
        if let [Node::Alt(alternatives)] = branch.body {
            for alternative in alternatives {
                words.push(word(branch, literal(slice::from_ref(alternative))?));
            }
        } else {
            words.push(word(branch, literal(branch.body)?));
        }
    }
    // Each word not held at both ends is searched for in turn: past a few, the automaton,
    // which reads the text once whatever their number, is the cheaper.
    let searched = words
        .iter()
        .filter(|word| !(word.start && word.end))
        .count();
    (searched <= SEARCHED).then_some(Simple::Words(words))
}

fn word(branch: &Branch<'_>, text: String) -> Word {
    Word {
        text,
        start: branch.start,
        end: branch.end,
    }
}

/// The text `nodes` match, when they match one text only.
pub(super) fn literal(nodes: &[Node]) -> Option<String> {
    let mut text = String::new();
    for node in nodes {
        match node {
            Node::Class(class) => text.push(class.single()?),
            Node::Concat(items) => text.push_str(&literal(items)?),
            Node::Alt(_) | Node::Repeat(..) | Node::Assert(_) => return None,
        }
    }
    Some(text)
}

fn run(branch: &Branch<'_>) -> Option<Run> {
    let (class, min, max) = match branch.body {
        [Node::Class(class)] => (class, 1, Some(1)),
        [Node::Repeat(inner, min, max)] => match inner.as_ref() {
            Node::Class(class) => (class, *min, *max),
            Node::Concat(_) | Node::Alt(_) | Node::Repeat(..) | Node::Assert(_) => return None,
        },
        _ => return None,
    };
    Some(Run {
        ascii: {
            let half = |bits: u128| u64::try_from(bits & u128::from(u64::MAX)).unwrap_or(0);
            [half(class.ascii()), half(class.ascii() >> 64), 0, 0]
        },
        class: class.clone(),
        min,
        max,
        start: branch.start,
        end: branch.end,
    })
}

impl Simple {
    pub(super) fn is_match(&self, text: &str) -> bool {
        match self {
            Self::Always => true,
            Self::Words(words) => words.iter().any(|word| word.is_match(text)),
            Self::Run(run) => run.is_match(text),
        }
    }
}

impl Word {
    fn is_match(&self, text: &str) -> bool {
        // Compared inline: a word is short, and a call to `memcmp` costs more than it does.
        let (bytes, word) = (text.as_bytes(), self.text.as_bytes());
        match (self.start, self.end) {
            (true, true) => same_bytes(bytes, word),
            (true, false) => (bytes.get(..word.len())).is_some_and(|head| same_bytes(head, word)),
            (false, true) => (bytes.len().checked_sub(word.len()))
                .and_then(|from| bytes.get(from..))
                .is_some_and(|tail| same_bytes(tail, word)),
            (false, false) => text.contains(&self.text),
        }
    }
}

impl Run {
    /// Whether `byte` is an ASCII character of the class.
    #[inline(always)]
    fn has(&self, byte: u8) -> bool {
        self.ascii[usize::from(byte >> 6)] >> (byte & 63) & 1 != 0
    }

    /// Whether `text` is the whole run, all of it ASCII: most texts that match a run held at
    /// both ends are, and are told so with one pass. `false` says only that the rest decides.
    #[inline(always)]
    pub(super) fn plainly(&self, text: &str) -> bool {
        let bytes = text.as_bytes();
        self.start
            && self.end
            && u32::try_from(bytes.len())
                .is_ok_and(|len| len >= self.min && self.max.is_none_or(|max| len <= max))
            && bytes.iter().all(|byte| self.has(*byte))
    }

    fn is_match(&self, text: &str) -> bool {
        // A run held at both ends is the whole text, whose length must stay within the bounds;
        // any other needs `min` characters only, as a match may stop before a longer run ends.
        let whole = self.start && self.end;
        // A character is a byte at least: a shorter text holds no run long enough.
        if text.len() < usize::try_from(self.min).unwrap_or(usize::MAX) {
            return false;
        }
        let max = self.max.filter(|_| whole).unwrap_or(u32::MAX);
        let bytes = text.as_bytes();
        // The whole of a text of ASCII alone, as most are: each byte is a character, asked of
        // the class's bits in one tight pass, and the text's length is its count.
        if whole {
            let strays = |byte: &u8| !self.has(*byte);
            match bytes.iter().position(strays).and_then(|at| bytes.get(at)) {
                None => return u32::try_from(bytes.len()).is_ok_and(|len| len <= max),
                Some(byte) if *byte < 0x80 => return false,
                // A character past ASCII: counted as the general pass counts them.
                Some(_) => {}
            }
        }
        // A run not held at both ends, in a text of ASCII alone: one tight pass, with only the
        // run's length kept.
        if !whole && text.is_ascii() {
            let min = self.min;
            // Held at its start, the run is the text's first characters; at its end, its last.
            if self.start {
                let lead = bytes.iter().take_while(|byte| self.has(**byte)).count();
                return u32::try_from(lead).is_ok_and(|lead| lead >= min);
            }
            let mut count: u32 = 0;
            for &byte in bytes {
                // One more where the byte is of the class, none where it is not, with no branch.
                count = count.saturating_add(1) * u32::from(self.has(byte));
                if !self.end && count >= min {
                    return true;
                }
            }
            return count >= min;
        }
        // The count only needs to reach the bounds: one held at u32::MAX is as good.
        let mut count: u32 = 0;
        let mut at = 0;
        while let Some(&byte) = bytes.get(at) {
            let held = if byte < 0x80 {
                at += 1;
                self.has(byte)
            } else {
                let Some(c) = text.get(at..).and_then(|rest| rest.chars().next()) else {
                    return false;
                };
                at += c.len_utf8();
                self.class.contains(c)
            };
            if held {
                count = count.saturating_add(1);
            } else if self.start {
                return false;
            } else {
                count = 0;
            }
            if count > max {
                return false;
            }
            if !self.end && count >= self.min {
                return true;
            }
        }
        count >= self.min
    }
}

#[cfg(test)]
#[path = "simple_tests.rs"]
mod tests;
