# Jauto · Rediseño del frontend en Dioxus

**Estado** — Implementado en siete etapas. Ver [capturas, pruebas y limitaciones](docs/frontend/README.md). Rama de trabajo `re-develop` (`fc4e0e3`). Referencia visual y de interacción en `master` (`db84eae`).

El objetivo es que una persona pueda crear un autómata, conectar dos estados y probar una cadena sin tener que aprender atajos. Quien ya conoce Jauto debe poder seguir trabajando con los gestos de la versión Vue.

## Decisiones acordadas

- Conservar el [logo original](images/Logo.png), el rojo y el azul. Hay libertad para reorganizar las pantallas y modernizar los controles.
- Mantener Rust y Dioxus en la interfaz compartida de web y escritorio.
- Priorizar mouse, teclado y trackpad. En tablet se debe poder editar y simular sin teclado físico.
- Ofrecer **Español / English** mediante un selector visible en el inicio y en el editor.
- El plan se revisó antes de implementar. La distribución y los valores siguientes documentan el diseño propuesto.

## 1. Recuperar lo que funcionaba en master

| Área | Referencia en Vue | Cambio propuesto en Dioxus |
| --- | --- | --- |
| Inicio | `HomePage.vue` mostraba el logo, tres opciones de creación y la apertura de archivos. | Sustituir el eslogan y los símbolos de texto por el logo, tarjetas con iconos SVG y acceso directo al documento recuperable. |
| Editor | `EditorView.vue` mantenía lienzo y simulación juntos, con el inspector a la derecha. | Quitar la altura fija de 520 px del área de trabajo. Aprovechar la ventana y evitar que las acciones principales queden fuera de pantalla. |
| Herramientas | `Toolbar.vue` combinaba icono, etiqueta y estado temporal de los modificadores. | Separar herramientas persistentes de acciones puntuales. Mostrar qué hará el próximo gesto, con alternativas visibles a los atajos. |
| Navegación | `usePanZoom.ts` desplazaba en ambos ejes y aplicaba zoom alrededor del puntero. | Corregir el zoom actual, que ignora el eje horizontal y siempre toma el centro del lienzo. |
| Interacción | `AutomatonCanvas.vue` cancelaba el gesto al perder el foco. | Cubrir además la pérdida de captura, los toques simultáneos y los clics que hoy pueden crear un bucle accidental. |

Las fuentes Vue se pueden consultar con `git show master:packages/ui/src/components/HomePage.vue` y `git show master:packages/ui/src/composables/usePanZoom.ts`. El logo de la rama actual coincide byte por byte con `master:packages/ui/src/assets/logo.png`.

## 2. Propuesta visual

### Inicio

Usar una columna centrada de hasta 560 px, con idioma y tema en la esquina superior derecha. Mostrar el logo completo, una breve orientación y tres tarjetas apiladas con iconos de grafo, pila y cinta. Cada tarjeta completa es un botón. Indicar que las máquinas de Turing admiten de 1 a 8 cintas.

Dejar **Abrir archivo .jff** siempre visible. Si `can_resume()` lo permite, destacar **Continuar documento** con su nombre y distinguir un borrador recuperado de un archivo guardado. Mantener la referencia a JFLAP 7.1 en el pie de inicio.

### Editor de escritorio

```text
┌──────────────────────────────────────────────────────────────────────┐
│ Jauto    Archivo ▾    ejemplo.jff •         Guardar    Español ▾   ☾ │
├──────────────────────────────────────────────────────────────────────┤
│ Seleccionar  Estado  Transición  Eliminar  │ ↶ ↷ │ Conversiones │ ☷  │
├─────────────────────────────────────────────────┬────────────────────┤
│                                                 │ Propiedades      × │
│           → (q0) ───── a ─────▶ ((q1))          │ Nombre     q1      │
│                                                 │ □ Inicial  ☑ Final │
│                                                 │ X          Y       │
│  Ayuda de gestos             −   100 %   +   ⛶  │ Aplicar cambios    │
├─────────────────────────────────────────────────┤                    │
│ Simulación    Individual  Por lotes     Estado  │                    │
│ Entrada  [ ab ]    ◀   ▶   Paso   Detener       │                    │
└─────────────────────────────────────────────────┴────────────────────┘
```

