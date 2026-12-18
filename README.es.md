# ARA 2059 — Planificador de Escenarios de Transición Energética

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="72" alt="logo"> **Cintas de la matriz energética más allá del fósil.**

## Qué hace

Compara escenarios de transición energética como cintas fluidas de la matriz (solar, eólica, hidro, otras limpias, fósil). Para cada escenario calcula parte limpia, demanda efectiva tras eficiencia, emisiones fósiles (0,45 t CO2/MWh), horas de almacenamiento frente a la carga media, riesgo de recorte de renovables variables, nota de transición 0–100, nivel (líder/avanzando/emergente/atado al fósil) y próximos movimientos concretos. Ranking, demo determinista, gráfico generado por el propio código, CLI y API local — todo sin conexión, solo biblioteca estándar de Rust.

![print](assets/print.png)

![chart](assets/grafico.svg)

## Demo determinista

Fictional fixed data, reference date 2026-12-18, fully offline:

```text
ARA 2059 — Energy Transition Scenario Planner (demo, 2026-12-18)
- Solar Belt 2040      score  83.4 leading       clean 90% fossil 10% emissions 5.54 Mt storage 9.97 h curtailment 0% -> grid_flexibility, protect_hydro
- Wind Corridor 2040   score  82.8 leading       clean 90% fossil 10% emissions 5.36 Mt storage 14.72 h curtailment 0% -> grid_flexibility, protect_hydro
- Coastal Grid 2030    score  56.5 advancing     clean 78% fossil 22% emissions 10.69 Mt storage 3.65 h curtailment 20% -> add_storage, grid_flexibility, protect_hydro
- Legacy Mix 2026      score  25.4 fossil_locked clean 40% fossil 60% emissions 29.11 Mt storage 0.65 h curtailment 7% -> add_storage, retire_fossil, expand_renewables, efficiency_program
4 scenarios · mean score 62.0 · best Solar Belt 2040 · lowest emissions Wind Corridor 2040 (5.36 Mt) · max clean 90%
```

## Cómo ejecutarlo

```sh
make demo        # deterministic demo
./bin/ara2059 plan exemplo/cenarios.json
make serve       # http://127.0.0.1:20590
make check       # tests + chart diff + demo + example
```

CLI accepts `--lang en|pt|es` and `--version`.

## API local

`GET /api/health` → `{"ok":true,"agente":"ara2059","porta":20590}` · `GET /api/demo` → JSON de la demo · `POST /api/plan` con tu JSON → JSON del análisis. La interfaz web es trilingüe (EN por defecto, PT, ES) con selector visible guardado en localStorage.

## Pruebas

`make check` ejecuta toda la suite de pruebas (incluida la cobertura trilingüe de UI/READMEs), regenera el gráfico y lo compara byte a byte, y ejecuta la demo y el comando principal con el ejemplo incluido.

## Privacidad

Se ejecuta solo en `127.0.0.1:20590`. Sin red externa, sin CDN, sin telemetría, sin cuenta. Tus escenarios nunca salen de tu máquina. Solo biblioteca estándar, cero dependencias.

## Límites honestos

Organizador local de escenarios con factores simplificados y promedios anuales. No sustituye a operadores de red, reguladores ni a la planificación energética oficial; las transiciones reales exigen modelado horario, estudios de red y política pública.

## Licencia

MIT © 2026 allyxzs. Ver [LICENSE](LICENSE).
