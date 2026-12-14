# Comparación de la interfaz de Jauto

Capturas de página completa en Chromium, ventana de 1440 × 900 px, inglés y tema oscuro. Se crearon dos estados en (230,190) y (480,190), se conectaron con ε, se seleccionó el segundo y se abrió Conversiones antes de iniciar la simulación. Las fuentes remotas se bloquearon para reproducir el inicio sin conexión.

| Pantalla | Vue en master, db84eae | Dioxus inicial, fc4e0e3 | Rediseño |
| --- | --- | --- | --- |
| Inicio | [Vue](vue/home.png) | [Dioxus](before/home.png) | [Dioxus](after/home.png) |
| Editor vacío | [Vue](vue/empty.png) | [Dioxus](before/empty.png) | [Dioxus](after/empty.png) |
| Grafo | [Vue](vue/graph.png) | [Dioxus](before/graph.png) | [Dioxus](after/graph.png) |
| Inspector | [Vue](vue/inspector.png) | [Dioxus](before/inspector.png) | [Dioxus](after/inspector.png) |
| Diálogo | [Vue](vue/dialog.png) | [Dioxus](before/dialog.png) | [Dioxus](after/dialog.png) |
| Simulación | [Vue](vue/simulation.png) | [Dioxus](before/simulation.png) | [Dioxus](after/simulation.png) |

## Otras pantallas

- [Inicio](tablet/inicio.png), [propiedades](tablet/propiedades.png) y [simulación](tablet/simulacion.png) con entrada táctil emulada en Chromium, 768 × 1024, español y tema claro.
- [Aplicación de Windows](windows.png) en WebView2, con perfil y archivos de prueba aislados.
- [Editor con zoom al 200 %](zoom.png) en Chromium. La ventana de 1440 × 900 ofrece 720 × 450 píxeles CSS. Los paneles se pueden desplazar verticalmente.

## Verificación del rediseño

| Etapa | Evidencia |
| --- | --- |
| 1. Referencias | Seis capturas por versión y tres corridas de los dos escenarios de rendimiento. |
| 2. Base común | Pruebas del catálogo, plurales, foco de teclado, persistencia del tema y separación de preferencias y recuperación. |
| 3. Inicio y archivo | Creación de las tres familias, idioma guardado, abrir, guardar como, cancelar, descartar y reanudar. |
| 4. Espacio de trabajo | Borrador al plegar el inspector, foco al cerrarlo, conversión reversible, redimensionado y panel superpuesto. |
| 5. Gestos | Desplazamiento en ambos ejes, anclaje del zoom, umbral de arrastre, bucles intencionales, cancelar, pérdida de captura y dos punteros. |
| 6. Simulación | Reproducción, avance y retroceso, pila, cintas, entrada individual y lotes, movimiento reducido, cambio de idioma y tema en plena traza. |
| 7. Regresión | Recorrido solo por teclado desde el inicio hasta la descarga, nombres largos, recuperación de espacios y Unicode, coordenadas inválidas y hash del PNG completo. |

Se probaron 1440 × 900, 1280 × 720, 1024 × 768, 768 × 1024 y 640 × 360 con ambos idiomas y temas. Las pruebas de pantalla están en [redesign.spec.mjs](../../crates/jauto-ui/tests/browser/redesign.spec.mjs) y las de punteros en [gestures.spec.mjs](../../crates/jauto-ui/tests/browser/gestures.spec.mjs).

Resultados locales del 14 de diciembre de 2026

