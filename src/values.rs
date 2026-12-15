use crate::{Stats, bump};
use cssparser::{Parser, Token, color};

pub fn record(stats: &mut Stats, name: &str, value: &str, important: bool) {
    stats.declarations += 1;
    if let Some(map) = stats.properties.get_mut(name) {
        bump(map, value)
    } else {
        bump(stats.properties.entry(name.to_owned()).or_default(), value)
    }
    if important {
        bump(&mut stats.important, &format!("{name}: {value}"))
    }
    if name.starts_with('-') && !name.starts_with("--") {
        bump(&mut stats.vendor, &format!("{name}: {value}"))
    }
    if (name.starts_with("margin") || name.starts_with("padding"))
        && value.split_whitespace().all(|s| {
            s.trim_end_matches(|c: char| c.is_ascii_alphabetic() || c == '%')
                .parse::<f64>()
                == Ok(0.0)
        })
    {
        bump(&mut stats.resets, name)
    }
    match name {
        "font-family" => bump(&mut stats.font_families, value),
        "font-size" => bump(&mut stats.font_sizes, value),
        "font" => font(stats, value),
        _ if name.contains("color")
            || name.starts_with("--")
            || name.starts_with("border")
            || name.starts_with("background")
            || name.ends_with("shadow")
            || matches!(
                name,
                "outline"
                    | "fill"
                    | "stroke"
                    | "text-decoration"
                    | "background"
                    | "filter"
                    | "column-rule"
            ) =>
        {
            let input = value;
            colors(stats, &mut Parser::new(input), 0);
        }
        _ => {}
    }
}
fn colors(stats: &mut Stats, p: &mut Parser, depth: u8) {
    while !p.is_exhausted() {
        p.skip_whitespace();
        let start = p.position();
        match p.next() {
            Ok(Token::IDHash(h) | Token::Hash(h))
                if color::parse_hash_color(h.as_bytes()).is_ok() =>
            {
                bump(&mut stats.colors, p.slice_from(start))
            }
            Ok(Token::Ident(n))
                if color::parse_named_color(n).is_ok() || n.eq_ignore_ascii_case("transparent") =>
            {
                bump(&mut stats.colors, p.slice_from(start))
            }
            Ok(Token::Function(n)) if depth < 20 => {
                let literal = matches!(
                    n.to_ascii_lowercase().as_str(),
                    "rgb"
                        | "rgba"
                        | "hsl"
                        | "hsla"
                        | "hwb"
                        | "lab"
                        | "lch"
                        | "oklab"
                        | "oklch"
                        | "color"
                        | "color-mix"
                        | "light-dark"
                );
                let _ = p.parse_nested_block::<_, _, ()>(|q| {
                    if literal {
                        while q.next().is_ok() {}
                    } else {
                        colors(stats, q, depth + 1)
                    }
                    Ok(())
                });
                if literal {
                    bump(&mut stats.colors, p.slice_from(start))
                }
            }
            _ => {}
        }
    }
}

fn font(stats: &mut Stats, value: &str) {
    let source = value;
    let mut p = Parser::new(source);
    while !p.is_exhausted() {
        p.skip_whitespace();
        let start = p.position();
        match p.next() {
            Ok(
                Token::Dimension { .. }
                | Token::Percentage { .. }
                | Token::Number { value: 0., .. },
            ) => {}
            Ok(Token::Ident(n))
                if matches!(
                    &**n,
                    "xx-small"
                        | "x-small"
                        | "small"
                        | "medium"
                        | "large"
                        | "x-large"
                        | "xx-large"
                        | "xxx-large"
                        | "smaller"
                        | "larger"
                ) => {}
            Ok(Token::Function(n)) if matches!(&**n, "calc" | "clamp" | "min" | "max" | "var") => {
                let _ = p.parse_nested_block::<_, _, ()>(|q| {
                    while q.next().is_ok() {}
                    Ok(())
                });
            }
            _ => continue,
        }
        bump(&mut stats.font_sizes, p.slice_from(start).trim());
        if p.try_parse(|p| p.expect_delim('/')).is_ok() {
            let _ = p.next();
            p.skip_whitespace();
        }
        let family = value[p.position().byte_index()..].trim();
        if !family.is_empty() {
            bump(&mut stats.font_families, family)
        }
        break;
    }
}
