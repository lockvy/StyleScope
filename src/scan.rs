//! Stream balanced components. cssparser skips strings, comments and inner delimiters.
use super::{Media, Report, Rule, Stats, Weight, bump, selector, values};
use cssparser::{Parser, Token};

#[derive(Default)]
struct Scope {
    depth: u8,
    keyframes: bool,
    parent: Weight,
    path: String,
    rule: Option<usize>,
}
pub fn stylesheet(css: &str, report: &mut Report) {
    let input = css.trim_start_matches('\u{feff}');
    block(
        &mut Parser::new(input),
        &mut report.stats,
        &mut report.media,
        &Scope::default(),
    );
}

fn block(p: &mut Parser, stats: &mut Stats, media: &mut Vec<Media>, scope: &Scope) {
    if scope.depth >= 24 {
        stats.skipped += 1;
        while p.next().is_ok() {}
        return;
    }
    let mut seen = std::collections::BTreeSet::new();
    loop {
        p.skip_whitespace();
        let start = p.position();
        let line = p.current_source_location().line + 1;
        let mut colon = None;
        let mut bang = None;
        let mut at = None;
        let mut custom = false;
        let mut first = true;
        loop {
            let pos = p.position();
            match p.next_including_whitespace() {
                Ok(Token::AtKeyword(n)) if first => {
                    at = Some((n.to_ascii_lowercase(), p.position()))
                }
                Ok(Token::Ident(n)) if first => custom = n.starts_with("--"),
                Ok(Token::Colon) if colon.is_none() => colon = Some((pos, p.position())),
                Ok(Token::Delim('!')) => bang = Some(pos),
                Ok(Token::CurlyBracketBlock) if !(custom && colon.is_some()) => {
                    let head = p.slice(start..pos).trim();
                    let mut inner = Scope {
                        depth: scope.depth + 1,
                        parent: scope.parent,
                        path: format!("{}{}:{}", scope.path, head.len(), head),
                        ..Default::default()
                    };
                    let mut query = None;
                    let mut index = None;
                    if let Some((name, after)) = at {
                        let params = p.slice(after..pos).trim();
                        record_at(stats, &name, params);
                        inner.keyframes = name.ends_with("keyframes");
                        if name == "media" {
                            query = Some(params)
                        }
                    } else {
                        if !scope.keyframes {
                            inner.parent = selector::list(head, scope.parent, &mut stats.selectors)
                        }
                        index = Some(stats.rules.len());
                        inner.rule = index;
                        stats.rules.push(Rule {
                            selector: head.to_owned(),
                            line,
                            ..Default::default()
                        });
                    }
                    let result = p.parse_nested_block::<_, _, ()>(|q| {
                        if let Some(query) = query {
                            let i = media.len();
                            media.push(Media {
                                query: query.to_owned(),
                                ..Default::default()
                            });
                            let mut profile = Stats::default();
                            block(q, &mut profile, media, &inner);
                            stats.merge(profile.clone());
                            media[i].stats = profile;
                        } else {
                            block(q, stats, media, &inner);
                        }
                        Ok(())
                    });
                    if result.is_err() {
                        stats.skipped += 1
                    }
                    if let Some(i) = index {
                        let mut digest = blake3::Hasher::new();
                        digest.update(inner.path.as_bytes());
                        digest.update(p.slice_from(pos).as_bytes());
                        stats.rules[i].fingerprint = digest.finalize().to_hex()[..32].to_owned();
                    }
                    break;
                }
                Ok(
                    Token::Function(_)
                    | Token::ParenthesisBlock
                    | Token::SquareBracketBlock
                    | Token::CurlyBracketBlock,
                ) => crate::skip_component(p),
                end @ (Err(_) | Ok(Token::Semicolon)) => {
                    let done = end.is_err();
                    let end = if done { p.position() } else { pos };
                    if let Some((name, after)) = at {
                        record_at(stats, &name, p.slice(after..end).trim());
                    } else if let Some((before, after)) = colon.filter(|_| scope.depth > 0) {
                        let key = p.slice(start..before).trim();
                        let important =
                            bang.filter(|&b| b >= after && is_important(p.slice(b..end)));
                        let value = p.slice(after..important.unwrap_or(end)).trim();
                        if !key.is_empty() && (!value.is_empty() || custom) {
                            if let Some(i) = scope.rule {
                                stats.rules[i].declarations += 1
                            }
                            let item = (key, value, important.is_some());

                            if !seen.insert(item) {
                                bump(&mut stats.redundant, &format!("{key}: {value}"))
                            }

                            values::record(stats, key, value, important.is_some());
                        } else {
                            stats.skipped += 1
                        }
                    } else if !p.slice(start..end).trim().is_empty() {
                        stats.skipped += 1
                    }
                    if done {
                        return;
                    }
                    break;
                }
                _ => {}
            }
            first = false;
        }
    }
}
fn is_important(text: &str) -> bool {
    let input = text;
    let mut parser = Parser::new(input);
    cssparser::parse_important(&mut parser).is_ok() && parser.is_exhausted()
}
fn record_at(stats: &mut Stats, name: &str, params: &str) {
    bump(&mut stats.at_rules, name);
    bump(stats.conditions.entry(name.into()).or_default(), params);
}
