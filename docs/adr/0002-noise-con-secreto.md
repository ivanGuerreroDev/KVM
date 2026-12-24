# 0002. Noise con un secreto precompartido

- Estado: aceptada
- Fecha: 2026-12-24

## Contexto

Por la conexión viajan contraseñas, y quien la controle controla la Mac. Tiene que ser cifrada y autenticada desde la primera versión, sin servidores ni certificados.

## Decisión

`Noise_NNpsk0_25519_ChaChaPoly_BLAKE2s`, con la biblioteca `snow` y un secreto aleatorio de 256 bits que el usuario copia una vez.

## Alternativas

- **TLS con certificados propios**: hay que crear, guardar y comparar certificados. Más piezas para el mismo resultado.
- **Una contraseña elegida por el usuario**: se puede adivinar sin conexión, salvo con un protocolo PAKE.
- **Claves estáticas por equipo (Noise XX o IK)**: permiten revocar un solo equipo. Convendrá cuando haya más de un cliente.

## Consecuencias

- Las claves de cada sesión son efímeras: si el secreto se filtra después, las sesiones ya grabadas siguen siendo ilegibles.
- Quien tenga el secreto puede hacerse pasar por cualquiera de las dos Mac.
- Para revocar hay que crear otro secreto en ambas.
- El usuario tiene que pasar 64 caracteres de una Mac a la otra.
