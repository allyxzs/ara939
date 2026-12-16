//! CLI do ARA 939 · Auditoria de Agentes: demo, auditar, explicar,
//! replay, grafico, serve, --version/--help.

use std::process::ExitCode;

use ara939::auditoria::{explicar, relatorio_texto, replay, Trilha};
use ara939::exemplo::trilha_exemplo;
use ara939::grafico::grafico_svg;
use ara939::json::trilha_de_json;
use ara939::web::{servir, PORTA_PADRAO};

const VERSAO: &str = "ara939 1.0.0";

const AJUDA: &str = "\
ARA 939 · Auditoria de Agentes — decisões revisadas e explicadas
Trilha de decisões com replay passo a passo, explicação (entradas,
regra aplicada, alternativa descartada) e achados de auditoria por
regras determinísticas. A demo usa uma trilha FICTÍCIA, simulada.

Uso:
  ara939 demo                        auditoria da trilha fictícia de demonstração
  ara939 auditar [arquivo.json]      audita uma trilha (padrão: exemplo/decisoes.json
                                     embutido, fictício)
  ara939 explicar <passo> [--arquivo f.json]
                                     explicação de uma decisão
  ara939 replay [ate] [--arquivo f.json]
                                     replay passo a passo até o passo dado
  ara939 grafico [saida.svg]         linha do tempo do processo em SVG
                                     (padrão: assets/grafico.svg)
  ara939 serve [porta]               sala de arquivo em http://127.0.0.1:9390/
  ara939 --version                   versão
  ara939 --help                      esta ajuda

Formato da trilha (JSON):
  {\"processo\": \"PROC-1\", \"agente\": \"meu-agente\", \"ficticia\": false,
   \"decisoes\": [{\"passo\": 1, \"acao\": \"...\", \"entradas\": {\"chave\": \"valor\"},
                 \"regra\": \"...\", \"alternativa\": \"...\", \"confianca\": 0.9,
                 \"resultado\": \"...\"}]}

Exemplos:
  ara939 auditar exemplo/decisoes.json
  ara939 explicar 4
  ara939 replay 5

Nada sai da sua máquina: o servidor escuta só em 127.0.0.1 e não há rede,
contas nem telemetria. Sem crates externas — só a stdlib do Rust.";

fn erro(msg: &str) -> ExitCode {
    eprintln!("erro: {}", msg);
    ExitCode::from(2)
}

fn carregar(arquivo: &Option<String>) -> Result<Trilha, String> {
    match arquivo {
        None => Ok(trilha_exemplo()),
        Some(caminho) => {
            let texto = std::fs::read_to_string(caminho)
                .map_err(|e| format!("não consegui ler '{}': {}", caminho, e))?;
            trilha_de_json(&texto)
        }
    }
}

/// Separa posicionais de `--arquivo X`.
fn analisar_args(args: &[String]) -> Result<(Vec<String>, Option<String>), String> {
    let mut pos = Vec::new();
    let mut arquivo = None;
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--arquivo" {
            i += 1;
            arquivo = Some(args.get(i).ok_or("--arquivo precisa de um caminho")?.clone());
        } else {
            pos.push(args[i].clone());
        }
        i += 1;
    }
    Ok((pos, arquivo))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(|s| s.as_str()).unwrap_or("--help");
    let resto: Vec<String> = args.iter().skip(1).cloned().collect();
    let (pos, arquivo) = match analisar_args(&resto) {
        Ok(v) => v,
        Err(e) => return erro(&e),
    };
    match comando {
        "--version" | "-V" => { println!("{}", VERSAO); ExitCode::SUCCESS }
        "--help" | "-h" | "ajuda" => { println!("{}", AJUDA); ExitCode::SUCCESS }
        "demo" => {
            println!("ARA 939 · Auditoria de Agentes — demonstração (trilha fictícia, data de referência 2026-12-16)\n");
            print!("{}", relatorio_texto(&trilha_exemplo()));
            ExitCode::SUCCESS
        }
        "auditar" => {
            let arquivo = arquivo.or_else(|| pos.first().cloned());
            match carregar(&arquivo) {
                Ok(t) => { print!("{}", relatorio_texto(&t)); ExitCode::SUCCESS }
                Err(e) => erro(&e),
            }
        }
        "explicar" => {
            let passo: i64 = match pos.first().and_then(|s| s.parse().ok()) {
                Some(p) => p,
                None => return erro("uso: ara939 explicar <passo> [--arquivo f.json]"),
            };
            match carregar(&arquivo) {
                Ok(t) => match t.decisoes.iter().find(|d| d.passo == passo) {
                    Some(d) => { println!("{}", explicar(d)); ExitCode::SUCCESS }
                    None => erro(&format!("passo {} não existe nesta trilha", passo)),
                },
                Err(e) => erro(&e),
            }
        }
        "replay" => {
            let ate: usize = pos.first().and_then(|s| s.parse().ok()).unwrap_or(usize::MAX);
            match carregar(&arquivo) {
                Ok(t) => {
                    if t.ficticia {
                        println!("(replay de trilha fictícia de demonstração)");
                    }
                    for linha in replay(&t, ate) { println!("{}", linha); }
                    ExitCode::SUCCESS
                }
                Err(e) => erro(&e),
            }
        }
        "grafico" => {
            let saida = pos.first().cloned().unwrap_or_else(|| "assets/grafico.svg".into());
            match carregar(&arquivo) {
                Ok(t) => match std::fs::write(&saida, grafico_svg(&t)) {
                    Ok(()) => { println!("gráfico escrito em {}", saida); ExitCode::SUCCESS }
                    Err(e) => erro(&format!("não consegui escrever '{}': {}", saida, e)),
                },
                Err(e) => erro(&e),
            }
        }
        "serve" => {
            let porta: u16 = pos.first().and_then(|s| s.parse().ok()).unwrap_or(PORTA_PADRAO);
            match servir(porta) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => erro(&format!("servidor falhou: {}", e)),
            }
        }
        outro => erro(&format!("comando desconhecido: '{}' (tente --help)", outro)),
    }
}
