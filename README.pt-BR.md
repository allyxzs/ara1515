<p align="center"><img src="assets/demo.gif" alt="ARA 1515 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1515 logo" width="120"></p>

# ARA 1515 — Debt Negotiation Planner

**Pese uma proposta à vista contra parcelas antes de sentar à mesa.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1515/actions/workflows/ci.yml/badge.svg)

## O que faz

ARA 1515 simula propostas de negociação de dívidas: pagamento à vista com desconto contra 6, 12 e 24 parcelas, confere cada uma contra seu orçamento mensal, ordena as dívidas pelo método avalanche (maior taxa primeiro) e recomenda a proposta viável mais barata.

- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo determinística offline
- Gráfico SVG gerado pelo próprio código (diff byte a byte no `make check`)
- Zero dependências, só biblioteca padrão
- UI: negotiation table scale (accent #a3e635), dark glass dashboard

## Interface

![ARA 1515](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Como rodar

Sem dependências externas. Só biblioteca padrão. (Rust)

```bash
./bin/ara1515 demo
./bin/ara1515 plan exemplo/debts.json
./bin/ara1515 grafico assets/grafico.svg
./bin/ara1515 serve   # http://127.0.0.1:15150
make check
```

## Demo determinística (saída real)

```text
{
  "agent": "ara1515",
  "avalanche_order": [
    {
      "balance": 4200,
      "monthly_rate_pct": 8.5,
      "name": "Card A",
      "share_pct": 35
    },
    {
      "balance": 1800,
      "monthly_rate_pct": 3.2,
      "name": "Store credit",
      "share_pct": 15
    },
    {
      "balance": 6000,
      "monthly_rate_pct": 1.9,
      "name": "Loan B",
      "share_pct": 50
    }
  ],
  "best_saving": 4800,
  "chart": [
    {
      "label": "lump_sum",
      "value": 7200
    },
    {
      "label": "installments_6",
      "value": 10019.87
    },
    {
      "label": "installments_12",
      "value": 12564.98
    },
    {
      "label": "installments_24",
      "value": 17318.69
    }
  ],
  "disclaimer": "Educational planning only — not financial or legal advice. Confirm any agreement with the creditor in writing.",
  "headline": "17318.69",
  "min_payments_total": 560,
  "monthly_budget": 900,
  "proposals": [
…
```

## Exemplo de entrada

[`exemplo/debts.json`](exemplo/debts.json) — dados fictícios e fixos (data de referência 2026-12-18), totalmente offline.

```json
{
  "monthly_budget": 900,
  "lump_discount_pct": 40,
  "debts": [
    {
      "name": "Card A",
      "balance": 4200,
      "monthly_rate_pct": 8.5,
      "min_payment": 210
    },
    {
      "name": "Store credit",
      "balance": 1800,
      "monthly_rate_pct": 3.2,
      "min_payment": 90
    },
    {
      "name": "Loan B",
      "balance": 6000,
      "monthly_rate_pct": 1.9,
      "min_payment": 260
    }
  ]
}
```

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1515","porta":15150}` |
| GET | `/api/demo` | deterministic demo summary |
| POST | `/api/plan` | main analysis (JSON body like the example) |

## Testes

```bash
make test
make check   # tests + chart byte-for-byte diff + demo + example
```

## Privacidade

Roda só em `127.0.0.1:15150`, offline, sem telemetria, sem CDN e sem nuvem. Seus dados nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos — leia isto

Apenas planejamento educacional — não é aconselhamento financeiro nem jurídico e não é um serviço de negociação. Descontos, taxas e aceitação dependem de cada credor; confirme qualquer acordo por escrito, confira o custo total e seus direitos de consumidor e procure um profissional qualificado ou órgão de defesa do consumidor antes de assinar.

## Licença

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
