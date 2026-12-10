# Fase 1: núcleo de dominio

## Modelos FA, PDA y Turing

- Implementación definitiva: `crates/jauto-core/src/models.rs`, sin Node/N-API y con `#![forbid(unsafe_code)]` en el crate.
- Tipos serde con discriminante `kind`, estados, transiciones, notas, metadatos y conservación de propiedades adicionales. Los movimientos y cantidades de cintas inválidos siguen siendo representables para que la validación diagnostique borradores.
- NaN, infinitos y -0 se conservan mediante los marcadores del corpus. Las coordenadas usan `f64`.
- Certificación inicial en `rust/models-rs`: 155/155 casos en diff, 91/91 casos nuevos con `fuzz --seed 20261209`, y `gate` aprobado con todos sus chequeos. Evidencia en `models-rs/gate-result.json`.
- Después de aprobar gate, el módulo se copió sin cambios al crate final. `cargo test -p jauto-core` reproduce los 155 casos y verifica round-trip de las tres familias, metadatos opcionales y coordenadas límite. Clippy con `-D warnings` y fmt correctos.
- Los valores fuera del enum TS retornan undefined en el puente de verificación; la API Rust exige `AutomatonKind`. No se habilita el puente en el frontend.
- El benchmark del puente para esta función diminuta es más lento que TS por el costo N-API; el objetivo de esta unidad es compatibilidad y tipado. No se atribuye una mejora de rendimiento al port.

## IDs con estado explícito

- `IdGenerator` en `crates/jauto-core/src/ids.rs` mantiene contadores independientes de estados/transiciones, evita IDs existentes, permite reset y se serializa para continuar una sesión.
- La fachada `migration-ids.ts` usa el generador local original y reproduce su búsqueda de colisiones sin alterar los contadores globales. Los tests TS comparan sus secuencias con `generateStateId` / `generateTransitionId` reales, incluidos reinicios e importaciones con 1.000 IDs ocupados.
- Certificado en `rust/ids-rs`: 208/208 casos grabados, 98/98 casos nuevos de fuzz (semilla 20261210) y 48 casos nuevos en el held-out de gate. El dominio usa secuencias de acciones tipadas generadas por `scripts/generate-id-cases.mjs`; no certifica objetos arbitrarios fuera de esos tipos.
- Cobertura del cierre TS: 77%. Las funciones globales originales no son ejecutadas directamente por el corpus puro; su equivalencia está respaldada por los tests de comparación explícita. No se retira el código TS.
- Los contadores Rust usan `u64` y devuelven un error tipado al agotarse, sin wraparound. Las secuencias certificadas arrancan de cero; no se afirma equivalencia con los redondeos de Number JS por encima de 2^53.
- Los puentes tienen su propio `[workspace]` para no incorporarse al workspace de entrega. También se volvió a aprobar gate de modelos después de crear el workspace raíz.

## Grafo, alfabetos y validación

- Promovidos los módulos `graph`, `alphabets`, `validation` e `inspection` a `jauto-core` después de aprobar gate en `rust/graph-rs`. La edición clona el documento, conserva el orden y rechaza los mismos IDs duplicados.
- La fachada expone edición, búsquedas (incluida la forma con predicado por ID), aristas entrantes/salientes, alfabetos ordenados y todos los diagnósticos. Los alfabetos de entrada/pila/cinta usan puntos de código; el alfabeto histórico de grafo conserva etiquetas completas y no incorpora las cintas secundarias, tal como TS.
- Certificación: 239/239 casos, incluidos 16 errores esperados con mensaje exacto; 495/495 casos nuevos de fuzz (semilla 424242), y 99 nuevos + 50 perturbados en gate. Cobertura del cierre TS: 100% de 488 líneas. Corpus permanente en `tests/recorded_graph.rs`.
- Se conservan las reglas existentes, incluida la comparación por ID al detectar conflictos TM y el uso de la primera inicial en alcanzabilidad. La validación admite borradores estructuralmente inválidos y mantiene el orden de diagnósticos.
- El dominio incluye datos con la forma de los modelos TS, Unicode escalar, campos opcionales ausentes y marcadores de números no finitos. No se afirma soporte de strings con surrogates aislados ni de propiedades opcionales presentes con `undefined` en el modelo Rust tipado.

## Comandos e historial

- Implementados `CommandData`, `CommandHistory`, ejecución, undo/redo, clear, etiquetas y snapshots. Incluyen alta/baja/edición de estados y transiciones, movimiento, batches anidados y reemplazos de documento.
- La baja captura los índices originales; undo inserta las transiciones en el orden suministrado por el comando, con los mismos límites de índice de TS. No se corrige silenciosamente el comportamiento de entradas inconsistentes.
- Certificado en `rust/history-rs`: 73/73 casos (8 errores esperados con mensaje exacto), fuzz 200/200 (semilla 20261211), 50 casos nuevos en gate y todos los chequeos aprobados. El arnés incorpora sólo las copias de modelos y mutaciones que usa el historial; el módulo de historial se promueve sin cambios al crate final y reproduce el corpus desde `tests/recorded_history.rs`.
- Los generadores respetan la familia de las transiciones; las pruebas fijas también verifican reemplazos entre familias y su undo/redo. Continúan las restricciones de datos JSON y strings del bloque anterior.

## Estado de cierre

Fase 1 completada dentro de los dominios de datos documentados y certificados. El siguiente bloque es fase 2: intercambio JFF, fixtures oficiales y prueba externa de conformidad con JFLAP 7.1. Las implementaciones TS continúan como referencia; no se habilitan los puentes N-API en el frontend.

