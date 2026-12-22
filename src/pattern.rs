//! JSON Schema's `pattern`: an ECMA-262 regular expression, matched anywhere in a string, on its
//! characters (Unicode scalar values, as the `u` flag reads them). The pattern is read by our own
//! parser (`parse.rs`) and checked by the cheapest matcher that takes it: a comparison or one
//! scan (`simple.rs`: `^x-`, `^(a|b)$`, `^[a-z0-9_-]{3,16}$`), else the position automaton, as a
//! DFA or simulated bit-parallel (`glushkov.rs`), else `regex-lite` given the pattern written
//! again in Rust's syntax with ECMA-262's meanings (`emit.rs`), for what the DFA's caps refuse: a
//! pattern with `\b` or `\B`, or of more than 512 positions, whose DFA is too large, or one of
//! more than 4,096 positions. Each is linear in the text: no pattern backtracks.

mod bits;
mod class;
mod emit;
mod glushkov;
mod parse;
mod shape;
mod simple;

use std::borrow::Cow;
use std::{fmt, slice};

use glushkov::{Automaton, Lean};
use simple::Simple;

/// The positions the widest automaton simulated holds.
const POSITIONS: usize = 512;
/// The positions an automaton built only for its DFA holds; a pattern with more, or with no DFA,
/// goes to `regex-lite`.
const DFA_POSITIONS: usize = 4096;
/// The cells the DFAs of one schema's patterns may take to build between them: sixteen of the
/// largest. A schema of a thousand patterns made to be slow to build runs the rest without one.
pub(crate) const CELLS: usize = 1 << 22;

/// A `pattern` compiled once: ECMA-262 syntax, as JSON Schema says.
pub(crate) struct Pattern {
    engine: Engine,
    /// The byte every match begins the text with and the byte every match ends it with, where
    /// the pattern says so (`^a…` and `…z$`): a text with another is told no match with no
    /// engine run. An object keyed by many patterns tries each name against them all.
    ends: (Option<u8>, Option<u8>),
}

enum Engine {
    Simple(Simple),
    // Boxed: an automaton is a kilobyte and more, and most patterns need none.
    Narrow(Box<Automaton<u64>>),
    Wide(Box<Automaton<u128>>),
    Wider(Box<Automaton<[u64; 4]>>),
    Widest(Box<Automaton<[u64; 8]>>),
    Table(Box<Lean>),
    Lite(regex_lite::Regex),
}

/// Why a pattern is not checked here: it is not an ECMA-262 regular expression, or it uses what
/// this matcher cannot check (a back-reference, a lookaround, a property escape).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Unsupported {
    kind: Kind,
    /// Said only where the pattern is built: judging its syntax asks only the kind.
    why: Cow<'static, str>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Invalid,
    Unchecked,
}

impl Unsupported {
    fn invalid(why: String) -> Self {
        Self {
            kind: Kind::Invalid,
            why: Cow::Owned(why),
        }
    }

    fn unchecked(why: Cow<'static, str>) -> Self {
        Self {
            kind: Kind::Unchecked,
            why,
        }
    }
}

impl fmt::Display for Unsupported {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.kind {
            Kind::Invalid => write!(f, "not an ECMA-262 regular expression: {}", self.why),
            Kind::Unchecked => f.write_str(&self.why),
        }
    }
}

impl Pattern {
    #[cfg(test)]
    pub(crate) fn new(source: &str) -> Result<Self, Unsupported> {
        Self::within(source, &mut CELLS.clone())
    }

    /// `source` compiled, its DFA of at most the `cells` its schema has left; `Err` with why for
    /// a pattern that is not a valid ECMA-262 regex, or one this matcher
    /// cannot check (a back-reference, a lookaround, `\p{..}`): the integrator reports those.
    pub(crate) fn within(source: &str, cells: &mut usize) -> Result<Self, Unsupported> {
        let node = parse::parse(source)?;
        let simple = shape::branches(&node).and_then(|branches| simple::simple(&branches));
        let engine = match simple {
            Some(simple) => Engine::Simple(simple),
            None => automaton(&node, cells).map_or_else(|| lite(&node), Ok)?,
        };
        Ok(Self {
            engine,
            ends: ends(&node),
        })
    }

