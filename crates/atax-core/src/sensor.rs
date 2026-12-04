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

/// Sensor nomor panjang di teks bebas (HP, rekening, identitas). Daftar putih: sebuah deret
/// berakhir hanya di huruf ASCII atau baris baru; tanda baca/spasi apa pun di antara angka tidak memutus deret.
/// Deret dengan ≥9 digit (angka skrip apa pun, termasuk fullwidth) diganti "[disensor]".
/// Akibatnya dua tanggal yang hanya dipisah tanda baca ikut tersensor — sengaja, privasi didahulukan.
pub fn sensor(t: &str) -> (String, bool) {
    let t = buang_escape(t);
    let ch: Vec<char> = t.chars().collect();
    let digit = |c: char| c.is_numeric();
    // hanya huruf ASCII dan baris baru yang memutus deret; karakter lain (termasuk huruf non-ASCII yang mirip spasi) tidak
    let pemutus = |c: char| c.is_ascii_alphabetic() || c == '\n' || c == '\r';
    let mut out = String::new();
    let mut kena = false;
    let mut i = 0;
    while i < ch.len() {
        if !digit(ch[i]) {
            out.push(ch[i]);
            i += 1;
            continue;
        }
        // perpanjang deret sampai huruf/baris baru; catat digit terakhir
        let mut j = i;
        let mut akhir = i;
        let mut n = 0;
        while j < ch.len() && !pemutus(ch[j]) {
            if digit(ch[j]) {
                n += 1;
                akhir = j;
            }
            j += 1;
        }
        // awalan '+' atau '(' tepat sebelum deret ikut disensor
        if n >= 9 {
            while out.ends_with('+') || out.ends_with('(') {
                out.pop();
            }
            out.push_str("[disensor]");
            kena = true;
        } else {
            out.extend(&ch[i..=akhir]);
        }
        i = akhir + 1;
    }
    (out, kena)
}

