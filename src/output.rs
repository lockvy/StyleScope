use super::{Export, Format, Result};
use std::fmt::Write;

pub(super) fn render(e: &Export, format: Format) -> Result<Vec<u8>> {
    if matches!(format, Format::Json) {
        return Ok(serde_json::to_vec(e)?);
    }
    let mut text = String::from("StyleScope  /  CSS analysis\n\n");
    let mut csv = String::from("metric,value,delta\r\n");
    for (name, value) in &e.metrics {
        let change = e
            .delta
            .get(name)
            .map(|v| format!("{v:+}"))
            .unwrap_or_default();
        writeln!(text, "{name:<18}{value:>12}   {change}")?;
        write!(csv, "{name},{value},{change}\r\n")?;
    }
    for message in e.report.summary.advice.iter().chain(&e.violations) {
        write!(text, "\n{message}\n")?;
    }
    match format {
        Format::Csv => Ok(csv.into_bytes()),
        Format::Pdf => Ok(pdf(&text)),
        Format::Html => {
            let text = text
                .replace('&', "&amp;")
                .replace('<', "&lt;")
                .replace('>', "&gt;");
            let json = serde_json::to_string_pretty(e)?
                .replace('&', "&amp;")
                .replace('<', "&lt;")
                .replace('>', "&gt;");
            Ok(format!(r#"<!doctype html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width"><title>StyleScope report</title>
<style>body{{font:16px system-ui;max-width:65rem;margin:6vh auto;padding:1rem;color:#173e36}}pre{{white-space:pre-wrap;overflow-wrap:anywhere;line-height:1.65;background:#eff6f3;padding:1rem}}summary{{cursor:pointer}}</style>
<h1>StyleScope</h1><pre>{text}</pre><details><summary>Full analysis data</summary><pre>{json}</pre></details></html>"#).into_bytes())
        }
        _ => Ok(text.into_bytes()),
    }
}

// Single-page ASCII metrics and engine-generated messages. No user CSS is embedded.
fn pdf(text: &str) -> Vec<u8> {
    let mut stream = String::from("BT /F 10 Tf 42 752 Td 15 TL ");
    for line in text.lines() {
        for bytes in line.as_bytes().chunks(86) {
            let escaped = String::from_utf8_lossy(bytes)
                .replace('\\', "\\\\")
                .replace('(', "\\(")
                .replace(')', "\\)");
            write!(stream, "({escaped}) Tj T* ").unwrap();
        }
        if line.is_empty() {
            stream.push_str("T* ")
        }
    }
    stream.push_str("ET");
    let mut data = String::from("%PDF-1.4\n");
    let mut offsets = vec![];
    for object in [
        "<< /Type /Catalog /Pages 2 0 R >>",
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /Font << /F 4 0 R >> >> /Contents 5 0 R >>",
        "<< /Type /Font /Subtype /Type1 /BaseFont /Courier >>",
        &format!(
            "<< /Length {} >>\nstream\n{stream}\nendstream",
            stream.len()
        ),
    ] {
        offsets.push(data.len());
        writeln!(data, "{} 0 obj\n{object}\nendobj", offsets.len()).unwrap();
    }
    let xref = data.len();
    data.push_str("xref\n0 6\n0000000000 65535 f \n");
    for pos in offsets {
        writeln!(data, "{pos:010} 00000 n ").unwrap()
    }
    writeln!(
        data,
        "trailer\n<< /Size 6 /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF"
    )
    .unwrap();
    data.into_bytes()
}
