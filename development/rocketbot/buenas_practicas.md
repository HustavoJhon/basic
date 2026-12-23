# RPA: conceptos y buenas prácticas

Ideas generales de automatización, válidas para Rocketbot y otras herramientas.

## ¿Qué procesos conviene automatizar?

| Buen candidato | Mal candidato |
|---|---|
| Repetitivo y frecuente | Ocurre una vez al año |
| Con reglas claras | Depende del criterio de una persona |
| Datos en formato digital | Papeles escritos a mano |
| Pantallas estables | Una aplicación que cambia cada semana |

Si el sistema ofrece una [API](../api/README.md), suele ser más fiable usarla que
imitar clics.

## Dos tipos de robot

- **Asistido:** trabaja junto a la persona, que lo inicia.
- **No asistido:** se ejecuta solo, normalmente con un horario.

## Pasos para crear uno

1. Haz el proceso a mano y anota cada paso y cada excepción.
2. Decide qué datos entran y cuáles deben salir.
3. Automatiza primero el caso normal.
4. Añade los casos de error.
5. Pruébalo con datos de ejemplo antes de usar los reales.

## Selectores XPath

| XPath | Resultado |
|---|---|
| `//input[@id='email']` | Preciso y estable |
| `//button[text()='Enviar']` | Depende del texto visible |
| `/html/body/div[2]/div[1]/input` | Frágil: se rompe si cambia la página |

## Buenas prácticas

- Espera a que aparezca el objeto, no un número fijo de segundos.
- Guarda las credenciales fuera del robot.
- Registra qué hizo y dónde falló, con una captura si es posible.
- Haz que repetirlo no duplique datos.
- Cierra el navegador y los archivos también cuando haya un error.