## Tipos de building blocks TM

`turing_blocks` representa estados con bloques anidados, tags, transiciones y `blockEdge` opcional, reutilizando los modelos base y preservando propiedades adicionales. La cantidad de cintas usa un tipo que sólo serializa el valor 1. Hay tests de round-trip recursivo, campos opcionales, coordenadas especiales y rechazo de familia/cintas incorrectas. El archivo TS contiene sólo interfaces (`analyze`: 0 exports ejecutables y 0 bridgeables), por lo que no hay comportamiento para grabar ni un port callable al que aplicar gate. La ejecución `runTuringBlockMachine` pertenece a fase 3 y no se da por portada aquí.

## L-systems

Tokenización y derivación paralela promovidas a `l_system`. La frontera `migration-l-system.ts` sustituye el callback por una secuencia serializable de elecciones y conserva el valor por defecto 0. Gate aprobado con 184/184 casos y cobertura TS 100%. Se usa el conjunto exacto de espacios de JS (incluye BOM, excluye NEL), la última regla para cada símbolo y el mismo orden de invocación del chooser. El corpus incluye elecciones y presupuestos inválidos.

## Lemas de bombeo

Validación y bombeo regular/context-free promovidos a `pumping`. Gate aprobado con 485/485 casos, cobertura TS 100% y 200 entradas nuevas + 200 perturbadas. Se cuentan puntos de código al validar descomposiciones y se preservan los RangeError de exponentes y tamaño máximo de string de la línea base Node v22.22.3 (536.870.888 unidades UTF-16). Los casos de exponentes enormes fallan antes de reservar memoria; segmentos vacíos siguen admitiendo esos exponentes como TS.

## Transductores

Mealy/Moore promovidos a `transducers`: salida inicial de Moore, salida acumulada por paso, palabras multicarácter y offsets UTF-16. Gate aprobado con 155/155 casos y cobertura TS 100%; 49 nuevos + 50 perturbados en held-out. Se mantiene la búsqueda por primera coincidencia de ID para emisiones, incluso con IDs duplicados; se conserva el orden de validación de inicial, epsilon, determinismo y referencias. El dominio respeta los campos de salida requeridos de cada familia.

## Gramáticas

Clasificación, Earley y CYK promovidos a `grammar`. Gate aprobado con 312/312 casos, 100% de cobertura TS y 113 entradas nuevas + 100 perturbadas en held-out. Se preservan el orden de expansión Earley, sus claves de deduplicación y su presupuesto global, y las reglas exactas de validación CNF. La clasificación mide longitudes UTF-16 donde lo hace JS; los reconocedores consumen puntos de código. El corpus incluye gramáticas no válidas y presupuestos inválidos para comprobar clases y mensajes de error.

## Expresiones regulares

Parser/formateador JFLAP, normalización union/concat/star y construcción de Thompson promovidos a `regular`. Certificación en `rust/regular-rs`: 197/197 casos, incluidos errores con posición exacta y AST sin normalizar, más held-out aprobado. Los offsets del parser cuentan puntos de código como el original (`[...source]`), y el formateador mantiene el escape de símbolos completos de la API AST. Las operaciones con rest y el objeto `regularExpressionOperations` se verifican mediante una fachada de datos (star recibe una expresión). Se conserva el corpus en `tests/recorded_regular.rs`.

## Transformaciones FA

Determinización con expansión de etiquetas, refinamiento de particiones para minimización y eliminación GNFA promovidos a `fa`. Gate aprobado con 244/244 casos, incluidos autómatas sin inicial, y 141 entradas nuevas held-out. Los órdenes de JS se conservan, incluida la ordenación lexicográfica UTF-16 (distinta de UTF-8 para algunos símbolos) y las claves compuestas con NUL. El corpus se reproduce en `tests/recorded_fa.rs`; se incluye el caso mínimo de cuatro estados para `(a+b)*abb`.

## Validación conjunta

Al cierre de fase 1, `cargo test --workspace` pasa 36 tests: 26 unitarios y 10 que reproducen los 2.252 casos grabados de TS. `cargo clippy --workspace --all-targets -- -D warnings` y `cargo fmt --all -- --check` correctos. `pnpm exec turbo run test typecheck lint --force` completa 24 tareas sin caché: 279 tests TS en 44 archivos, tipos y lint correctos. El crate de entrega depende únicamente de serde y serde_json.

La certificación adicional de esta entrega queda en los archivos `gate-result.json` de cada puente:

| Unidad | Casos grabados, todos coinciden | Casos de fuzz adicionales, todos coinciden | Semilla de fuzz |
| --- | ---: | ---: | ---: |
| Regex / Thompson | 197 | 239 | 20261212 |
| Transformaciones FA | 244 | 441 | 20261213 |
| Gramáticas / Earley / CYK | 312 | 391 | 20261214 |
| Mealy / Moore | 155 | 249 | 20261215 |
| Pumping | 485 | 797 | 20261216 |
| L-systems | 184 | 191 | 20261217 |

Los generadores acotan tamaños y profundidad para que la verificación sea reproducible sin agotar recursos. Los resultados certifican esos dominios; no equivalen a una prueba formal de todas las entradas posibles. Se conservan mensajes y clases de errores integrados, sin tolerancia numérica ni diferencias conocidas aceptadas. Las excepciones esperadas forman parte de los corpus y no son tests fallidos.
