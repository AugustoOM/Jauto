# Fase 2: intercambio JFF

## XML y frontera de sesión

- Se añadió un argumento opcional de sesión a `parseJFF` y `parseJFFDocument`, y un generador opcional a cada parser de transiciones. Los callers actuales conservan los contadores globales; la verificación usa generadores locales y comprueba aislamiento y avance secuencial.
- `jauto-jff` contiene errores tipados de importación/exportación y primitivas XML independientes de Node. Mantiene decodificación única de entidades, escape de whitespace semántico, rechazo de caracteres prohibidos en exportación y las conversiones/formato numérico de JS.
- `rust/jff-xml-rs`: gate aprobado con 212/212 casos y 19 casos nuevos held-out. El corpus se reproduce en `crates/jauto-jff/tests/recorded_xml.rs`; los casos inválidos forman parte del contrato, sin diferencias aceptadas ni tolerancia numérica.
- La fachada de pruebas acepta datos serializables que representan las firmas de las primitivas. No se afirma equivalencia para objetos fuera de esos tipos ni strings con surrogates aislados.

## Conformidad externa

Java 8 está disponible. El JAR oficial está en `rust/.bridge-check/` (ignorado por Git), descargado desde la URL documentada. SHA-256 verificado: `700D324AB1EFE9FBFCC71DA70B63FF52CC148D5FA0C91A6EC9D681D0741EFAB3`. La reapertura de exportaciones Rust todavía está pendiente.

## Pendiente

Parser XML, importación/exportación de las familias JFF, corpus oficial y reapertura con JFLAP 7.1. La fase 2 aún no está terminada.
