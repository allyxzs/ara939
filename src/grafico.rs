//! Gráfico SVG determinístico gerado pelo próprio código: a linha do
//! tempo do processo arquivado, caixas de decisão, curva de confiança
//! e a lupa do auditor sobre o passo com achados.

use crate::auditoria::{auditar, fmt2, Trilha};

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

fn truncar(s: &str, max: usize) -> String {
    if s.chars().count() <= max { return s.to_string(); }
    let corte: String = s.chars().take(max - 1).collect();
    format!("{}…", corte)
}

/// Posição x do passo i (0-based) na linha do tempo de 1000px.
pub fn x_passo(i: usize, total: usize) -> f64 {
    if total <= 1 { return 500.0; }
    90.0 + (820.0 * i as f64) / ((total - 1) as f64)
}

pub fn grafico_svg(t: &Trilha) -> String {
    let rel = auditar(t);
    let total = t.decisoes.len();
    let passos_com_achado: Vec<i64> = rel.achados.iter().filter_map(|a| a.passo).collect();
    let mut s = String::new();
    s.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"1000\" height=\"560\" viewBox=\"0 0 1000 560\">\n");
    // Papel de arquivo pautado + prateleira de caixas no topo.
    s.push_str("<rect width=\"1000\" height=\"560\" fill=\"#f3ead6\"/>\n");
    for y in (60..560).step_by(28) {
        s.push_str(&format!("<line x1=\"0\" y1=\"{}\" x2=\"1000\" y2=\"{}\" stroke=\"#e0d2ae\" stroke-width=\"1\"/>\n", y, y));
    }
    for i in 0..6 {
        let x = 60 + i * 150;
        let rotulo = ["934", "935", "936", "939", "940", "941"][i];
        let cor = if i == 3 { "#8a5a2b" } else { "#b98d55" };
        s.push_str(&format!(
            "<g><rect x=\"{}\" y=\"18\" width=\"128\" height=\"54\" fill=\"{}\" stroke=\"#6e451f\" stroke-width=\"2\"/>\
             <rect x=\"{}\" y=\"18\" width=\"128\" height=\"14\" fill=\"#6e451f\"/>\
             <rect x=\"{}\" y=\"40\" width=\"64\" height=\"22\" fill=\"#f8f2df\" stroke=\"#6e451f\"/>\
             <text x=\"{}\" y=\"56\" text-anchor=\"middle\" font-family=\"Georgia,serif\" font-size=\"15\" fill=\"#4a2f12\">{}</text></g>\n",
            x, cor, x, x + 32, x + 64, rotulo));
    }
    s.push_str("<line x1=\"40\" y1=\"82\" x2=\"960\" y2=\"82\" stroke=\"#6e451f\" stroke-width=\"5\"/>\n");
    s.push_str(&format!(
        "<text x=\"500\" y=\"118\" text-anchor=\"middle\" font-family=\"Georgia,serif\" font-size=\"25\" fill=\"#4a2f12\">ARA 939 · Auditoria de Agentes</text>\n\
         <text x=\"500\" y=\"142\" text-anchor=\"middle\" font-family=\"Georgia,serif\" font-size=\"15\" font-style=\"italic\" fill=\"#7a5c33\">{} · {} decisões · pontuação {}/100 · {} (trilha fictícia de demonstração)</text>\n",
        esc(&t.processo), total, rel.pontuacao, rel.veredito));
    // Linha do tempo.
    s.push_str("<line x1=\"70\" y1=\"300\" x2=\"930\" y2=\"300\" stroke=\"#6e451f\" stroke-width=\"3\"/>\n");
    // Curva de confiança (y: 0,60 -> 300; 1,00 -> 180).
    let pontos: Vec<String> = t.decisoes.iter().enumerate().map(|(i, d)| {
        let x = x_passo(i, total);
        let y = 300.0 - (d.confianca - 0.60) * 300.0;
        format!("{:.1},{:.1}", x, y)
    }).collect();
    s.push_str(&format!(
        "<polyline points=\"{}\" fill=\"none\" stroke=\"#2e6b6b\" stroke-width=\"2.5\" stroke-dasharray=\"6 4\"/>\n",
        pontos.join(" ")));
    s.push_str("<text x=\"930\" y=\"172\" text-anchor=\"end\" font-family=\"Georgia,serif\" font-size=\"13\" fill=\"#2e6b6b\">confiança por passo</text>\n");
    // Fichas de decisão alternando acima/abaixo da linha.
    for (i, d) in t.decisoes.iter().enumerate() {
        let x = x_passo(i, total);
        let acima = i % 2 == 0;
        let (y_caixa, y_lig) = if acima { (168.0, 252.0) } else { (348.0, 348.0) };
        let tem_achado = passos_com_achado.contains(&d.passo);
        let borda = if tem_achado { "#a33327" } else { "#6e451f" };
        s.push_str(&format!(
            "<line x1=\"{:.1}\" y1=\"300\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\" stroke-width=\"1.5\"/>\n",
            x, x, if acima { y_caixa + 84.0 } else { y_lig }, borda));
        s.push_str(&format!(
            "<g><rect x=\"{:.1}\" y=\"{:.1}\" width=\"150\" height=\"84\" fill=\"#fffaf0\" stroke=\"{}\" stroke-width=\"{}\"/>\
             <text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-family=\"Georgia,serif\" font-size=\"13\" font-weight=\"bold\" fill=\"#4a2f12\">passo {} · {}</text>\
             <text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-family=\"Georgia,serif\" font-size=\"11\" fill=\"#5d4526\">{}</text>\
             <text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-family=\"Georgia,serif\" font-size=\"11\" fill=\"#2e6b6b\">confiança {}</text></g>\n",
            x - 75.0, y_caixa, borda, if tem_achado { "3" } else { "1.5" },
            x, y_caixa + 22.0, d.passo, if tem_achado { "⚑" } else { "✓" },
            x, y_caixa + 44.0, esc(&truncar(&d.acao, 24)),
            x, y_caixa + 66.0, fmt2(d.confianca)));
        s.push_str(&format!(
            "<circle cx=\"{:.1}\" cy=\"300\" r=\"11\" fill=\"{}\" stroke=\"#f3ead6\" stroke-width=\"3\"/>\
             <text x=\"{:.1}\" y=\"305\" text-anchor=\"middle\" font-family=\"Georgia,serif\" font-size=\"12\" fill=\"#fffaf0\">{}</text>\n",
            x, if tem_achado { "#a33327" } else { "#6e451f" }, x, d.passo));
    }
    // Lupa do auditor sobre o primeiro passo com achado.
    if let Some(i) = t.decisoes.iter().position(|d| passos_com_achado.contains(&d.passo)) {
        let x = x_passo(i, total);
        s.push_str(&format!(
            "<g><circle cx=\"{:.1}\" cy=\"300\" r=\"58\" fill=\"#ffffff\" fill-opacity=\"0.22\" stroke=\"#333\" stroke-width=\"7\"/>\
             <line x1=\"{:.1}\" y1=\"342\" x2=\"{:.1}\" y2=\"408\" stroke=\"#333\" stroke-width=\"13\" stroke-linecap=\"round\"/>\
             <text x=\"{:.1}\" y=\"428\" text-anchor=\"middle\" font-family=\"Georgia,serif\" font-size=\"14\" font-style=\"italic\" fill=\"#a33327\">lupa no passo {}: {} achado(s)</text></g>\n",
            x, x + 42.0, x + 86.0, x + 60.0, t.decisoes[i].passo,
            rel.achados.iter().filter(|a| a.passo == Some(t.decisoes[i].passo)).count()));
    }
    // Carimbo do veredito.
    s.push_str(&format!(
        "<g transform=\"rotate(-7 845 478)\"><rect x=\"700\" y=\"452\" width=\"290\" height=\"52\" fill=\"none\" stroke=\"#a33327\" stroke-width=\"3\"/>\
         <text x=\"845\" y=\"486\" text-anchor=\"middle\" font-family=\"Georgia,serif\" font-size=\"19\" letter-spacing=\"2\" fill=\"#a33327\">{}</text></g>\n",
        rel.veredito.to_uppercase()));
    s.push_str(&format!(
        "<text x=\"60\" y=\"530\" font-family=\"Georgia,serif\" font-size=\"13\" font-style=\"italic\" fill=\"#7a5c33\">achados: {} · gerado localmente pelo ara939 grafico · dados fictícios</text>\n</svg>\n",
        rel.achados.len()));
    s
}
