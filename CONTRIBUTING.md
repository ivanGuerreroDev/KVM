# Contribuir

## Antes de enviar un cambio

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Los tests no necesitan permisos de macOS, y no tocan tu teclado, tu mouse ni tu portapapeles.

## Reglas

- **Primero el test.** Si algo se puede decidir sin macOS, va en `core/` con su test.
- **`core/` sigue [las reglas de Rattle](docs/RATTLE.md#reglas-para-core).**
- **Un cambio en los mensajes** actualiza [PROTOCOL](docs/PROTOCOL.md) en el mismo commit, y la versión si es incompatible.
- **Un requisito nuevo o cumplido** actualiza su estado en [SPEC](docs/SPEC.md).
- **Una decisión difícil de revertir** agrega un registro en `docs/adr/`.
- **Nunca registres** teclas, texto copiado ni el secreto.
- **Commits**: `tipo: descripción`, con `feat`, `fix`, `refactor`, `docs`, `test`, `chore`, `perf` o `ci`.

El código y sus comentarios están en inglés, y la documentación en español.

## Prueba manual con dos Mac

Lo que los tests no pueden cubrir. Ten a mano `Control + Option + Command + Escape`.

1. Empareja y conecta. `kvm doctor` no debe mostrar nada pendiente.
2. Cruza el borde y vuelve, a varias alturas.
3. Escribe con mayúsculas, acentos y flechas. Prueba `⌘C`, `⌘V` y `⌘Tab`.
4. Haz clic, doble clic, clic derecho, scroll y arrastra una ventana.
5. Mantén `Shift` presionada, cruza el borde y suéltala. No debe quedar pegada en ninguna Mac.
6. Copia un texto con emojis en cada sentido. Copia una contraseña desde un gestor: no debe pasar.
7. Con el puntero en el cliente, apaga su Wi-Fi. El servidor debe recuperar el cursor en unos 5 segundos.
8. Conecta y desconecta un monitor en cada Mac. El borde debe seguir funcionando tras unos segundos.
9. Con el puntero en el cliente, cierra `kvm connect` con `Control + C` escrito desde el servidor. `Control` no debe quedar pegada.
10. Repite el paso 7 con `kill -9` al cliente, y después al servidor.
