//! Count selector components on token boundaries, including nested selector lists.
use cssparser::{Parser, Token};
use serde::{Deserialize, Serialize};

pub type Weight = [u32; 3];

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct Selector {
    pub text: String,
    pub specificity: Weight,
    pub complexity: usize,
    pub kinds: u8,
}

pub(crate) fn chart([a, b, c]: Weight) -> u32 {
    a.min(9) * 100 + b.min(9) * 10 + c.min(9)
}

fn add(into: &mut Weight, by: Weight) {
    for (a, b) in into.iter_mut().zip(by) {
        *a = a.saturating_add(b);
    }
}

#[derive(Default)]
struct Counter {
    weight: Weight,
    kinds: u8,
    anchor: bool,
    steps: usize,
}

impl Counter {
    fn unit(&mut self, index: usize, kind: u8) {
        self.weight[index] = self.weight[index].saturating_add(1);
        self.kinds |= kind;
    }
    fn finish(mut self, parent: Weight) -> Self {
        if !self.anchor {
            add(&mut self.weight, parent)
        }
        self
    }
}

pub(crate) fn list(text: &str, parent: Weight, out: &mut Vec<Selector>) -> Weight {
    let source = text;
    let mut p = Parser::new(source);
    parse(&mut p, parent, Some(out), 0).weight
}

// A selector list contributes its strongest argument to :is(), :not() and :has().
fn parse(
    p: &mut Parser,
    parent: Weight,
    mut out: Option<&mut Vec<Selector>>,
    depth: u8,
) -> Counter {
    let mut best = Counter::default();
    let mut current = Counter::default();
    let mut start = p.position();
    let (mut dots, mut colons, mut space) = (false, 0u32, false);
    let mut compound = false;
    loop {
        let pos = p.position();
        let token = p.next_including_whitespace().ok().cloned();
        if matches!(token, None | Some(Token::Comma)) {
            let text = p.slice(start..pos).trim();
            if !text.is_empty() {
                if depth == 0 {
                    current = current.finish(parent);
                }
                best.weight = best.weight.max(current.weight);
                best.kinds |= current.kinds;
                best.anchor |= current.anchor;
                best.steps = best.steps.max(current.steps);
                if let Some(v) = out.as_mut() {
                    v.push(Selector {
                        text: text.into(),
                        specificity: current.weight,
                        complexity: current.steps,
                        kinds: current.kinds,
                    });
                }
            }
            if token.is_none() {
                break;
            }
            start = p.position();
            current = Counter::default();
            (dots, colons, space, compound) = (false, 0, false, false);
            continue;
        }
        let token = token.unwrap();
        match token {
            Token::WhiteSpace(_) => {
                space = true;
                continue;
            }
            Token::Delim('>' | '+' | '~') => {
                compound = false;
                continue;
            }
            _ => {}
        }
        if space || !compound {
            current.steps += 1;
            compound = true;
            space = false;
        }
        match token {
            Token::IDHash(_) => current.unit(0, 1),
            Token::SquareBracketBlock => {
                current.unit(1, 4);
                crate::skip_component(p)
            }
            Token::ParenthesisBlock => crate::skip_component(p),
            Token::Delim('.') => {
                dots = true;
                continue;
            }
            Token::Colon => {
                colons = colons.saturating_add(1);
                continue;
            }
            Token::Delim('&') => {
                add(&mut current.weight, parent);
                current.anchor = true;
            }
            Token::Ident(_) if dots => current.unit(1, 2),
            Token::Ident(name) if colons > 0 => {
                if colons >= 2
                    || matches!(
                        name.to_ascii_lowercase().as_str(),
                        "after" | "before" | "first-line" | "first-letter"
                    )
                {
                    current.unit(2, 16)
                } else {
                    current.unit(1, 8)
                }
            }
            Token::Ident(_) => {
                let state = p.state();
                let namespace = matches!(p.next_including_whitespace(), Ok(Token::Delim('|')));
                p.reset(&state);
                if !namespace {
                    current.unit(2, 32);
                }
            }
            Token::Function(name) => {
                let name = name.to_ascii_lowercase();
                let nth = matches!(name.as_str(), "nth-child" | "nth-last-child");
                let zero = name == "where";
                current.kinds |= if colons >= 2 { 16 } else { 8 };
                if colons >= 2 {
                    current.unit(2, 16)
                } else if !matches!(name.as_str(), "where" | "is" | "has" | "not") {
                    current.unit(1, 8)
                }
                if depth < 24
                    && (nth
                        || matches!(
                            name.as_str(),
                            "is" | "has" | "not" | "where" | "host" | "host-context" | "slotted"
                        ))
                {
                    let nested = p
                        .parse_nested_block::<_, _, ()>(|q| {
                            if nth {
                                loop {
                                    match q.next() {
                                        Ok(Token::Ident(s)) if s.eq_ignore_ascii_case("of") => {
                                            break;
                                        }
                                        Err(_) => return Ok(Counter::default()),
                                        _ => {}
                                    }
                                }
                            }
                            Ok(parse(q, parent, None, depth + 1))
                        })
                        .unwrap_or_default();
                    if !zero {
                        add(&mut current.weight, nested.weight)
                    }
                    current.kinds |= nested.kinds;
                    current.anchor |= nested.anchor;
                    current.steps += nested.steps.saturating_sub(1);
                } else {
                    crate::skip_component(p)
                }
            }
            _ => {}
        }
        dots = false;
        colons = 0;
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chart_is_capped() {
        assert_eq!(chart([1, 11, 22]), 199)
    }
    #[test]
    fn full_weight() {
        assert_eq!(
            list(":where(#x) a:not(.x,#b):hover::before", [0; 3], &mut vec![]),
            [1, 1, 2]
        )
    }
    #[test]
    fn escaped() {
        assert_eq!(
            list(r".x\:hover[title=','] > svg|a", [0; 3], &mut vec![]),
            [0, 2, 1]
        )
    }
    #[test]
    fn nth() {
        assert_eq!(
            list("li:nth-child(2n of #id,.a)", [0; 3], &mut vec![]),
            [1, 1, 1]
        )
    }
}
