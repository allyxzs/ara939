//! JSON mínimo escrito à mão (sem crates): parser completo o bastante
//! para trilhas de decisão e serialização das respostas da API.

use crate::auditoria::{auditar, confianca_media, explicar, Achado, Decisao, Trilha};

#[derive(Debug, Clone, PartialEq)]
pub enum Valor {
    Nulo,
    Bool(bool),
    Numero(f64),
    Texto(String),
    Lista(Vec<Valor>),
    Objeto(Vec<(String, Valor)>),
}

impl Valor {
    pub fn campo(&self, nome: &str) -> Option<&Valor> {
        match self {
            Valor::Objeto(pares) => pares.iter().find(|(k, _)| k == nome).map(|(_, v)| v),
            _ => None,
        }
    }
    pub fn texto(&self) -> Option<&str> {
        match self { Valor::Texto(s) => Some(s), _ => None }
    }
    pub fn numero(&self) -> Option<f64> {
        match self { Valor::Numero(n) => Some(*n), _ => None }
    }
}

pub fn analisar(texto: &str) -> Result<Valor, String> {
    let chars: Vec<char> = texto.chars().collect();
    let mut pos = 0usize;
    let v = valor(&chars, &mut pos)?;
    pular_espacos(&chars, &mut pos);
    if pos != chars.len() {
        return Err(format!("lixo depois do JSON na posição {}", pos));
    }
    Ok(v)
}

fn pular_espacos(c: &[char], pos: &mut usize) {
    while *pos < c.len() && c[*pos].is_whitespace() { *pos += 1; }
}

fn esperar(c: &[char], pos: &mut usize, esperado: char) -> Result<(), String> {
    pular_espacos(c, pos);
    if *pos < c.len() && c[*pos] == esperado {
        *pos += 1;
        Ok(())
    } else {
        Err(format!("esperava '{}' na posição {}", esperado, pos))
    }
}

fn valor(c: &[char], pos: &mut usize) -> Result<Valor, String> {
    pular_espacos(c, pos);
    match c.get(*pos) {
        None => Err("JSON terminou de repente".into()),
        Some('{') => {
            *pos += 1;
            let mut pares = Vec::new();
            pular_espacos(c, pos);
            if c.get(*pos) == Some(&'}') { *pos += 1; return Ok(Valor::Objeto(pares)); }
            loop {
                let chave = match valor(c, pos)? {
                    Valor::Texto(s) => s,
                    _ => return Err("chave de objeto precisa ser texto".into()),
                };
                esperar(c, pos, ':')?;
                let v = valor(c, pos)?;
                pares.push((chave, v));
                pular_espacos(c, pos);
                match c.get(*pos) {
                    Some(',') => { *pos += 1; }
                    Some('}') => { *pos += 1; break; }
                    _ => return Err(format!("esperava ',' ou '}}' na posição {}", pos)),
                }
            }
            Ok(Valor::Objeto(pares))
        }
        Some('[') => {
            *pos += 1;
            let mut itens = Vec::new();
            pular_espacos(c, pos);
            if c.get(*pos) == Some(&']') { *pos += 1; return Ok(Valor::Lista(itens)); }
            loop {
                itens.push(valor(c, pos)?);
                pular_espacos(c, pos);
                match c.get(*pos) {
                    Some(',') => { *pos += 1; }
                    Some(']') => { *pos += 1; break; }
                    _ => return Err(format!("esperava ',' ou ']' na posição {}", pos)),
                }
            }
            Ok(Valor::Lista(itens))
        }
        Some('"') => Ok(Valor::Texto(texto_json(c, pos)?)),
        Some(ch) if *ch == '-' || ch.is_ascii_digit() => {
            let inicio = *pos;
            while *pos < c.len() && matches!(c[*pos], '-' | '+' | '.' | 'e' | 'E' | '0'..='9') {
                *pos += 1;
            }
            let bruto: String = c[inicio..*pos].iter().collect();
            bruto.parse::<f64>().map(Valor::Numero)
                .map_err(|_| format!("número inválido: '{}'", bruto))
        }
        Some(_) => {
            let resto: String = c[*pos..].iter().take(5).collect();
            if resto.starts_with("true") { *pos += 4; Ok(Valor::Bool(true)) }
            else if resto.starts_with("false") { *pos += 5; Ok(Valor::Bool(false)) }
            else if resto.starts_with("null") { *pos += 4; Ok(Valor::Nulo) }
            else { Err(format!("valor JSON desconhecido na posição {}", pos)) }
        }
    }
}

fn texto_json(c: &[char], pos: &mut usize) -> Result<String, String> {
    *pos += 1; // aspas de abertura
    let mut out = String::new();
    loop {
        match c.get(*pos) {
            None => return Err("texto JSON sem fechar".into()),
            Some('"') => { *pos += 1; return Ok(out); }
            Some('\\') => {
                *pos += 1;
                match c.get(*pos) {
                    Some('"') => out.push('"'),
                    Some('\\') => out.push('\\'),
                    Some('/') => out.push('/'),
                    Some('n') => out.push('\n'),
                    Some('r') => out.push('\r'),
                    Some('t') => out.push('\t'),
                    Some('b') => out.push('\u{0008}'),
                    Some('f') => out.push('\u{000C}'),
                    Some('u') => {
                        let hex: String = c.iter().skip(*pos + 1).take(4).collect();
                        let codigo = u32::from_str_radix(&hex, 16)
                            .map_err(|_| "escape \\u inválido".to_string())?;
                        out.push(char::from_u32(codigo).ok_or("escape \\u inválido")?);
                        *pos += 4;
                    }
                    _ => return Err("escape inválido em texto JSON".into()),
                }
                *pos += 1;
            }
            Some(ch) => { out.push(*ch); *pos += 1; }
        }
    }
}

