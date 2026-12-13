# Fase 4: plataforma e I/O en Rust

Implementada y verificada el 2026-12-13 en `crates/jauto-platform`. La capa nueva no depende de Tauri ni de Node. Se entrega en paralelo a los servicios Vue/Tauri actuales: su conexión con el editor Dioxus y el cierre de la ventana nativa corresponden a fase 5.

## Servicios comunes

`PlatformServices` define abrir JFF, guardar, guardar como, exportar bytes PNG, confirmar, mostrar errores y guardar/cargar/borrar recuperación. Los pickers y diálogos devuelven futuros compatibles con WASM, sin imponer `Send` a los objetos DOM. `OpenedFile`, `SavedFile`, `RecoveryDraft`, `PlatformError` y su clase son serializables.

`open_automaton` conserva las advertencias estructuradas de `jauto-jff`; `open_document` admite sus familias extendidas. Los helpers de guardado serializan antes de abrir un picker o escribir. Cancelar es un resultado explícito; errores de disco, parseo, serialización, almacenamiento, navegador y entorno no disponible permanecen separados. No se interpreta un fallo de lectura como cancelación.

## Desktop

- `DesktopPlatform` usa `rfd 0.15.4` y `std::fs` directamente. Guardar con ruta actual no abre un diálogo; pasar `None` solicita Guardar como. JFF y PNG tienen filtros y nombres sugeridos específicos.
- El borrador usa `ProjectDirs::data_local_dir()/recovery-draft-v1.json`. Se serializa antes de tocar el checkpoint, escribe y sincroniza un archivo temporal en la misma carpeta y reemplaza el anterior. La eliminación es idempotente. Un borrador corrupto se diagnostica y conserva, en lugar de borrarse silenciosamente.
- Nueve tests usan disco real y pickers inyectados para verificar cancelación, diagnósticos, errores, guardar sin picker, guardar como, PNG, recuperación, límite UTF-16 y serialización fallida antes de cualquier efecto.
- `examples/native_smoke.rs` ejecutó los diálogos reales de Windows mediante Computer Use: abrir el fixture oficial, guardar en la ruta actual, guardar una copia distinta, exportar PNG, cancelar Abrir/Guardar como, confirmar y mostrar un error. La recuperación se guardó en disco y se comprobó desde una nueva instancia del servicio, con un directorio aislado del perfil real.
- Resultado en [phase4/native-smoke.json](phase4/native-smoke.json). El PNG válido exportado coincide byte a byte con `tests/browser/pixel.png`: SHA-256 `5E3D382DB4DD83D59AA5742793AD6B7903409E865C83BCBC54835049F043BC15`. Se corrigió el CRC del fixture de prueba y se repitió la exportación con el diálogo real mediante `native_smoke --png-only <directorio>`.

La prueba interactiva se realizó en Windows x86_64. Los checks Cargo se agregaron a la matriz Windows/macOS existente de CI; no se afirma haber ejecutado aquí diálogos de macOS/Linux.

## Web

- `WebPlatform` se compila a `wasm32-unknown-unknown`. Usa `web-sys`, `File.text()`, Blob y `localStorage`; no usa `@tauri-apps/*`.
- El input de archivos se adjunta al DOM, distingue selección/cancelación y retira nodos y callbacks al terminar. Se conserva el límite JFF de 5.000.000 unidades UTF-16; los archivos evidentemente demasiado grandes se descartan antes de leer el texto.
- Guardar y Guardar como inician descargas XML con bytes UTF-8 exactos; exportar conserva los bytes PNG. No se inventa una ruta local. Los anchors se eliminan y las URLs Blob se revocan con demora, después de iniciar la descarga. El navegador no permite confirmar si el usuario finalmente conserva un archivo descargado.
- `BeforeUnloadGuard` añade protección al marcar el documento sucio; al limpiar o destruir el guard elimina el listener. La prueba de navegación real confirma que el usuario puede cancelar la salida.
- El formato de recuperación mantiene la clave `jauto:recovery-draft:v1` y los campos `automaton`, `fileName`, `filePath`. Los tests cubren persistencia tras recargar, limpieza, corrupción, cuota excedida y acceso denegado.

Catorce pruebas Playwright en Chromium ejecutan el WASM real, incluyendo selección, cancelación, errores de parseo/lectura, límites, Guardar/Guardar como, PNG, limpieza de URLs, fallos de Blob/storage, confirmación, alertas y beforeunload. El test PNG comprueba también los CRC de sus chunks y su decodificación como imagen de 1×1. Resumen en [phase4/browser-smoke.json](phase4/browser-smoke.json).

## Reproducción

```powershell
cargo test --workspace
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
cargo clippy -p jauto-platform --target wasm32-unknown-unknown --all-targets -- -D warnings
pnpm install --frozen-lockfile
pnpm exec playwright install chromium
pnpm test:platform-web
pnpm exec turbo run test typecheck lint --force
```

El CLI y la dependencia wasm-bindgen tienen la misma versión (`0.2.130`). `pnpm test:platform-web` construye el ejemplo, genera bindings, levanta un servidor local para los tests y lo cierra al terminar. Los binarios, bindings y artefactos temporales están ignorados por Git; los tests y resultados resumidos están versionados. Las pruebas de plataforma son integración directa, según el alcance de esta fase; no se usa `rust-anything` para simular efectos de disco o DOM.

Para repetir los diálogos nativos, ejecutar `cargo run -p jauto-platform --example native_smoke -- <directorio-absoluto-desechable>` y seguir las instrucciones del [README](../crates/jauto-platform/README.md). El ejemplo crea `source.jff`; seleccionar ese archivo, guardar copias dentro del directorio de prueba y cancelar los diálogos indicados. Genera `progress.txt` y `result.json`. El PNG procede de un fixture: la rasterización del diagrama se implementa en fase 5.

## Cierre y siguiente etapa

Verificados 67 tests Rust del workspace, 312 tests TS heredados en 48 archivos y 14 pruebas adicionales de navegador; formato, Clippy nativo/WASM y las 24 tareas Turbo de test/typecheck/lint y builds requeridos aprobados sin caché. El árbol de dependencias de `jauto-platform` no contiene Tauri en ninguno de los targets inspeccionados.

La capa de servicios de fase 4 queda completa y operativa mediante sus harnesses sin Tauri. El editor Vue/Tauri sigue disponible durante la migración. Fase 5 debe inyectar estos servicios en el editor Dioxus, actualizar el guard al editar/guardar/restaurar, limpiar recuperación al guardar/descartar y conectar la protección del cierre nativo y los menús. No se ha sustituido todavía el frontend.
