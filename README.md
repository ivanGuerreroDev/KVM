# KVM

Usa un solo teclado, un solo mouse y un solo portapapeles en dos Mac, por la red local y sin hardware adicional. Empuja el puntero contra un borde de la pantalla y pasa a la otra Mac.

> [!WARNING]
> **Versión 0.1, en desarrollo.** Los tests cubren la lógica, el cifrado y la sesión completa en una sola máquina. Todavía no se ha probado entre dos Mac reales, y Rattle todavía no ha verificado el núcleo.

## Qué hace

- **Teclado y mouse**: teclas, modificadores, clics, doble clic, arrastre y scroll.
- **Portapapeles**: texto de hasta 1 MiB, en ambos sentidos. Omite lo que los gestores de contraseñas marcan como privado.
- **Cifrado**: todo viaja con Noise, y solo se conectan Mac que comparten un secreto de 256 bits.
- **Sin teclas pegadas**: cada tecla se suelta en la Mac donde se presionó, y al perder la conexión se suelta todo.
- **Salida de emergencia**: `Control + Option + Command + Escape` devuelve el puntero.

## Instalación

Necesitas macOS y una versión estable reciente de [Rust](https://rustup.rs) en ambas Mac. Se ha probado con Rust 1.97 en Apple Silicon.

```sh
git clone https://github.com/ivanGuerreroDev/KVM.git
cd KVM
cargo install --path app --locked
```

## Uso

El **servidor** es la Mac que tiene el teclado y el mouse. El **cliente** es la que controlas desde ella.

1. En el servidor, crea el secreto con `kvm init`. En el cliente, ejecuta `kvm pair` y pégalo.
2. En el servidor, indica de qué lado está la otra Mac:

   ```sh
   kvm serve --side right
   ```

3. En el cliente, conéctate por nombre o por IP:

   ```sh
   kvm connect nombre-del-servidor.local
   ```

La primera vez, macOS pide permisos para tu terminal en **Ajustes del Sistema > Privacidad y seguridad**: Accesibilidad en ambas Mac, y también Monitoreo de entrada en el servidor. `kvm doctor` muestra qué falta.

## Relación con Rattle

La lógica del proyecto está en [`core/`](core/src), escrita para el dialecto Rust de [Rattle](https://github.com/anthropics/rattle), el lenguaje verificable de Anthropic. Rattle solo genera ejecutables para Linux x86-64, así que **el programa que corre en tu Mac lo compila `rustc`**, y Rattle queda como verificador de ese mismo código fuente. [docs/RATTLE.md](docs/RATTLE.md) explica qué se puede afirmar y qué no.

## Documentación

| Documento | Contenido |
|---|---|
| [SPEC](docs/SPEC.md) | Qué debe hacer el producto, y el estado de cada requisito |
| [ARCHITECTURE](docs/ARCHITECTURE.md) | Los módulos, los hilos y el recorrido de un evento |
| [PROTOCOL](docs/PROTOCOL.md) | El formato exacto de lo que viaja por la red |
| [RATTLE](docs/RATTLE.md) | Cómo se usa Rattle y cómo ejecutar la verificación |
| [ROADMAP](docs/ROADMAP.md) | Lo que sigue |
| [Decisiones](docs/adr) | Por qué el diseño es así |
| [SECURITY](SECURITY.md) | El modelo de amenazas y cómo reportar un problema |
| [CONTRIBUTING](CONTRIBUTING.md) | Cómo desarrollar y probar |

## Licencia

[MIT](LICENSE)
