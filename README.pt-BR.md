# ARA 2059 — Planejador de Cenários de Transição Energética

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="72" alt="logo"> **Fitas da matriz energética para além do fóssil.**

## O que faz

Compare cenários de transição energética como fitas fluindo da matriz (solar, eólica, hidro, outras limpas, fóssil). Para cada cenário calcula parcela limpa, demanda efetiva após eficiência, emissões fósseis (0,45 t CO2/MWh), horas de armazenamento frente à carga média, risco de corte das renováveis variáveis, nota de transição 0–100, nível (líder/avançando/emergente/preso ao fóssil) e próximos movimentos concretos. Ranking, demo determinística, gráfico gerado pelo próprio código, CLI e API local — tudo offline, só biblioteca padrão do Rust.

![print](assets/print.png)

![chart](assets/grafico.svg)

## Demo determinística

Fictional fixed data, reference date 2026-12-18, fully offline:

```text
ARA 2059 — Energy Transition Scenario Planner (demo, 2026-12-18)
- Solar Belt 2040      score  83.4 leading       clean 90% fossil 10% emissions 5.54 Mt storage 9.97 h curtailment 0% -> grid_flexibility, protect_hydro
- Wind Corridor 2040   score  82.8 leading       clean 90% fossil 10% emissions 5.36 Mt storage 14.72 h curtailment 0% -> grid_flexibility, protect_hydro
- Coastal Grid 2030    score  56.5 advancing     clean 78% fossil 22% emissions 10.69 Mt storage 3.65 h curtailment 20% -> add_storage, grid_flexibility, protect_hydro
- Legacy Mix 2026      score  25.4 fossil_locked clean 40% fossil 60% emissions 29.11 Mt storage 0.65 h curtailment 7% -> add_storage, retire_fossil, expand_renewables, efficiency_program
4 scenarios · mean score 62.0 · best Solar Belt 2040 · lowest emissions Wind Corridor 2040 (5.36 Mt) · max clean 90%
```

## Como rodar

```sh
make demo        # deterministic demo
./bin/ara2059 plan exemplo/cenarios.json
make serve       # http://127.0.0.1:20590
make check       # tests + chart diff + demo + example
```

CLI accepts `--lang en|pt|es` and `--version`.

## API local

`GET /api/health` → `{"ok":true,"agente":"ara2059","porta":20590}` · `GET /api/demo` → JSON da demo · `POST /api/plan` com seu JSON → JSON da análise. A interface web é trilíngue (EN padrão, PT, ES) com seletor visível salvo em localStorage.

## Testes

`make check` roda toda a suíte de testes (incluindo cobertura trilíngue de UI/READMEs), regenera o gráfico e compara byte a byte, e executa a demo e o comando principal no exemplo incluído.

## Privacidade

Roda só em `127.0.0.1:20590`. Sem rede externa, sem CDN, sem telemetria, sem conta. Seus cenários nunca saem da sua máquina. Só biblioteca padrão, zero dependências.

## Limites honestos

Organizador local de cenários com fatores simplificados e médias anuais. Não substitui operadores de rede, reguladores nem o planejamento energético oficial; transições reais exigem modelagem horária, estudos de rede e política pública.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
