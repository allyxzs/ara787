//! JSON mínimo (só stdlib): escapar, extrair campos e montar a resposta.
use crate::nucleo::Simulacao;

pub fn esc(s: &str) -> String {
    let mut o = String::new();
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o
}

fn desescapar(s: &str) -> String {
    let mut o = String::new();
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n') => o.push('\n'),
                Some('t') => o.push('\t'),
                Some('r') => o.push('\r'),
                Some('"') => o.push('"'),
                Some('\\') => o.push('\\'),
                Some('/') => o.push('/'),
                Some('u') => {
                    let hex: String = chars.by_ref().take(4).collect();
                    if let Some(ch) = u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32) {
                        o.push(ch);
                    }
                }
                Some(outro) => o.push(outro),
                None => {}
            }
        } else {
            o.push(c);
        }
    }
    o
}

/// Extrai o valor string de `"campo": "..."` (primeira ocorrência).
pub fn campo_string(json: &str, campo: &str) -> Option<String> {
    let chave = format!("\"{campo}\"");
    let pos = json.find(&chave)? + chave.len();
    let resto = json[pos..].trim_start().strip_prefix(':')?.trim_start();
    let resto = resto.strip_prefix('"')?;
    let mut fim = 0;
    let bytes = resto.as_bytes();
    while fim < bytes.len() {
        match bytes[fim] {
            b'\\' => fim += 2,
            b'"' => return Some(desescapar(&resto[..fim])),
            _ => fim += 1,
        }
    }
    None
}

pub fn campo_numero(json: &str, campo: &str) -> Option<u64> {
    let chave = format!("\"{campo}\"");
    let pos = json.find(&chave)? + chave.len();
    let resto = json[pos..].trim_start().strip_prefix(':')?.trim_start();
    let digitos: String = resto.chars().take_while(|c| c.is_ascii_digit()).collect();
    digitos.parse().ok()
}

/// Lê `{"eventos":[{"tipo":"..","dados":".."}], "capacidade":8, "ultimo_id":5}`.
pub fn ler_pedido(json: &str) -> (Vec<(String, String)>, usize, u64) {
    let mut eventos = Vec::new();
    let mut resto = json;
    while let Some(pos) = resto.find("\"tipo\"") {
        let trecho = &resto[pos..];
        let tipo = campo_string(trecho, "tipo").unwrap_or_else(|| "message".into());
        let dados = campo_string(trecho, "dados").unwrap_or_default();
        eventos.push((tipo, dados));
        resto = &trecho[6..];
    }
    let capacidade = campo_numero(json, "capacidade").unwrap_or(8) as usize;
    let ultimo = campo_numero(json, "ultimo_id")
        .or_else(|| campo_numero(json, "ultimo_visto"))
        .unwrap_or(0);
    (eventos, capacidade, ultimo)
}

pub fn simulacao_json(s: &Simulacao) -> String {
    let evs: Vec<String> = s
        .replay
        .eventos
        .iter()
        .map(|e| {
            format!(
                "{{\"id\":{},\"tipo\":\"{}\",\"dados\":\"{}\"}}",
                e.id,
                esc(&e.tipo),
                esc(&e.dados)
            )
        })
        .collect();
    format!(
        "{{\"total_publicados\":{},\"capacidade\":{},\"ultimo_visto\":{},\"lacuna\":{},\"perdidos\":{},\"proximo_id\":{},\"veredito\":\"{}\",\"eventos\":[{}],\"fio\":\"{}\"}}",
        s.total_publicados,
        s.capacidade,
        s.ultimo_visto,
        s.replay.lacuna,
        s.replay.perdidos,
        s.replay.proximo_id,
        esc(&s.veredito),
        evs.join(","),
        esc(&s.fio)
    )
}
