//! JSON mínimo, só stdlib: escapar texto e ler pares "chave": "valor".

/// Escapa uma string para JSON (com aspas).
pub fn texto(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn ler_string(chars: &[char], inicio: usize) -> Option<(String, usize)> {
    // chars[inicio] == '"'; devolve (conteúdo, índice após a aspa final)
    let mut s = String::new();
    let mut i = inicio + 1;
    while i < chars.len() {
        match chars[i] {
            '"' => return Some((s, i + 1)),
            '\\' => {
                i += 1;
                if i >= chars.len() {
                    return None;
                }
                match chars[i] {
                    'n' => s.push('\n'),
                    't' => s.push('\t'),
                    'r' => s.push('\r'),
                    'u' if i + 4 < chars.len() => {
                        let hex: String = chars[i + 1..i + 5].iter().collect();
                        if let Ok(n) = u32::from_str_radix(&hex, 16) {
                            if let Some(c) = char::from_u32(n) {
                                s.push(c);
                            }
                        }
                        i += 4;
                    }
                    outro => s.push(outro),
                }
                i += 1;
            }
            c => {
                s.push(c);
                i += 1;
            }
        }
    }
    None
}

/// Extrai todos os pares "chave": "valor" (strings) de um JSON,
/// em qualquer nível. Serve para {"respostas": {"e01": "print"}}.
pub fn pares_texto(entrada: &str) -> Vec<(String, String)> {
    let chars: Vec<char> = entrada.chars().collect();
    let mut pares = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '"' {
            if let Some((chave, depois)) = ler_string(&chars, i) {
                let mut j = depois;
                while j < chars.len() && chars[j].is_whitespace() {
                    j += 1;
                }
                if j < chars.len() && chars[j] == ':' {
                    j += 1;
                    while j < chars.len() && chars[j].is_whitespace() {
                        j += 1;
                    }
                    if j < chars.len() && chars[j] == '"' {
                        if let Some((valor, fim)) = ler_string(&chars, j) {
                            pares.push((chave, valor));
                            i = fim;
                            continue;
                        }
                    }
                }
                i = depois;
                continue;
            }
        }
        i += 1;
    }
    pares
}
