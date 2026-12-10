# Fase 3: simulación nativa

Completada el 2026-12-09. El crate `jauto-simulator` es Rust puro, prohíbe `unsafe` y usa `jauto-core`, serde y serde_json. La aplicación TS permanece activa hasta la integración de las fases posteriores.

## Runners incrementales

- DFA: primera transición literal aplicable, consumo por prefijos e índices UTF-16.
- NFA: cierre epsilon ordenado, deduplicación por estado/posición, ramas que consumen etiquetas de distinta longitud y testigo de aceptación completo.
- PDA: pila inicial `Z`, pop/push literales con el símbolo izquierdo en la cima, BFS deduplicada y límite de 1.000 configuraciones. Al superar el límite conserva el frontier anterior, igual que TS.
- TM: 1–8 cintas, expansión en ambos extremos, alias de blanco, aceptación por estado final o parada y validación previa de no determinismo, atajos, tamaños de símbolos y stay. Se conserva el orden de los errores.
- Building blocks: cinta dispersa compartida, bloques anidados, variables, negación, identidad, aristas de bloque y presupuesto común.

Los constructores públicos reciben modelos de `jauto-core`. `Runner` mantiene estado propio y expone step/run/reset/cancel y snapshots separados del estado mutable. Las trazas conservan IDs de ramas/transiciones, configuraciones activas, `acceptingPath` y los discriminantes TS: `running`, `accepted`, `rejected`, `halted`, `canceled`, `incomplete`. `invalid` sigue representable en `Status`; los originales reportan máquinas no soportadas mediante excepciones, que la API nativa distingue con `SimulationError` y `ErrorKind`.

Se preservan diferencias observables del contrato: `step()` informa las transiciones recién ejecutadas, mientras `current_step()` normalmente no; el snapshot inicial NFA incluye su cierre epsilon. El getter PDA de aceptación puede seguir siendo verdadero tras cancelar una máquina ya aceptada, aunque su estado pase a `canceled`. Los presupuestos inválidos son errores, `run(0)` no ejecuta pasos y los límites no se convierten en rechazo.

## Ejecución por lotes

`run_batch(&BatchRequest)` ejecuta todas las palabras dentro de una llamada Rust. Prepara la máquina una vez y comparte estados/aristas mediante `Arc`, con un runtime independiente por palabra. Devuelve resultados finales y motivos de incompletitud sin materializar las trazas. La ruta DFA evita asignaciones de ramas/caminos por paso. Los demás runners conservan sus reglas de exploración; los bloques comparten la definición leída una vez para todo el lote. La API es síncrona y respeta el presupuesto por palabra.

`Runner::run_summary` es la ruta para resultados finales sin testigos; no debe usarse para obtener después una traza completa de esos pasos omitidos. Los callers que necesitan testigos usan `run`/`step`.

El puente de medición adicional se generó con `--batch acceptDFA:input`: `AcceptDFABatch` retiene las entradas en Rust y el scaffold generado usa rayon. Esa dependencia pertenece al puente de pruebas, no al crate final.

## Verificación conductual

| Puerto | Corpus permanente | Fuzz posterior | Gate |
| --- | ---: | ---: | --- |
| `rust/simulator-rs` | 450/450 | 990/990, semilla `20261222` | Aprobado; 47 entradas nuevas y 250 perturbadas adicionales |
| `rust/simulator-batch-rs` | 495/495 | 1.181/1.181, semilla `20261223` | Aprobado; 60 entradas nuevas y 50 perturbadas adicionales |

Los 945 casos se reproducen en `cargo test` sin Node. Se comparan mensajes, errores y arrays en orden; solo se ignora el orden de claves de objetos, sin tolerancia numérica ni diferencias aceptadas. Los tests originales se graban mediante `record --from-tests`; el wrapper exige además el código real 0 de Vitest.

