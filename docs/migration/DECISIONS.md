# Decisiones de la migración

Fecha: 2026-12-09. Referencia: [rust_plan.md](../rust_plan.md).

## Frontera de verificación y entrega

- Las fachadas `packages/core/src/migration-history.ts` y `packages/simulator/src/migration-runners.ts` son herramientas de verificación. No se exportan desde los índices públicos ni se incorporan al frontend.
- `replayHistory(initial, actions)` reconstruye las clases originales, ejecuta comandos (incluidos batches y reemplazos), undo/redo/clear y devuelve el documento y las etiquetas después de cada acción. El primer frame representa el estado inicial. El historial se transporta como secuencia de acciones; no se serializan instancias ni closures.
- `replayDFA`, `replayNFA`, `replayPDA` y `replayTM` reconstruyen un runner y ejecutan step/run/reset/cancel/snapshot. Devuelven configuraciones, ramas, transiciones, testigos y resultados de run. `runBlocks` delega al runner de building blocks. No se cambia ningún algoritmo de producción.
- Estas fachadas reproducen una secuencia completa desde su origen. Su costo de reconstrucción es aceptable para certificar comportamiento; no son la API incremental ni el benchmark de la implementación Rust final.
- Todos los frames se copian antes de continuar para evitar que una ejecución posterior o un consumidor modifique resultados anteriores. Se conserva el resultado de `step()` porque `currentStep` es otra observación y no conserva sus `transitionIds`.
- Los puentes de certificación se generan con `--kind napi --end-state scaffold`. Las pruebas locales usan `rust/.bridge-check/` (ignorado por Git); `scripts/verify-rust-boundaries.ps1` los recrea y graba las suites reales. Los crates finales serán Rust puro, sin Node/N-API. Generar un puente no significa que su port esté implementado ni certificado por `gate`.

## Errores

- Los adaptadores conservan las excepciones originales. Rust devolverá `Result<T, String>` en el port de verificación y errores tipados en los crates definitivos.
- Se exige `record --messages`: comparar clase y mensaje. Los errores integrados se expresan con el prefijo reconocido por el puente, por ejemplo `RangeError: maxSteps must be a non-negative integer`. No convertir un presupuesto inválido en un rechazo del autómata.
- `rust-anything` compara las clases personalizadas como `Error`; preservar también el mensaje de `UnsupportedSimulationError`, `JFFParseError` y `RegularExpressionSyntaxError`. La identidad tipada deberá comprobarse en los tests de los crates finales.
- `incomplete` con `incompleteReason: step-limit/configuration-limit`, `rejected`, `invalid`, `halted` y `canceled` siguen el contrato TS. Los términos del plan no reemplazan los discriminantes reales.

## Números y texto

- No se añade tolerancia numérica: `f64` para números JS y comparación exacta en el corpus. No convertir coordenadas a enteros.
- No normalizar silenciosamente NaN, infinitos, -0 o coordenadas no finitas. Conservar las decisiones de validación de cada función original. JSON ordinario no representa los primeros valores: sus casos se graban mediante los marcadores de `rust-anything`, sin pasarlos por `JSON.stringify`.
- Los presupuestos de runners aceptan enteros finitos >= 0, incluido `run(0)`; building blocks exige enteros >= 1. Validar antes de convertir a `usize` en Rust.
- Conservar los índices y longitudes UTF-16 de JS donde se usa `string.length`/`slice`; no sustituirlos por offsets UTF-8 ni por el número de caracteres Unicode. Las operaciones que usan `[...input]` tienen semántica de puntos de código y se portarán como tales.

## Colecciones y JSON

- El `ReadonlySet<string>` de NFA se expone como `activeStates: string[]`, en orden de inserción. Nunca convertirlo implícitamente en `{}` ni ordenarlo. Ramas, estados, aristas, pasos, cintas y caminos conservan su orden original.
- Se usa `--ignore-key-order` sólo para las propiedades de objetos JSON: su orden no forma parte del contrato de dominio. No se ignora el orden de arrays. Las salidas XML y las listas de IDs sí requieren su orden exacto.
- En las fachadas se omiten propiedades opcionales ausentes de simulación y se usa `null` para etiquetas de historial y resultados de run ausentes. Los documentos/comandos mantienen sus campos originales; las pruebas de round-trip usan entradas JSON válidas.
- Los contadores globales y closures de `ids.ts` requieren otra frontera con estado explícito en fase 1; la clasificación `ready` de analyze no demuestra por sí sola que cada export pueda certificarse.

## Windows y ejecución

- `pnpm` es un shim `.cmd` en esta máquina. Para `record --from-tests`, usar `-- cmd /c pnpm --filter <paquete> test`; el CLI no puede ejecutar directamente ese shim como si fuera un binario.
- `record --from-tests` puede devolver 0 aunque los tests fallen. El script de verificación usa `scripts/record-rust-tests.mjs`, que ejecuta ese comando y escribe el código real de la suite en un archivo; se exige código 0 además de una grabación válida.
- No se usa `record --sandbox` ni `profile --hotpath`. Las fachadas no acceden a disco, red, UI ni reloj; las pruebas se ejecutan en un proceso separado y el corpus se deriva de sus llamadas reales, sin inputs aleatorios inválidos para DTOs complejos (`--count 0`). Agregar dominios y fuzz semántico antes de certificar cada port.
