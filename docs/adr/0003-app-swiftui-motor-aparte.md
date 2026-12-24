# 0003. App en SwiftUI, con el motor en otro proceso

- Estado: aceptada
- Fecha: 2026-12-24

## Contexto

Hace falta una interfaz sencilla y fluida. El motor en Rust ya funciona, y debe poder migrarse a Rattle más adelante.

## Decisión

Una app nativa en SwiftUI y AppKit, que ejecuta el motor como proceso hijo y se entiende con él por líneas de texto.

## Alternativas

- **Tauri o Electron**: suman un navegador para tres pantallas, y no se sienten nativas.
- **Una interfaz en Rust (egui, iced)**: un solo lenguaje, pero sin los controles, la accesibilidad ni las animaciones de macOS.
- **Enlazar el motor como biblioteca**: un solo proceso, pero un fallo de la interfaz afectaría al teclado, y detener el motor sería más delicado.

## Consecuencias

- Matar la app siempre devuelve el teclado.
- Cambiar el motor de lenguaje no toca la interfaz.
- Hay que mantener un segundo lenguaje, y el formato de los eventos.
