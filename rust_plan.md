# Plan de migración de Jauto a Rust (`rust-anything` + Dioxus)

**Fecha:** 2026-12-09  
**Rama base:** `develop`  
**Objetivo:** Migrar el núcleo de dominio, intercambio `.jff` y simulación de Jauto a Rust verificado conductualmente con [`rust-anything`](file:///C:/Programacion/rust-anything-main/rust-anything-main/README.md), y reescribir la interfaz de usuario (`packages/ui`, `apps/web`, `apps/desktop`) en **Dioxus** (Web + Desktop), manteniendo la compatibilidad con JFLAP 7.1 definida en [docs/COMPATIBILITY.md](docs/COMPATIBILITY.md).

---

## 1. Alcance y división de responsabilidades

La migración se divide en dos estrategias técnicas distintas porque las herramientas cubren capas diferentes:

| Capa actual en Jauto | Volumen aprox. | Destino en Rust | Herramienta de migración y verificación |
| --- | ---: | --- | --- |
| `packages/core` | 37 archivos (~2,391 líneas) | `crates/jauto-core` | **`rust-anything`** (`analyze`, `bridge`, `record`, `diff`, `fuzz`, `gate`) |
| `packages/jff` | 31 archivos (~1,665 líneas) | `crates/jauto-jff` | **`rust-anything`** + corpus oficial JFLAP 7.1 + `XMLCodec.decode` |
| `packages/simulator` | 18 archivos (~1,377 líneas) | `crates/jauto-simulator` | **`rust-anything`** (`record`, `diff`, `bench`, `--batch`, `gate`) |
| `packages/file-io` + `apps/desktop/src-tauri` | ~211 líneas TS + ~224 líneas Rust | `crates/jauto-platform` | Reescritura / consolidación directa en Rust (`rfd`, `std::fs`, `web-sys`) |
| `packages/ui` + `apps/web` + `apps/desktop` (renderer) | ~5,887 líneas Vue/TS/CSS | `crates/jauto-ui` + `apps/jauto-web` + `apps/jauto-desktop` | Reescritura manual en **Dioxus** (`rust-anything` **no** porta UI Vue/DOM/Canvas) |

> [!IMPORTANT]
> **`rust-anything` no traduce código automáticamente ni migra UI.** Su rol en este plan es generar los puentes y arneses de prueba contra el código TypeScript actual para demostrar que el comportamiento de cada unidad Rust es idéntico al de Jauto en TS antes de retirar la versión original.

---

## 2. Arquitectura objetivo del Workspace Cargo

Al finalizar la migración, el repositorio pasará de monorepo `pnpm` + Turborepo + Tauri a un workspace Cargo unificado (pudiendo coexistir temporalmente en paralelo dentro de `rust/` y `crates/` durante la transición):

```text
jauto/
  Cargo.toml                  # Workspace Rust definitivo
  crates/
    jauto-core/               # Modelos (FA, PDA, TM), grafo, validación, CommandHistory, RE, gramáticas, transductores, L-systems, pumping, bloques TM
    jauto-jff/                # Parser y serializador XML estricto (.jff JFLAP 7.1)
    jauto-simulator/          # Runners DFA, NFA, PDA, TM (1-8 cintas) y building blocks
    jauto-platform/           # Trait FileService + recuperación de borradores + diálogos (Web y Desktop)
    jauto-ui/                 # Componentes Dioxus, estado con Signals, lienzo, atajos, exportación PNG, CSS
  apps/
    jauto-web/                # Binario WASM (dioxus-web)
    jauto-desktop/            # Binario nativo Windows/macOS/Linux (dioxus-desktop + rfd + menús nativos)
  rust/                       # Workspace temporal generado por `rust-anything` durante la verificación TS ↔ Rust
```

---

## 3. Reglas técnicas y restricciones de `rust-anything`

Antes de iniciar el código, se deben fijar las siguientes decisiones de diseño en `rust/DECISIONS.md` según las capacidades reales verificadas en `rust-anything`:

1. **Frontera pura sin callbacks, `void` ni métodos de instancia complejos** ([docs/types.md](file:///C:/Programacion/rust-anything-main/rust-anything-main/docs/types.md)):
   - `rust-anything` rechaza funciones que retornan `void`/`undefined`, parámetros con callbacks/funciones y genéricos no acotados a datos.
   - Clases o closures con estado como `CommandHistory` y `SimulationRunner` (`createDFARunner`, `createNFARunner`, `createPDARunner`, `createTMRunner`) deben exponerse a `rust-anything` mediante funciones puras serializables (por ejemplo `step_snapshot(state, automaton)` y `run_to_completion(automaton, input, budget)`) o envoltorios de estado explícito antes de ejecutar `bridge`.
2. **Verificación vía Node (`napi-rs`) y entrega como crates Rust puros / WASM**:
   - En `rust-anything`, el flujo TS/JS más maduro (`record --from-tests`, `diff`, `fuzz`, `bench`, `gate`) usa el puente `napi-rs` en Node.
   - El flujo de trabajo recomendado es: **grabar y certificar cada módulo vía `rust-anything` con Node**, y una vez aprobado `gate`, promover el código limpio de `src/port.rs` a los crates definitivos (`crates/jauto-*`) sin dependencia de Node/N-API, manteniendo las mismas suites de casos como tests `cargo test`.
3. **Consideraciones de plataforma (Windows)**:
   - Según [docs/STATUS.md](file:///C:/Programacion/rust-anything-main/rust-anything-main/docs/STATUS.md), `record --sandbox` y `profile --hotpath` no están disponibles/probados en Windows. Los casos de prueba deben ejecutarse sobre copias limpias y sin efectos secundarios en disco/red.

---

## 4. Plan de ejecución por fases

### Fase 0 — Preparación, línea base y adaptadores de frontera

**Meta:** Tener `rust-anything` operativo sobre `Jauto`, línea base de pruebas en verde y fronteras TS listas para grabar casos.

- [x] Instalar `rust-anything` (desde `C:\Programacion\rust-anything-main\rust-anything-main` con `cargo install --path .` o binario precompilado) y ejecutar `rust-anything doctor`. *(Validado: `rust-anything 5.2.0` compilado e instalado con `rustc 1.100.1`; `doctor` confirma `cargo 1.100.1`, `node v22.22.3` compatible con `engines.node` y servidor MCP activo con 34 herramientas; integraciones externas de agentes y targets Android/WASM opcionales pendientes para fases posteriores).*
- [x] Ejecutar `pnpm test`, `pnpm typecheck`, `pnpm lint` y `pnpm --filter @jauto/ui bench` para fijar la línea base actual. *(Ejecutado en la rama de trabajo `re-develop`, distinta de la base prevista `develop`; ver [rust/BASELINE.md](docs/migration/BASELINE.md). Verificación final sin caché: 244 tests, typecheck y lint correctos; medias de 1,0723 ms indexado, 25,6285 ms render y 0,6295 ms DFA).*
- [x] Ejecutar `rust-anything analyze .` sobre `packages/core`, `packages/jff` y `packages/simulator` para generar el mapa de unidades, riesgos y orden de portado. *(Inventario completo en [rust/analysis.json](docs/migration/reports/analysis.json): 52 archivos, 35 unidades, 25 ready, 10 caution, 0 blocked y 0 errores de parseo).*
- [x] Crear adaptadores TS de fachada pura (sin mutación oculta ni callbacks) para:
  - `CommandHistory` (aplicar/deshacer/rehacer sobre un estado serializable de documento).
  - Los 4 runners de `packages/simulator` + `runTuringBlockMachine`.
- [x] Inicializar `rust/DECISIONS.md` documentando: política de errores (`Result<T, String>` mapeando clases JS), manejo de `NaN`/coordenadas finitas y representación de `Set`/orden de claves JSON.

**Resultado de fase 0 (2026-12-09):** Las seis funciones de `migration-history.ts` y `migration-runners.ts` se aceptan en puentes N-API sin exports retenidos. `scripts/verify-rust-boundaries.ps1` reproduce la grabación de 55 casos desde las suites reales y comprueba el código de salida de los tests. Las clases originales siguen requiriendo estas fachadas; `ids.ts` necesitará estado explícito en fase 1. No se han implementado ni aprobado ports Rust todavía. Evidencias, comandos, riesgos y próximo bloque en [rust/BASELINE.md](docs/migration/BASELINE.md).

**Criterio de salida:** `rust-anything analyze` lista todas las unidades de `core`, `jff` y `simulator` sin bloqueos estructurales en sus interfaces públicas.

---

### Fase 1 — Migración de `@jauto/core` → `crates/jauto-core`

**Alcance:** ~2,391 líneas en `packages/core/src/`.

**Avance verificado:**
- [x] Workspace Cargo y modelos serde FA/PDA/Turing en `crates/jauto-core`; `createEmptyAutomaton` certificado: 155/155 casos, fuzz 91/91 y `gate` aprobado. Corpus reproducido en `cargo test`; ver [rust/PHASE1.md](docs/migration/PHASE1.md).
- [x] IDs con estado explícito y prevención de colisiones: 208/208 casos, fuzz 98/98 y gate aprobado; promovidos a `crates/jauto-core/src/ids.rs` con corpus permanente.
- [x] Operaciones de grafo, alfabetos y validación: 239/239 casos, fuzz 495/495, cobertura TS 100% y gate aprobado; corpus permanente en `jauto-core`.
- [x] Comandos e historial: 73/73 casos, fuzz 200/200 y gate aprobado; incluye índices exactos al deshacer, batches y reemplazos, con corpus permanente.
- [x] Regex y transformaciones FA: parser/formateador, operaciones de AST, Thompson, determinización, minimización y eliminación GNFA certificados con gate; corpus permanentes en `jauto-core`.
- [x] Gramáticas, transductores, L-systems y pumping certificados con gate y corpus permanentes; modelos recursivos de bloques TM verificados por serde (el TS sólo define interfaces, sin exports ejecutables). El runner de bloques sigue en fase 3.

**Orden sugerido de unidades en `rust-anything`:**
1. **Modelos, IDs y grafo** (`types.ts`, `ids.ts`, `graph.ts`, `alphabets.ts`, `validation.ts`):
   - Enums discriminados en Rust (`Automaton::Fa`, `Automaton::Pda`, `Automaton::Turing`) con `serde`.
   - Generación de IDs sin colisiones y validaciones estructurales (`validate`, `validateStructure`, `isDeterministic`, `isComplete`, `hasUnreachableStates`).
2. **Sistema de comandos e historial** (`commands/*.ts`):
   - `AddState`, `RemoveState` (preservando índices exactos al deshacer), `MoveState`, `UpdateState`, `AddTransition`, `RemoveTransition`, `UpdateTransition`, `Batch`, `ReplaceAutomaton`, `CommandHistory`.
3. **Lenguajes regulares y transformaciones FA** (`regular-expression.ts`, `fa-transformations.ts`):
   - Parser/formateador de regex JFLAP, construcción de Thompson (`regularExpressionToNFA`), determinización (`determinize`), minimización (`minimizeDFA`) y eliminación de estados GNFA (`finiteAutomatonToRegularExpression`).
4. **Familias extendidas de JFLAP** (`grammar.ts`, `transducers.ts`, `l-system.ts`, `pumping-lemma.ts`, `turing-blocks.ts`):
   - Clasificación de gramáticas, Earley y CYK.
   - Máquinas de Mealy/Moore (`runTransducer` con salida inicial de Moore).
   - Derivación de L-systems y validadores/generadores de lemas de bombeo.

**Validación con `rust-anything`:**
- Grabar casos con `record --from-tests -- pnpm --filter @jauto/core test` (cubre los 9 suites de `packages/core/__tests__/`).
- Ejecutar `fuzz` con semillas dedicadas para expresiones regulares, grafos cíclicos y coordenadas límite.
- Exigir `rust-anything gate` en verde para cada unidad antes de mover el código a `crates/jauto-core`.

**Criterio de salida:** 100% de casos grabados de `@jauto/core` coinciden en `diff` y pasan `gate`; `cargo test -p jauto-core` verde.

**Resultado de fase 1 (2026-12-09):** Completada en los dominios documentados en [rust/PHASE1.md](docs/migration/PHASE1.md): diez corpus permanentes con 2.252 casos coincidentes, gates de todos los puertos ejecutables aprobados y tipos de bloques TM verificados por serde. Validación conjunta: 36 tests Rust, clippy sin warnings, fmt correcto y 279 tests TS más tipos/lint sin caché. Cada funcionalidad se incorporó mediante un commit separado. Siguiente paso: fase 2 (`jauto-jff`); la ejecución de building blocks permanece en fase 3.

---

### Fase 2 — Migración de `@jauto/jff` → `crates/jauto-jff`

**Alcance:** ~1,665 líneas en `packages/jff/src/`.

**Avance verificado:**
- [x] Primitivas XML y errores tipados en `jauto-jff`, con sesión TS local opcional para verificación reproducible; 212 casos coincidentes y gate aprobado. Evidencia en [rust/PHASE2.md](docs/migration/PHASE2.md).
- [x] Importación/exportación FA, PDA y TM de 1–8 cintas.
- [x] Familias extendidas y building blocks.
- [x] Corpus oficial, gate de intercambio con 491 casos y reapertura externa de 15 exportaciones con JFLAP 7.1. JFLAP admite 1–5 cintas; el rechazo de 8 se verifica por separado y Jauto conserva 1–8. Fase 2 terminada.

**Implementación en Rust:**
- Reemplazar `fast-xml-parser` por `quick-xml` + `roxmltree` (sin soporte de DTD ni entidades custom, manteniendo el límite TS de 5.000.000 unidades UTF-16 en importación).
- Preservar **exactamente** las reglas de [docs/COMPATIBILITY.md](docs/COMPATIBILITY.md):
  - Escape estricto de texto XML y rechazo de caracteres prohibidos por XML.
  - Preservación de espacios en blanco semánticos en símbolos de transición y notas.
  - Mapeo determinista de IDs internos a enteros únicos compatibles con JFLAP en exportación, actualizando extremos `from`/`to`.
  - Soporte completo para `fa`, `pda`, `turing` (1–8 cintas), `turing-blocks`, `re`, gramáticas, Mealy/Moore, L-systems y archivos de pumping.
  - Retorno estructurado de advertencias (`JFFValidationWarning`) y errores (`JFFParseError`).

**Validación con `rust-anything` + conformance:**
- Grabar con `record --from-tests -- pnpm --filter @jauto/jff test` e inyectar todos los fixtures oficiales de `packages/jff/__tests__/fixtures/official/` mediante `--inputs`.
- Verificar round-trip bit/estructura equivalente contra TS con `rust-anything diff` y `gate`.
- **Prueba externa obligatoria:** reabrir `.jff` generados por `jauto-jff` con `JFLAP7.1_With_Source.jar` (`file.XMLCodec.decode`), repitiendo la verificación documentada en [docs/conformance/JFLAP_7_1.md](docs/conformance/JFLAP_7_1.md).

**Criterio de salida:** Todos los fixtures oficiales y tests de `@jauto/jff` pasan `gate` y abren sin errores en JFLAP 7.1.

**Resultado:** cumplido para los 13 fixtures oficiales y las exportaciones representativas; 703 casos de fase 2 coinciden con TS. La prueba externa confirma el límite de 5 cintas de JFLAP 7.1; los casos de 6–8 mantienen round-trip en Jauto y no se declaran reabribles por ese destino.

---

### Fase 3 — Migración de `@jauto/simulator` → `crates/jauto-simulator`

**Alcance:** ~1,377 líneas en `packages/simulator/src/`.

**Avance verificado:**
- [x] Runners DFA, NFA, PDA, TM de 1–8 cintas y building blocks promovidos a `jauto-simulator`, con errores tipados y constructores sobre modelos de `jauto-core`.
- [x] Trazas, ramas, testigos, reinicio, cancelación y límites certificados contra TS: 450 casos y gate aprobado.
- [x] `run_batch` nativo con máquina compartida y sin serialización por paso: 495 casos y gate aprobado.
- [x] Fuzz: 990 casos incrementales y 1.181 de batch coincidentes. Benchmark de 32 palabras de 10.000 pasos: 34,43 ms TS frente a 8,48 ms Rust (4,06×); puente `--batch` con entradas retenidas/rayon, 1,18 ms (29,15×). Evidencias y condiciones en [rust/PHASE3.md](docs/migration/PHASE3.md).

**Implementación en Rust:**
- `dfa-runner`, `nfa-runner` (cierre-epsilon, transiciones multi-carácter con coincidencia por prefijos), `pda-runner` (pila inicial `Z`, exploración BFS deduplicada, límite explícito de configuraciones), `tm-runner` (1–8 cintas, perfiles de aceptación por estado final / parada, rechazo previo de TM no determinista o atajos no soportados) y `turing-block-runner`.
- Trazas completas idénticas al contrato actual: IDs de transición atravesados, configuraciones activas, identidades de rama, testigos de aceptación (`acceptingPath`) y estados terminales diferenciados (`accepted`, `rejected`, `step-limit`, `configuration-limit`, `invalid`, `canceled`).
- **Optimización batch nativa:** implementar un entrypoint de ejecución por lotes (`run_batch`) donde todas las palabras y pasos corran en un único ciclo en Rust (evitando serializar cada paso). En Desktop puede usar `rayon` o hilos estándar; en Web puede correr dentro de un Web Worker o síncrono por presupuesto.

**Validación con `rust-anything`:**
- `record --from-tests -- pnpm --filter @jauto/simulator test` + casos de estrés (ciclos epsilon, `run(0)`, presupuestos negativos, cadenas largas, PDA `a^n b^n`, TM 3 cintas `a^n b^n c^n` y `asfirst.jff`).
- Comparar tiempos con `rust-anything bench` (incluyendo `--batch` en 10,000 pasos de DFA).
- Aprobar `rust-anything gate`.

**Criterio de salida:** Paridad conductual 100% en `diff` y `gate` para todos los simuladores; mejora medida en ejecución por lotes respecto a los `74.13 ms` de TS.

**Resultado de fase 3 (2026-12-09):** completada en los dominios documentados: 945 casos permanentes coincidentes y ambos gates aprobados. La mejora usa comparación contemporánea de la misma carga (4,06× en `run_batch`); la línea base real registrada en fase 0 para una palabra de 10.000 pasos era 0,6295 ms, por lo que la cifra previa de 74,13 ms no se usa como denominador. Workspace verificado con 58 tests Rust y 312 tests TS más tipos/lint/formato/Clippy. La aplicación sigue usando TS hasta la integración posterior. Siguiente etapa: fase 4.

---

### Fase 4 — Plataforma I/O, almacenamiento y ciclo de vida (`crates/jauto-platform`)

**Alcance:** Sustituir `packages/file-io` (~211 líneas), `apps/desktop/src-tauri/src/lib.rs` (~224 líneas) y `apps/desktop/src/renderer/src/DesktopFileService.ts`.

**Avance verificado:**
- [x] `PlatformServices`, modelos y errores tipados; helpers JFF sobre `jauto-jff`, con diagnósticos y serialización previa a los efectos.
- [x] Desktop con `rfd` + `std::fs`, guardado directo/Guardar como, PNG y recuperación en app-data con reemplazo de checkpoints.
- [x] Web/WASM con selección/cancelación de archivos, descargas Blob, recuperación `localStorage` y guard de `beforeunload`.
- [x] Nueve tests de plataforma nativa, 14 tests con WASM real en Chromium y smoke de diálogos reales de Windows aprobados. Evidencias y reproducción en [rust/PHASE4.md](docs/migration/PHASE4.md).

- Definir un `trait PlatformServices` (o módulo condicional `#[cfg(target_arch = "wasm32")]` / `#[cfg(not(target_arch = "wasm32"))]`) con:
  - `open_jff() -> Result<Option<OpenedFile>, PlatformError>`
  - `save_jff(default_name, content, current_path) -> Result<Option<SavedFile>, PlatformError>`
  - `export_png(bytes, default_name) -> Result<bool, PlatformError>`
  - `confirm_dialog(message) -> bool` y `show_error_dialog(message)`
  - `save_recovery_draft` / `load_recovery_draft` / `clear_recovery_draft` (`localStorage` en Web; archivo en carpeta de datos de app o almacenamiento webview en Desktop).
- En **Desktop (`apps/jauto-desktop`)**: usar `rfd` + `std::fs` directamente desde Rust (sin serialización IPC de Tauri para archivos ni PNG).
- En **Web (`apps/jauto-web`)**: usar `web-sys` / `gloo-file` / `<input type="file">` y descarga de `Blob` para `.jff` y `.png`, además de `beforeunload` para proteger trabajo sin guardar.

**Criterio de salida:** Abrir, Guardar, Guardar como, Exportar PNG y recuperación de borradores funcionan en Web y Desktop sin depender de `@tauri-apps/*`.

**Resultado de fase 4 (2026-12-13):** capa Rust completa y verificada en harnesses nativo/Web sin Tauri; 67 tests Rust, 312 tests TS heredados y 14 de navegador aprobados, junto con formato, Clippy nativo/WASM y tipos/lint. CI incorpora el workspace Rust y las pruebas WASM/Chromium. Los servicios Vue/Tauri permanecen operativos hasta el reemplazo e integración del frontend Dioxus de fase 5; no se declara retirada esa interfaz.

---

### Fase 5 — Migración del Frontend a Dioxus (`crates/jauto-ui`, `apps/jauto-web`, `apps/jauto-desktop`)

**Alcance:** ~5,887 líneas entre `packages/ui`, `apps/web` y `apps/desktop/src/renderer`.

**Implementación y pruebas:** editor compartido Dioxus disponible en Web y Desktop; validación local Windows/Chromium y correcciones de recuperación, modales y resize documentadas en [rust/PHASE5.md](docs/migration/PHASE5.md). Suite: 74 pruebas Rust, 20 del editor Web, 14 de plataforma Web y 312 heredadas TS. Benchmark 500/4.000 con recorte y paridad PNG nativo/WASM verificados. La retirada de Vue/Tauri y la distribución se mantienen en fase 6.

> [!NOTE]
> **`rust-anything` no aplica en esta fase.** Se realizará como reescritura directa en Dioxus (0.6+/0.7+), validada con tests unitarios/componentes y pruebas de interacción manuales y automatizadas en WebView/navegador.

#### 5.1 Mapeo de estado (Pinia → Dioxus Signals)
| Store actual (Pinia) | Equivalente Dioxus (`crates/jauto-ui/src/state/`) | Responsabilidades clave |
| --- | --- | --- |
| `stores/document.ts` | `DocumentState` (`Signal` en contexto) | `current_view`, `automaton`, `file_name`, `file_path`, `document_id`, `revision`, `saved_revision`, `is_dirty()`, `selected_element`, `active_tool`, `held_modifier`, `import_warnings`, flush de borradores del inspector y `recovery-draft` |
| `stores/history.ts` | `HistoryState` (`Signal` sobre `jauto_core::CommandHistory`) | `dispatch`, `undo`, `redo`, `can_undo`, `can_redo` restaurando revisión exacta |
| `stores/simulation.ts` | `SimulationState` (`Signal` sobre `jauto_simulator`) | Cursor de replay independiente del execution head, límite de 10,000 pasos retenidos, trazas, `batch_results`, temporizador `Play/Pause` (con `async`/intervalo compatible Web y Desktop), invalidación ante ediciones semánticas |
| `stores/theme.ts` | `ThemeState` | Tema claro/oscuro sincronizado con CSS variables (`variables.css`, `base.css`) |

#### 5.2 Mapeo de componentes UI
- `HomePage` (selección `fa`, `pda`, `turing`, `Resume current document`, `Open File`).
- `EditorView` (layout responsive, avisos de importación, toggle colapsable del inspector).
- `Toolbar` (herramientas `select`, `add-state`, `add-transition`, `delete`, indicadores de modificador Shift/Ctrl, Undo/Redo, botón **Save** visible y funcional en Web y Desktop — cerrando ítem de `pendientes.txt`).
- `InspectorPanel` (edición de nombre, inicial/final, transiciones FA/PDA/TM 1–8 cintas; flush garantizado al cambiar selección, guardar, iniciar simulación o deshacer; resolver foco automático al crear nodos/aristas de `pendientes.txt`).
- `SimulationControls` (input individual, Step/Previous/Next/Play/Pause/Reset/Stop, vista de pila PDA, cinta/cabezal TM, ramas activas, testigo de aceptación y testing por lotes).
- `ConversionTools` (diálogo modal para NFA→DFA, minimización DFA, FA→RE y RE→NFA).
- `SemanticDiagramPanel` (panel nativo accesible con controles HTML estándar y anuncios ARIA para operar el grafo sin ratón).

#### 5.3 Estrategia para el Lienzo (`AutomatonCanvas`) y Exportación PNG
El equivalente de `AutomatonCanvas.vue` + `useCanvasRenderer.ts` + `transitionGeometry.ts` + `renderIndex.ts` + `usePanZoom.ts` + `useInteractionManager.ts` + `diagramExport.ts` es la pieza de mayor complejidad visual. Opciones en Dioxus:

- **Opción recomendada — SVG interactivo declarativo en Dioxus + rasterizador Rust (`resvg` + `tiny-skia`) para PNG:**
  - En Dioxus (tanto `dioxus-web` como `dioxus-desktop`), el `<svg>` nativo soporta eventos `onpointerdown`, `onpointermove`, `onpointerup`, `onpointercancel`, `onwheel`, curvas cuadráticas de Bézier (`<path>`), auto-lazos y texto nítido en cualquier HiDPI sin escribir bindings frágiles a `CanvasRenderingContext2D`.
  - La lógica de geometría (`transitionGeometry`, `renderIndex`, *viewport culling* por bounding box y hit-testing) se escribe una sola vez en Rust puro dentro de `crates/jauto-ui`.
  - Para **exportación PNG**, generar el SVG de diagrama completo usando `get_diagram_bounds` y rasterizarlo en Rust puro con `resvg` + `tiny-skia` produce exactamente el mismo PNG en Web y Desktop sin depender del DOM.
  - *Nota de rendimiento:* validar con el benchmark de 500 estados / 4,000 transiciones; si un `<svg>` con 4,500 nodos DOM resulta lento al arrastrar en WebKit/WebView2, usar un `<canvas>` 2D vía `web-sys` en Web / `document::eval` o `vello`/`tiny-skia` sobre buffer de imagen solo para el fondo estático + capa SVG para el elemento en arrastre.

#### 5.4 Shell Desktop (`apps/jauto-desktop`) y Atajos Globales
- Configurar menús nativos (`File`, `Edit`, `View`) con `muda` conectado al loop de eventos de `dioxus-desktop` (replicando todos los comandos de `applicationCommands.ts`: `menu:home`, `menu:new-*`, `menu:open`, `menu:save`, `menu:save-as`, `menu:export-png`, `menu:undo`, `menu:redo`).
- Interceptar el evento de cierre de ventana (`CloseRequested`) para ejecutar la misma protección `Save / Discard / Cancel` cuando `is_dirty == true`.
- Centralizar las guardas de teclado (`isEditableKeyTarget`, IME `isComposing`, modificadores) para que `Backspace`/`Delete` dentro del inspector o controles nunca borren estados del lienzo.

**Criterio de salida:** Paridad completa de edición, accesibilidad, simulación, atajos, exportación PNG, recuperación de borradores y menús desktop respecto a la versión Vue/Tauri.

---

### Fase 6 — Validación integral, rendimiento, empaquetado y corte

**Estado 2026-12-14:** matriz Web/Windows/macOS aprobada, incluido arranque de la aplicación extraída del DMG universal. Corte aplicado: Rust/Dioxus predeterminado, fuentes heredadas retiradas de Git, corpus e informes conservados. Evidencia, límites y reproducción en [docs/PHASE6.md](docs/PHASE6.md).

- [x] **Suite de pruebas Rust:** `cargo test --workspace` + `cargo clippy --workspace --all-targets -- -D warnings` + `cargo fmt --check`. *(76 pruebas locales aprobadas.)*
- [x] **Benchmarks comparativos:** Reproducidos los casos de [performance.bench.ts](https://github.com/AugustoOM/Jauto/blob/vue-tauri-backup-0.3.0/packages/ui/benchmarks/performance.bench.ts): indexado, preparación del diagrama 500/4.000 y batch DFA 10.000 pasos. Datos, diferencias de APIs y costes de snapshots en [docs/PHASE6.md](docs/PHASE6.md). Arrastre con 4.000 aristas visibles: P95 inicial de 35,6 ms, 18,7 ms tras optimizar y 21,1 ms en la ejecución final.
- [x] **Build y smoke tests de plataformas:**
  - Web: `dx build --platform web --release` (SPA estática lista para Nginx/Docker).
  - Desktop: `dx bundle --platform desktop` para Windows (`.msi`/`.exe`) y macOS (`.dmg`/universal), probando abrir/guardar `.jff`, cierre con cambios pendientes y exportación PNG.
- [x] **Corte (Cutover):**
  - [x] Etiquetar la última versión Vue/Tauri en `git` como respaldo: `vue-tauri-backup-0.3.0` (`72378e7`).
  - [x] Retirar fuentes de `packages/*` (TS/Vue), `apps/web`, `apps/desktop`, `pnpm-workspace.yaml`, `turbo.json` y los proyectos temporales `rust/` después de aprobar toda la matriz. Corpus permanentes en los crates e informes en `docs/migration`; caches locales retirados del control de versiones e ignorados.

---

## 5. Estimación de esfuerzo y riesgos principales

### Esfuerzo estimado (1 desarrollador asistido por agente)
| Fase | Tiempo estimado | Notas |
| --- | --- | --- |
| Fase 0 (Setup, análisis, adaptadores) | 2 – 4 días | Adaptar interfaces con estado a DTOs puros para `rust-anything` |
| Fase 1 (`jauto-core`) | 1.5 – 2.5 semanas | Incluye RE, NFA→DFA, minimización, gramáticas, transductores, L-systems, pumping |
| Fase 2 (`jauto-jff`) | 4 – 7 días | Validación XML estricta y prueba cruzada con `JFLAP7.1_With_Source.jar` |
| Fase 3 (`jauto-simulator`) | 1 – 1.5 semanas | Incluye trazas exactas, BFS deduplicado de PDA y runner batch |
| Fase 4 (`jauto-platform`) | 3 – 5 días | Web File API + Desktop `rfd`/menús nativos/cierre protegido |
| Fase 5 (`jauto-ui` en Dioxus) | 4 – 7 semanas | Parte más costosa: lienzo interactivo, inspector, simulador, accesibilidad, PNG |
| Fase 6 (QA, benchmarks, CI/release) | 1 – 1.5 semanas | CI multiplataforma (`dx build` / `dx bundle`) y smoke tests |
| **Total estimado** | **9 a 14 semanas** | Tiempo completo (~2.5 a 3.5 meses) |

### Riesgos y mitigaciones
1. **Diferencias sutiles de `rust-anything` entre Node (`napi`) y el crate final WASM/Desktop:**
   - *Mitigación:* Convertir toda la batería de `cases.jsonl` generada por `rust-anything` en tests permanentes de `cargo test` ejecutables tanto en nativo como en `wasm32-unknown-unknown` (`wasm-bindgen-test`).
2. **Rendimiento del `<svg>` de Dioxus en diagramas masivos (500+ estados / 4,000+ transiciones):**
   - *Mitigación:* Aplicar *viewport culling* desde la Fase 5.3 y medir temprano con el benchmark de 500/4,000; si el DOM SVG supera el presupuesto de frame (`16–24 ms`), migrar el trazado del grafo a `<canvas>` 2D o buffer rasterizado `tiny-skia` dejando solo overlays interactivos en HTML/SVG.
3. **Pérdida de accesibilidad del editor semántico o atajos de teclado al dejar Vue:**
   - *Mitigación:* Mantener `SemanticDiagramPanel` como HTML nativo con roles/labels ARIA dentro de Dioxus y replicar las pruebas de guardas de teclado (`keyboard.test.ts`) y ciclo de vida de documentos (`document-lifecycle.test.ts`).
4. **Madurez de `dioxus-desktop` en menús nativos y firma de binarios respecto a Tauri 2:**
   - *Mitigación:* Prototipar en la Fase 4 el flujo completo de menú nativo (`muda`) + `CloseRequested` + `rfd` antes de construir toda la UI de Fase 5; reutilizar los flujos de firma/notarización de GitHub Actions documentados en `docs/RELEASING.md`.
