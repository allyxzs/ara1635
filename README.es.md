# ARA 1635 · Explorador de Tectónica de Placas

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

![logo](assets/logo.svg)

> Centímetros por año, continentes por era.

## Qué hace

Explora límites de placas y deriva continental: convierte una tasa de convergencia en deriva en diez millones de años, tiempo para cerrar una cuenca oceánica, movimiento diario e índices simples de subducción y enfriamiento desde el espesor de la corteza y la edad de la placa.

Interfaz: crust plate map · acento `#f87171` · Rust · trilingüe EN/PT/ES (inglés por defecto, selector + preferencia guardada).

## Demo (determinista, sin conexión)

Entrada: `convergence_cm_year=5.5`, `plate_age_mya=120`, `crust_thickness_km=35`, `distance_km=800`

| | |
|---|---|
| Deriva en 10 Ma (km) | 550 |
| Tiempo para cerrar (Ma) | 14.5455 |
| Movimiento (mm/día) | 0.1507 |
| Ángulo de subducción aprox. (°) | 53 |
| Índice de enfriamiento de la placa | 2.7429 |

## Captura

![print](assets/print.png)

## Gráfico

![grafico](assets/grafico.svg)

## Cómo ejecutar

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

## Pruebas

`make check` ejecuta la suite completa (incluidas comprobaciones trilingües), regenera el gráfico y lo compara, y ejecuta la demo y el comando principal en el ejemplo.

## Privacidad

Local y privado: el servidor escucha solo en `127.0.0.1:16350`, sin red externa, sin CDN, sin telemetría, cero dependencias (solo biblioteca estándar).

## Límites honestos

Herramienta educativa con las simplificaciones declaradas en la interfaz. No sustituye a un profesor, manual de laboratorio ni juicio profesional. Aritmética de tasa constante para enseñar: el movimiento real de las placas cambia de dirección y velocidad con el tiempo y se mide por geodesia, no se extrapola así.

## Licencia

MIT © 2026 allyxzs