- **Cabecera.** Logo para volver al inicio, menú Archivo con Nuevo, Abrir, Guardar como y Exportar PNG, nombre con indicador de cambios, Guardar destacado, idioma y tema. Compartir los comandos con el menú nativo y conservar la protección de cambios pendientes.
- **Barra.** Agrupar herramientas, historial y conversiones. Mostrar conversiones solo para autómatas finitos. Identificar el botón del inspector con icono, etiqueta accesible y estado expandido. Conservar el editor accesible de estados y transiciones a un clic o mediante teclado.
- **Lienzo.** Darle el espacio restante. Usar una cuadrícula tenue alineada al desplazamiento y la escala. En vacío, ofrecer Crear estado y una pista breve. Mantener zoom, porcentaje y Ajustar al diagrama fuera de la zona de edición de etiquetas.
- **Inspector.** Panel lateral plegable de unos 300 px con desplazamiento propio. Mostrar propiedades de la selección, agrupar las acciones por cinta y mantener a la vista los errores. Si falla la validación, conservar el borrador y enfocar el campo afectado.
- **Simulación.** Franja inferior plegable con entrada, reproducción, velocidad, paso y resultado. Expandir el detalle de ramas, pila, cintas o lotes sin desplazar toda la página. Mantener visibles los controles y el estado durante la reproducción.
- **Tablet y ventanas angostas.** Cuando las dos columnas dejen menos de 560 px al lienzo, convertir el inspector en un panel superpuesto que se pueda cerrar. Reunir acciones secundarias en un menú. Evitar que el teclado virtual cubra el campo activo. Reservar al menos 44 × 44 px por control táctil.

### Color, tipografía e iconos

Tomar como base `master:packages/ui/src/styles/variables.css`. Probar ambos temas desde el primer componente.

| Uso | Oscuro | Claro |
| --- | --- | --- |
| Fondo, panel y tarjeta | `#1b1b1b`, `#232323`, `#282828` | `#fafafa`, `#ffffff`, `#f0f0f0` |
| Texto principal | `#f0f0f0` | `#141414` |
| Acción principal con texto blanco | `#4263eb` | `#4263eb` |
| Foco, selección y enlaces | `#91a7ff` | `#3b5bdb` |
| Eliminación y errores | `#ff8787` sobre panel | `#c92a2a` sobre panel |

Recuperar el rojo `#e03131` para los acentos de peligro y el azul para la herramienta activa. Diferenciar inicio, aceptación, selección y ejecución mediante flecha, doble anillo, contorno y resaltado independiente. Una selección debe seguir mostrando si el estado está activo. Acompañar los resultados con texto e iconos.

Usar tipografía de sistema para la interfaz y monoespaciada para símbolos y cintas. Diseñar iconos SVG de trazo uniforme, con `currentColor` y nombres accesibles en los botones. Mantener intactos la fuente de exportación y el PNG generado.

## 3. Contrato de gestos y animaciones

| Intención | Mouse, teclado y trackpad | Tablet |
| --- | --- | --- |
| Seleccionar o mover | Clic para seleccionar. Arrastrar desde el estado conservando el punto de agarre. | Tocar para seleccionar. Arrastrar el estado con un dedo. |
| Crear estado | Clic derecho en espacio vacío o herramienta Estado y clic. Evitar superponer otro estado por accidente. | Elegir Estado y tocar el fondo. |
| Conectar | Mayús + arrastre o herramienta Transición. También admitir dos clics, origen y destino, con esa herramienta. | Elegir Transición y tocar origen y destino. Resaltar el origen mientras se espera el segundo toque. |
| Crear bucle | Salir del estado y volver a soltar sobre él, o elegir dos veces el mismo estado en modo Transición. | Dos toques intencionales sobre el mismo estado en modo Transición. |
| Desplazar | Rueda o dos dedos en ambos ejes, botón central o Espacio + arrastre. | Arrastrar el fondo en modo Seleccionar o desplazar con dos dedos en cualquier modo. |
| Acercar o alejar | Ctrl + rueda o pellizco del trackpad anclado al puntero. Los botones − y + usan el centro. | Pellizcar alrededor del punto medio de los dedos. Mantener los botones como alternativa. |
| Eliminar | Supr sobre la selección, herramienta Eliminar o Ctrl/Cmd + clic derecho sobre un elemento. | Seleccionar y pulsar Eliminar. Permitir deshacer de inmediato. |
| Cancelar | Escape, pérdida de foco o de captura, cambio de herramienta o documento. | Cancelación del puntero, botón Cancelar durante una conexión o inicio de gesto con dos dedos. |

