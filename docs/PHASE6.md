# Fase 6: validación y distribución Rust

Trabajo iniciado el 2026-12-13 y retomado el 2026-12-14. El corte requiere completar la matriz de distribución y los smoke tests de todas las plataformas. Vue/Tauri se conserva hasta cumplir esa condición del plan.

## Entregas

- Corpus JSONL y ejemplos JFLAP con ubicación permanente en los crates, independientes de `rust/` y `packages/`: [procedencia](RUST_FIXTURES.md).
- Tag de respaldo `vue-tauri-backup-0.3.0` publicado, apuntando a `72378e7`, sin modificar los tags de releases existentes.
- Benchmark nativo `pnpm bench:rust`. Se eliminó la copia cuadrática del testigo en cada paso DFA; un test de 10.000 pasos verifica el testigo completo y la estabilidad del estado terminal.
- `pnpm bundle:rust-desktop`: MSI/EXE Windows y preparación de app universal arm64/x86_64 y DMG macOS con firma ad-hoc. Genera checksums SHA-256 y manifiesto con commit, árbol modificado y modo de firma.
- `Dockerfile.rust`: SPA Dioxus servida con Nginx, MIME WASM, cache de assets, fallback SPA y health check. El Dockerfile heredado sigue disponible hasta el corte.
- Workflow `Rust distribution validation`: tests Rust, Clippy, formato, instaladores, extracción/arranque del MSI, arquitecturas y firma macOS, y suite Chromium contra el contenedor. Publica artefactos de validación; no publica una release ni sobrescribe `v0.3.0`.

El CLI 0.7.11 es un [parche oficial exclusivo del CLI](https://github.com/DioxusLabs/dioxus/releases/tag/v0.7.11); Dioxus permanece en 0.7.10. CI usa archivos oficiales con SHA-256 fijado. El builder Linux usa Trixie: el CLI oficial requiere glibc 2.39 y no funciona en Bookworm.

## Evidencia local

- 76 tests Cargo aprobados, formato y Clippy con advertencias como errores.
- 21 pruebas del editor WASM y 14 de plataforma Web aprobadas. Incluyen PNG de referencia, arrastre del grafo completo y equivalencia de previews con geometría confirmada en FA/PDA/TM.
- Imagen Docker release compilada, incluyendo ejecución del CLI oficial verificado. La revisión automática bloqueó el arranque local del contenedor con «blocked by policy»; el smoke Nginx y la suite contra el contenedor se verifican por separado en CI.
- MSI y EXE Windows generados. El script extrae administrativamente el MSI a `target/installed-smoke`, arranca `jauto.exe` con recuperación aislada y comprueba que creó una ventana.
- Smoke interactivo sobre la aplicación extraída del MSI: abrir JFF, guardar como, crear un estado, cancelar cierre y guardar antes de cerrar. El archivo final contiene tres estados y el proceso termina correctamente.
- PNG del paquete instalado: 30.591 bytes, SHA-256 `382DAF57F9D2A9FC68314A1065B15D3C6CBD73C40BCA334D3A2148D4551CDC78`, idéntico al fixture Web/nativo de fase 5.

Las operaciones interactivas se ejecutaron en Windows/WebView2. No se atribuyen a macOS pruebas manuales realizadas en Windows.

## Rendimiento

Se reprodujo `packages/ui/benchmarks/performance.bench.ts` en el mismo equipo (Core i5-13400F, Node 22.22.3, Rust 1.100.1, release). TS usa el muestreo adaptativo de Vitest; Rust hace tres calentamientos y 21 muestras. [Datos Rust completos](benchmarks/phase6-rust.json).

| Trabajo | TS, media ms | Rust, media ms | Alcance |
| --- | ---: | ---: | --- |
| Indexar 500 estados / 4.000 transiciones | 0,8582 | 0,1978 | Lookups y agrupación de transiciones |
| Preparar el diagrama completo | 26,1356 | 17,4019 | Canvas con contexto simulado en TS; SVG serializado en Rust |
| Resultado final DFA, 10.000 pasos | 0,7307 | 0,1972 | TS itera step; Rust usa el resumen de batch sin retener snapshots |
| Materializar cada snapshot DFA, 10.000 pasos | 0,7307 | 136,0797 | Rust construye DTOs JSON y copia el texto UTF-16 restante |

Batch y preparación del diagrama mejoran las referencias iniciales de 74,13 ms y 23,82 ms. La comparación de render no mide rasterización GPU ni presupone el mismo coste para Canvas y SVG. La API incremental con snapshots JSON sigue siendo más costosa que el runner JS: no se declara paridad de velocidad de esa API. El editor por lotes usa el resumen Rust; la simulación interactiva conserva snapshots y testigos.

Chromium mide dos escenarios y valida preview y Undo: viewport recortado y el fixture original con los 500 estados y las 4.000 aristas montados. El segundo detectó un P95 de 35,6 ms por frame. Compartir geometría inmutable, recalcular sólo aristas incidentes y omitir el render de componentes SVG sin cambios lo redujo a 18,7 ms (mediana 16,6 ms, máximo 20,3 ms). [Datos del diagrama completo](benchmarks/phase6-fitted-browser.json).

## Reproducción y corte

```powershell
pnpm test:rust-ui
pnpm test:platform-web
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo fmt --all -- --check
pnpm bench:rust
pnpm bundle:rust-desktop
./scripts/smoke-windows-bundle.ps1
docker build -f Dockerfile.rust -t jauto-rust:validation .
```

El workflow usa `JAUTO_UI_URL` para ejecutar la suite contra Nginx en un runner aislado. Windows produce instaladores unsigned; macOS usa firma ad-hoc, sin notarización. Firma de distribución y publicación de releases son pasos independientes.

Antes de retirar Vue/Tauri deben aprobarse builds y smoke tests de Web, Windows y macOS para el commit a distribuir. Después se actualizarán comandos predeterminados, Docker/Compose, documentación y releases, retirando carpetas heredadas y puentes temporales pero conservando pruebas y evidencia. El tag de respaldo permite recuperar la implementación anterior.
