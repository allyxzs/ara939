# Changelog — ARA 939 · Auditoria de Agentes

## 1.0.0 — 2026-12-16

- Lançamento inicial: auditoria local de trilhas de decisão de agentes.
- Núcleo determinístico com regras de auditoria A01–A08, pontuação
  0–100 e veredito (aprovado / aprovado com ressalvas / requer
  correções / reprovado na auditoria).
- Replay passo a passo com pontuação parcial e explicação de cada
  decisão (entradas, regra aplicada, alternativa descartada).
- CLI: `demo`, `auditar [arquivo.json]`, `explicar <passo>`,
  `replay [ate]`, `grafico`, `serve`, `--version`, `--help`.
- Sala de arquivo web em `127.0.0.1:9390`: prateleira de caixas de
  processo, linha do tempo com lupa, ficha da decisão, achados
  clicáveis e auditoria de trilha colada em JSON.
- API JSON: `/api/health`, `/api/demo`, `/api/trilha`,
  `POST /api/auditar`, `POST /api/explicar`, `POST /api/replay`.
- Trilha de demonstração fictícia e rotulada como tal (8 decisões,
  pontuação 76/100), exemplo em `exemplo/decisoes.json`.
- Assets: logo, print e demo.gif (PIL) e `grafico.svg` gerado pelo
  próprio código, determinístico byte a byte.
- Rust só com stdlib, zero crates externas; 17 testes de integração.
