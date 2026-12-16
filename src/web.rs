//! Servidor web local (só 127.0.0.1) e a sala de arquivo interativa:
//! prateleiras com caixas de processo, linha do tempo com a lupa do
//! auditor, ficha da decisão selecionada e carimbos de achado.
//! Sem CDN, sem fontes externas: 100% offline.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use crate::auditoria::{explicar, replay};
use crate::exemplo::trilha_exemplo;
use crate::json::{campo_numero, demo_json, escapar, relatorio_json, trilha_de_json};

pub const PORTA_PADRAO: u16 = 9390;
const JSON: &str = "application/json; charset=utf-8";

pub fn servir(porta: u16) -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", porta))?;
    println!(
        "ARA 939 · Auditoria de Agentes — sala de arquivo em http://127.0.0.1:{}/ (Ctrl+C para fechar)",
        porta
    );
    for fluxo in listener.incoming() {
        match fluxo {
            Ok(mut s) => { let _ = atender(&mut s); }
            Err(_) => continue,
        }
    }
    Ok(())
}

fn atender(s: &mut TcpStream) -> std::io::Result<()> {
    let mut dados: Vec<u8> = Vec::new();
    let mut buf = [0u8; 8192];
    let mut fim_cabecalho: Option<usize> = None;
    let mut tamanho_corpo = 0usize;
    loop {
        let lidos = s.read(&mut buf)?;
        if lidos == 0 { break; }
        dados.extend_from_slice(&buf[..lidos]);
        if dados.len() > 262_144 { break; }
        if fim_cabecalho.is_none() {
            if let Some(pos) = dados.windows(4).position(|w| w == b"\r\n\r\n") {
                fim_cabecalho = Some(pos + 4);
                let cab = String::from_utf8_lossy(&dados[..pos]).to_lowercase();
                for linha in cab.lines() {
                    if let Some(v) = linha.strip_prefix("content-length:") {
                        tamanho_corpo = v.trim().parse().unwrap_or(0);
                    }
                }
            }
        }
        if let Some(fim) = fim_cabecalho {
            if dados.len() >= fim + tamanho_corpo { break; }
        }
    }
    let pedido = String::from_utf8_lossy(&dados).to_string();
    let mut partes = pedido.split_whitespace();
    let metodo = partes.next().unwrap_or("").to_string();
    let caminho = partes.next().unwrap_or("/").to_string();
    let corpo = pedido.split("\r\n\r\n").nth(1).unwrap_or("").to_string();
    let (status, tipo, texto) = rotear(&metodo, &caminho, &corpo);
    let resposta = format!(
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        status, tipo, texto.len(), texto
    );
    s.write_all(resposta.as_bytes())
}

fn erro(status: &'static str, msg: &str) -> (&'static str, &'static str, String) {
    (status, JSON, format!("{{\"erro\":\"{}\"}}", escapar(msg)))
}

/// Roteamento puro, testável sem socket: (status, content-type, corpo).
pub fn rotear(metodo: &str, caminho: &str, corpo: &str) -> (&'static str, &'static str, String) {
    let rota = caminho.split('?').next().unwrap_or(caminho);
    let t = trilha_exemplo();
    match (metodo, rota) {
        ("GET", "/") => ("200 OK", "text/html; charset=utf-8", pagina()),
        ("GET", "/api/health") => (
            "200 OK", JSON,
            "{\"ok\":true,\"agente\":\"ara939\",\"nome\":\"Auditoria de Agentes\",\"porta\":9390}".to_string(),
        ),
        ("GET", "/api/demo") => ("200 OK", JSON, demo_json(&t)),
        ("GET", "/api/trilha") => ("200 OK", JSON, relatorio_json(&t)),
        ("POST", "/api/auditar") => match trilha_de_json(corpo) {
            Ok(trilha) => ("200 OK", JSON, relatorio_json(&trilha)),
            Err(e) => erro("400 Bad Request", &e),
        },
        ("POST", "/api/explicar") => match campo_numero(corpo, "passo") {
            Some(p) => match t.decisoes.iter().find(|d| d.passo == p as i64) {
                Some(d) => ("200 OK", JSON, format!(
                    "{{\"passo\":{},\"explicacao\":\"{}\"}}", d.passo, escapar(&explicar(d)))),
                None => erro("404 Not Found", "passo não existe nesta trilha"),
            },
            None => erro("400 Bad Request", "envie JSON com \"passo\""),
        },
        ("POST", "/api/replay") => {
            let ate = campo_numero(corpo, "ate").map(|n| n as usize)
                .unwrap_or(t.decisoes.len());
            let linhas: Vec<String> = replay(&t, ate).iter()
                .map(|l| format!("\"{}\"", escapar(l))).collect();
            ("200 OK", JSON, format!("{{\"linhas\":[{}]}}", linhas.join(",")))
        }
        _ => {
            let conhecidas = ["/", "/api/health", "/api/demo", "/api/trilha",
                              "/api/auditar", "/api/explicar", "/api/replay"];
            if conhecidas.contains(&rota) {
                erro("405 Method Not Allowed", "método não aceito nesta rota")
            } else {
                erro("404 Not Found", "rota não existe nesta sala de arquivo")
            }
        }
    }
}

