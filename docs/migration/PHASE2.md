# Fase 2: intercambio JFF

## XML y frontera de sesión

- Se añadió un argumento opcional de sesión a `parseJFF` y `parseJFFDocument`, y un generador opcional a cada parser de transiciones. Los callers actuales conservan los contadores globales; la verificación usa generadores locales y comprueba aislamiento y avance secuencial.
- `jauto-jff` contiene errores tipados de importación/exportación y primitivas XML independientes de Node. Mantiene decodificación única de entidades, escape de whitespace semántico, rechazo de caracteres prohibidos en exportación y las conversiones/formato numérico de JS.
- `rust/jff-xml-rs`: gate aprobado con 212/212 casos y 19 casos nuevos held-out. El corpus se reproduce en `crates/jauto-jff/tests/recorded_xml.rs`; los casos inválidos forman parte del contrato, sin diferencias aceptadas ni tolerancia numérica.
- La fachada de pruebas acepta datos serializables que representan las firmas de las primitivas. No se afirma equivalencia para objetos fuera de esos tipos ni strings con surrogates aislados.

## Importación y exportación completas

- `quick-xml` procesa el XML y `roxmltree` valida las exportaciones de forma independiente. Se rechazan DTD y entidades custom. El límite de importación conserva las 5.000.000 unidades UTF-16 del código TS; no es un contador de bytes UTF-8.
- FA, PDA y TM de 1–8 cintas conservan símbolos, notas, coordenadas y puntos de control. Los IDs exportados son enteros únicos, con remapeo consistente de extremos.
- Se migraron expresiones regulares, gramáticas, Mealy/Moore, L-systems, pumping y máquinas de Turing con bloques anidados.
- La API pública ofrece `JffDocument`, `ParseResult`, `JffValidationWarning`, errores tipados y `ParseSession` reiniciable. También hay entradas específicas para autómatas y building blocks. La aplicación sigue usando TS hasta la integración prevista en fases posteriores.
- `rust/jff-exchange-rs`: gate aprobado con 491/491 casos, incluidos los 13 fixtures oficiales, XML de salida idéntico, errores, advertencias y sesiones; otros 22 casos held-out pasaron. Fuzz posterior: 177/177 entradas nuevas, semilla `20261220`, sin diferencias. La configuración solo ignora el orden de claves de objetos: compara mensajes y no aplica tolerancia numérica.
- Los dos corpus de fase 2 suman 703 casos. Se reproducen sin Node en los tests de `jauto-jff`. El dominio es el de las fachadas serializables y generadores versionados; esta evidencia no afirma equivalencia para cualquier XML malformado u objeto fuera de esos tipos.

## Conformidad externa

Verificada el 2026-12-09 con Java `1.8.0_513` y el JAR oficial en `rust/.bridge-check/` (ignorado por Git). SHA-256: `700D324AB1EFE9FBFCC71DA70B63FF52CC148D5FA0C91A6EC9D681D0741EFAB3`.

El ejemplo `export_official` genera 16 documentos con la API Rust. El driver `scripts/verify-jflap.js` invoca el `file.XMLCodec.decode` real de JFLAP mediante Nashorn: abre los 13 fixtures oficiales reexportados, el caso de IDs mezclados y el de 5 cintas. Comprueba por separado el rechazo de 8 cintas: **JFLAP 7.1 admite de 1 a 5**, aunque Jauto conserva y reabre de 1 a 8. No se considera ese rechazo una exportación compatible. Salida guardada en `rust/jff-exchange-rs/jflap-conformance.txt`; reproducción en [la evidencia de conformidad](../docs/conformance/JFLAP_7_1.md).

## Cierre

Fase 2 terminada. Verificación del workspace: 50 tests Rust; 301 tests TS en 46 archivos; 24 tareas Turbo de test, typecheck, lint y builds requeridos aprobadas sin caché. `cargo fmt --all -- --check` y Clippy con `-D warnings` aprobados. La siguiente etapa es la fase 3, `jauto-simulator`.