**Reglas de implementación**

1. Separar los gestos transitorios del documento en un módulo Rust. Registrar identificadores de puntero, posición inicial, herramienta y fase. Dar prioridad a la navegación con dos dedos y descartar cualquier edición pendiente de ese gesto.
2. Probar umbrales iniciales de 4 px con mouse y 8 px con tacto, medidos en pantalla. Crear, borrar o confirmar al soltar. Recalcular con la posición final aunque falte el último evento de movimiento. Un arrastre válido genera una sola operación de historial. Cancelar deja el grafo intacto.
3. Normalizar las coordenadas respecto del SVG raíz y las unidades de rueda. Reutilizar `Viewport::world`, `zoom_at` y `fit`. Limitar la captura de gestos al lienzo. El desplazamiento de paneles y campos debe seguir siendo nativo.
4. Mostrar cursor, línea provisional y destino válido durante la conexión. Restituir herramienta y modificadores al terminar. Respetar edición de texto, composición IME, diálogos y atajos del sistema. Ofrecer ayuda breve con equivalencias para teclado y tacto.

**Movimiento propuesto.** Usar 100–150 ms para botones, foco visual y cambio de tema, y 160–200 ms para la entrada de paneles y diálogos. Animar opacidad y desplazamiento de superficies pequeñas. El foco de teclado aparece de inmediato. Durante el arrastre, el desplazamiento y el zoom directo, seguir al puntero sin interpolación. En simulación, resaltar únicamente los elementos afectados y cancelar el efecto anterior al avanzar, retroceder o detener. Respetar `prefers-reduced-motion` con cambios inmediatos y conservar toda la información visual.

## 4. Componentes e idiomas

