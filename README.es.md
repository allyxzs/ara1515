<p align="center"><img src="assets/demo.gif" alt="ARA 1515 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1515 logo" width="120"></p>

# ARA 1515 — Debt Negotiation Planner

**Pesa una oferta al contado frente a cuotas antes de sentarte a la mesa.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1515/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1515 simula propuestas de negociación de deudas: pago al contado con descuento frente a 6, 12 y 24 cuotas, comprueba cada una contra tu presupuesto mensual, ordena las deudas por avalancha (mayor tasa primero) y recomienda la propuesta viable más barata.

- Interfaz trilingüe EN (por defecto) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinista sin conexión
- Gráfico SVG generado por el propio código (diff byte a byte en `make check`)
- Cero dependencias, solo biblioteca estándar
- UI: negotiation table scale (accent #a3e635), dark glass dashboard

## Interfaz

![ARA 1515](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Cómo ejecutarlo

Sin dependencias externas. Solo biblioteca estándar. (Rust)

```bash
./bin/ara1515 demo
./bin/ara1515 plan exemplo/debts.json
./bin/ara1515 grafico assets/grafico.svg
./bin/ara1515 serve   # http://127.0.0.1:15150
make check
```

## Demo determinista (salida real)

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

## Ejemplo de entrada

[`exemplo/debts.json`](exemplo/debts.json) — datos ficticios y fijos (fecha de referencia 2026-12-18), totalmente sin conexión.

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

## Pruebas

```bash
make test
make check   # tests + chart byte-for-byte diff + demo + example
```

## Privacidad

Funciona solo en `127.0.0.1:15150`, sin conexión, sin telemetría, sin CDN y sin nube. Tus datos nunca salen de tu máquina. La interfaz es trilingüe (EN por defecto, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos — lee esto

Solo planificación educativa: no es asesoramiento financiero ni legal ni un servicio de negociación. Descuentos, tasas y aceptación dependen de cada acreedor; confirma todo acuerdo por escrito, revisa el costo total y tus derechos de consumidor y busca un profesional calificado o un organismo de defensa del consumidor antes de firmar.

## Licencia

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
