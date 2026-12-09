# Fase 1: núcleo de dominio

## Modelos FA, PDA y Turing

- Implementación definitiva: `crates/jauto-core/src/models.rs`, sin Node/N-API y con `#![forbid(unsafe_code)]` en el crate.
- Tipos serde con discriminante `kind`, estados, transiciones, notas, metadatos y conservación de propiedades adicionales. Los movimientos y cantidades de cintas inválidos siguen siendo representables para que la validación diagnostique borradores.
- NaN, infinitos y -0 se conservan mediante los marcadores del corpus. Las coordenadas usan `f64`.
- Certificación inicial en `rust/models-rs`: 155/155 casos en diff, 91/91 casos nuevos con `fuzz --seed 20261209`, y `gate` aprobado con todos sus chequeos. Evidencia en `models-rs/gate-result.json`.
- Después de aprobar gate, el módulo se copió sin cambios al crate final. `cargo test -p jauto-core` reproduce los 155 casos y verifica round-trip de las tres familias, metadatos opcionales y coordenadas límite. Clippy con `-D warnings` y fmt correctos.
- Los valores fuera del enum TS retornan undefined en el puente de verificación; la API Rust exige `AutomatonKind`. No se habilita el puente en el frontend.
- El benchmark del puente para esta función diminuta es más lento que TS por el costo N-API; el objetivo de esta unidad es compatibilidad y tipado. No se atribuye una mejora de rendimiento al port.

## Siguiente bloque

IDs con estado explícito y prevención de colisiones; después grafo, alfabetos y validación. El resto de fase 1 (comandos, regex, transformaciones y familias extendidas) continúa pendiente.