El dominio versionado incluye los fixtures oficiales FA/PDA/TM de una y tres cintas y `asfirst.jff`, ciclos epsilon, prefijos solapados, Unicode, IDs vacíos, borradores con IDs duplicados, errores de perfiles, presupuestos negativos/fraccionarios/no finitos, cancelación/reinicio y overflow PDA. Las expectativas de lenguajes oficiales se comprueban también por separado desde la API tipada. El transporte NFA usa arrays ordenados; las celdas UTF-16 aisladas producidas al partir un carácter no BMP usan el marcador `$utf16`, conservando su valor exacto.

Esta evidencia cubre los DTOs y dominios de los generadores, no cualquier objeto JS. Las cadenas de entrada son Unicode válido; no se afirma equivalencia para argumentos con surrogates aislados, grafos arbitrarios fuera de esos DTOs, presupuestos ilimitados ni anidamiento patológico. El gate incremental descartó tres perturbaciones fuera de los tipos declarados; no son diferencias aceptadas. Los casos negativos explícitos sí forman parte de los corpus.

## Rendimiento

Medición local con Node `v22.22.3`, Intel i5-13400F, build release del puente, cinco calentamientos y 21 muestras por carga. Medianas de [benchmark-10000.json](simulator-batch-rs/benchmark-10000.json):

| Carga | TS | Rust | Comparación |
| --- | ---: | ---: | --- |
| Una palabra de 10.000 pasos (`run` / resultado escalar) | 1,2102 ms | 0,2793 ms | El escalar Rust evita almacenar pasos |
| Lote de 32 palabras de 10.000 pasos | 34,4287 ms | 8,4790 ms | `run_batch`, 4,06× |
| Mismo lote con entradas retenidas y rayon | 34,4287 ms | 1,1811 ms | Puente `--batch`, 29,15×; excluye construcción del lote retenido |

El loop TS que solo llama `step` midió 0,8967 ms por palabra. La línea base real de fase 0 fue 0,6295 ms; los 74,13 ms mencionados en el plan son una referencia previa de otra medición, no el denominador de estas mejoras. Las cifras varían con carga, calentamiento, tamaño de resultado y máquina. No se afirma que transportar trazas completas sea más rápido.

También se ejecutó `rust-anything bench` sobre ambos corpus. Los JSON separan tiempo del port y del cruce; sus promedios mezclan casos cortos, negativos y fixtures y no sustituyen el benchmark dedicado de 10.000 pasos. El replay con trazas completas es más lento a través de N-API (aproximadamente 0,60–0,92× para los cuatro runners), aunque el port aislado es más rápido: el transporte de snapshots domina esa medición. El batch evita ese coste por paso.

## Reproducción y cierre

Desde la raíz, con pnpm/Node y rust-anything disponibles:

```powershell
pnpm exec turbo run build --filter=@jauto/jff --filter=@jauto/simulator
node scripts/generate-simulator-cases.mjs | Set-Content rust/simulator-rs/stress-inputs.jsonl -Encoding utf8
node scripts/generate-simulator-batch-cases.mjs | Set-Content rust/simulator-batch-rs/stress-inputs.jsonl -Encoding utf8
rust-anything gate rust/simulator-rs
rust-anything gate rust/simulator-batch-rs
rust-anything bench rust/simulator-rs --min-ms 100 --json
rust-anything bench rust/simulator-batch-rs --min-ms 200 --json
pnpm --filter @jauto/simulator build
node scripts/bench-simulator.mjs
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
pnpm exec turbo run test typecheck lint --force
```

Los corpus originales ya están versionados: no hay que regenerarlos para reproducir el gate o los tests Cargo. Para volver a grabar, usar `rust-anything record <puerto> --count 0 --inputs <puerto>/stress-inputs.jsonl --messages --ignore-key-order --from-tests -- node scripts/record-rust-tests.mjs @jauto/simulator <puerto>/test-exit-code.txt` y exigir que ese último archivo contenga `0` antes del gate.

Verificación final del workspace: 58 tests Rust, 312 tests TS en 48 archivos, Clippy sin warnings, formato y 24 tareas Turbo de test/typecheck/lint y builds requeridos aprobadas sin caché. El próximo bloque es fase 4, servicios de plataforma e I/O.
