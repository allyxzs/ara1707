<p align="center"><img src="assets/demo.gif" alt="ARA 1707 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1707 logo" width="120"></p>

# ARA 1707 — Laboratório de Potência no Ciclismo

**Zonas de potência a partir do seu FTP, W/kg e estimativa de subida com física simples — só na sua máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1707/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1707 transforma FTP e peso corporal nas seis zonas clássicas de potência (watts e % do FTP), calcula W/kg e estima uma subida com modelo físico simples (gravidade, resistência ao rolamento e arrasto aerodinâmico resolvidos para a velocidade), dando velocidade, tempo e VAM.

- Seis zonas de potência Z1–Z6 com faixas em watts a partir do FTP
- W/kg e estimador de subida (velocidade, tempo, VAM) por distância, elevação e potência
- Interface colina da curva de potência, trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo determinística offline, gráfico SVG do próprio código

## Interface

![ARA 1707](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Como rodar

Sem dependências externas. Só biblioteca padrão. (Rust, no external crates)

```bash
./bin/ara1707 demo
./bin/ara1707 analyze exemplo/perfil.json
./bin/ara1707 grafico assets/grafico.svg
./bin/ara1707 serve   # http://127.0.0.1:17070
make check
```

## Demo determinística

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

## Exemplo de entrada

Veja [`exemplo/`](exemplo/) — dados fictícios e fixos (data de referência 2026-12-18), totalmente offline. Entrada: `{"ftp_w":250,"weight_kg":72,"climb_distance_km":8,"climb_elevation_m":480,"climb_power_w":260}`.

## API local

| Método | Rota | Descrição |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1707","porta":17070}` |
| GET | `/api/demo` | análise do perfil da demo determinística |
| POST | `/api/analyze` | analisa um perfil de ciclista em JSON (FTP, peso, subida) |

## Testes

```bash
make test
make check   # tests + chart byte-for-byte diff + demo + example
```

## Privacidade

Roda só em `127.0.0.1`, offline, sem telemetria, sem CDN e sem nuvem. Seus dados nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

Estimativas de um modelo físico simplificado (massa da bike, CdA, rolamento e densidade do ar fixos) e percentuais de zona da prática comum de treino. Não substitui treinador, calibração do medidor de potência nem orientação médica; treine dentro dos seus limites de saúde e das regras de segurança viária.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
