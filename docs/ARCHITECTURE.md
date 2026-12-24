# Arquitectura

## Idea central

La lógica no conoce macOS, y macOS no toma decisiones. `core/` recibe eventos como datos y devuelve qué hacer. `app/` captura, envía y ejecuta.

```
 SERVIDOR                                               CLIENTE

 teclado y mouse
       │ CGEventTap
       ▼
 macos/capture ──► core/engine ──► session ═══ Noise ═══► session ──► macos/inject
                       │             ▲        sobre TCP       ▲            │ CGEventPost
                       ▼             │                        │            ▼
                 macos/display   macos/pasteboard     macos/pasteboard    apps
                 (cursor)
```

## Módulos

| Módulo | Responsabilidad |
|---|---|
| `core/protocol` | Los mensajes y su codificación |
| `core/switcher` | Decide qué Mac tiene el puntero |
| `core/inputs` | Recuerda qué está presionado y dónde |
| `core/engine` | Une los anteriores: de un evento a un mensaje, si se oculta y qué hace el cursor |
| `core/clipboard` | Parte un texto en fragmentos y lo reconstruye |
| `app/transport` | La negociación Noise y los mensajes cifrados |
| `app/session` | El saludo, la señal de vida y el portapapeles, igual en ambos lados |
| `app/server`, `app/client` | Los dos roles |
| `app/secret`, `app/cli` | El secreto y la línea de comandos |
| `app/macos` | Todas las llamadas a macOS |
| `app/events`, `app/stop` | Informar el estado, y terminar sin dejar teclas presionadas |
| `ui/SidehopKit` | El estado y las pantallas de la app |
| `ui/SidehopApp` | La ventana y la barra de menú |

Los tipos de `core/` son inmutables: cada operación consume el estado y devuelve el siguiente.

## Recorrido de un evento

1. macOS llama a `macos/capture` antes de entregar el evento a cualquier app.
2. `core/engine` decide con el estado actual. Esto ocurre con un candado que nunca se retiene mientras se espera a la red.
3. Si el foco está en el cliente, el mensaje entra en una cola y el evento se oculta del servidor.
4. Un hilo cifra y envía la cola.
5. El cliente descifra, valida y crea el evento con `macos/inject`.

Aunque el evento se oculte de las apps, macOS mueve igual el cursor del servidor. Por eso `macos/display` lo oculta al salir y lo devuelve al mismo punto en cada movimiento. Ocultarlo desde un proceso en segundo plano requiere una propiedad privada de macOS, `SetsCursorInBackground`.

El paso 2 tiene que ser rápido, porque macOS desactiva una captura lenta. Si eso ocurre, `macos/capture` la reactiva en 250 ms como máximo.

## La app y el motor

La app gráfica está en Swift y no captura nada. Ejecuta `sidehop serve --ui` o `sidehop connect --ui` como proceso hijo, que es el **motor**. Están separados para que un fallo de la interfaz no afecte al teclado, y para que la terminal y la app usen exactamente el mismo código.

- **De la app al motor**: la entrada estándar. Cuando se cierra, el motor libera todo y termina. Como macOS la cierra si la app muere, el motor nunca queda huérfano.
- **Del motor a la app**: la salida estándar, con una línea por evento y sus campos separados por tabuladores. La escribe un hilo aparte, así que una interfaz lenta no frena la captura.

| Línea | Significado |
|---|---|
| `listening`, dirección | El servidor espera al cliente |
| `connected`, la otra Mac | Hay una sesión |
| `disconnected` | Terminó la sesión, o falló un intento |
| `focus`, `remote` o `local` | Qué Mac tiene el puntero |
| `problem`, código, texto | `wrong-secret`, `unreachable`, `port-in-use`, `permission`, `version` u `other` |

El secreto viaja por la entrada estándar y nunca como argumento, ya que otros procesos pueden leer los argumentos.

## Hilos

| Hilo | Lado | Trabajo |
|---|---|---|
| Principal | Servidor | Captura la entrada |
| Conexiones | Servidor | Acepta un cliente y lee sus mensajes |
| Principal | Cliente | Lee los mensajes y crea los eventos |
| Escritura | Ambos | Cifra y envía la cola, y manda un `Ping` si no hay nada que enviar |
| Vigilancia | Ambos | Mira cada 300 ms si hay algo nuevo en el portapapeles o si cambiaron las pantallas |

## Cuando algo falla

La regla es que **el usuario nunca pierde el control del servidor**.

| Falla | Resultado |
|---|---|
| La red se corta | El servidor deja de recibir `Ping`, y a los 5 segundos libera el cursor. El cliente suelta las teclas. |
| La red se atasca | La cola se llena a los 1024 mensajes y la conexión se abandona en ese momento |
| Llega un mensaje inválido | La conexión termina |
| Se conecta o se quita una pantalla | La conexión se reinicia con el tamaño nuevo |
| El cliente se cierra con `Control + C` o `kill` | Suelta las teclas antes de salir |
| El proceso del servidor muere | macOS retira la captura junto con el proceso |
| Cualquier otra | `Control + Option + Command + Escape` |
