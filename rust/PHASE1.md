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

## Siguiente bloque

Comandos e historial. El resto de fase 1 (regex, transformaciones y familias extendidas) continúa pendiente.