/// Converte JSON no formato da trilha. Campos ausentes viram vazio/0 —
/// quem aponta a falta é a auditoria (achados), não o parser.
pub fn trilha_de_json(texto: &str) -> Result<Trilha, String> {
    let raiz = analisar(texto)?;
    let agente = raiz.campo("agente").and_then(|v| v.texto()).unwrap_or("agente sem nome").to_string();
    let decisoes_json = match raiz.campo("decisoes") {
        Some(Valor::Lista(itens)) => itens.clone(),
        _ => return Err("JSON precisa de \"decisoes\": [ ... ]".into()),
    };
    let mut decisoes = Vec::new();
    for (i, item) in decisoes_json.iter().enumerate() {
        let entradas = match item.campo("entradas") {
            Some(Valor::Objeto(pares)) => pares.iter().map(|(k, v)| {
                let valor = match v {
                    Valor::Texto(s) => s.clone(),
                    Valor::Numero(n) => format!("{}", n),
                    Valor::Bool(b) => b.to_string(),
                    _ => String::new(),
                };
                (k.clone(), valor)
            }).collect(),
            _ => Vec::new(),
        };
        decisoes.push(Decisao {
            passo: item.campo("passo").and_then(|v| v.numero()).map(|n| n as i64)
                .unwrap_or((i + 1) as i64),
            agente: item.campo("agente").and_then(|v| v.texto()).unwrap_or(&agente).to_string(),
            acao: item.campo("acao").and_then(|v| v.texto()).unwrap_or("").to_string(),
            entradas,
            regra: item.campo("regra").and_then(|v| v.texto()).unwrap_or("").to_string(),
            alternativa: item.campo("alternativa").and_then(|v| v.texto()).unwrap_or("").to_string(),
            confianca: item.campo("confianca").and_then(|v| v.numero()).unwrap_or(0.0),
            resultado: item.campo("resultado").and_then(|v| v.texto()).unwrap_or("").to_string(),
        });
    }
    Ok(Trilha {
        processo: raiz.campo("processo").and_then(|v| v.texto()).unwrap_or("processo sem número").to_string(),
        agente,
        ficticia: matches!(raiz.campo("ficticia"), Some(Valor::Bool(true))),
        decisoes,
    })
}

pub fn escapar(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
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
    out
}

fn aspas(s: &str) -> String { format!("\"{}\"", escapar(s)) }

pub fn decisao_json(d: &Decisao) -> String {
    let entradas: Vec<String> = d.entradas.iter()
        .map(|(k, v)| format!("{}:{}", aspas(k), aspas(v))).collect();
    format!(
        "{{\"passo\":{},\"agente\":{},\"acao\":{},\"entradas\":{{{}}},\"regra\":{},\"alternativa\":{},\"confianca\":{:.2},\"resultado\":{},\"explicacao\":{}}}",
        d.passo, aspas(&d.agente), aspas(&d.acao), entradas.join(","),
        aspas(&d.regra), aspas(&d.alternativa), d.confianca,
        aspas(&d.resultado), aspas(&explicar(d))
    )
}

pub fn achado_json(a: &Achado) -> String {
    let passo = a.passo.map(|p| p.to_string()).unwrap_or_else(|| "null".into());
    format!(
        "{{\"codigo\":{},\"severidade\":{},\"passo\":{},\"mensagem\":{}}}",
        aspas(a.codigo), aspas(a.severidade), passo, aspas(&a.mensagem)
    )
}

/// Trilha + relatório completos, para a página e para a API.
pub fn relatorio_json(t: &Trilha) -> String {
    let rel = auditar(t);
    let decisoes: Vec<String> = t.decisoes.iter().map(decisao_json).collect();
    let achados: Vec<String> = rel.achados.iter().map(achado_json).collect();
    format!(
        "{{\"processo\":{},\"agente\":{},\"ficticia\":{},\"total_decisoes\":{},\"confianca_media\":{:.4},\"pontuacao\":{},\"veredito\":{},\"decisoes\":[{}],\"achados\":[{}]}}",
        aspas(&t.processo), aspas(&t.agente), t.ficticia, t.decisoes.len(),
        confianca_media(t), rel.pontuacao, aspas(rel.veredito),
        decisoes.join(","), achados.join(",")
    )
}

pub fn demo_json(t: &Trilha) -> String {
    let rel = auditar(t);
    let achados: Vec<String> = rel.achados.iter().map(achado_json).collect();
    format!(
        "{{\"processo\":{},\"agente\":{},\"ficticia\":{},\"aviso\":\"trilha fictícia de demonstração\",\"total_decisoes\":{},\"confianca_media\":{:.4},\"pontuacao\":{},\"veredito\":{},\"achados\":[{}]}}",
        aspas(&t.processo), aspas(&t.agente), t.ficticia, t.decisoes.len(),
        confianca_media(t), rel.pontuacao, aspas(rel.veredito), achados.join(",")
    )
}

/// Lê um campo numérico simples de um objeto JSON: `"campo": 3`.
pub fn campo_numero(corpo: &str, campo: &str) -> Option<f64> {
    analisar(corpo).ok()?.campo(campo)?.numero()
}
