# Dioxus Components: selección para Jauto

Análisis del sitio solicitado: [dioxuslabs.com/components](https://dioxuslabs.com/components), cuya galería se aloja en [dioxus-components](https://dioxuslabs.github.io/dioxus-components/). La librería distribuye componentes Rust/CSS que se incorporan al proyecto, sobre primitivas de interacción accesibles; no reemplaza la lógica de dominio del editor.

Se revisaron el catálogo y el código de button, input, dialog, alert_dialog, tabs, toolbar, select y collapsible. Para Dioxus estable 0.7.10 corresponde la rama `v0.7`, fijada durante esta revisión en `8db95e8d6e024f3181547100ba74724db0793780`: [fuente compatible](https://github.com/DioxusLabs/dioxus-components/tree/8db95e8d6e024f3181547100ba74724db0793780). `main` está avanzando hacia 0.8; mezclarlo con 0.7 produciría tipos incompatibles. El CLI 0.7.11 incorpora la selección compatible por defecto.

| Grupo del catálogo | Aplicación en Jauto | Decisión |
| --- | --- | --- |
| Button, Input, Textarea, Label, Checkbox, Select | Acciones del editor, nombres, símbolos, pila, cintas y batch | Controles HTML nativos en componentes Dioxus pequeños; conservar whitespace y etiquetas accesibles. El select nativo basta para movimientos L/R/S y 1–8 cintas. |
| Dialog, Alert Dialog | Conversiones y Save/Discard/Cancel | Adoptar el patrón de modal controlado con título, descripción, foco inicial, Escape, confinamiento y devolución de foco; comprobarlo en navegador/WebView. |
| Toolbar, Toggle Group, Tooltip | Herramientas del grafo y navegación de simulación | Botones con estado pulsado, texto/atajos visibles y navegación por teclado; el tooltip no debe ser la única etiqueta. |
| Tabs, Collapsible, Sheet, Sidebar | Simulación individual/batch, inspector responsive y navegación | Paneles con roles/relaciones ARIA; colapsar el inspector sin perder su borrador. |
| Badge, Progress, Toast | Estado de ejecución, avisos de importación y operaciones | Texto de estado anunciado; conservar los errores visibles y los resultados incompletos diferenciados. |
| Scroll Area, Virtual List | Listas de estados, transiciones y trazas grandes | Mantener listas operables con teclado; limitar la traza a 10.000 pasos y evitar renderizar todos sus frames. |
| Card, Separator, Aspect Ratio | Inicio y estructura visual | Usar el diseño existente de Jauto, sin importar los ejemplos de dashboard o autenticación de la galería. |
| Calendar, Date Picker, Avatar, Color Picker, Tag Group | No intervienen en la edición de autómatas | No añadir dependencias o interfaz sin un uso concreto. |

La geometría SVG, pan/zoom, hit testing, historial, semántica de simulación y rasterización PNG siguen siendo código propio: el catálogo no ofrece un editor de autómatas. La accesibilidad declarada por una librería no sustituye las pruebas de foco, IME, atajos, dialog y estados disabled en nuestra aplicación. La retirada de Vue/Tauri sigue reservada a la fase 6, tras la validación completa.
