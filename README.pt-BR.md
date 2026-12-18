# ARA 1635 · Explorador de Tectônica de Placas

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

![logo](assets/logo.svg)

> Centímetros por ano, continentes por era.

## O que faz

Explora limites de placas e deriva continental: transforma uma taxa de convergência em deriva em dez milhões de anos, tempo para fechar uma bacia oceânica, movimento diário e índices simples de subducção e resfriamento a partir da espessura da crosta e da idade da placa.

Interface: crust plate map · acento `#f87171` · Rust · trilíngue EN/PT/ES (inglês padrão, seletor + preferência salva).

## Demo (determinística, offline)

Entrada: `convergence_cm_year=5.5`, `plate_age_mya=120`, `crust_thickness_km=35`, `distance_km=800`

| | |
|---|---|
| Deriva em 10 Ma (km) | 550 |
| Tempo para fechar (Ma) | 14.5455 |
| Movimento (mm/dia) | 0.1507 |
| Ângulo de subducção aprox. (°) | 53 |
| Índice de resfriamento da placa | 2.7429 |

## Print

![print](assets/print.png)

## Gráfico

![grafico](assets/grafico.svg)

## Como rodar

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

## Testes

`make check` roda a suíte completa (incluindo checagens trilíngues), regenera o gráfico e faz diff, e roda a demo e o comando principal no exemplo.

## Privacidade

Local e privado: o servidor escuta só em `127.0.0.1:16350`, sem rede externa, sem CDN, sem telemetria, zero dependências (só biblioteca padrão).

## Limites honestos

Ferramenta educacional com as simplificações declaradas na interface. Não substitui professor, manual de laboratório nem julgamento profissional. Aritmética de taxa constante para ensino: o movimento real das placas muda de direção e velocidade com o tempo e é medido por geodesia, não extrapolado assim.

## Licença

MIT © 2026 allyxzs
