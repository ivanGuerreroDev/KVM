# Hoja de ruta

Los identificadores son los de la [especificación](SPEC.md).

## 0.1: base

- [x] Núcleo: protocolo, cambio de pantalla, entrada y portapapeles
- [x] Transporte cifrado y emparejamiento con secreto
- [x] Captura e inyección en macOS, y línea de comandos
- [ ] Prueba manual entre dos Mac
- [ ] Medir la latencia (NF-1)
- [ ] Ejecutar Rattle sobre `core/` (NF-3)

## 0.2: uso diario

- [x] App de barra de menú, con inicio automático
- [x] Instalador para Apple Silicon e Intel
- [ ] Certificado de Apple y notarización (UI-9)
- [ ] Descubrimiento por Bonjour (NET-7)
- [ ] Protocolo 2: `Ping` con respuesta, para cortar una conexión con retraso excesivo
- [ ] Opción para no compartir el portapapeles
- [x] Ocultar el cursor del servidor (SW-7)
- [ ] Varias pantallas no alineadas, y todas las del cliente
- [ ] Teclas multimedia (IN-7)

## 0.3: Sidehop

- [x] Nombre propio, página web y primera descarga pública
- [ ] App en inglés

## 0.4: portapapeles completo

- [ ] Imágenes y texto con formato (CB-5)
- [ ] Archivos (CB-5)

## Más adelante

- [ ] **Migrar `app/` a Rattle** cuando genere programas para macOS
- [ ] Contratos de Rattle sobre `core/`
- [ ] Más de un cliente
- [ ] Windows y Linux
