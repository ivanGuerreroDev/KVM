# Especificación

Versión del documento: 0.3 · Versión del protocolo: 1

## Objetivo

Que una persona con dos Mac en la misma red las use como si fueran una sola: con un teclado, un mouse y un portapapeles.

**Fuera de alcance**: compartir video o audio, controlar una Mac por internet y manejar una Mac antes de iniciar sesión.

## Términos

- **Servidor**: la Mac con el teclado y el mouse físicos.
- **Cliente**: la Mac controlada.
- **Foco**: la Mac que recibe la entrada en este momento.
- **Borde compartido**: el lado del escritorio del servidor donde está el cliente.

## Requisitos

Estado: **Probado** significa que hay tests automáticos. **Escrito** significa que el código existe, pero solo se puede comprobar con dos Mac y aún no se ha hecho. **Comprobado entre dos Mac** significa que alguien lo vio funcionar en dos equipos reales. **Pendiente** significa que no existe.

### Cambio de pantalla

| ID | Requisito | Estado |
|---|---|---|
| SW-1 | Con el puntero en el borde compartido, moverlo hacia afuera pasa el foco al cliente. Solo tocar el borde no lo pasa. | Probado |
| SW-2 | El puntero entra a la altura proporcional a la que salió. | Probado |
| SW-3 | Cruzar de vuelta el mismo borde devuelve el foco al servidor. | Probado |
| SW-4 | Mientras hay un botón presionado, el foco no cambia. | Probado |
| SW-5 | `Control + Option + Command + Escape` devuelve el foco siempre. | Probado |
| SW-6 | Mientras el cliente tiene el foco, el cursor del servidor vuelve en cada movimiento al punto por donde salió. | Probado en la lógica, escrito en macOS |
| SW-7 | El cursor del servidor se oculta mientras el cliente tiene el foco. | Comprobado entre dos Mac |
| SW-8 | Si cambian las pantallas de una Mac, el borde compartido se ajusta. | Probado en la sesión, escrito en macOS |

### Teclado y mouse

| ID | Requisito | Estado |
|---|---|---|
| IN-1 | Con el foco en el cliente, ninguna tecla, clic ni scroll llega a las apps del servidor. | Probado en la lógica, escrito en macOS |
| IN-2 | Soltar una tecla o un botón llega a la Mac que recibió la pulsación, aunque el foco haya cambiado. | Probado |
| IN-3 | Si la conexión se pierde, el cliente suelta todo lo que mantenía presionado. | Escrito |
| IN-4 | Los modificadores izquierdo y derecho se distinguen. | Probado |
| IN-5 | El doble clic y el arrastre funcionan en el cliente. | Escrito |
| IN-6 | Bloq Mayús es independiente en cada Mac. | Escrito |
| IN-7 | Las teclas multimedia y los gestos del trackpad se comparten. | Pendiente |

### Portapapeles

| ID | Requisito | Estado |
|---|---|---|
| CB-1 | Un texto UTF-8 de hasta 1 MiB copiado en una Mac queda disponible en la otra en menos de un segundo, en una red local normal. | Probado en una máquina, sin medir en red |
| CB-2 | Un texto recibido no se reenvía a quien lo mandó. | Escrito |
| CB-3 | No se comparte lo que está marcado como oculto o transitorio según [nspasteboard.org](https://nspasteboard.org). | Escrito |
| CB-4 | No se comparte lo que se copió antes de conectar. | Escrito |
| CB-5 | Se comparten imágenes, texto con formato y archivos. | Pendiente |

### Conexión y seguridad

| ID | Requisito | Estado |
|---|---|---|
| NET-1 | Todo el tráfico va cifrado y autenticado en ambos sentidos. | Probado |
| NET-2 | Una Mac sin el secreto no puede conectarse. | Probado |
| NET-3 | Un mensaje alterado o repetido termina la conexión. | Probado |
| NET-4 | Si la otra Mac deja de responder, la conexión termina en 5 segundos y el foco vuelve al servidor. | Escrito |
| NET-5 | El cliente se reconecta solo. | Escrito |
| NET-6 | El secreto solo lo puede leer su usuario, y nunca aparece en los mensajes de error. | Probado en los permisos del archivo |
| NET-7 | Las Mac se encuentran solas en la red. | Pendiente |

### App

| ID | Requisito | Estado |
|---|---|---|
| UI-1 | La configuración pide solo lo necesario: qué Mac es, el código y los permisos. | Probado en la lógica |
| UI-2 | Al terminarla, Sidehop empieza a compartir sin otro paso. | Probado |
| UI-3 | La pantalla principal dice en una frase qué pasa y qué hacer. | Probado con imágenes de cada estado |
| UI-4 | El lado de la otra Mac se elige en un dibujo, y se aplica al instante. | Probado en la lógica |
| UI-5 | Cerrar la ventana no detiene Sidehop, que sigue en la barra de menú. | Escrito |
| UI-6 | Si la app termina, incluso por un fallo, el motor libera el teclado y termina. | Probado |
| UI-7 | Con «Reducir movimiento» activado, los elementos no se desplazan. | Escrito |
| UI-8 | El instalador sirve en Apple Silicon e Intel. | Probado en Apple Silicon |
| UI-9 | La app está certificada por Apple y se abre sin avisos. | Pendiente: requiere una cuenta de desarrollador |

### No funcionales

| ID | Requisito | Estado |
|---|---|---|
| NF-1 | La latencia añadida por evento es menor que 10 ms en el percentil 95, en una red local por cable. | Sin medir |
| NF-2 | `core/` no tiene dependencias, E/S ni `unsafe`. | Cumplido: lo exige `forbid(unsafe_code)` |
| NF-3 | Rattle acepta `core/` sin módulos excluidos. | Pendiente de ejecutar |

## Límites conocidos

- **Campos de contraseña**: macOS impide interceptar el teclado mientras una app del servidor activa la entrada segura. Las teclas se quedan en el servidor.
- **Varias pantallas**: el servidor usa el rectángulo que rodea a todas sus pantallas. Si no están alineadas, parte del borde compartido puede quedar inalcanzable. En el cliente solo se usa la pantalla principal.
- **Distribución del teclado**: viajan códigos de tecla y no letras, así que cada Mac aplica su propia distribución.
- **Un cliente a la vez.**

## Criterio de aceptación de la primera versión estable

1. `cargo test --workspace`, `cargo clippy` y `scripts/test-ui.sh` pasan sin avisos.
2. Entre dos Mac reales se completa la [prueba manual](../CONTRIBUTING.md#prueba-manual-con-dos-mac).
3. NF-1 está medido y publicado.
