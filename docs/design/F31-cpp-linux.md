# F31 — C++ y Linux: rutas completas, conceptos y práctica

Las dos rutas más complejas del vault pasan a tener una explicación, una ficha de conceptos
con tres preguntas y al menos un ejercicio en cada lección.

| | C++ | Linux |
|---|---|---|
| Lecciones | 41 (antes 9) | 45 (antes 13) |
| Documentos nuevos | 41, en `development/cpp/` | 36, en `linux/` |
| Preguntas | 123 | 135 |
| Ejercicios | 93: 47 fáciles, 38 medios, 8 difíciles | 104: 49 fáciles, 45 medios, 10 difíciles |

Las lecciones que ya existían conservan su identificador, así que no se pierde el progreso.

## Runner de C++

`runners/cpp.rs` usa `g++` 13 o `clang++` 17, con C++20.

- Compila con `-fsanitize=address,undefined`. Un acceso fuera de límites, un uso tras liberar o
  una fuga hacen fallar el caso aunque la salida sea la esperada. Es lo que se quiere enseñar.
- El informe del analizador se resume en una frase con la línea donde ocurre.
- Si el sistema no tiene los analizadores, compila sin ellos.

Los puntos de partida con una condición de carrera hacen una pausa entre leer y guardar, para
que el fallo no dependa de la suerte.

## Runner de Linux

`runners/shell.rs` comprueba la sintaxis con `bash -n` y ejecuta cada caso en su propia
carpeta. La entrada del caso son comandos:

```bash
printf 'uno\ndos\n' > lista.txt
$ script.sh lista.txt
cat resultado.txt
```

Lo que hay antes de la línea `$` prepara los archivos; esa línea es la llamada al script, y lo
que sigue comprueba lo que ha dejado hecho. Así se practican permisos, enlaces, copias o
señales, y no solo texto. Sin línea `$`, el script se llama sin argumentos.

- El idioma, la zona horaria y `umask` son fijos, para que el resultado sea igual en todos los
  equipos.
- Ningún ejercicio necesita `root`: `sudo` se sustituye por un aviso. Lo que exigiría permisos,
  como `fstab`, los registros o el cortafuegos, se practica con archivos de ejemplo.
- Lo que quede en segundo plano se detiene al terminar el caso.
- **No es una caja aislada**: el script se ejecuta con los permisos del usuario, como en los
  demás lenguajes.

## Documentos

Todos los bloques de C++ se han compilado y ejecutado, también los que deben fallar. En Linux, los
bloques `console` se han ejecutado en un entorno aislado, sin red y con un usuario ficticio, y
su salida es la real. Son ejemplos escritos a mano las salidas que dependen del equipo o de
`root`: `ip`, `ss`, `lsblk`, `free`, `id`, `/proc/pressure` y las ACL. Los bloques `bash` con
`sudo`, systemd o gestores de paquetes no se han ejecutado.

## Comprobaciones

`cargo test --lib runners::cpp -- --ignored` y `cargo test --lib runners::shell -- --ignored`
ejecutan todas las soluciones, que deben pasar, y todos los puntos de partida, que no.
