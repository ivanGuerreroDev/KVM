# Seguridad

## Reportar un problema

Usa **Security > Report a vulnerability** en GitHub, y no un issue público.

## Modelo de amenazas

| Atacante | Protección |
|---|---|
| Alguien en tu red que escucha | Todo va cifrado, con claves nuevas en cada sesión |
| Alguien en tu red que se hace pasar por una de tus Mac | No puede sin el secreto de 256 bits |
| Alguien que altera o repite mensajes | La conexión termina |
| Otro usuario de tu Mac | El archivo del secreto solo lo lees tú, y el programa rechaza uno con permisos abiertos |
| Una Mac emparejada que envía datos maliciosos | Los tamaños están limitados y todo mensaje se valida |

## Qué no protege

- **Un equipo comprometido**: quien controla el servidor controla el cliente. Quien controla el cliente puede leer y reemplazar el portapapeles del servidor en cualquier momento, por ejemplo para cambiar un comando justo antes de que lo pegues. Quien ejecuta código como tu usuario puede leer el secreto.
- **Los retrasos**: alguien que controle la red puede demorar los mensajes sin alterarlos, y tus teclas llegarían tarde, quizás a otra ventana. Detectarlo requiere un cambio de protocolo que está en la [hoja de ruta](docs/ROADMAP.md).
- **La disponibilidad**: alguien en tu red puede ocupar el puerto e impedir que te conectes. No puede enviar teclas.
- **El tráfico**: el tamaño y el ritmo de los mensajes delatan cuándo escribes, aunque no qué.
- **El portapapeles**: lo que copias en una Mac queda legible para las apps de la otra. Solo se omite lo que la app de origen marca como privado.

## Recomendaciones

- Usa `sidehop serve --listen` con la dirección de tu red privada, para no escuchar en todas.
- No abras el puerto a internet.
- Si el secreto pudo filtrarse, borra `~/.config/sidehop/secret` en ambas Mac y empareja otra vez.

## Permisos de macOS

La app los pide para sí misma. Si usas `sidehop` desde la terminal, se conceden a tu terminal, y con ella a todo lo que ejecutes ahí.

Sin un certificado de Apple, macOS no puede confirmar quién hizo la app. Descárgala solo de este repositorio, o créala tú.
