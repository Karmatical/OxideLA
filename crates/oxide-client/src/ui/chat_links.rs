use std::ops::Range;

pub fn plain(text: &str) -> String {
    let mut chars = text.chars();
    let mut out = String::new();
    while let Some(c) = chars.next() {
        if c == '§' {
            chars.next();
        } else {
            out.push(c);
        }
    }
    out
}
/// The colours `line` draws the visible bytes in `range` with, as runs: a link
/// keeps the colour of its text, and changes where a colour code splits it.
pub fn colors(line: &str, range: Range<usize>) -> Vec<(Range<usize>, [f32; 3])> {
    let mut runs: Vec<(Range<usize>, [f32; 3])> = Vec::new();
    let mut color = [1.; 3];
    let mut at = 0;
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        if c == '§' {
            if let Some(code) = chars.next() {
                color = crate::hud::formatting_color(code.to_digit(16).unwrap_or(15) as u8, false);
            }
            continue;
        }
        let next = at + c.len_utf8();
        if at >= range.start && next <= range.end {
            match runs.last_mut() {
                Some((run, last)) if *last == color => run.end = next,
                _ => runs.push((at..next, color)),
            }
        }
        at = next;
    }
    runs
}
pub fn links(text: &str) -> Vec<(Range<usize>, String)> {
    let mut out = Vec::new();
    let mut at = 0;
    for word in text.split_inclusive(char::is_whitespace) {
        let token = word
            .trim_end()
            .trim_end_matches(['.', ',', '!', '?', ')', ']', '}', ';', ':']);
        let token = token.trim_start_matches(['(', '[', '{', '<']);
        let start = at + word.find(token).unwrap_or(0);
        let candidate = if token.starts_with("www.") {
            format!("https://{token}")
        } else {
            token.to_owned()
        };
        if let Some(url) = web_url(&candidate) {
            out.push((start..start + token.len(), url));
        }
        at += word.len();
    }
    out
}
pub fn web_url(text: &str) -> Option<String> {
    if text.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return None;
    }
    let url = url::Url::parse(text).ok()?;
    (matches!(url.scheme(), "http" | "https")
        && url.host_str().is_some()
        && url.username().is_empty()
        && url.password().is_none())
    .then(|| url.to_string())
}
pub fn open(text: &str) -> anyhow::Result<()> {
    let url = web_url(text).ok_or_else(|| anyhow::anyhow!("Unsupported website address"))?;
    #[cfg(target_os = "windows")]
    let mut command = {
        let mut c = std::process::Command::new("rundll32.exe");
        c.arg("url.dll,FileProtocolHandler");
        c
    };
    #[cfg(target_os = "macos")]
    let mut command = std::process::Command::new("open");
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let mut command = std::process::Command::new("xdg-open");
    command.arg(url).spawn()?;
    Ok(())
}
#[cfg(test)]
mod tests;
