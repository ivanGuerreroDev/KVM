# Contribuir

## Antes de enviar un cambio

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
./scripts/test-ui.sh
```

`./scripts/test-ui.sh --snapshots CARPETA` dibuja cada pantalla en claro y oscuro, para revisar el diseño.

## Crear el instalador

```sh
rustup target add aarch64-apple-darwin x86_64-apple-darwin
./scripts/build-dmg.sh
```

El resultado queda en `dist/`. Con un certificado «Developer ID Application», las variables que explica el script lo firman y lo notarizan.

Los tests no necesitan permisos de macOS, y no tocan tu teclado, tu mouse ni tu portapapeles.

## Reglas

- **Primero el test.** Si algo se puede decidir sin macOS, va en `core/` con su test.
- **`core/` sigue [las reglas de Rattle](docs/RATTLE.md#reglas-para-core).**
- **Un cambio en los mensajes** actualiza [PROTOCOL](docs/PROTOCOL.md) en el mismo commit, y la versión si es incompatible.
- **Un requisito nuevo o cumplido** actualiza su estado en [SPEC](docs/SPEC.md).
- **Una decisión difícil de revertir** agrega un registro en `docs/adr/`.
- **Nunca registres** teclas, texto copiado ni el secreto.
- **Commits**: `tipo: descripción`, con `feat`, `fix`, `refactor`, `docs`, `test`, `chore`, `perf` o `ci`.

El código y sus comentarios están en inglés, y la documentación técnica en español. Los issues y pull requests pueden estar en cualquiera de los dos.

## La página web

Está en `site/`, en HTML sin herramientas de compilación, y se publica sola al llegar a `main`. Cada cambio va en las dos versiones: la inglesa en la raíz y la española en `site/es/`. Lo mismo vale para `README.md` y `README.es.md`. Para verla:

```sh
python3 -m http.server --directory site
```

`site/logo.svg` es también el icono de la app.

## Prueba manual con dos Mac

Lo que los tests no pueden cubrir. Ten a mano `Control + Option + Command + Escape`.

1. Instala, empareja y conecta con la app, siguiendo el README como si fuera la primera vez.
2. Cruza el borde y vuelve, a varias alturas. En el servidor, el puntero debe desaparecer al cruzar y reaparecer en el borde al volver.
3. Escribe con mayúsculas, acentos y flechas. Prueba `⌘C`, `⌘V` y `⌘Tab`.
4. Haz clic, doble clic, clic derecho, scroll y arrastra una ventana.
5. Mantén `Shift` presionada, cruza el borde y suéltala. No debe quedar pegada en ninguna Mac.
6. Copia un texto con emojis en cada sentido. Copia una contraseña desde un gestor: no debe pasar.
7. Con el puntero en el cliente, apaga su Wi-Fi. El servidor debe recuperar el cursor en unos 5 segundos.
8. Conecta y desconecta un monitor en cada Mac. El borde debe seguir funcionando tras unos segundos.
9. Con el puntero en el cliente, cierra `sidehop connect` con `Control + C` escrito desde el servidor. `Control` no debe quedar pegada.
10. Repite el paso 7 con `kill -9` al cliente, y después al servidor.
