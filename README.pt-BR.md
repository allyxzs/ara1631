<p align="center"><img src="assets/demo.gif" alt="ARA 1631 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1631 logo" width="120"></p>

# ARA 1631 — Laboratório de Qualidade da Água

**pH, turbidez e oxigênio — frascos de amostra pontuados frente a faixas seguras.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1631/actions/workflows/ci.yml/badge.svg)

## O que faz

ARA 1631 registra amostras de água: pH, turbidez e oxigênio dissolvido, um índice transparente de qualidade frente a faixas seguras educativas, classes de qualidade e as amostras mais limpa e mais turva.

- sample vial rack — dark premium dashboard, glass cards, neon accent #38bdf8
- Inputs: pH, Turbidez, Oxigênio dissolvido
- Trilingual interface EN (default) / PT / ES with saved preference
- CLI + local JSON API, deterministic offline demo, chart SVG from the code itself

## Interface

![ARA 1631](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Rodar localmente

Sem dependências externas. Só biblioteca padrão. (Rust)

```bash
./bin/ara1631 demo
./bin/ara1631 assess exemplo/exemplo.json
./bin/ara1631 grafico assets/grafico.svg
./bin/ara1631 serve   # http://127.0.0.1:16310
make check
```

## Demo determinística

```text
ARA 1631 — Laboratório de Qualidade da Água (demo, 2026-12-18)
- Tap sample             90.70       limpa
- River upstream         83.00       limpa
- Pond                   53.60       turva
- Rain barrel            81.20       limpa
- Well                   84.40       limpa
5 registros · média 78.58 · maior Tap sample · menor Pond
```

## Exemplo de entrada

[`exemplo/exemplo.json`](exemplo/exemplo.json) — Dados fictícios e fixos (data de referência 2026-12-18), totalmente offline.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1631","porta":16310}` |
| GET | `/api/demo` | deterministic demo summary |
| POST | `/api/assess` | analyze `{"items":[...]}` |

## Testes

```bash
make check
```

## Privacidade

Roda só em 127.0.0.1; seus dados nunca saem desta máquina. Sem telemetria, sem CDN, sem contas.

## Limites honestos

Caderno educativo — o índice é uma heurística e nunca certifica água como potável; use análise oficial.

MIT · Copyright (c) 2026 allyxzs