Mantener Dioxus `0.7.10` y CLI `0.7.11`. Revisar el [catálogo oficial](https://dioxuslabs.com/components/) junto con la [selección existente para Jauto](docs/DIOXUS_COMPONENTS.md). Comprobar la compatibilidad con la rama `v0.7` antes de incorporar código del catálogo.

| Familia del catálogo | Aplicación en Jauto |
| --- | --- |
| Button, Toolbar, Toggle Group, Tooltip | Botones con icono y texto, grupos navegables con teclado y ayudas al enfocar. Reservar `aria-pressed` para herramientas con estado. |
| Dropdown Menu, Select, Dialog, Alert Dialog | Archivo, idioma, conversiones y cambios pendientes. Reutilizar el control de foco y la devolución al botón de origen. |
| Collapsible, Sheet, Tabs, Badge | Inspector, simulación individual o por lotes y resultados. Mantener los borradores al plegar. |
| Componentes propios | Logo, iconos del dominio, lienzo SVG, estados, transiciones, pila y cintas. Conservar `RenderIndex`, recorte por área visible y actualización de aristas incidentes. |

**Español e inglés**

- Crear un catálogo tipado en `crates/jauto-ui/src/i18n.rs` con parámetros y plurales. Usar una señal de idioma independiente del documento. Proponer la última elección guardada, luego el idioma del navegador o sistema y, si no coincide, inglés.
- Ofrecer **Español** y **English** en ambos idiomas. Cambiar en el momento títulos, botones, menús propios, ayudas, etiquetas accesibles, mensajes, resultados y atributo `lang`. Actualizar también las etiquetas de Jauto del menú nativo, que hoy se crea al arrancar. Los diálogos del sistema siguen su configuración regional.
- Mantener una clave de preferencias web y un archivo de preferencias de escritorio separados de la recuperación. Si el almacenamiento falla, conservar la elección durante la sesión.
- Mostrar diagnósticos conocidos mediante claves y parámetros. Conservar el detalle técnico original cuando provenga de una fuente externa. Preservar nombres, símbolos, espacios, cadenas, XML y códigos de movimiento `L/R/S`.
- Verificar que cambiar idioma o tema mientras se edita o reproduce conserve selección, borrador, historial, posición del lienzo, paso y estado de guardado.

## 5. Orden de implementación y criterios de cierre

Las rutas de código son relativas a [crates/jauto-ui](crates/jauto-ui/) salvo indicación contraria.

| Paso | Trabajo y archivos principales | Se considera terminado cuando… |
| --- | --- | --- |
| 1. Referencias | Capturar inicio, editor vacío, grafo, inspector, diálogo y simulación en ambas ramas. Registrar dimensiones, idioma, tema y tiempos de arrastre. | Hay referencias comparables para evaluar cambios visuales y de rendimiento. |
| 2. Base común | Organizar `assets/app.css` por secciones, introducir iconos y controles reutilizables, preferencias e idiomas en `src/lib.rs`, `src/platform.rs` e `i18n.rs`. | Ambos idiomas tienen las mismas claves y parámetros. Tema, contraste y foco funcionan en los controles básicos. |
| 3. Inicio y archivo | Actualizar `src/app.rs`, `src/desktop.rs` y `apps/jauto-desktop/src/main.rs` desde la raíz. Adaptar las pruebas que buscan el eslogan anterior. | Se puede crear cada familia, abrir, continuar, guardar, descartar y cancelar en ambos idiomas. |
| 4. Espacio de trabajo | Reorganizar `src/editor.rs` y `src/conversion.rs`. Separar barra, inspector, panel accesible y navegación del lienzo en componentes. | El editor aprovecha la ventana. Plegar y desplegar conserva los datos y devuelve el foco correctamente. |
| 5. Gestos | Extraer el manejo de punteros de `src/editor.rs`, reutilizar `src/geometry.rs` y confirmar ediciones mediante `src/state.rs`. | Pasan las pruebas de anclaje, cancelación, bucles intencionales, dos dedos y un único Deshacer por arrastre. |
| 6. Simulación y movimiento | Actualizar `src/simulation.rs`, indicadores SVG y transiciones CSS. | Se leen estados activos, pila y hasta ocho cintas. Reproducir, pausar y retroceder mantienen una única secuencia, incluso con movimiento reducido. |
| 7. Verificación | Ampliar [las pruebas de navegador](crates/jauto-ui/tests/browser/) y comparar web, escritorio y tablet con el paso 1. | Quedan registradas las capturas finales, resultados, mediciones y plataformas pendientes de comprobar. |

## 6. Validación

**Referencia local del 14 de diciembre de 2026.** Pasaron las 23 pruebas de Playwright sobre la compilación web de producción ya disponible, sin recompilarla. En Chromium a 1280 × 900, con 500 estados y 4.000 transiciones, se midieron estos intervalos entre cuadros durante el arrastre.

| Escenario | Mediana | Percentil 95 |
| --- | ---: | ---: |
| Diagrama completo ajustado | 16,8 ms | 19,8 ms |
| Solo elementos visibles | 16,4 ms | 18,1 ms |

Repetir los dos escenarios tres veces antes y después en el mismo equipo y comparar las medianas de los percentiles 95. Investigar aumentos sostenidos superiores al 10 % como criterio propuesto de revisión local. Separar estas mediciones del benchmark nativo y consultar las [mediciones de la migración](docs/PHASE6.md).

- [x] Probar 1440 × 900 y 1280 × 720 en escritorio, 1024 × 768 y 768 × 1024 en tablet. Revisar ambos idiomas y temas, nombres largos, zoom del navegador al 200 % y movimiento reducido.
- [x] Recorrer solo con teclado la creación de dos estados, su conexión, la simulación y el guardado. Comprobar foco visible, orden de tabulación, Escape y devolución del foco. Verificar contraste mínimo de 4,5 a 1 para texto normal y 3 a 1 para controles reconocibles.
- [x] Comprobar en Chromium que el punto bajo el cursor se desplace como máximo 1 px al hacer zoom y que cancelar o pellizcar no cree, mueva ni borre elementos.
- [ ] Repetir la validación de gestos con mouse, trackpad y tablet físicos.
- [x] Cubrir FA, PDA y Turing de 1 a 8 cintas, transiciones ε, lotes, conversiones, recuperación, deshacer/rehacer y exportación del PNG completo con su hash de referencia.
- [x] Fijar el idioma de las pruebas existentes, añadir recorridos en español e inglés y comprobar los nombres accesibles. Documentar las plataformas y el tipo de prueba en el informe.
- [ ] Completar la comprobación física de los menús, atajos y cierre protegido en macOS.

Comandos de verificación desde la raíz

```powershell
cargo fmt --all -- --check
pnpm lint
pnpm test
pnpm test:rust-ui
pnpm test:platform-web
pnpm bench:rust
cargo run -p jauto-desktop
```
