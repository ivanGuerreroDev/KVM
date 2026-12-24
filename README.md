# KVM

Usa un solo teclado, un solo mouse y un solo portapapeles en dos Mac, por la red local y sin hardware adicional. Empuja el puntero contra un borde de la pantalla y pasa a la otra Mac.

> [!WARNING]
> **Versión 0.2, en desarrollo.** Los tests cubren la lógica, el cifrado, la sesión completa en una sola máquina y el estado de la app. Todavía no se ha probado entre dos Mac reales, y Rattle todavía no ha verificado el núcleo.

## Qué hace

- **App nativa**: vive en la barra de menú y se configura en un minuto.
- **Teclado y mouse**: teclas, modificadores, clics, doble clic, arrastre y scroll.
- **Portapapeles**: texto de hasta 1 MiB, en ambos sentidos. Omite lo que los gestores de contraseñas marcan como privado.
- **Cifrado**: todo viaja con Noise, y solo se conectan Mac que comparten un secreto de 256 bits.
- **Sin teclas pegadas**: cada tecla se suelta en la Mac donde se presionó, y al perder la conexión se suelta todo.
- **Salida de emergencia**: `Control + Option + Command + Escape` devuelve el puntero.

## Instalación

Necesitas macOS 14 o posterior en ambas Mac, con Apple Silicon o Intel.

1. Consigue `KVM-0.2.1.dmg` de [Releases](https://github.com/ivanGuerreroDev/KVM/releases), o [créalo tú](CONTRIBUTING.md#crear-el-instalador).
2. Ábrelo y arrastra **KVM** a **Aplicaciones**.
3. La primera vez, macOS avisa que no puede comprobar la app, porque todavía no está certificada por Apple. Pulsa **Listo**, abre **Ajustes del Sistema > Privacidad y seguridad** y pulsa **Abrir igualmente**.

## Uso

1. **En la Mac del teclado**, abre KVM y elige «La que tiene el teclado y el mouse». Pulsa **Copiar código**.
2. **En la otra**, abre KVM, elige «La otra Mac» y pulsa **Pegar código**. Si ambas usan la misma cuenta de Apple, basta con copiar y pegar. Si no, envíate el código por un medio privado, porque quien lo tenga puede controlar tus Mac.
3. **En ambas**, concede los permisos que pide la app.
4. En el dibujo, mueve la otra Mac al lado donde la tienes. Empuja el puntero contra ese borde para pasar.

KVM queda en la barra de menú, desde donde puedes pausarlo.

### Si algo falla

| Problema | Solución |
|---|---|
| El puntero quedó en la otra Mac | `Control + Option + Command + Escape` |
| Tras actualizar KVM, el permiso aparece activado pero la app lo sigue pidiendo | Quita KVM de la lista con el botón **−** y concédelo otra vez. Pasa porque la app aún no tiene un certificado. |
| macOS pregunta si KVM puede pegar desde otras apps | Permítelo: así se comparte el portapapeles |
| No encuentra la otra Mac | Comprueba que ambas estén en la misma red, y que KVM esté permitido en **Privacidad y seguridad > Red local** |

### Desde la terminal

`cargo install --path app --locked` instala el comando `kvm`, que hace lo mismo sin la app. `kvm help` muestra cómo usarlo. Los permisos se conceden entonces a tu terminal.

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
