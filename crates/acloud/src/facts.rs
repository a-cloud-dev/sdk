//! Joins the parts of a fact that is only known once constants are.

pub const fn length(parts: &[&str]) -> usize {
    let mut total = 0;
    let mut part = 0;
    while part < parts.len() {
        total += parts[part].len();
        part += 1;
    }
    total
}

pub const fn joined<const N: usize>(parts: &[&str]) -> [u8; N] {
    let mut whole = [0; N];
    let mut at = 0;
    let mut part = 0;
    while part < parts.len() {
        let bytes = parts[part].as_bytes();
        let mut byte = 0;
        while byte < bytes.len() {
            whole[at] = bytes[byte];
            byte += 1;
            at += 1;
        }
        part += 1;
    }
    whole
}