    /// Whether the pattern matches anywhere in `text` (unanchored, as JSON Schema says).
    #[inline]
    pub(crate) fn is_match(&self, text: &str) -> bool {
        // A text that is one run of a class, as many patterns ask, is told so with no call.
        if let Engine::Simple(Simple::Run(run)) = &self.engine
            && run.plainly(text)
        {
            return true;
        }
        let bytes = text.as_bytes();
        let apart = |end: Option<u8>, byte: Option<&u8>| end.is_some_and(|end| byte != Some(&end));
        !apart(self.ends.0, bytes.first()) && !apart(self.ends.1, bytes.last()) && self.run(text)
    }

    fn run(&self, text: &str) -> bool {
        match &self.engine {
            Engine::Simple(simple) => simple.is_match(text),
            Engine::Narrow(automaton) => automaton.is_match(text),
            Engine::Wide(automaton) => automaton.is_match(text),
            Engine::Wider(automaton) => automaton.is_match(text),
            Engine::Widest(automaton) => automaton.is_match(text),
            Engine::Table(lean) => lean.is_match(text),
            Engine::Lite(regex) => regex.is_match(text),
        }
    }
}

/// The one text `source` matches, where it is a pattern that matches a whole text and no other
/// (`^name$`): a `patternProperties` keyed by it is a property of that name.
pub(crate) fn exact(source: &str) -> Option<String> {
    let node = parse::parse(source).ok()?;
    match &*shape::branches(&node)? {
        [branch] if branch.start && branch.end => simple::literal(branch.body),
        _ => None,
    }
}

/// The bytes a pattern's every match begins and ends the text with: the one character after
/// a `^` that opens the pattern, the one before a `$` that closes it.
fn ends(node: &parse::Node) -> (Option<u8>, Option<u8>) {
    use parse::{Assert, Node};
    let Node::Concat(parts) = node else {
        return (None, None);
    };
    let only = |part: Option<&Node>| match part {
        Some(Node::Class(class)) => class.only(),
        Some(Node::Concat(_) | Node::Alt(_) | Node::Repeat(..) | Node::Assert(_)) | None => None,
    };
    let first = match parts.first() {
        Some(Node::Assert(Assert::Start)) => only(parts.get(1)),
        _ => None,
    };
    let last = match parts.last() {
        Some(Node::Assert(Assert::End)) => {
            only(parts.len().checked_sub(2).and_then(|at| parts.get(at)))
        }
        _ => None,
    };
    (first, last)
}

/// Whether `text` is an ECMA-262 regular expression, as the `regex` format asks: one that uses
/// what this matcher cannot run (a lookaround, a back-reference) is one.
pub(crate) fn is_regex(text: &str) -> bool {
    match parse::syntax(text) {
        Ok(()) => true,
        Err(why) => why.kind == Kind::Unchecked,
    }
}

/// The position automaton of `node`, sized to its positions, unless it has too many.
fn automaton(node: &parse::Node, cells: &mut usize) -> Option<Engine> {
    let positions = glushkov::positions(slice::from_ref(node));
    // `\b` and `\B` are read by the DFA alone.
    if glushkov::bounded(node) {
        return table(node, positions, cells);
    }
    match positions {
        0..=64 => Some(Engine::Narrow(Box::new(Automaton::within(node, cells)))),
        65..=128 => Some(Engine::Wide(Box::new(Automaton::within(node, cells)))),
        129..=256 => Some(Engine::Wider(Box::new(Automaton::within(node, cells)))),
        257..=POSITIONS => Some(Engine::Widest(Box::new(Automaton::within(node, cells)))),
        // Past what is simulated well, only the DFA is worth its build.
        _ => table(node, positions, cells),
    }
}

/// The DFA alone of `node`'s automaton of `positions`, when it has one.
fn table(node: &parse::Node, positions: usize, cells: &mut usize) -> Option<Engine> {
    let lean = match positions {
        0..=64 => Lean::new::<u64>(node, cells),
        65..=128 => Lean::new::<u128>(node, cells),
        129..=256 => Lean::new::<[u64; 4]>(node, cells),
        257..=POSITIONS => Lean::new::<[u64; 8]>(node, cells),
        _ if positions <= DFA_POSITIONS => Lean::new::<[u64; 64]>(node, cells),
        _ => None,
    };
    lean.map(|lean| Engine::Table(Box::new(lean)))
}

fn lite(node: &parse::Node) -> Result<Engine, Unsupported> {
    regex_lite::Regex::new(&emit::emit(node))
        .map(Engine::Lite)
        .map_err(|error| Unsupported::unchecked(format!("too large to check: {error}").into()))
}

#[cfg(test)]
#[path = "pattern_tests.rs"]
mod tests;
