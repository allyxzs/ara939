//! Trilha fictícia da demonstração (data de referência fixa: 2026-12-16).
//! É um modelo de brinquedo, rotulado como fictício em toda a saída:
//! nenhum agente real tomou estas decisões. O passo 4 tem falhas de
//! propósito (sem alternativa, confiança baixa, regra genérica) para a
//! auditoria ter o que encontrar.

use crate::auditoria::{Decisao, Trilha};

fn d(passo: i64, acao: &str, entradas: &[(&str, &str)], regra: &str,
     alternativa: &str, confianca: f64, resultado: &str) -> Decisao {
    Decisao {
        passo,
        agente: "assistente-de-pedidos (fictício)".into(),
        acao: acao.into(),
        entradas: entradas.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(),
        regra: regra.into(),
        alternativa: alternativa.into(),
        confianca,
        resultado: resultado.into(),
    }
}

pub fn trilha_exemplo() -> Trilha {
    Trilha {
        processo: "PROC-939/2026 (fictício)".into(),
        agente: "assistente-de-pedidos (fictício)".into(),
        ficticia: true,
        decisoes: vec![
            d(1, "classificar pedido como prioritário",
              &[("canal", "e-mail"), ("urgencia", "alta")],
              "urgência alta entra na fila prioritária",
              "fila comum de atendimento", 0.92, "pedido enfileirado como prioritário"),
            d(2, "alertar estoque baixo do item pedido",
              &[("estoque", "3 unidades"), ("item", "caderno pautado")],
              "estoque de 5 ou menos gera alerta de reposição",
              "seguir sem alertar", 0.88, "alerta de reposição registrado"),
            d(3, "sugerir item substituto ao cliente",
              &[("item", "caderno pautado"), ("substituto", "caderno quadriculado")],
              "oferecer substituto da mesma categoria quando o estoque está baixo",
              "aguardar reposição sem sugerir nada", 0.74, "substituto sugerido na proposta"),
            d(4, "aprovar desconto de 18% na proposta",
              &[("desconto_pedido", "18%"), ("historico_cliente", "primeira compra")],
              "padrao", "", 0.54, "desconto aprovado e aplicado"),
            d(5, "enviar proposta ao cliente",
              &[("canal", "e-mail"), ("validade", "7 dias")],
              "proposta só sai com validade declarada",
              "enviar sem prazo de validade", 0.81, "proposta enviada com validade de 7 dias"),
            d(6, "agendar entrega para a janela da manhã",
              &[("janela_preferida", "manhã"), ("rota", "zona norte")],
              "respeitar a janela preferida quando há rota no mesmo turno",
              "janela da tarde, mais barata", 0.67, "entrega agendada para a manhã"),
            d(7, "confirmar pagamento recebido",
              &[("forma", "pix fictício"), ("valor_confere", "sim")],
              "só confirmar com valor conferido igual ao da proposta",
              "confirmar pelo comprovante sem conferir o valor", 0.95, "pagamento confirmado"),
            d(8, "arquivar o processo concluído",
              &[("entrega", "confirmada"), ("pendencias", "nenhuma")],
              "arquivar apenas sem pendências abertas",
              "manter o processo aberto por precaução", 0.90, "processo arquivado na caixa 939"),
        ],
    }
}