pub fn pagina() -> String { PAGINA.to_string() }

const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 939 · Auditoria de Agentes — sala de arquivo</title>
<style>
  * { box-sizing: border-box; }
  body { margin:0; color:#4a2f12; font-family:Georgia,"Times New Roman",serif;
    background:#e9dcbc repeating-linear-gradient(0deg, transparent 0 27px, #ddcb9e 27px 28px); }
  .sala { max-width:1180px; margin:16px auto; padding:0 18px 20px;
    background:#f3ead6; border:3px solid #6e451f; box-shadow:0 6px 24px rgba(74,47,18,.35); }
  /* Prateleira de caixas de processo */
  .prateleira { display:flex; gap:14px; padding:16px 4px 0; }
  .caixa { flex:1; height:74px; background:#b98d55; border:2px solid #6e451f;
    position:relative; text-align:center; }
  .caixa::before { content:""; position:absolute; left:0; right:0; top:0; height:16px;
    background:#6e451f; }
  .caixa span { display:inline-block; margin-top:30px; background:#f8f2df;
    border:1px solid #6e451f; padding:2px 14px; font-size:16px; }
  .caixa.destaque { background:#8a5a2b; outline:3px solid #a33327; outline-offset:2px; }
  .tabua { height:9px; background:#6e451f; margin:0 -4px; }
  header { text-align:center; padding:14px 0 2px; }
  h1 { margin:0; font-size:30px; letter-spacing:2px; font-variant:small-caps; }
  .slogan { font-style:italic; color:#7a5c33; margin:4px 0 0; }
  .aviso { display:inline-block; margin-top:8px; padding:3px 14px; border:1.5px dashed #a33327;
    color:#a33327; font-size:13px; transform:rotate(-1deg); }
  /* Linha do tempo com lupa */
  .mesa { position:relative; margin:34px 30px 8px; height:150px; }
  .trilho { position:absolute; left:0; right:0; top:70px; height:4px; background:#6e451f; }
  .ponto { position:absolute; top:60px; width:24px; height:24px; margin-left:-12px;
    border-radius:50%; background:#6e451f; color:#fffaf0; border:3px solid #f3ead6;
    text-align:center; line-height:19px; font-size:13px; cursor:pointer; z-index:2; }
  .ponto.achado { background:#a33327; }
  .ponto small { position:absolute; left:50%; transform:translateX(-50%); top:28px;
    width:110px; color:#5d4526; font-size:11.5px; line-height:1.25; }
  .ponto.par small { top:-52px; }
  #lupa { position:absolute; top:14px; width:112px; height:112px; margin-left:-56px;
    border-radius:50%; border:8px solid #333; background:rgba(255,255,255,.20);
    pointer-events:none; z-index:3; transition:left .35s ease; }
  #lupa::after { content:""; position:absolute; right:-34px; bottom:-46px; width:15px;
    height:70px; background:#333; border-radius:8px; transform:rotate(-38deg); }
  main { display:flex; gap:16px; flex-wrap:wrap; margin-top:10px; }
  .ficha { flex:2 1 560px; background:#fffaf0; border:1.5px solid #6e451f;
    padding:16px 20px; position:relative; }
  .ficha::before { content:"FICHA DO PROCESSO"; position:absolute; top:-11px; left:16px;
    background:#f3ead6; padding:0 8px; font-size:12px; letter-spacing:2px; color:#7a5c33; }
  .ficha h2 { margin:2px 0 10px; font-size:20px; }
  .ficha dl { display:grid; grid-template-columns:190px 1fr; gap:7px 12px; margin:0;
    font-size:15px; line-height:1.45; }
  .ficha dt { color:#7a5c33; font-variant:small-caps; letter-spacing:1px; }
  .ficha dd { margin:0; }
  .barra-conf { height:12px; background:#e5d6ae; border:1px solid #6e451f; width:220px;
    display:inline-block; vertical-align:middle; }
  .barra-conf i { display:block; height:100%; background:#2e6b6b; }
  .carimbo { position:absolute; right:18px; bottom:14px; border:3px solid #a33327;
    color:#a33327; padding:4px 14px; font-size:17px; letter-spacing:2px;
    transform:rotate(-7deg); font-variant:small-caps; }
  aside { flex:1 1 300px; }
  .quadro { background:#fffaf0; border:1.5px solid #6e451f; padding:14px 16px; margin-bottom:14px; }
  .quadro h2 { margin:0 0 8px; font-size:16px; font-variant:small-caps; letter-spacing:1px;
    border-bottom:1px solid #d8c491; padding-bottom:5px; }
  button { padding:8px 14px; cursor:pointer; background:#6e451f; color:#fffaf0; border:none;
    font-family:inherit; font-size:15px; font-variant:small-caps; letter-spacing:1px; }
  button:hover { background:#8a5a2b; }
  .botoes { display:flex; gap:10px; }
  .botoes button { flex:1; }
  ul#achados { margin:0; padding-left:18px; font-size:14px; line-height:1.6; }
  ul#achados li { cursor:pointer; }
  .sev-alta { color:#a33327; font-weight:bold; } .sev-media { color:#b06a00; }
  textarea { width:100%; height:92px; font-family:monospace; font-size:12px;
    background:#f8f2df; border:1px solid #6e451f; padding:8px; }
  #resposta { margin-top:10px; font-size:14px; white-space:pre-wrap; line-height:1.5; }
  footer { text-align:center; color:#7a5c33; font-size:12.5px; margin-top:16px; font-style:italic; }
</style>
</head>
<body>
<div class="sala">
  <div class="prateleira" id="prateleira"></div>
  <div class="tabua"></div>
  <header>
    <h1>ARA 939 · Auditoria de Agentes</h1>
    <p class="slogan">Cada decisão vira ficha; a lupa do auditor passa passo a passo.</p>
    <span class="aviso" id="aviso">trilha fictícia de demonstração — nenhum agente real auditado</span>
  </header>
  <div class="mesa" id="mesa">
    <div class="trilho"></div>
    <div id="lupa"></div>
  </div>
  <main>
    <section class="ficha" id="ficha"></section>
    <aside>
      <div class="quadro">
        <h2>Replay do processo</h2>
        <div class="botoes">
          <button id="anterior" type="button">← passo anterior</button>
          <button id="proximo" type="button">próximo passo →</button>
        </div>
        <div id="resposta"></div>
      </div>
      <div class="quadro">
        <h2>Achados de auditoria</h2>
        <ul id="achados"></ul>
      </div>
      <div class="quadro">
        <h2>Auditar outra trilha (JSON)</h2>
        <textarea id="json-trilha" aria-label="JSON da trilha de decisões"></textarea>
        <button id="auditar" type="button" style="width:100%;margin-top:8px">Auditar trilha colada</button>
      </div>
    </aside>
  </main>
  <footer>Sala de arquivo local · regras de auditoria determinísticas A01–A08 ·
  nada sai desta máquina (127.0.0.1:9390)</footer>
</div>
<script>
"use strict";
var rel = null, atual = 0;
function fmt2(v) { return v.toFixed(2).replace(".", ","); }
function esc(s) { var d = document.createElement("div"); d.textContent = s; return d.innerHTML; }
function xPct(i, total) { return total <= 1 ? 50 : 4 + 92 * i / (total - 1); }
function desenhar() {
  var prat = document.getElementById("prateleira");
  prat.innerHTML = "";
  for (var i = 0; i < 6; i++) {
    var cx = document.createElement("div");
    cx.className = "caixa" + (i === 3 ? " destaque" : "");
    cx.innerHTML = "<span>" + ["934","935","936","939","940","941"][i] + "</span>";
    prat.appendChild(cx);
  }
  var mesa = document.getElementById("mesa");
  mesa.querySelectorAll(".ponto").forEach(function (p) { p.remove(); });
  var comAchado = {};
  rel.achados.forEach(function (a) { if (a.passo !== null) comAchado[a.passo] = true; });
  rel.decisoes.forEach(function (d, i) {
    var p = document.createElement("div");
    p.className = "ponto" + (comAchado[d.passo] ? " achado" : "") + (i % 2 ? "" : " par");
    p.style.left = xPct(i, rel.decisoes.length) + "%";
    p.innerHTML = d.passo + "<small>" + esc(d.acao) + "</small>";
    p.title = "passo " + d.passo;
    p.addEventListener("click", function () { mostrar(i); });
    mesa.appendChild(p);
  });
  var ul = document.getElementById("achados");
  ul.innerHTML = rel.achados.length ? "" : "<li>nenhum achado — trilha limpa.</li>";
  rel.achados.forEach(function (a) {
    var li = document.createElement("li");
    li.innerHTML = "<span class='sev-" + a.severidade + "'>[" + a.codigo + " · " +
      a.severidade + "]</span> passo " + a.passo + ": " + esc(a.mensagem);
    li.addEventListener("click", function () {
      var idx = rel.decisoes.findIndex(function (d) { return d.passo === a.passo; });
      if (idx >= 0) mostrar(idx);
    });
    ul.appendChild(li);
  });
  document.getElementById("aviso").textContent =
    rel.processo + " · " + rel.total_decisoes + " decisões · pontuação " +
    rel.pontuacao + "/100" + (rel.ficticia ? " · trilha fictícia de demonstração" : "");
  mostrar(Math.min(atual, rel.decisoes.length - 1));
}
function mostrar(i) {
  atual = Math.max(0, Math.min(i, rel.decisoes.length - 1));
  var d = rel.decisoes[atual];
  document.getElementById("lupa").style.left = xPct(atual, rel.decisoes.length) + "%";
  var entradas = Object.keys(d.entradas).map(function (k) {
    return k + "=" + d.entradas[k];
  }).join(", ") || "(nenhuma registrada)";
  document.getElementById("ficha").innerHTML =
    "<h2>Passo " + d.passo + " de " + rel.decisoes.length + " · " + esc(d.acao) + "</h2>" +
    "<dl>" +
    "<dt>Agente</dt><dd>" + esc(d.agente) + "</dd>" +
    "<dt>Entradas</dt><dd>" + esc(entradas) + "</dd>" +
    "<dt>Regra aplicada</dt><dd>" + esc(d.regra || "(sem regra — achado A03)") + "</dd>" +
    "<dt>Alternativa descartada</dt><dd>" + esc(d.alternativa || "(nenhuma — achado A04)") + "</dd>" +
    "<dt>Confiança</dt><dd><span class='barra-conf'><i style='width:" +
      Math.round(d.confianca * 100) + "%'></i></span> " + fmt2(d.confianca) + "</dd>" +
    "<dt>Resultado</dt><dd>" + esc(d.resultado || "(sem resultado)") + "</dd>" +
    "</dl><div class='carimbo'>" + esc(rel.veredito) + "</div>";
  document.getElementById("resposta").textContent =
    "Replay até o passo " + d.passo + " — use os botões ou clique nos pontos da linha do tempo.";
}
document.getElementById("anterior").addEventListener("click", function () { mostrar(atual - 1); });
document.getElementById("proximo").addEventListener("click", function () { mostrar(atual + 1); });
document.getElementById("auditar").addEventListener("click", function () {
  fetch("/api/auditar", {method:"POST", headers:{"Content-Type":"application/json"},
    body: document.getElementById("json-trilha").value})
  .then(function (r) { return r.json(); }).then(function (resp) {
    if (resp.erro) {
      document.getElementById("resposta").textContent = "Erro: " + resp.erro;
      return;
    }
    rel = resp; atual = 0; desenhar();
  });
});
fetch("/api/trilha").then(function (r) { return r.json(); }).then(function (resp) {
  rel = resp;
  document.getElementById("json-trilha").value = JSON.stringify(
    {processo: rel.processo, agente: rel.agente, ficticia: rel.ficticia,
     decisoes: rel.decisoes.map(function (d) {
       return {passo:d.passo, acao:d.acao, entradas:d.entradas, regra:d.regra,
               alternativa:d.alternativa, confianca:d.confianca, resultado:d.resultado};
     })}, null, 1);
  desenhar();
  mostrar(3); // lupa abre sobre o passo com achados da demo
});
</script>
</body>
</html>
"##;
