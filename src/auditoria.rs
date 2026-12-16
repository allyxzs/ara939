//! Núcleo de auditoria: trilha de decisões, explicação, replay e achados.
//!
//! As regras de auditoria são determinísticas e explicáveis — nada de
//! fingir IA julgando IA. Cada achado cita o passo e o motivo.

#[derive(Debug, Clone, PartialEq)]
pub struct Decisao {
    pub passo: i64,
    pub agente: String,
    pub acao: String,
    pub entradas: Vec<(String, String)>,
    pub regra: String,
    pub alternativa: String,
    pub confianca: f64,
    pub resultado: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Trilha {
    pub processo: String,
    pub agente: String,
    /// true quando a trilha é simulada/de brinquedo (demo e exemplo).
    pub ficticia: bool,
    pub decisoes: Vec<Decisao>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Achado {
    pub codigo: &'static str,
    pub severidade: &'static str, // "alta" | "media" | "baixa"
    pub passo: Option<i64>,
    pub mensagem: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Relatorio {
    pub achados: Vec<Achado>,
    pub pontuacao: i64,
    pub veredito: &'static str,
}

impl Relatorio {
    pub fn contar(&self, severidade: &str) -> usize {
        self.achados.iter().filter(|a| a.severidade == severidade).count()
    }
}

const REGRAS_GENERICAS: [&str; 6] = ["padrao", "padrão", "sempre", "default", "normal", "usual"];

fn achado(codigo: &'static str, severidade: &'static str, passo: Option<i64>, mensagem: String) -> Achado {
    Achado { codigo, severidade, passo, mensagem }
}

/// Audita a trilha inteira com regras fixas A01–A08.
pub fn auditar(trilha: &Trilha) -> Relatorio {
    let mut achados: Vec<Achado> = Vec::new();
    if trilha.decisoes.is_empty() {
        achados.push(achado("A01", "alta", None, "trilha vazia: nenhuma decisão registrada".into()));
    }
    let mut anterior: Option<&Decisao> = None;
    for (i, d) in trilha.decisoes.iter().enumerate() {
        let esperado = (i + 1) as i64;
        if d.passo != esperado {
            achados.push(achado("A01", "alta", Some(d.passo),
                format!("passo fora de sequência: esperado {}, registrado {}", esperado, d.passo)));
        }
        if d.acao.trim().is_empty() {
            achados.push(achado("A06", "alta", Some(d.passo), "decisão sem ação registrada".into()));
        }
        if d.entradas.is_empty() {
            achados.push(achado("A02", "alta", Some(d.passo),
                "decisão sem entradas: não dá para saber o que o agente viu".into()));
        }
        if d.regra.trim().is_empty() {
            achados.push(achado("A03", "alta", Some(d.passo),
                "decisão sem regra aplicada: justificativa ausente".into()));
        } else if REGRAS_GENERICAS.contains(&d.regra.trim().to_lowercase().as_str()) {
            achados.push(achado("A07", "baixa", Some(d.passo),
                format!("regra genérica demais ('{}'): não explica esta decisão", d.regra.trim())));
        }
        if d.alternativa.trim().is_empty() {
            achados.push(achado("A04", "media", Some(d.passo),
                "nenhuma alternativa descartada registrada".into()));
        }
        if !(0.0..=1.0).contains(&d.confianca) {
            achados.push(achado("A05", "alta", Some(d.passo),
                format!("confiança fora do intervalo 0–1: {}", fmt2(d.confianca))));
        } else if d.confianca < 0.60 && !d.resultado.to_lowercase().contains("revis") {
            achados.push(achado("A05", "media", Some(d.passo),
                format!("confiança baixa ({}) sem revisão registrada no resultado", fmt2(d.confianca))));
        }
        if let Some(p) = anterior {
            if (d.confianca - p.confianca).abs() > 0.35 {
                achados.push(achado("A08", "baixa", Some(d.passo),
                    format!("salto de confiança de {} para {} entre passos vizinhos",
                        fmt2(p.confianca), fmt2(d.confianca))));
            }
        }
        anterior = Some(d);
    }
    let desconto: i64 = achados.iter().map(|a| match a.severidade {
        "alta" => 25, "media" => 10, _ => 4,
    }).sum();
    let pontuacao = (100 - desconto).max(0);
    let veredito = if pontuacao >= 90 {
        "aprovado"
    } else if pontuacao >= 70 {
        "aprovado com ressalvas"
    } else if pontuacao >= 40 {
        "requer correções"
    } else {
        "reprovado na auditoria"
    };
    Relatorio { achados, pontuacao, veredito }
}

/// Explicação legível de uma decisão: o que entrou, qual regra valeu,
/// o que foi descartado e com que confiança.
pub fn explicar(d: &Decisao) -> String {
    let entradas = if d.entradas.is_empty() {
        "(nenhuma entrada registrada)".to_string()
    } else {
        d.entradas.iter().map(|(k, v)| format!("{}={}", k, v)).collect::<Vec<_>>().join(", ")
    };
    let alternativa = if d.alternativa.trim().is_empty() {
        "(nenhuma alternativa registrada — achado A04)".to_string()
    } else {
        d.alternativa.clone()
    };
    format!(
        "Passo {} · {} decidiu: {}\n  entradas: {}\n  regra aplicada: {}\n  alternativa descartada: {}\n  confiança: {} · resultado: {}",
        d.passo, d.agente, d.acao, entradas,
        if d.regra.trim().is_empty() { "(sem regra — achado A03)" } else { &d.regra },
        alternativa, fmt2(d.confianca),
        if d.resultado.trim().is_empty() { "(sem resultado)" } else { &d.resultado },
    )
}

/// Replay passo a passo até `ate` (1-based, limitado ao tamanho da
/// trilha): cada linha mostra a decisão e a pontuação acumulada da
/// auditoria parcial até ali — como rebobinar a fita do processo.
pub fn replay(trilha: &Trilha, ate: usize) -> Vec<String> {
    let limite = ate.min(trilha.decisoes.len());
    let mut linhas = Vec::new();
    for i in 1..=limite {
        let parcial = Trilha {
            processo: trilha.processo.clone(),
            agente: trilha.agente.clone(),
            ficticia: trilha.ficticia,
            decisoes: trilha.decisoes[..i].to_vec(),
        };
        let rel = auditar(&parcial);
        let d = &trilha.decisoes[i - 1];
        linhas.push(format!(
            "[{}/{}] passo {} · {} (confiança {}) → {} · pontuação parcial {}/100 · {} achado(s) até aqui",
            i, trilha.decisoes.len(), d.passo, d.acao, fmt2(d.confianca),
            if d.resultado.trim().is_empty() { "sem resultado" } else { &d.resultado },
            rel.pontuacao, rel.achados.len()
        ));
    }
    linhas
}

pub fn confianca_media(trilha: &Trilha) -> f64 {
    if trilha.decisoes.is_empty() { return 0.0; }
    trilha.decisoes.iter().map(|d| d.confianca).sum::<f64>() / trilha.decisoes.len() as f64
}

/// Relatório de texto completo (demo e CLI `auditar`).
pub fn relatorio_texto(trilha: &Trilha) -> String {
    let rel = auditar(trilha);
    let mut out = String::new();
    out.push_str(&format!("Processo {} · agente auditado: {}\n", trilha.processo, trilha.agente));
    if trilha.ficticia {
        out.push_str("AVISO: trilha fictícia, simulada para demonstração — nenhum agente real foi auditado.\n");
    }
    out.push_str(&format!(
        "{} decisão(ões) · confiança média {} · pontuação {}/100 · veredito: {}\n",
        trilha.decisoes.len(), fmt2(confianca_media(trilha)), rel.pontuacao, rel.veredito
    ));
    out.push_str("\nReplay passo a passo:\n");
    for linha in replay(trilha, trilha.decisoes.len()) {
        out.push_str(&format!("  {}\n", linha));
    }
    out.push_str("\nExplicações:\n");
    for d in &trilha.decisoes {
        out.push_str(&format!("{}\n", explicar(d)));
    }
    out.push_str(&format!(
        "\nAchados de auditoria: {} ({} alta(s), {} média(s), {} baixa(s))\n",
        rel.achados.len(), rel.contar("alta"), rel.contar("media"), rel.contar("baixa")
    ));
    if rel.achados.is_empty() {
        out.push_str("  nenhum achado — trilha limpa.\n");
    }
    for a in &rel.achados {
        let passo = a.passo.map(|p| format!("passo {}", p)).unwrap_or_else(|| "trilha".into());
        out.push_str(&format!("  [{} · {} · {}] {}\n", a.codigo, a.severidade, passo, a.mensagem));
    }
    out
}

pub fn fmt2(v: f64) -> String {
    format!("{:.2}", v).replace('.', ",")
}
