# Protocolo, versión 1

## Transporte

TCP, puerto 24850 por defecto. El cliente inicia la conexión.

### Negociación

[Noise](https://noiseprotocol.org/noise.html) con `Noise_NNpsk0_25519_ChaChaPoly_BLAKE2s`:

- **Clave precompartida**: los 32 bytes del secreto, en la posición 0.
- **Prólogo**: los bytes ASCII de `ivanGuerreroDev/Sidehop 1`.
- **Mensajes**: dos de 48 bytes, el primero del cliente, ambos con contenido vacío y sin prefijo de longitud.

La negociación debe terminar en 5 segundos. Si los secretos difieren, falla en el primer mensaje.

### Tramas

Después, cada mensaje viaja así:

| Bytes | Contenido |
|---|---|
| 2 | Longitud de lo que sigue |
| n + 16 | El mensaje cifrado y su etiqueta de autenticación |

La longitud va de 17 a 32797. Una trama completa debe llegar en 5 segundos, contando la espera desde la anterior.

El nonce de cada sentido empieza en 0 y aumenta en 1 por trama. No viaja, así que una trama perdida, repetida o fuera de orden no se puede descifrar y termina la conexión.

## Mensajes

El primer byte es el tipo. Los enteros son big-endian, los que tienen signo usan complemento a dos y un booleano es `0` o `1`.

| Tipo | Nombre | Campos | Quién lo envía |
|---|---|---|---|
| `0x01` | Hello | versión `u16`, ancho `u32`, alto `u32` | Ambos |
| `0x02` | Enter | x `i32`, y `i32` | Servidor |
| `0x03` | Leave | | Servidor |
| `0x10` | MouseMove | x `i32`, y `i32` | Servidor |
| `0x11` | MouseButton | botón `u8`, presionado `bool`, clics `u8` | Servidor |
| `0x12` | Scroll | dx `i32`, dy `i32` | Servidor |
| `0x20` | Key | código `u16`, presionada `bool` | Servidor |
| `0x30` | ClipboardChunk | transferencia `u32`, total `u32`, posición `u32`, datos | Ambos |
| `0x40` | Ping | | Ambos |

- **Hello** es el primer mensaje de cada lado. Las versiones deben coincidir. Ancho y alto van de 1 a 65535 puntos.
- **Enter** y **MouseMove** llevan la posición absoluta en la pantalla del cliente, en puntos desde su esquina superior izquierda.
- **MouseButton**: 0 es el izquierdo, 1 el derecho y 2 el central. `clics` es 2 en un doble clic.
- **Scroll** se mide en píxeles.
- **Key** lleva un código de tecla virtual de macOS. Los modificadores también son teclas.
- **ClipboardChunk** lleva hasta 32 KiB, y sus datos llegan hasta el final del mensaje. El total va de 1 byte a 1 MiB. Los fragmentos van en orden y sin huecos, y uno en la posición 0 empieza una transferencia nueva. El resultado debe ser UTF-8 válido.
- **Ping** se envía tras un segundo sin otros mensajes. No tiene respuesta. Un lado que no recibe nada en 5 segundos termina la conexión.

## Errores

No hay mensajes de error. Quien recibe un tipo desconocido, un valor no permitido, un mensaje cortado o con bytes de más cierra la conexión. El servidor también la cierra si el cliente envía un mensaje de entrada.

## Compatibilidad

Todo cambio incompatible aumenta la versión en Hello y en el prólogo. Como el prólogo participa en la negociación, dos versiones distintas fallan ahí, igual que con un secreto distinto.
