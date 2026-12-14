# Comparación de la interfaz de Jauto

Capturas de página completa en Chromium, ventana de 1440 × 900 px, inglés y tema oscuro. Se crearon dos estados en (230,190) y (480,190), se conectaron con ε, se seleccionó el segundo y se abrió Conversiones antes de iniciar la simulación. Las fuentes remotas se bloquearon para reproducir el inicio sin conexión.

| Pantalla | Vue en master, db84eae | Dioxus inicial, fc4e0e3 |
| --- | --- | --- |
| Inicio | [Vue](vue/home.png) | [Dioxus](before/home.png) |
| Editor vacío | [Vue](vue/empty.png) | [Dioxus](before/empty.png) |
| Grafo | [Vue](vue/graph.png) | [Dioxus](before/graph.png) |
| Inspector | [Vue](vue/inspector.png) | [Dioxus](before/inspector.png) |
| Diálogo | [Vue](vue/dialog.png) | [Dioxus](before/dialog.png) |
| Simulación | [Vue](vue/simulation.png) | [Dioxus](before/simulation.png) |

## Rendimiento inicial

La compilación de producción de Dioxus se reconstruyó con `pnpm build:web`. Se ejecutó `pnpm exec playwright test -c crates/jauto-ui/tests/browser/playwright.config.mjs performance --repeat-each=3` en Windows. Chromium usó una ventana de 1280 × 900 y el grafo de 500 estados y 4000 transiciones. Pasaron las seis pruebas de arrastre y deshacer.

| Escenario | P95 de cada corrida en ms | Mediana de P95 |
| --- | --- | --- |
| Diagrama completo | 20,9 · 19,9 · 18,3 | 19,9 ms |
| Área visible | 18,1 · 18,0 · 17,9 | 18,0 ms |

La referencia de rendimiento es el editor SVG de la rama de trabajo. La versión Vue usa Canvas y se utilizó como referencia visual.
