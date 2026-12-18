# ARA 1635 · Plate Tectonics Explorer

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

![logo](assets/logo.svg)

> Centimetres per year, continents per era.

## What it does

Explores plate boundaries and continental drift: turns a convergence rate into drift over ten million years, time to close an ocean basin, daily motion, and simple subduction and cooling indices from crust thickness and plate age.

Interface: crust plate map · accent `#f87171` · Rust · trilingual EN/PT/ES (English default, selector + saved preference).

## Demo (deterministic, offline)

Input: `convergence_cm_year=5.5`, `plate_age_mya=120`, `crust_thickness_km=35`, `distance_km=800`

| | |
|---|---|
| Drift in 10 Myr (km) | 550 |
| Time to close (Myr) | 14.5455 |
| Motion (mm/day) | 0.1507 |
| Subduction-angle proxy (°) | 53 |
| Plate cooling index | 2.7429 |

## Screenshot

![print](assets/print.png)

## Chart

![grafico](assets/grafico.svg)

## Run

```sh
./bin/ara1635 demo
./bin/ara1635 explore exemplo/entrada.json
./bin/ara1635 grafico assets/grafico.svg
./bin/ara1635 serve   # http://127.0.0.1:16350
./bin/ara1635 --version
```

## API

- `GET /api/health` → `{"ok":true,"agente":"ara1635","porta":16350}`
- `GET /api/demo`
- `POST /api/explore` with a JSON body like `exemplo/entrada.json`

## Tests

`make check` runs the full test suite (including trilingual checks), regenerates the chart and diffs it, and runs the demo and the main command on the example.

## Privacy

Local and private: the server binds only to `127.0.0.1:16350`, no external network, no CDN, no telemetry, zero dependencies (standard library only).

## Honest limits

Educational tool with the simplifications stated in the interface. It does not replace a teacher, laboratory manual or professional judgement. Constant-rate arithmetic for teaching: real plate motion changes direction and speed over time and is measured by geodesy, not extrapolated like this.

## License

MIT © 2026 allyxzs
