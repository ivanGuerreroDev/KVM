<div align="center">

<img src="site/logo.svg" width="128" height="128" alt="">

# Sidehop

**Un teclado y un mouse para tus dos Mac.**

Empuja el puntero más allá del borde de la pantalla y salta a la Mac de al lado.<br>
Tu teclado y tu portapapeles van con él.

[Página web](https://ivanguerrerodev.github.io/Sidehop/es/) · [Descargar](https://github.com/ivanGuerreroDev/Sidehop/releases/latest) · [Guía](https://ivanguerrerodev.github.io/Sidehop/es/docs/) · [English](README.md)

[![CI](https://github.com/ivanGuerreroDev/Sidehop/actions/workflows/ci.yml/badge.svg)](https://github.com/ivanGuerreroDev/Sidehop/actions/workflows/ci.yml)

<img src="site/hop.svg" width="820" alt="Un puntero copia un texto en una Mac, salta a la de al lado y lo pega ahí">

</div>

## Qué hace

- **Puntero y teclado**: los clics, dobles clics, arrastres, el desplazamiento y todos los atajos van a la Mac que tiene el puntero.
- **Portapapeles**: texto de hasta 1 MiB, en ambos sentidos. Omite lo que los gestores de contraseñas marcan como privado.
- **Cifrado**: el tráfico va directo entre tus Mac con el protocolo [Noise](https://noiseprotocol.org) y un secreto de 256 bits. Sin servidores, cuentas ni telemetría.
- **Sin teclas pegadas**: cada tecla se suelta en la Mac donde la presionaste, y al perder la conexión se suelta todo.
- **Siempre puedes volver**: `Control + Option + Command + Escape` devuelve el puntero.
- **App nativa**: SwiftUI en la barra de menú, con un motor en Rust.

Si ambas Mac usan la misma cuenta de Apple, Control Universal ya viene incluido y además pasa archivos. Sidehop es para las que no, como la del trabajo y la tuya, y para quien quiere leer el código que ve su teclado.

## Instalación

Necesitas macOS 14 o posterior en ambas Mac, con Apple Silicon o Intel.

1. Descarga `Sidehop.dmg` de la [última versión](https://github.com/ivanGuerreroDev/Sidehop/releases/latest) y arrastra **Sidehop** a **Aplicaciones**, en ambas Mac.
2. Apple no ha certificado la app, así que macOS la bloquea la primera vez. Pulsa **Listo** y luego **Ajustes del Sistema > Privacidad y seguridad > Abrir igualmente**.
3. En la Mac del teclado, copia el código. En la otra, pégalo.
4. Concede los permisos y elige el lado donde está la otra Mac.

La [guía](https://ivanguerrerodev.github.io/Sidehop/es/docs/) explica cada paso y resuelve los problemas comunes.

## Estado

Es una versión temprana. Cruzar entre dos Mac reales funciona, y hay tests automáticos de la lógica, el cifrado y las pantallas de configuración. Queda pendiente:

- Medir la latencia, y probar la versión para Intel en una Mac con Intel.
- Una auditoría de seguridad externa. Lee el [modelo de amenazas](SECURITY.md).
- Que [Rattle](https://github.com/anthropics/rattle) revise el núcleo.

## Por qué Rattle

La lógica de [`core/`](core/src) está escrita para el dialecto Rust de Rattle, el lenguaje verificable de Anthropic, sin dependencias ni `unsafe`. Rattle solo genera programas para Linux x86-64, así que **lo que corre en tu Mac lo compila `rustc`**, y Rattle queda para revisar ese mismo código. El resto de la app pasará a Rattle cuando soporte macOS. [docs/RATTLE.md](docs/RATTLE.md) explica qué se puede afirmar y qué no.

## Contribuir

```sh
cargo test --workspace
./scripts/test-ui.sh
./scripts/build-dmg.sh
```

Buenos puntos para empezar: la interfaz en inglés, encontrar la otra Mac automáticamente y las imágenes en el portapapeles.

| Documento | Contenido |
|---|---|
| [CONTRIBUTING](CONTRIBUTING.md) | Cómo desarrollar y probar |
| [SPEC](docs/SPEC.md) | Qué debe hacer el producto, y el estado de cada requisito |
| [ARCHITECTURE](docs/ARCHITECTURE.md) | Los módulos, los hilos y el recorrido de un evento |
| [PROTOCOL](docs/PROTOCOL.md) | El formato exacto de lo que viaja por la red |
| [Decisiones](docs/adr) | Por qué el diseño es así |
| [ROADMAP](docs/ROADMAP.md) | Lo que sigue |

## Licencia

[MIT](LICENSE)
