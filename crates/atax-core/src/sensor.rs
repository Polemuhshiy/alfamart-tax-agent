//! Sensor nomor pribadi di teks bebas.

/// Ubah escape gaya Debug (`\\t`, `\\n`, `\\r`, `\\0`, `\\u{..}`) menjadi spasi agar hurufnya
/// tidak memutus deret angka.
fn buang_escape(t: &str) -> String {
    let ch: Vec<char> = t.chars().collect();
    let mut out = String::with_capacity(t.len());
    let mut i = 0;
    while i < ch.len() {
        if ch[i] == '\\' {
            match ch.get(i + 1) {
                Some('t' | 'n' | 'r' | '0' | '\\' | '"' | '\'') => {
                    out.push(' ');
                    i += 2;
                    continue;
                }
                Some('u') if ch.get(i + 2) == Some(&'{') => {
                    if let Some(tutup) = ch[i + 3..].iter().position(|c| *c == '}') {
                        out.push(' ');
                        i += 3 + tutup + 1;
                        continue;
                    }
                }
                _ => {}
            }
        }
        out.push(ch[i]);
        i += 1;
    }
    out
}

/// Kutipan aman untuk pesan: sensor dulu, baru dikutip.
pub fn kutip(t: &str) -> String {
    format!("\"{}\"", sensor(t).0)
}

/// Sensor v2: kenali tanggal/jam/nominal uang lebih dulu, lalu gabungkan grup digit
/// hanya dengan pemisah tunggal yang dispesifikasikan. Deret ≥9 digit diganti marker.
pub fn sensor(t: &str) -> (String, bool) {
    let text = buang_escape(t);
    let mut dilindungi = vec![false; text.len()];
    let pola = [
        r"\b\d{4}-\d{2}-\d{2}\b", r"\b\d{2}[/-]\d{2}[/-]\d{4}\b",
        r"\b\d{2}:\d{2}(?::\d{2})?\b", r"\b\d{8}T\d{6}\b",
        r"(?i)\bRp ?\d{1,3}(?:[.,]\d{3})+(?:,\d{2})?\b",
    ];
    static RE: std::sync::OnceLock<Vec<regex::Regex>> = std::sync::OnceLock::new();
    let compiled = RE.get_or_init(|| pola.into_iter().map(|p| regex::Regex::new(p).expect("sensor pattern")).collect());
    for re in compiled {
        for m in re.find_iter(&text) {
            for b in dilindungi.iter_mut().take(m.end()).skip(m.start()) { *b = true; }
        }
    }
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let is_digit = |c: char| c.is_numeric();
    let mut masked = vec![false; chars.len()];
    let protected_at = |byte: usize| dilindungi[byte];
    let mut i = 0;
    let mut kena = false;
    while i < chars.len() {
        let (_, c) = chars[i];
        if !is_digit(c) || protected_at(chars[i].0) { i += 1; continue; }
        let start = i;
        let mut end = i;
        let mut digits = 0usize;
        loop {
            if end >= chars.len() || protected_at(chars[end].0) { break; }
            let (_, x) = chars[end];
            if is_digit(x) { digits += 1; end += 1; continue; }
            let sep_start = end;
            let mut sep_end = end;
            while sep_end < chars.len() && !is_digit(chars[sep_end].1) && !protected_at(chars[sep_end].0) {
                sep_end += 1;
            }
            if sep_end >= chars.len() || protected_at(chars[sep_end].0) || !is_digit(chars[sep_end].1) { break; }
            let sep: String = chars[sep_start..sep_end].iter().map(|(_, z)| *z).collect();
            let left = digits;
            let mut right = 0usize; let mut q = sep_end;
            while q < chars.len() && !protected_at(chars[q].0) && is_digit(chars[q].1) { right += 1; q += 1; }
            let single = sep.chars().count() == 1;
            let legacy_separator = !sep.contains(',') && sep.chars().all(|z| {
                z.is_whitespace() || matches!(z, '(' | ')' | '/' | '-' | '_' | '.')
                    || !z.is_ascii()
            });
            let joins = if !single && !legacy_separator { false } else if !single {
                true
            } else {
                match sep.chars().next().unwrap() {
                    ' ' | '.' | '-' | '_' | ',' => true,
                    '/' => left >= 3 && right >= 3,
                    'a'..='z' | 'A'..='Z' => true,
                    _ => legacy_separator,
                }
            };
            if !joins { break; }
            end = sep_end;
        }
        if digits >= 9 {
            for k in masked.iter_mut().take(end).skip(start) { *k = true; }
            kena = true;
        }
        i = end.max(start + 1);
    }
    let mut out = String::with_capacity(text.len());
    let mut marker = false;
    for (idx, (_, c)) in chars.iter().enumerate() {
        if masked[idx] {
            if !marker { out.push_str("[disensor]"); marker = true; }
        } else { out.push(*c); marker = false; }
    }
    (out, kena)
}

