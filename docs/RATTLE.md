# Rattle en este proyecto

[Rattle](https://github.com/anthropics/rattle) es un lenguaje de Anthropic parecido a Rust, publicado en diciembre de 2026, que permite demostrar propiedades de un programa. Es una vista previa de investigación: sus autores avisan que no está auditado, que tiene fallas conocidas y que no recibe mantenimiento.

## Por qué la app no es 100 % Rattle

Rattle [solo genera ejecutables para Linux x86-64](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#limitations). No existe un compilador de Rattle para macOS ni para Apple Silicon, y sin eso no se puede llamar a las funciones del sistema que capturan el teclado.

Lo que sí ofrece es un **dialecto Rust**: acepta archivos `.rs` corrientes. De ahí sale el diseño:

| | `core/` | `app/` |
|---|---|---|
| Lenguaje | Rust dentro del dialecto de Rattle | Rust |
| Lo compila para macOS | `rustc` | `rustc` |
| Lo verifica Rattle | Sí, en Linux x86-64 | No |

## Estado

**La verificación todavía no se ha ejecutado.** `core/` se escribió siguiendo la documentación del dialecto, pero hasta que Rattle lo acepte puede haber construcciones que rechace. No describas este proyecto como verificado.

## Qué demostraría

Cuando Rattle acepte `core/`, sabremos que ese código no tiene comportamiento indefinido, según el modelo de Rattle. No sabremos lo siguiente:

- **Que haga lo correcto**: sin contratos, el código todavía puede entrar en pánico, no terminar o dar un resultado equivocado. De eso se ocupan los tests, y más adelante los contratos.
- **Que el ejecutable de tu Mac sea correcto**: lo compila `rustc`, y la demostración no lo cubre. Tampoco cubre las diferencias entre el dialecto y Rust.
- **Nada sobre `app/`**, ni sobre macOS, `snow` u otras dependencias.

## Cómo ejecutarla

Necesitas Linux x86-64 con AVX2, 32 GiB de memoria, red, Bash 4.4 o posterior, gcc, [rustup](https://rustup.rs) y [Bazelisk](https://bazel.build/install/bazelisk) instalado como `bazel`.

```sh
./scripts/check-rattle.sh
```

La primera vez compila Rattle desde el código fuente, lo que según su documentación toma de cuatro a seis horas con 12 núcleos. El script fija el commit de Rattle para que el resultado se pueda repetir. No está en la CI, porque los ejecutores gratuitos de GitHub no tienen memoria suficiente.

El script tampoco se ha probado todavía.

## Reglas para `core/`

- Nada de dependencias, E/S, reloj ni `unsafe`.
- Bucles `for` y tipos sencillos, en lugar de cadenas de iteradores. Rattle los demuestra mejor.
- Los tests van en `core/tests/`, que Rattle no lee.
- Un archivo `.rs` no puede tener contratos. Agregar uno exige pasarlo a `.rt`, y `rustc` ya no podría compilarlo.

## Siguiente paso

La última regla obliga a elegir cómo escribir contratos sin duplicar el código. La opción a evaluar es un crate `.rt` aparte, que importe `core/` y demuestre propiedades como estas:

- `decode(encode(m)) = m` para todo mensaje válido.
- La posición del puntero siempre queda dentro de la pantalla del cliente.
- Toda pulsación y su liberación van a la misma Mac.
