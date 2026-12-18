<p align="center"><img src="assets/demo.gif" alt="ARA 1707 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1707 logo" width="120"></p>

# ARA 1707 — Laboratorio de Potencia en Ciclismo

**Zonas de potencia desde tu FTP, W/kg y una estimación de subida con física simple — solo en tu máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1707/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1707 convierte FTP y peso corporal en las seis zonas clásicas de potencia (vatios y % del FTP), calcula W/kg y estima una subida con un modelo físico simple (gravedad, resistencia a la rodadura y arrastre aerodinámico resueltos para la velocidad), dando velocidad, tiempo y VAM.

- Seis zonas de potencia Z1–Z6 con rangos en vatios desde el FTP
- W/kg y estimador de subida (velocidad, tiempo, VAM) por distancia, desnivel y potencia
- Interfaz colina de la curva de potencia, trilingüe EN (por defecto) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinista sin conexión, gráfico SVG del propio código

## Interfaz

![ARA 1707](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Cómo ejecutarlo

Sin dependencias externas. Solo biblioteca estándar. (Rust, no external crates)

```bash
./bin/ara1707 demo
./bin/ara1707 analyze exemplo/perfil.json
./bin/ara1707 grafico assets/grafico.svg
./bin/ara1707 serve   # http://127.0.0.1:17070
make check
```

## Demo determinista

```text
ARA 1707 — Cycling Power Lab (demo, 2026-12-18)
FTP 250 W · 72.0 kg · 3.47 W/kg
- Z1 recovery       0-138   W  (0-55% FTP)
- Z2 endurance    140-188   W  (56-75% FTP)
- Z3 tempo        190-225   W  (76-90% FTP)
- Z4 threshold    228-262   W  (91-105% FTP)
- Z5 vo2max       265-300   W  (106-120% FTP)
- Z6 anaerobic    302-375   W  (121-150% FTP)
climb 6.0% grade · 16.48 km/h · 29.1 min · VAM 989 m/h · 3.61 W/kg
```

## Ejemplo de entrada

Mira [`exemplo/`](exemplo/) — datos ficticios y fijos (fecha de referencia 2026-12-18), totalmente sin conexión. Entrada: `{"ftp_w":250,"weight_kg":72,"climb_distance_km":8,"climb_elevation_m":480,"climb_power_w":260}`.

## API local

| Método | Ruta | Descripción |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1707","porta":17070}` |
| GET | `/api/demo` | análisis del perfil de la demo determinista |
| POST | `/api/analyze` | analiza un perfil de ciclista en JSON (FTP, peso, subida) |

## Pruebas

```bash
make test
make check   # tests + chart byte-for-byte diff + demo + example
```

## Privacidad

Funciona solo en `127.0.0.1`, sin conexión, sin telemetría, sin CDN y sin nube. Tus datos nunca salen de tu máquina. La interfaz es trilingüe (EN por defecto, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

Estimaciones de un modelo físico simplificado (masa de la bici, CdA, rodadura y densidad del aire fijos) y porcentajes de zona de la práctica común de entrenamiento. No sustituye a un entrenador, la calibración del potenciómetro ni la orientación médica; entrena dentro de tus límites de salud y de las normas de seguridad vial.

## Licencia

MIT © 2026 allyxzs. Mira [LICENSE](LICENSE).
