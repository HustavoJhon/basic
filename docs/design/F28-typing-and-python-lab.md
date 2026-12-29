# F28 — Python en Code Lab y mecanografía

## Python

34 ejercicios enlazados con las lecciones de la ruta de Python que tienen
explicación. Cada lección tiene al menos uno fácil, y resolver los fáciles es
lo que pide para completarse.

El runner sigue los pasos del de JavaScript: detecta Python 3, comprueba la
sintaxis con `compile()` sin ejecutar nada y lanza `main.py` una vez por caso.
Usa `-I`, que ignora los paquetes y las variables `PYTHON*` del usuario: solo hay
biblioteca estándar. `py-limite-de-tiempo` necesita Python 3.11.

## Mecanografía

Es la quinta sección (`5` o `Espacio` `m`). `typing/` contiene el motor sin
interfaz; `app/typing.rs`, el estado; y `ui/screens/typing.rs`, la pantalla.

| Grupo | Ejercicios |
|---|---|
| Teclas | teclas guía, filas, tildes, mayúsculas, números, símbolos y teclas débiles |
| Inglés contrarreloj | 1, 2 o 3 minutos de palabras o de párrafos |
| Inglés | 25, 60 o 120 palabras, palabras largas, programación, frases y párrafos |
| Palabras en español | 25 o 60 palabras frecuentes |
| Textos en español | frases y párrafos |
| Código | Python, JavaScript, C# y terminal |

Los de teclas mezclan grupos sueltos con palabras que solo usan las letras ya
aprendidas.

### Medidas

- **Velocidad**: caracteres correctos entre cinco, por minuto (`ppm`). El reloj
  empieza con la primera tecla y una pausa cuenta como máximo cinco segundos.
- **Precisión**: pulsaciones correctas sobre el total. Corregir un error no la
  mejora. Un ejercicio se supera con el 95 %, y la mejor marca solo cuenta
  sesiones superadas.
- **Teclas débiles**: las que fallan al menos un 4 % de las veces. Los recuentos
  se reducen a la mitad al pasar de 200, así que pesa más lo reciente.

Una sesión que se deja a medias no se guarda.

### Contrarreloj

El reloj empieza con la primera tecla y va hacia atrás. Aquí las pausas cuentan
enteras, y la prueba termina sola aunque no se escriba. El resultado añade las
palabras completas y sin errores; `ppm` sigue contando cinco caracteres por palabra,
así que ambas cifras no coinciden. Se prepara texto para 250 ppm, más del que nadie
llega a escribir. Los textos están en `typing/english.rs`.

### Teclados

`t` cambia entre inglés (EE. UU.), español de España y español de Latinoamérica.
El teclado en pantalla resalta la siguiente tecla y dice qué dedo la pulsa.

El valor inicial es el inglés, que no tiene `ñ` ni tildes: los textos son los
mismos, pero acepta la letra sencilla (`n` por `ñ`, `?` por `¿`). Si se escribe la
tilde, también vale. Con un teclado español las tildes son obligatorias y tienen
su propio ejercicio.

BASIC no detecta el teclado del sistema: una aplicación de terminal solo recibe
los caracteres.

### Teclas

Durante una sesión todas las teclas son texto, incluidos `q`, `/`, `?` y el
espacio. Solo `Esc`, `Tab`, `Retroceso` y `Ctrl+W` conservan su función. Al
terminar, las teclas se ignoran 0,7 segundos para no saltarse el resultado
(2 segundos contrarreloj, porque el final llega a mitad de una palabra).

## Migración v8

`typing_sessions` guarda cada sesión terminada y `typing_keys`, los aciertos y
fallos por carácter. La distribución elegida va en `meta`. La reversión está en
`0008_typing.down.sql`.
