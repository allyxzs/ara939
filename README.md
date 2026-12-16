# ARA 939 · Auditoria de Agentes

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="120" alt="Logo do ARA 939: caixa de processo 939 e lupa sobre a linha do tempo">

> **Cada decisão vira ficha; a lupa do auditor passa passo a passo.**

Decisões de agentes revisadas e explicadas, 100% local: trilha de
decisões, **replay passo a passo**, **explicação** de cada decisão
(entradas, regra aplicada, alternativa descartada) e **achados de
auditoria** por regras determinísticas A01–A08. A interface é uma
**sala de arquivo**: prateleira com caixas de processo, linha do tempo
com a lupa do auditor, ficha da decisão selecionada e carimbo do
veredito.

> ⚠️ **Trilha fictícia:** a demonstração e o arquivo de exemplo usam
> decisões **simuladas, de brinquedo** (um "assistente-de-pedidos"
> inventado, data de referência 2026-12-16) — nenhum agente real foi
> auditado. O passo 4 tem falhas de propósito para a auditoria ter o
> que encontrar. Para auditar de verdade, alimente o `auditar` com a
> trilha JSON do seu próprio agente.

![print da sala de arquivo](assets/print.png)

## O que faz

- **Audita uma trilha de decisões** em JSON: sequência dos passos,
  entradas, regra aplicada, alternativa descartada, confiança e
  resultado de cada decisão.
- **Explica cada decisão** em linguagem direta: o que o agente viu
  (entradas), qual regra valeu, o que foi descartado e com que
  confiança.
- **Replay passo a passo**: rebobina o processo mostrando a pontuação
  parcial da auditoria a cada passo — dá para ver exatamente em que
  decisão a trilha desandou.
- **Achados A01–A08** com severidade (alta/média/baixa), pontuação
  0–100 e veredito carimbado: *aprovado*, *aprovado com ressalvas*,
  *requer correções* ou *reprovado na auditoria*.
- **Sala de arquivo web** local: clique nos pontos da linha do tempo
  (a lupa acompanha), avance/volte o replay, clique num achado para
  pular ao passo, ou cole outra trilha JSON e audite na hora.
- **Gráfico SVG** da linha do tempo gerado pelo próprio código,
  determinístico byte a byte.

### Regras de auditoria

| Código | Severidade | O que aponta |
|---|---|---|
| A01 | alta | passo fora de sequência (lacuna/duplicado) ou trilha vazia |
| A02 | alta | decisão sem entradas registradas |
| A03 | alta | decisão sem regra aplicada |
| A04 | média | nenhuma alternativa descartada registrada |
| A05 | alta/média | confiança fora de 0–1, ou abaixo de 0,60 sem revisão no resultado |
| A06 | alta | decisão sem ação registrada |
| A07 | baixa | regra genérica demais ("padrao", "sempre"…) |
| A08 | baixa | salto de confiança maior que 0,35 entre passos vizinhos |

Pontuação: começa em 100; cada achado alto desconta 25, médio 10 e
baixo 4 (piso 0).

## Exemplo conferido (demo fictícia)

```console
$ ./bin/ara939 demo
ARA 939 · Auditoria de Agentes — demonstração (trilha fictícia, data de referência 2026-12-16)

Processo PROC-939/2026 (fictício) · agente auditado: assistente-de-pedidos (fictício)
AVISO: trilha fictícia, simulada para demonstração — nenhum agente real foi auditado.
8 decisão(ões) · confiança média 0,80 · pontuação 76/100 · veredito: aprovado com ressalvas

Replay passo a passo:
  [1/8] passo 1 · classificar pedido como prioritário (confiança 0,92) → pedido enfileirado como prioritário · pontuação parcial 100/100 · 0 achado(s) até aqui
  ...
  [4/8] passo 4 · aprovar desconto de 18% na proposta (confiança 0,54) → desconto aprovado e aplicado · pontuação parcial 76/100 · 3 achado(s) até aqui
  ...

Achados de auditoria: 3 (0 alta(s), 2 média(s), 1 baixa(s))
  [A07 · baixa · passo 4] regra genérica demais ('padrao'): não explica esta decisão
  [A04 · media · passo 4] nenhuma alternativa descartada registrada
  [A05 · media · passo 4] confiança baixa (0,54) sem revisão registrada no resultado
```

![gráfico da linha do tempo](assets/grafico.svg)

## Como rodar

Requer Rust (cargo). Zero crates externas — só a stdlib.

```sh
make demo        # auditoria da trilha fictícia
make serve       # sala de arquivo em http://127.0.0.1:9390/
make test        # testes
make check       # testes + gráfico byte a byte + exemplo
```

Ou direto pelo lançador:

```sh
./bin/ara939 demo
./bin/ara939 auditar exemplo/decisoes.json
./bin/ara939 explicar 4
./bin/ara939 replay 5
./bin/ara939 grafico assets/grafico.svg
./bin/ara939 serve          # http://127.0.0.1:9390/
./bin/ara939 --version
```

### Formato da trilha

```json
{"processo": "PROC-1", "agente": "meu-agente", "ficticia": false,
 "decisoes": [{"passo": 1, "acao": "classificar pedido",
               "entradas": {"urgencia": "alta"},
               "regra": "urgência alta entra na fila prioritária",
               "alternativa": "fila comum", "confianca": 0.92,
               "resultado": "enfileirado como prioritário"}]}
```

Campos ausentes não quebram o parser — quem aponta a falta é a
auditoria (achados A02–A06).

## API local

Servidor só em `127.0.0.1:9390`, sem rede externa, sem CDN, sem
telemetria.

| Rota | Descrição |
|---|---|
| `GET /` | sala de arquivo interativa |
| `GET /api/health` | `{"ok":true,"agente":"ara939","nome":"Auditoria de Agentes","porta":9390}` |
| `GET /api/demo` | resumo da auditoria da trilha fictícia |
| `GET /api/trilha` | trilha fictícia completa + achados + explicações |
| `POST /api/auditar` | corpo = trilha JSON → relatório completo |
| `POST /api/explicar` | corpo `{"passo": 4}` → explicação da decisão |
| `POST /api/replay` | corpo `{"ate": 5}` → linhas do replay até o passo |

## Testes

17 testes de integração (`tests/integracao.rs`) cobrindo o núcleo de
auditoria (pontuação, achados A01–A08, explicação, replay), o parser
JSON, o exemplo batendo com a demo, determinismo do gráfico e do JSON
da API, e o servidor (health/demo/trilha/POSTs/página offline/404/405).

```sh
cargo test
```

## Privacidade

Tudo roda na sua máquina: o servidor escuta apenas em `127.0.0.1`,
não há contas, telemetria nem chamadas externas, e nenhuma crate é
baixada. As trilhas que você auditar nunca saem do seu computador.

## Licença

MIT — Copyright (c) 2026 allyxzs. Veja [LICENSE](LICENSE).