- Pasaron 79 pruebas Rust del workspace, 39 del editor en Chromium y 14 de la plataforma web. También pasaron `cargo fmt --all -- --check` y `pnpm lint`. Se ejecutó `pnpm bench:rust`.
- En el tema claro, el contraste de texto principal, secundario, azul y rojo frente a la tarjeta fue de 16,17, 6,09, 4,97 y 4,79 a 1. En oscuro fue de 12,94, 7,19, 6,44 y 6,37 a 1. El botón azul con texto blanco dio 4,98 a 1. Estas mediciones de la paleta base no son una auditoría completa de accesibilidad.
- Los nombres largos se abrevian dentro del círculo. Se comprobó que la etiqueta accesible, el inspector y el archivo guardado mantienen el nombre completo, los espacios y Unicode.
- El CLI 0.7.11 emite un aviso de diferencia de versión con Dioxus 0.7.10 al compilar. Se mantuvieron las versiones [fijadas en la migración](../PHASE6.md) y la compilación de producción terminó correctamente.

En Windows se compiló el binario con `cargo build -p jauto-desktop --locked`. La prueba automatizada de WebView2 abrió un autómata, creó y renombró un estado, cambió idioma y tema, ejecutó la simulación y canceló tanto la vuelta a inicio como el cierre con Ctrl+W. Se verificó el archivo de preferencias en un directorio temporal.

**Pendiente de comprobación física.** Los eventos de mouse, rueda, pellizco y contacto se generaron por software. Quedan la prueba con trackpad y tablet físicos, la navegación del menú nativo con dispositivos reales y la ejecución de esta versión en macOS. Los diálogos propios del sistema operativo conservan su idioma.

## Rendimiento inicial

La compilación de producción de Dioxus se reconstruyó con `pnpm build:web`. Se ejecutó `pnpm exec playwright test -c crates/jauto-ui/tests/browser/playwright.config.mjs performance --repeat-each=3` en Windows. Chromium usó una ventana de 1280 × 900 y el grafo de 500 estados y 4000 transiciones. Pasaron las seis pruebas de arrastre y deshacer.

| Escenario | P95 de cada corrida en ms | Mediana de P95 |
| --- | --- | --- |
| Diagrama completo | 20,9 · 19,9 · 18,3 | 19,9 ms |
| Área visible | 18,1 · 18,0 · 17,9 | 18,0 ms |

La referencia de rendimiento es el editor SVG de la rama de trabajo. La versión Vue usa Canvas y se utilizó como referencia visual.

## Comparación final del arrastre

Tras reanudar el trabajo, el rendimiento de la compilación inicial también había variado. Para comparar en condiciones similares se sirvió su archivo WASM original (`fc4e0e3`) y luego el rediseño, con el mismo Chromium, dimensiones, grafo y pruebas. Pasaron los doce recorridos. Se mide el tiempo entre cuadros durante el arrastre, en milisegundos. Un valor menor es mejor.

| Escenario | P95 inicial, tres repeticiones | P95 final, tres repeticiones | Medianas | Variación |
| --- | --- | --- | --- | --- |
| Diagrama completo | 30,1 · 33,4 · 30,1 | 34,0 · 32,8 · 33,6 | 30,1 → 33,6 ms | +11,6 % |
| Área visible | 18,1 · 17,6 · 18,0 | 17,8 · 17,7 · 17,6 | 18,0 → 17,7 ms | −1,7 % |

Con recorte, el área de edición nueva mostró 40 estados y 455 aristas frente a 32 y 308. En el escenario completo, con los 500 estados y las 4000 aristas montados, el aumento de 3,5 ms supera el 10 % sugerido para investigar. Se conservaron las previsualizaciones de aristas incidentes y se agruparon las comparaciones de geometría en bloques de 64 elementos para reducir el trabajo de Dioxus.

Se probaron por separado tres variantes temporales en Chromium. Quitar el contorno de las etiquetas dio una mediana de P95 de 34,0 ms, fijar el lienzo en 520 px dio 34,1 ms y priorizar la velocidad de dibujo SVG dio 34,8 ms. Ninguna variante mejoró el resultado, por lo que se mantuvieron las etiquetas legibles y el lienzo adaptable. Queda una regresión medida en el caso de máxima densidad. Las diferencias entre sesiones impiden atribuirla a una única causa.
