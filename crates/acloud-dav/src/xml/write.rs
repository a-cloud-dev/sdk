use std::fmt::Write;

fn entity(byte: u8) -> Option<&'static str> {
    Some(match byte {
        b'&' => "&amp;",
        b'<' => "&lt;",
        b'>' => "&gt;",
        b'"' => "&quot;",
        b' '..=0xff | b'\t' | b'\n' => return None,
        b'\r' => "&#13;",
        _ => "\u{fffd}",
    })
}

pub fn escape_into(out: &mut String, text: &str) {
    let mut from = 0;
    for (at, byte) in text.bytes().enumerate() {
        if byte > b'>' && byte != 0xef {
            continue;
        }
        let is_no_character = byte == 0xef
            && text
                .get(at..at + 3)
                .is_some_and(|one| matches!(one, "\u{fffe}" | "\u{ffff}"));
        let (width, instead) = match entity(byte) {
            Some(instead) => (1, instead),
            None if is_no_character => (3, "\u{fffd}"),
            None => continue,
        };
        out.push_str(&text[from..at]);
        out.push_str(instead);
        from = at + width;
    }
    out.push_str(&text[from..]);
}

pub fn open(out: &mut String, tag: &str) {
    out.push('<');
    out.push_str(tag);
    out.push('>');
}

pub fn close(out: &mut String, tag: &str) {
    out.push_str("</");
    out.push_str(tag);
    out.push('>');
}

pub fn text_element(out: &mut String, tag: &str, text: &str) {
    open(out, tag);
    escape_into(out, text);
    close(out, tag);
}

pub fn int_element(out: &mut String, tag: &str, value: i64) {
    open(out, tag);
    write!(out, "{value}").ok();
    close(out, tag);
}

pub fn raw_element(out: &mut String, tag: &str, markup: &str) {
    open(out, tag);
    out.push_str(markup);
    close(out, tag);
}

#[cfg(test)]
mod tests {
    use super::escape_into;

    #[test]
    fn text_is_written_so_that_it_reads_back_the_same() {
        let told = |text: &str| {
            let mut out = String::new();
            escape_into(&mut out, text);
            out
        };
        assert_eq!(
            told("a<b>&\"c\"\r\n\tü€"),
            "a&lt;b&gt;&amp;&quot;c&quot;&#13;\n\tü€"
        );
        assert_eq!(
            told("ﬁ\u{ffff}x\u{0}\u{fffe}"),
            "ﬁ\u{fffd}x\u{fffd}\u{fffd}"
        );
    }
}
