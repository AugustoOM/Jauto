# Línea base de la migración

Validada el 2026-12-09 en Windows, en la rama de trabajo `re-develop`, HEAD `db84eaedada82cf87cf6983d2ff71286f9f6bd68`, más los adaptadores de esta entrega. El plan menciona `develop` como base; esa rama apunta a `a78e9f3bb56c96402edfa4487bc942bfd034fc81`. Estos resultados corresponden a `re-develop`; no se cambió de rama.

Entorno: Node v22.22.3, pnpm 11.5.2, rust-anything 5.2.0. Las decisiones de contrato están en [DECISIONS.md](DECISIONS.md).

## Pruebas y chequeos

Los comandos `pnpm test`, `pnpm typecheck` y `pnpm lint` finalizaron correctamente inicialmente con caché de Turbo. Después de agregar las fachadas se ejecutó todo sin caché:

```powershell
pnpm exec turbo run test typecheck lint --force
```

Resultado: 24 tareas correctas, 0 tareas cacheadas; 244 tests en 40 archivos (77 core, 71 simulator, 59 jff, 4 file-io, 33 ui). Los 29 tests nuevos comprueban comandos reales y sus índices al deshacer, batches anidados, reemplazos, ramas de redo, independencia de snapshots, trazas, orden de Set, cancelación, reinicio, presupuestos y TM multicinta.

## Rendimiento TypeScript

Ejecutado con `pnpm --filter @jauto/ui bench` sobre `packages/ui/benchmarks/performance.bench.ts`:

| Caso | Media | Muestras | Error relativo |
| --- | ---: | ---: | ---: |
| Indexar 500 estados / 4.000 transiciones | 1,0723 ms | 467 | ±2,67% |
| Renderizar 500 estados / 4.000 transiciones | 25,6285 ms | 20 | ±4,84% |
| Ejecutar 10.000 pasos DFA | 0,6295 ms | 795 | ±2,00% |

Son mediciones locales de Vitest: el render usa un contexto Canvas simulado y el DFA llama `step()` en un bucle, sin retener la traza de `run()`. La comparación Rust debe repetir ese trabajo y esas condiciones; los 23,82 / 74,13 ms históricos del plan no son la línea base de esta ejecución. Aún no se midió Rust.

## Inventario y fronteras

[analysis.json](analysis.json) contiene el resultado completo de:

```powershell
rust-anything analyze . --include 'packages/core/src/**' --include 'packages/jff/src/**' --include 'packages/simulator/src/**' --json -o rust/analysis.json
```

Resultado: 3 paquetes, 52 archivos fuente, 35 unidades; 25 `ready`, 10 `caution`, 0 `blocked`, 0 errores de parseo. Se comparó el inventario con los archivos fuente de los tres paquetes: no hay omisiones. `analyze` agrupa subdirectorios (por ejemplo `commands/`) y no cuenta cada archivo como una unidad.

Los riesgos restantes incluyen colecciones ordenadas, offsets de strings, excepciones y clases. `commands/` no tiene exports directamente certificables; su lógica se verificará por `replayHistory`. Los cuatro factories de runners se verifican mediante las fachadas de replay. `ids.ts` conserva contadores globales: su adaptación es parte del primer bloque de fase 1. La etiqueta `ready` no equivale a un `gate` aprobado.

## Grabación reproducible

```powershell
./scripts/verify-rust-boundaries.ps1
```

Este script crea puentes N-API temporales con `--end-state scaffold`, verifica que todas las funciones se aceptan sin `js_only` y graba sus llamadas desde las suites reales con `--count 0 --from-tests --messages --ignore-key-order`. Comprueba que cada función tenga casos exitosos y que el comando de tests haya terminado con código 0.

Última ejecución correcta: `rust/.bridge-check/3018cd3f1b654673a6d8bf2cefc3c2f0/`. Los artefactos quedan ignorados por Git y se regeneran en cada ejecución.

| Función | Casos grabados | Casos con excepción esperada |
| --- | ---: | ---: |
| replayHistory | 11 | 0 |
| replayDFA | 11 | 4 |
| replayNFA | 10 | 4 |
| replayPDA | 9 | 4 |
| replayTM | 11 | 5 |
| runBlocks | 3 | 1 |
| Total | 55 | 18 |

Los 18 errores son casos intencionales: presupuestos negativos/fraccionarios/no finitos y un perfil TM que deshabilita stay. La advertencia de proporción de throws del CLI no implica una suite fallida; no se generaron inputs aleatorios. Hay que ampliar el corpus y definir dominios de fuzz antes de aprobar los ports.

`rust-anything record --from-tests` puede devolver 0 aunque la suite falle. `scripts/record-rust-tests.mjs` registra por separado el código de salida real; el script PowerShell lo comprueba. Se probó también la ruta de fallo con un proceso de tests simulado que devuelve 7: se conservaron tanto el código 7 como el archivo de estado.

La fase 0 queda preparada. Todavía no hay lógica Rust portada, `diff`, `fuzz` ni `gate`; el próximo bloque es fase 1: modelos, IDs con estado explícito, grafo, alfabetos y validación, seguido por la certificación y promoción a `crates/jauto-core`.
