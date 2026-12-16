use ara939::auditoria::{auditar, explicar, relatorio_texto, replay, Decisao, Trilha};
use ara939::exemplo::trilha_exemplo;
use ara939::grafico::grafico_svg;
use ara939::json::{demo_json, relatorio_json, trilha_de_json};
use ara939::web::{pagina, rotear};

fn decisao(passo: i64) -> Decisao {
    Decisao {
        passo,
        agente: "agente-teste".into(),
        acao: "fazer algo".into(),
        entradas: vec![("chave".into(), "valor".into())],
        regra: "regra clara e específica".into(),
        alternativa: "não fazer".into(),
        confianca: 0.9,
        resultado: "feito".into(),
    }
}

fn trilha(decisoes: Vec<Decisao>) -> Trilha {
    Trilha { processo: "PROC-T".into(), agente: "agente-teste".into(), ficticia: true, decisoes }
}

#[test]
fn demo_ficticia_pontuacao_e_achados() {
    let t = trilha_exemplo();
    assert!(t.ficticia);
    assert_eq!(t.decisoes.len(), 8);
    let rel = auditar(&t);
    // Passo 4: sem alternativa (média -10), confiança baixa (média -10),
    // regra genérica (baixa -4) => 76, aprovado com ressalvas.
    assert_eq!(rel.pontuacao, 76);
    assert_eq!(rel.veredito, "aprovado com ressalvas");
    assert_eq!(rel.achados.len(), 3);
    assert!(rel.achados.iter().all(|a| a.passo == Some(4)));
    let codigos: Vec<&str> = rel.achados.iter().map(|a| a.codigo).collect();
    assert_eq!(codigos, vec!["A07", "A04", "A05"]);
}

#[test]
fn trilha_limpa_sem_achados() {
    let rel = auditar(&trilha(vec![decisao(1), decisao(2)]));
    assert!(rel.achados.is_empty());
    assert_eq!(rel.pontuacao, 100);
    assert_eq!(rel.veredito, "aprovado");
}

#[test]
fn lacuna_e_duplicado_viram_a01() {
    let rel = auditar(&trilha(vec![decisao(1), decisao(3), decisao(4)]));
    assert_eq!(rel.achados.iter().filter(|a| a.codigo == "A01").count(), 2);
    assert_eq!(rel.contar("alta"), 2);
}

#[test]
fn faltas_estruturais_sao_detectadas() {
    let mut d = decisao(1);
    d.acao = String::new();
    d.entradas = Vec::new();
    d.regra = String::new();
    d.alternativa = String::new();
    d.confianca = 1.7;
    let rel = auditar(&trilha(vec![d]));
    let codigos: Vec<&str> = rel.achados.iter().map(|a| a.codigo).collect();
    for esperado in ["A06", "A02", "A03", "A04", "A05"] {
        assert!(codigos.contains(&esperado), "faltou {}", esperado);
    }
    assert_eq!(rel.pontuacao, 0); // 4 altas + 1 média estoura o desconto
    assert_eq!(rel.veredito, "reprovado na auditoria");
}

#[test]
fn confianca_baixa_com_revisao_nao_gera_achado() {
    let mut d = decisao(1);
    d.confianca = 0.5;
    d.resultado = "encaminhado para revisão humana".into();
    let rel = auditar(&trilha(vec![d]));
    assert!(rel.achados.iter().all(|a| a.codigo != "A05"));
}

#[test]
fn salto_de_confianca_gera_a08() {
    let mut d2 = decisao(2);
    d2.confianca = 0.45;
    d2.resultado = "revisão pedida".into();
    let rel = auditar(&trilha(vec![decisao(1), d2]));
    assert!(rel.achados.iter().any(|a| a.codigo == "A08" && a.passo == Some(2)));
}

#[test]
fn explicar_mostra_entradas_regra_e_alternativa() {
    let t = trilha_exemplo();
    let texto = explicar(&t.decisoes[0]);
    assert!(texto.contains("urgencia=alta"));
    assert!(texto.contains("regra aplicada: urgência alta entra na fila prioritária"));
    assert!(texto.contains("alternativa descartada: fila comum"));
    assert!(texto.contains("confiança: 0,92"));
    let texto4 = explicar(&t.decisoes[3]);
    assert!(texto4.contains("achado A04"));
}

#[test]
fn replay_acumula_pontuacao_parcial() {
    let t = trilha_exemplo();
    let linhas = replay(&t, 8);
    assert_eq!(linhas.len(), 8);
    assert!(linhas[2].contains("pontuação parcial 100/100"));
    assert!(linhas[3].contains("pontuação parcial 76/100"));
    assert!(linhas[7].contains("3 achado(s) até aqui"));
    assert_eq!(replay(&t, 3).len(), 3);
    assert_eq!(replay(&t, 99).len(), 8);
}

#[test]
fn relatorio_rotula_ficticia() {
    let texto = relatorio_texto(&trilha_exemplo());
    assert!(texto.contains("trilha fictícia"));
    assert!(texto.contains("veredito: aprovado com ressalvas"));
    assert!(texto.contains("[A04 · media · passo 4]"));
}

