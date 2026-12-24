# 0001. Núcleo en el dialecto de Rattle, capa macOS en Rust

- Estado: aceptada
- Fecha: 2026-12-24

## Contexto

El proyecto se pidió para macOS y en Rattle. Rattle solo genera ejecutables para Linux x86-64, sin glibc, y no puede llamar a las bibliotecas de macOS. Su dialecto Rust acepta archivos `.rs`.

## Decisión

La lógica vive en `core/`, en Rust que respeta el dialecto. `rustc` la compila para macOS y Rattle la verifica en Linux. La capa que habla con macOS está en Rust y es lo más delgada posible.

## Alternativas

- **Todo en Rattle**: no puede ejecutarse en macOS.
- **Un proceso Rattle en una máquina virtual Linux, y un agente nativo**: cada tecla cruzaría la frontera de la máquina virtual y, en Apple Silicon, también una emulación de x86. Costaría latencia y consumo, y el agente nativo seguiría haciendo falta.
- **Todo en Rust o Swift, sin Rattle**: más simple, pero renuncia a verificar.
- **Esperar un compilador de Rattle para macOS**: no está anunciado.

## Consecuencias

- La app corre de forma nativa, y `core/` queda listo para otros sistemas.
- `core/` renuncia a dependencias y a parte de Rust.
- La demostración cubre el código fuente de `core/`, y no el ejecutable.
- Si Rattle llega a macOS, `core/` ya es compatible, y entonces se migrará `app/`.
