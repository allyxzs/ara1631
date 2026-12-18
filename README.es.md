<p align="center"><img src="assets/demo.gif" alt="ARA 1631 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1631 logo" width="120"></p>

# ARA 1631 — Laboratorio de Calidad del Agua

**pH, turbidez y oxígeno — viales de muestra puntuados frente a rangos seguros.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1631/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1631 registra muestras de agua: pH, turbidez y oxígeno disuelto, un índice transparente de calidad frente a rangos seguros educativos, clases de calidad y las muestras más limpia y más turbia.

- sample vial rack — dark premium dashboard, glass cards, neon accent #38bdf8
- Inputs: pH, Turbidez, Oxígeno disuelto
- Trilingual interface EN (default) / PT / ES with saved preference
- CLI + local JSON API, deterministic offline demo, chart SVG from the code itself

## Interfaz

![ARA 1631](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Ejecutar localmente

Sin dependencias externas. Solo biblioteca estándar. (Rust)

```bash
./bin/ara1631 demo
./bin/ara1631 assess exemplo/exemplo.json
./bin/ara1631 grafico assets/grafico.svg
./bin/ara1631 serve   # http://127.0.0.1:16310
make check
```

## Demo determinista

```text
ARA 1631 — Laboratorio de Calidad del Agua (demo, 2026-12-18)
- Tap sample             90.70       clara
- River upstream         83.00       clara
- Pond                   53.60       turbia
- Rain barrel            81.20       clara
- Well                   84.40       clara
5 registros · promedio 78.58 · mayor Tap sample · menor Pond
```

## Ejemplo de entrada

[`exemplo/exemplo.json`](exemplo/exemplo.json) — Datos ficticios y fijos (fecha de referencia 2026-12-18), totalmente sin conexión.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1631","porta":16310}` |
| GET | `/api/demo` | deterministic demo summary |
| POST | `/api/assess` | analyze `{"items":[...]}` |

## Pruebas

```bash
make check
```

## Privacidad

Se ejecuta solo en 127.0.0.1; tus datos nunca salen de esta máquina. Sin telemetría, sin CDN, sin cuentas.

## Límites honestos

Cuaderno educativo — el índice es una heurística y nunca certifica el agua como potable; usa análisis oficial.

MIT · Copyright (c) 2026 allyxzs