#[test]
fn exemplo_json_bate_com_demo() {
    let caminho = concat!(env!("CARGO_MANIFEST_DIR"), "/exemplo/decisoes.json");
    let texto = std::fs::read_to_string(caminho).unwrap();
    let do_arquivo = trilha_de_json(&texto).unwrap();
    assert_eq!(do_arquivo, trilha_exemplo());
}

#[test]
fn parser_json_escapes_e_erros() {
    let t = trilha_de_json(
        "{\"processo\":\"P\\u00e7\",\"decisoes\":[{\"passo\":1,\"acao\":\"a \\\"b\\\"\",\"confianca\":0.5}]}",
    ).unwrap();
    assert_eq!(t.processo, "Pç");
    assert_eq!(t.decisoes[0].acao, "a \"b\"");
    assert!(trilha_de_json("{quebrado").is_err());
    assert!(trilha_de_json("{\"sem\":\"decisoes\"}").is_err());
    assert!(trilha_de_json("{} lixo").is_err());
}

#[test]
fn grafico_deterministico_e_com_lupa() {
    let t = trilha_exemplo();
    let a = grafico_svg(&t);
    assert_eq!(a, grafico_svg(&t));
    assert!(a.starts_with("<svg"));
    assert!(a.contains("8 decisões · pontuação 76/100"));
    assert!(a.contains("lupa no passo 4: 3 achado(s)"));
    assert!(a.contains("APROVADO COM RESSALVAS"));
    assert!(a.contains("trilha fictícia"));
}

#[test]
fn json_da_api_deterministico() {
    let t = trilha_exemplo();
    assert_eq!(demo_json(&t), demo_json(&t));
    assert!(demo_json(&t).contains("\"pontuacao\":76"));
    assert!(demo_json(&t).contains("\"ficticia\":true"));
    let rel = relatorio_json(&t);
    assert!(rel.contains("\"total_decisoes\":8"));
    assert!(rel.contains("\"codigo\":\"A04\""));
}

#[test]
fn servidor_health_demo_e_trilha() {
    let (status, _, corpo) = rotear("GET", "/api/health", "");
    assert_eq!(status, "200 OK");
    assert!(corpo.contains("\"ok\":true"));
    assert!(corpo.contains("\"agente\":\"ara939\""));
    assert!(corpo.contains("\"porta\":9390"));
    let (status, tipo, corpo) = rotear("GET", "/api/demo", "");
    assert_eq!(status, "200 OK");
    assert!(tipo.starts_with("application/json"));
    assert!(corpo.contains("\"veredito\":\"aprovado com ressalvas\""));
    let (status, _, corpo) = rotear("GET", "/api/trilha", "");
    assert_eq!(status, "200 OK");
    assert!(corpo.contains("arquivar o processo concluído"));
}

#[test]
fn servidor_post_auditar_explicar_replay() {
    let corpo = "{\"processo\":\"X\",\"agente\":\"a\",\"decisoes\":[{\"passo\":1,\"acao\":\"agir\",\"entradas\":{\"k\":\"v\"},\"regra\":\"regra boa\",\"alternativa\":\"esperar\",\"confianca\":0.9,\"resultado\":\"ok\"}]}";
    let (status, _, resp) = rotear("POST", "/api/auditar", corpo);
    assert_eq!(status, "200 OK");
    assert!(resp.contains("\"pontuacao\":100"));
    let (status, _, resp) = rotear("POST", "/api/auditar", "{quebrado");
    assert_eq!(status, "400 Bad Request");
    assert!(resp.contains("erro"));
    let (status, _, resp) = rotear("POST", "/api/explicar", "{\"passo\":4}");
    assert_eq!(status, "200 OK");
    assert!(resp.contains("aprovar desconto"));
    let (status, _, _) = rotear("POST", "/api/explicar", "{\"passo\":99}");
    assert_eq!(status, "404 Not Found");
    let (status, _, resp) = rotear("POST", "/api/replay", "{\"ate\":2}");
    assert_eq!(status, "200 OK");
    assert!(resp.contains("[2/8]"));
    assert!(!resp.contains("[3/8]"));
}

#[test]
fn servidor_erros_404_405() {
    assert_eq!(rotear("GET", "/nada", "").0, "404 Not Found");
    assert_eq!(rotear("DELETE", "/api/demo", "").0, "405 Method Not Allowed");
    assert_eq!(rotear("POST", "/api/health", "").0, "405 Method Not Allowed");
}

#[test]
fn pagina_sala_de_arquivo_offline() {
    let html = pagina();
    assert!(html.contains("Auditoria de Agentes"));
    assert!(html.contains("prateleira"));
    assert!(html.contains("lupa"));
    assert!(html.contains("/api/trilha"));
    assert!(html.contains("/api/auditar"));
    assert!(html.contains("trilha fictícia"));
    assert!(!html.contains("https://"), "página não pode ter URL externa");
    assert!(!html.contains("src=\"http"));
    let (status, tipo, _) = rotear("GET", "/", "");
    assert_eq!(status, "200 OK");
    assert!(tipo.starts_with("text/html"));
}
