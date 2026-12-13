# Fase 5: editor Dioxus y validación

Verificación del 2026-12-13 en Windows x86_64, WebView2 y Chromium. El editor compartido está en `crates/jauto-ui`; `apps/jauto-web` y `apps/jauto-desktop` lo conectan con los servicios Rust de fase 4. Vue/Tauri sigue disponible durante la migración; su retirada y los paquetes de distribución corresponden a fase 6.

## Cobertura

- Signals de documento, historial, borrador del inspector y simulación. Undo/Redo restaura la revisión exacta; un guardado asíncrono usa la identidad y revisión capturadas para no limpiar ediciones posteriores.
- Inicio FA/PDA/TM, abrir, guardar/guardar como, recuperación, advertencias, temas y protección de cambios pendientes.
- SVG con arrastre, pan/zoom, conexiones, curvas y lazos, selección y borrado. Recorte por viewport con `ResizeObserver`, inspector colapsable y panel semántico con controles HTML.
- Inspector FA/PDA y TM de 1–8 cintas, conservación de espacios y foco automático al crear estados/transiciones. El borrador se aplica antes de guardar, cambiar selección, simular o deshacer.
- Replay independiente del execution head, temporizador Play/Pause, pila PDA, todas las cintas TM, ramas activas, testigo de aceptación y lotes ejecutados en Rust. Conversiones NFA→DFA, minimización, FA→regex y regex→NFA con historial.
- Menús File/Edit/View mediante muda, diálogos nativos rfd y cierre protegido con Save/Discard/Cancel. En Dioxus 0.7 el evento CloseRequested usa inicialmente WindowHides y vuelve a mostrar la ventana mientras espera la decisión; el cierre aceptado cambia a WindowCloses.
- PNG del grafo completo con resvg/tiny-skia y Noto Sans embebida, independiente del viewport y del DOM. Se limita a 8192 px por lado y 32 millones de píxeles.

El [análisis de Dioxus Components](../docs/DIOXUS_COMPONENTS.md) documenta el catálogo revisado y las decisiones. Los controles nativos y modales controlados son componentes propios; no se incorporó toda la librería de la galería.

## Resultados de pruebas

| Verificación local | Resultado |
| --- | --- |
| Cargo workspace | 74 pruebas aprobadas |
| Formato y Clippy nativo/WASM | Aprobados, advertencias tratadas como errores |
| Editor WASM en Chromium | 20 pruebas aprobadas |
| Plataforma Web Rust | 14 pruebas aprobadas |
| Suite heredada TypeScript | 312 pruebas, 48 archivos; 24 tareas Turbo de test/tipos/lint sin caché |
| Desktop real | File→Open y diálogo nativo, Ctrl+S en ruta actual, Ctrl+Z deshace una sola acción, recuperación, Cancelar cierre, Guardar antes de cerrar y Ctrl+W sobre documento limpio |

Las pruebas adicionales detectaron y corrigieron pérdida del borrador del inspector al recargar, propagación de Delete desde el modal al grafo y recorte desactualizado tras ampliar el viewport. Los tests comprueban también retorno de foco, IME, ocho cintas, guardado con cambios pendientes y PNG fuera de pantalla.

El fixture `crates/jauto-ui/tests/fixtures/export.jff` contiene coordenadas negativas, estados fuera del viewport, caracteres escapados, Ω, espacios, aristas opuestas y un lazo. El PNG nativo y el descargado por WASM coincidieron byte a byte: 30.591 bytes, SHA-256 `382DAF57F9D2A9FC68314A1065B15D3C6CBD73C40BCA334D3A2148D4551CDC78`. Chromium pudo decodificar la imagen completa.

## Rendimiento

El benchmark reproducible abre 500 estados y 4.000 transiciones, arrastra un estado durante 60 frames y comprueba el preview y Undo. En Chromium, viewport de 1280×900, la última ejecución midió:

| Medida | Resultado |
| --- | --- |
| Apertura hasta controles disponibles | 176 ms |
| Estados/aristas montados tras recorte | 32 / 308 |
| Muestras tras descartar calentamiento | 57 |
| Intervalo entre frames, mediana / P95 / máximo | 16,7 / 17,7 / 18,1 ms |

Estas cifras corresponden al escenario con recorte y al equipo local. No son una garantía de latencia para todos los grafos, zooms o equipos. El test adjunta `ui-benchmark.json` y no impone un umbral temporal frágil en CI. No se midieron aquí WebKit, Linux ni macOS.

## Reproducción

```powershell
cargo install dioxus-cli --version 0.7.11 --locked --features disable-telemetry
rustup target add wasm32-unknown-unknown
pnpm exec playwright install chromium
pnpm test:rust-ui
pnpm test:platform-web
cargo test --workspace
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo clippy -p jauto-ui --target wasm32-unknown-unknown --all-targets -- -D warnings
pnpm exec turbo run test typecheck lint --force
cargo run -p jauto-desktop
```

`pnpm build:rust-ui` construye solamente Web. El servidor de prueba sirve `target/dx/jauto-web/release/web/public` en localhost:4180 y Playwright lo cierra al terminar. La suite está incorporada al job WASM/Chromium existente; el workspace nativo se comprueba en la matriz Windows/macOS. La ejecución remota de CI no forma parte de esta evidencia local.

Dioxus está fijado en 0.7.10 y el CLI en 0.7.11, un parche del CLI. Este CLI imprime un diagnóstico de incompatibilidad para esa combinación, pero la compilación y los tests finalizan correctamente.

Para comparar la rasterización nativa con el artefacto `diagram.png` de Playwright:

```powershell
cargo run -p jauto-ui --example export_diagram -- crates/jauto-ui/tests/fixtures/export.jff target/native-diagram.png
Get-FileHash target/native-diagram.png
```

Desktop guarda la recuperación en el directorio local de la aplicación; `JAUTO_DATA_DIR` permite aislarlo para pruebas. El smoke interactivo usó un directorio temporal dentro del workspace. Los binarios, descargas, logs y artefactos de Playwright están ignorados por Git.
