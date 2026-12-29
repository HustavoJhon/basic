//! Fichas de conceptos de Linux, con su cuestionario.

use super::CONCEPTS;
use crate::code_lab::catalog::{LessonSeed, QuestionSeed};

pub const LESSONS: &[LessonSeed] = &[
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "linux-sistema",
        title: "Las piezas de un sistema Linux",
        summary: "Kernel, distribución, shell y directorios principales.",
        content_md: r#"# Las piezas de un sistema Linux

Kernel, distribución, shell y directorios principales.

## Conceptos

- **kernel**: habla con el hardware y reparte memoria y procesador.
- **distribución**: kernel, utilidades y gestor de paquetes ya combinados.
- **`/etc`**: la configuración del sistema.
- **`/var`**: datos que cambian, como los registros.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["kernel", "distribución", "/etc", "/var"],
        order_index: 1,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué es Linux, estrictamente?",
                options: &["El escritorio", "El kernel", "La terminal"],
                correct_index: 1,
                explanation: "Lo demás lo añade cada distribución.",
            },
            QuestionSeed {
                prompt: "¿Dónde se busca la configuración de un servicio?",
                options: &["En `/etc`", "En `/usr/bin`", "En `/tmp`"],
                correct_index: 0,
                explanation: "En `/usr` están los programas, que cambia el gestor de paquetes.",
            },
            QuestionSeed {
                prompt: "¿Qué es `/proc`?",
                options: &[
                    "Los programas instalados",
                    "Copias de seguridad",
                    "Información del kernel y de los procesos, no archivos en disco",
                ],
                correct_index: 2,
                explanation: "Su contenido se genera al leerlo.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "linux-terminal",
        title: "La terminal y la ayuda",
        summary: "Partes de un comando, manuales y teclas útiles.",
        content_md: r#"# La terminal y la ayuda

Partes de un comando, manuales y teclas útiles.

## Conceptos

- **shell**: programa que lee y ejecuta los comandos.
- **opción**: cambia lo que hace un comando, como `-l`.
- **man**: el manual de cada comando.
- **código de salida**: 0 si ha ido bien; otro número si no.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["shell", "opción", "man", "código de salida"],
        order_index: 2,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué significa `command not found`?",
                options: &[
                    "No existe el archivo indicado",
                    "Faltan permisos",
                    "No existe un programa con ese nombre en `PATH`",
                ],
                correct_index: 2,
                explanation: "Si faltara el archivo diría `No such file or directory`.",
            },
            QuestionSeed {
                prompt: "Un comando no muestra nada. ¿Qué suele significar?",
                options: &[
                    "Que ha ido bien",
                    "Que ha fallado",
                    "Que sigue ejecutándose",
                ],
                correct_index: 0,
                explanation: "Compruébalo con `echo $?`.",
            },
            QuestionSeed {
                prompt: "¿Qué hace `Ctrl+C`?",
                options: &[
                    "Detiene el comando en marcha",
                    "Copia el texto",
                    "Cierra la terminal",
                ],
                correct_index: 0,
                explanation: "En la mayoría de las terminales se copia con `Ctrl+Mayús+C`.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "linux-rutas",
        title: "Rutas y directorios",
        summary: "Moverse por el sistema de archivos.",
        content_md: r#"# Rutas y directorios

Moverse por el sistema de archivos.

## Conceptos

- **ruta absoluta**: empieza por `/` y vale desde cualquier sitio.
- **ruta relativa**: parte del directorio actual.
- **~**: tu directorio personal.
- **..**: el directorio de arriba.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["ruta absoluta", "ruta relativa", "~", ".."],
        order_index: 3,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "Estás en `/home/ana/web`. ¿A dónde lleva `cd ../api`?",
                options: &["`/home/ana/web/api`", "`/api`", "`/home/ana/api`"],
                correct_index: 2,
                explanation: "`..` sube a `/home/ana` y después entra en `api`.",
            },
            QuestionSeed {
                prompt: "¿Qué hace `cd` sin argumentos?",
                options: &[
                    "Va a tu directorio personal",
                    "Muestra dónde estás",
                    "Sube un nivel",
                ],
                correct_index: 0,
                explanation: "Para saber dónde estás, `pwd`.",
            },
            QuestionSeed {
                prompt: "¿Cómo se ven los archivos ocultos?",
                options: &["`ls -a`", "`ls -l`", "`ls -h`"],
                correct_index: 0,
                explanation: "Son los que empiezan por punto.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "linux-comandos",
        title: "Comandos esenciales",
        summary: "Información del sistema, archivos y búsqueda.",
        content_md: r#"# Comandos esenciales

Información del sistema, archivos y búsqueda.

## Conceptos

- **ls**: lista el contenido de un directorio.
- **cp**: copia.
- **find**: busca archivos por nombre, fecha o tamaño.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["ls", "cp", "find"],
        order_index: 4,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué muestra `ls -lh`?",
                options: &[
                    "Solo los archivos ocultos",
                    "Detalles, con tamaños legibles",
                    "El historial",
                ],
                correct_index: 1,
                explanation: "`-h` convierte los bytes en K, M o G.",
            },
            QuestionSeed {
                prompt: "¿Qué comando muestra el espacio libre de los discos?",
                options: &["`du -sh`", "`df -h`", "`free -h`"],
                correct_index: 1,
                explanation: "`du` mide directorios y `free`, la memoria.",
            },
            QuestionSeed {
                prompt: "¿Qué dice `uname -r`?",
                options: &[
                    "La versión del kernel",
                    "El nombre del usuario",
                    "La distribución",
                ],
                correct_index: 0,
                explanation: "La distribución está en `/etc/os-release`.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "linux-archivos",
        title: "Crear, copiar, mover y borrar",
        summary: "Trabajar con archivos y enlaces.",
        content_md: r#"# Crear, copiar, mover y borrar

Trabajar con archivos y enlaces.

## Conceptos

- **mv**: mueve o cambia el nombre.
- **rm -r**: borra un directorio con todo su contenido.
- **enlace simbólico**: archivo que apunta a una ruta.
- **enlace duro**: otro nombre para los mismos datos.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["mv", "rm -r", "enlace simbólico", "enlace duro"],
        order_index: 5,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué pasa con `cp a.txt b.txt` si `b.txt` ya existe?",
                options: &[
                    "Da un error",
                    "Se reemplaza sin preguntar",
                    "Crea `b.txt.1`",
                ],
                correct_index: 1,
                explanation: "Con `-i` pregunta antes.",
            },
            QuestionSeed {
                prompt: "Borras el archivo al que apunta un enlace simbólico. ¿Qué ocurre?",
                options: &[
                    "El enlace conserva los datos",
                    "El enlace queda roto",
                    "También se borra el enlace",
                ],
                correct_index: 1,
                explanation: "Quien conserva los datos es un enlace duro.",
            },
            QuestionSeed {
                prompt: "¿Cómo se borra un archivo llamado `-f`?",
                options: &["`rm -f`", r#"`rm "-f"`"#, "`rm -- -f`"],
                correct_index: 2,
                explanation: "`--` indica que ya no hay más opciones. Las comillas no bastan.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "linux-comodines",
        title: "Comodines y comillas",
        summary: "Lo que hace la shell antes de ejecutar.",
        content_md: r#"# Comodines y comillas

Lo que hace la shell antes de ejecutar.

## Conceptos

- **`*`**: cualquier texto, también vacío.
- **?**: un solo carácter.
- **comillas dobles**: sustituyen variables, pero no comodines.
- **comillas simples**: no sustituyen nada.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["*", "?", "comillas dobles", "comillas simples"],
        order_index: 6,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Quién convierte `*.jpg` en una lista de archivos?",
                options: &[
                    "La shell, antes de ejecutar el comando",
                    "El comando",
                    "El kernel",
                ],
                correct_index: 0,
                explanation: "Por eso `echo *.jpg` muestra los nombres.",
            },
            QuestionSeed {
                prompt: r#"¿Por qué se escribe `"$archivo"` con comillas?"#,
                options: &[
                    "Para que un nombre con espacios no se parta",
                    "Para que sea más rápido",
                    "Para poder usar comodines",
                ],
                correct_index: 0,
                explanation: "Sin ellas, cada palabra sería un argumento.",
            },
            QuestionSeed {
                prompt: "¿Qué escribe `echo '$HOME'`?",
                options: &["`/home/ana`", "Nada", "`$HOME`"],
                correct_index: 2,
                explanation: "Las comillas simples no sustituyen nada.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "linux-leer",
        title: "Leer archivos",
        summary: "Ver, seguir y comparar su contenido.",
        content_md: r#"# Leer archivos

Ver, seguir y comparar su contenido.

## Conceptos

- **less**: lee un archivo por páginas.
- **tail -f**: muestra las líneas nuevas según llegan.
- **\r**: carácter de más en los archivos creados en Windows.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["less", "tail -f", r#"\r"#],
        order_index: 7,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué hace `tail -n +5 a.txt`?",
                options: &[
                    "Muestra las 5 últimas",
                    "Muestra desde la línea 5",
                    "Muestra solo la línea 5",
                ],
                correct_index: 1,
                explanation: "Sin el `+`, serían las cinco últimas.",
            },
            QuestionSeed {
                prompt: "¿Cómo se sale de `less` y de `man`?",
                options: &["Con `Esc`", "Con `q`", "Con `:wq`"],
                correct_index: 1,
                explanation: "Usan el mismo visor.",
            },
            QuestionSeed {
                prompt: "Un script da un error extraño y `cat -A` muestra `^M$`. ¿Qué ocurre?",
                options: &[
                    "Está cifrado",
                    "Tiene finales de línea de Windows",
                    "Le falta la primera línea",
                ],
                correct_index: 1,
                explanation: r#"Se arregla con `sed -i 's/\r$//' script.sh`."#,
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "linux-tuberias",
        title: "Tuberías y redirecciones",
        summary: "Encadenar comandos pequeños.",
        content_md: r#"# Tuberías y redirecciones

Encadenar comandos pequeños.

## Conceptos

- **stdin, stdout, stderr**: la entrada, la salida y los errores.
- **`|`**: conecta la salida de uno con la entrada de otro.
- **`>`**: guarda la salida y reemplaza el archivo.
- **`2>`**: redirige solo los errores.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["stdin, stdout, stderr", "|", ">", "2>"],
        order_index: 8,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué diferencia hay entre `>` y `>>`?",
                options: &[
                    "`>>` es para errores",
                    "Ninguna",
                    "`>` reemplaza y `>>` añade",
                ],
                correct_index: 2,
                explanation: "`>` vacía el archivo antes de empezar.",
            },
            QuestionSeed {
                prompt: "¿Qué deja `sort a.txt > a.txt`?",
                options: &[
                    "El archivo vacío",
                    "El archivo ordenado",
                    "Un error y el archivo intacto",
                ],
                correct_index: 0,
                explanation: "La shell lo vacía antes de que `sort` lo lea. Usa `sort -o`.",
            },
            QuestionSeed {
                prompt: "¿Cómo se guardan la salida y los errores en `f`?",
                options: &[
                    "`comando 2>&1 > f`",
                    "`comando > f 2>&1`",
                    "`comando > f 2> f`",
                ],
                correct_index: 1,
                explanation: "El orden importa: `2>&1` copia el destino que tenga la salida en ese momento.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "linux-grep",
        title: "Buscar con grep",
        summary: "Encontrar líneas y expresiones regulares.",
        content_md: r#"# Buscar con grep

Encontrar líneas y expresiones regulares.

## Conceptos

- **grep**: muestra las líneas que encajan con un patrón.
- **-v**: las que no encajan.
- **-r**: busca en todo un directorio.
- **expresión regular**: patrón que describe un texto.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["grep", "-v", "-r", "expresión regular"],
        order_index: 9,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué encaja con `^a.*z$`?",
                options: &[
                    "Líneas que contienen `a.*z`",
                    "Solo la línea `az`",
                    "Líneas que empiezan por `a` y terminan en `z`",
                ],
                correct_index: 2,
                explanation: "`.*` es «cualquier texto», también vacío.",
            },
            QuestionSeed {
                prompt: "¿Qué devuelve `grep` si no encuentra nada?",
                options: &["El código 0", "Un mensaje de error", "El código 1"],
                correct_index: 2,
                explanation: "Por eso se puede usar en un `if`.",
            },
            QuestionSeed {
                prompt: "¿Cómo se busca el texto `1.5` sin que el punto sea «cualquier carácter»?",
                options: &["`grep '1.5'`", "`grep -F '1.5'`", "`grep -i '1.5'`"],
                correct_index: 1,
                explanation: r#"También vale escaparlo: `'1\.5'`."#,
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "linux-filtros",
        title: "Ordenar, contar y recortar",
        summary: "sort, uniq, cut, tr y comm.",
        content_md: r#"# Ordenar, contar y recortar

sort, uniq, cut, tr y comm.

## Conceptos

- **sort**: ordena líneas.
- **uniq**: quita o cuenta repetidos seguidos.
- **cut**: recorta columnas o caracteres.
- **tr**: cambia o borra caracteres.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["sort", "uniq", "cut", "tr"],
        order_index: 10,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Por qué va `sort` antes de `uniq`?",
                options: &[
                    "`uniq` solo ve repetidos que van seguidos",
                    "`uniq` lo exige y da error",
                    "Para que sea más rápido",
                ],
                correct_index: 0,
                explanation: "Sin ordenar quedarían repetidos.",
            },
            QuestionSeed {
                prompt: "¿En qué orden pone `sort` los números 9 y 10?",
                options: &["10 y después 9", "9 y después 10", "Depende del archivo"],
                correct_index: 0,
                explanation: "Compara texto. Para números, `sort -n`.",
            },
            QuestionSeed {
                prompt: "¿Qué hace `cut -d: -f1`?",
                options: &[
                    "Da la primera columna, separando por `:`",
                    "Quita la primera columna",
                    "Da la primera línea",
                ],
                correct_index: 0,
                explanation: "`-d` es el separador y `-f`, el campo.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "linux-sed",
        title: "Cambiar texto con sed",
        summary: "Sustituir, borrar y seleccionar líneas.",
        content_md: r#"# Cambiar texto con sed

Sustituir, borrar y seleccionar líneas.

## Conceptos

- **`s/a/b/`**: cambia la primera `a` de cada línea.
- **g**: cambia todas las de la línea.
- **-i**: modifica el propio archivo.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["s/a/b/", "g", "-i"],
        order_index: 11,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué hace `sed 's/a/b/' f`?",
                options: &[
                    "Modifica `f`",
                    "Crea `f.bak`",
                    "Muestra el resultado sin tocar `f`",
                ],
                correct_index: 2,
                explanation: "Para modificarlo hace falta `-i`.",
            },
            QuestionSeed {
                prompt: "¿Cómo se borran los comentarios?",
                options: &["`sed 's/#//'`", "`sed '/^#/d'`", "`sed -n '/^#/p'`"],
                correct_index: 1,
                explanation: "La segunda solo quita el símbolo y la tercera muestra solo los comentarios.",
            },
            QuestionSeed {
                prompt: "¿Por qué `sed 's/x/$nuevo/'` no usa la variable?",
                options: &[
                    "Falta la `g`",
                    "Las comillas simples impiden sustituirla",
                    "`sed` no admite variables",
                ],
                correct_index: 1,
                explanation: "Con comillas dobles, la shell la sustituye antes.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "linux-awk",
        title: "Columnas con awk",
        summary: "Filtrar, sumar y agrupar por columnas.",
        content_md: r#"# Columnas con awk

Filtrar, sumar y agrupar por columnas.

## Conceptos

- **`$1`**: la primera columna.
- **`$NF`**: la última columna.
- **NR**: número de línea.
- **END**: se ejecuta al terminar.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["$1", "$NF", "NR", "END"],
        order_index: 12,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué hace `awk '$3 > 100'`?",
                options: &[
                    "Muestra la tercera columna",
                    "Suma la tercera columna",
                    "Muestra las líneas cuya tercera columna pasa de 100",
                ],
                correct_index: 2,
                explanation: "Sin acción, muestra la línea completa.",
            },
            QuestionSeed {
                prompt: "¿Cómo se suma una columna?",
                options: &[
                    "`awk '{ t += $2 } END { print t }'`",
                    "`awk '{ print t += $2 }'`",
                    "`awk 'END { t += $2 }'`",
                ],
                correct_index: 0,
                explanation: "La segunda escribe el total parcial en cada línea.",
            },
            QuestionSeed {
                prompt: "¿Para qué sirve `-F,`?",
                options: &[
                    "Filtra las líneas con comas",
                    "Separa las columnas por comas",
                    "Escribe comas en la salida",
                ],
                correct_index: 1,
                explanation: "El separador de salida es `OFS`.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "linux-find",
        title: "Encontrar archivos",
        summary: "Buscar y actuar con find y xargs.",
        content_md: r#"# Encontrar archivos

Buscar y actuar con find y xargs.

## Conceptos

- **-type f**: solo archivos.
- **-mtime +30**: modificados hace más de 30 días.
- **-exec**: ejecuta algo con lo encontrado.
- **xargs**: convierte líneas en argumentos.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["-type f", "-mtime +30", "-exec", "xargs"],
        order_index: 13,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Por qué lleva comillas `-name '*.log'`?",
                options: &[
                    "Porque es una expresión regular",
                    "Son opcionales siempre",
                    "Para que el patrón le llegue a `find`",
                ],
                correct_index: 2,
                explanation: "Sin ellas, la shell podría sustituirlo por los archivos del directorio actual.",
            },
            QuestionSeed {
                prompt: "¿Qué hace `find . -delete -name '*.tmp'`?",
                options: &["Borra los `.tmp`", "Da un error", "Lo borra todo"],
                correct_index: 2,
                explanation: "Las condiciones se aplican en orden: `-delete` va siempre al final.",
            },
            QuestionSeed {
                prompt: "¿Para qué sirven `-print0` y `xargs -0`?",
                options: &[
                    "Para nombres con espacios o saltos de línea",
                    "Para ir más rápido",
                    "Para no imprimir nada",
                ],
                correct_index: 0,
                explanation: "Separan con un carácter que no puede estar en un nombre.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "linux-usuarios",
        title: "Usuarios, grupos y sudo",
        summary: "Quién eres y qué puedes hacer.",
        content_md: r#"# Usuarios, grupos y sudo

Quién eres y qué puedes hacer.

## Conceptos

- **root**: el administrador, con número 0.
- **grupo**: conjunto de usuarios con permisos comunes.
- **sudo**: ejecuta un comando como administrador.
- **`/etc/passwd`**: la lista de usuarios.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["root", "grupo", "sudo", "/etc/passwd"],
        order_index: 14,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué hace `usermod -G docker ana`, sin `-a`?",
                options: &[
                    "Le quita los demás grupos adicionales",
                    "Añade el grupo",
                    "Crea el grupo",
                ],
                correct_index: 0,
                explanation: "`-aG` añade. Es un error que puede dejarte sin `sudo`.",
            },
            QuestionSeed {
                prompt: "¿Dónde están las contraseñas, cifradas?",
                options: &["`/etc/shadow`", "`/etc/passwd`", "`/home`"],
                correct_index: 0,
                explanation: "`shadow` solo lo lee `root`; `passwd` lo lee cualquiera.",
            },
            QuestionSeed {
                prompt: "¿Por qué un servicio tiene su propio usuario?",
                options: &[
                    "Para que arranque antes",
                    "Porque lo exige el kernel",
                    "Para limitar el daño si lo atacan",
                ],
                correct_index: 2,
                explanation: "Solo podrá tocar sus archivos.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "linux-permisos",
        title: "Permisos",
        summary: "Quién puede leer, escribir y ejecutar.",
        content_md: r#"# Permisos

Quién puede leer, escribir y ejecutar.

## Conceptos

- **rwx**: leer, escribir y ejecutar.
- **chmod**: cambia los permisos.
- **chown**: cambia el dueño y el grupo.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["rwx", "chmod", "chown"],
        order_index: 15,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué permisos son 640?",
                options: &[
                    "Todos leen",
                    "Dueño lee y escribe; grupo lee; otros, nada",
                    "Dueño todo; grupo escribe",
                ],
                correct_index: 1,
                explanation: "6 es `rw-`, 4 es `r--` y 0 es nada.",
            },
            QuestionSeed {
                prompt: "¿Qué permiso permite borrar un archivo?",
                options: &[
                    "Escribir en su directorio",
                    "Escribir en el archivo",
                    "Ser siempre `root`",
                ],
                correct_index: 0,
                explanation: "Borrar es cambiar el contenido del directorio.",
            },
            QuestionSeed {
                prompt: "¿Qué permite `x` en un directorio?",
                options: &[
                    "Ejecutar sus archivos",
                    "Entrar y acceder a su contenido",
                    "Ver los nombres",
                ],
                correct_index: 1,
                explanation: "Los nombres se ven con `r`.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "linux-permisos-especiales",
        title: "Permisos especiales",
        summary: "umask, setuid, directorios compartidos y ACL.",
        content_md: r#"# Permisos especiales

umask, setuid, directorios compartidos y ACL.

## Conceptos

- **umask**: permisos que se quitan a lo que se crea.
- **setuid**: el programa se ejecuta como su dueño.
- **sticky**: en un directorio, solo cada dueño borra lo suyo.
- **ACL**: permisos para usuarios concretos.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["umask", "setuid", "sticky", "ACL"],
        order_index: 16,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "Con `umask 027`, ¿qué permisos tiene un archivo nuevo?",
                options: &["640", "750", "027"],
                correct_index: 0,
                explanation: "Los archivos parten de 666, no de 777.",
            },
            QuestionSeed {
                prompt: "¿Por qué `/tmp` tiene el bit *sticky*?",
                options: &[
                    "Para que se borre al reiniciar",
                    "Para que nadie borre archivos ajenos",
                    "Para que nadie ejecute programas",
                ],
                correct_index: 1,
                explanation: "Todos pueden escribir, así que hace falta.",
            },
            QuestionSeed {
                prompt: "¿Qué indica el `+` final en `-rw-r--r--+`?",
                options: &["Que es un enlace", "Que hay una ACL", "Que es setuid"],
                correct_index: 1,
                explanation: "Se consulta con `getfacl`.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "linux-procesos",
        title: "Procesos",
        summary: "Ver y controlar lo que se está ejecutando.",
        content_md: r#"# Procesos

Ver y controlar lo que se está ejecutando.

## Conceptos

- **PID**: número que identifica un proceso.
- **señal**: mensaje que se envía a un proceso.
- **TERM**: pide terminar.
- **KILL**: lo elimina sin avisarle.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["PID", "señal", "TERM", "KILL"],
        order_index: 17,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Por qué no empezar con `kill -9`?",
                options: &[
                    "Solo lo puede usar `root`",
                    "No siempre funciona con programas propios",
                    "El programa no puede guardar ni limpiar",
                ],
                correct_index: 2,
                explanation: "Usa primero `kill`, que envía `TERM`.",
            },
            QuestionSeed {
                prompt: "¿Qué es un proceso zombi?",
                options: &[
                    "Ha terminado, pero su padre no lo ha recogido",
                    "Consume toda la CPU",
                    "Se ha quedado sin memoria",
                ],
                correct_index: 0,
                explanation: "No se puede matar: ya ha terminado.",
            },
            QuestionSeed {
                prompt: "¿Qué hace `Ctrl+Z`?",
                options: &["Pausa el programa", "Lo cierra", "Deshace la última orden"],
                correct_index: 0,
                explanation: "Se continúa con `fg` o `bg`.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "linux-vim",
        title: "Vim",
        summary: "Modos, movimientos y el lenguaje verbo + objeto.",
        content_md: r#"# Vim

Modos, movimientos y el lenguaje verbo + objeto.

## Conceptos

- **modo normal**: las teclas son órdenes.
- **modo insertar**: se escribe texto.
- **operador**: qué hacer: `d`, `c`, `y`.
- **movimiento**: hasta dónde: `w`, `$`, `iw`.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["modo normal", "modo insertar", "operador", "movimiento"],
        order_index: 18,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Cómo se sale sin guardar?",
                options: &["`Ctrl+C`", "`:w`", "`Esc` y `:q!`"],
                correct_index: 2,
                explanation: "`:wq` guarda y sale.",
            },
            QuestionSeed {
                prompt: "¿Qué hace `ciw`?",
                options: &[
                    "Cambia la palabra bajo el cursor",
                    "Copia la palabra",
                    "Borra la línea",
                ],
                correct_index: 0,
                explanation: "`c` es cambiar e `iw`, la palabra entera.",
            },
            QuestionSeed {
                prompt: "¿Qué hace la tecla `.`?",
                options: &["Va al final", "Busca", "Repite el último cambio"],
                correct_index: 2,
                explanation: "Junto con `n`, permite cambiar una aparición tras otra.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "linux-script",
        title: "Tu primer script",
        summary: "Variables, cuentas y entorno.",
        content_md: r#"# Tu primer script

Variables, cuentas y entorno.

## Conceptos

- **`#!`**: primera línea: con qué programa se ejecuta.
- **`$( )`**: se sustituye por la salida de un comando.
- **export**: hace que los programas hereden una variable.
- **PATH**: directorios donde se buscan los programas.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["#!", "$( )", "export", "PATH"],
        order_index: 19,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué está mal en `edad = 30`?",
                options: &[
                    "Los espacios alrededor de `=`",
                    "Faltan comillas",
                    "Falta `$`",
                ],
                correct_index: 0,
                explanation: "Bash cree que `edad` es un programa.",
            },
            QuestionSeed {
                prompt: "¿Cuánto da `$(( 7 / 2 ))`?",
                options: &["3.5", "4", "3"],
                correct_index: 2,
                explanation: "Solo hay enteros. Para decimales, `awk`.",
            },
            QuestionSeed {
                prompt: "¿Por qué se escribe `./script.sh`?",
                options: &[
                    "Porque está oculto",
                    "Para ejecutarlo como administrador",
                    "El directorio actual no está en `PATH`",
                ],
                correct_index: 2,
                explanation: "Además debe tener permiso de ejecución.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "linux-condiciones",
        title: "Condiciones",
        summary: "Decidir con if, [[ ]] y case.",
        content_md: r#"# Condiciones

Decidir con if, [[ ]] y case.

## Conceptos

- **`[[ ]]`**: comprueba textos y archivos.
- **(( ))**: cálculos y comparación de números.
- **-f, -d**: es un archivo, es un directorio.
- **case**: elige según un patrón.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["[[ ]]", "(( ))", "-f, -d", "case"],
        order_index: 20,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué compara `[[ 10 > 9 ]]`?",
                options: &["Números: es verdadero", "Da un error", "Textos: es falso"],
                correct_index: 2,
                explanation: "Para números, `(( 10 > 9 ))`.",
            },
            QuestionSeed {
                prompt: "¿Qué comprueba `if grep -q error log`?",
                options: &[
                    "Si `grep` ha escrito algo",
                    "Si el archivo existe",
                    "Si `grep` ha terminado bien",
                ],
                correct_index: 2,
                explanation: "`if` mira el código de salida.",
            },
            QuestionSeed {
                prompt: "¿Por qué falla `[[-f a.txt]]`?",
                options: &[
                    "Faltan comillas",
                    "`-f` no existe",
                    "Faltan espacios junto a los corchetes",
                ],
                correct_index: 2,
                explanation: "`[[` es una palabra y necesita estar separada.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "linux-bucles",
        title: "Bucles",
        summary: "Repetir con archivos, líneas y números.",
        content_md: r#"# Bucles

Repetir con archivos, líneas y números.

## Conceptos

- **for**: repite con cada elemento.
- **while read**: lee línea a línea.
- **break**: sale del bucle.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["for", "while read", "break"],
        order_index: 21,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Cómo se recorren bien los archivos `.txt`?",
                options: &[
                    "`for f in $(ls *.txt)`",
                    r#"`for f in "*.txt"`"#,
                    "`for f in *.txt`",
                ],
                correct_index: 2,
                explanation: "`$(ls)` parte los nombres con espacios y las comillas impiden el comodín.",
            },
            QuestionSeed {
                prompt: "Un contador vuelve a 0 tras `cat f | while read …`. ¿Por qué?",
                options: &[
                    "El bucle se ejecutó en otra shell",
                    "`read` lo borra",
                    "Falta `export`",
                ],
                correct_index: 0,
                explanation: "Usa `done < f`.",
            },
            QuestionSeed {
                prompt: "¿Para qué sirve `-r` en `read -r`?",
                options: &[
                    "Para leer al revés",
                    r#"Para no interpretar las barras `\`"#,
                    "Para repetir",
                ],
                correct_index: 1,
                explanation: "Ponlo siempre.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "linux-funciones",
        title: "Argumentos y funciones",
        summary: "Recibir datos y repartir el trabajo.",
        content_md: r#"# Argumentos y funciones

Recibir datos y repartir el trabajo.

## Conceptos

- **`$1, $#`**: el primer argumento, cuántos hay.
- **`"$@"`**: todos los argumentos, sin partirlos.
- **local**: variable propia de la función.
- **getopts**: lee opciones como `-v`.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["$1, $#", r#""$@""#, "local", "getopts"],
        order_index: 22,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Cómo devuelve texto una función?",
                options: &[
                    "Con `echo`, y se recoge con `$( )`",
                    r#"Con `return "texto"`"#,
                    "Con `exit`",
                ],
                correct_index: 0,
                explanation: "`return` solo da un número de 0 a 255.",
            },
            QuestionSeed {
                prompt: "¿A dónde van los mensajes de error?",
                options: &["A `stderr`, con `>&2`", "A `stdout`", "A `/dev/null`"],
                correct_index: 0,
                explanation: "Así no se mezclan con el resultado.",
            },
            QuestionSeed {
                prompt: "¿Qué ocurre sin `local`?",
                options: &[
                    "La función no funciona",
                    "Se puede cambiar una variable de fuera",
                    "La variable no existe",
                ],
                correct_index: 1,
                explanation: "En Bash, por defecto, todas son globales.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "linux-expansiones",
        title: "Texto y listas en Bash",
        summary: "Cortar textos, listas y diccionarios.",
        content_md: r#"# Texto y listas en Bash

Cortar textos, listas y diccionarios.

## Conceptos

- **`${v%.txt}`**: quita por detrás.
- **`${v##*/}`**: quita por delante lo más posible.
- **`${v:-x}`**: usa `x` si está vacía.
- **array**: lista de valores: `a=(uno dos)`.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["${v%.txt}", "${v##*/}", "${v:-x}", "array"],
        order_index: 23,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "`f=/srv/a.tar.gz`. ¿Qué da `${f##*/}`?",
                options: &["`a.tar.gz`", "`/srv`", "`gz`"],
                correct_index: 0,
                explanation: "Quita todo hasta la última barra.",
            },
            QuestionSeed {
                prompt: "¿Cómo se recorre una lista conservando los espacios?",
                options: &["`${a[*]}`", r#"`"${a[@]}"`"#, "`$a`"],
                correct_index: 1,
                explanation: "`$a` es solo el primer elemento.",
            },
            QuestionSeed {
                prompt: "¿Qué hace `${PUERTO:?falta}`?",
                options: &[
                    "Pregunta el valor",
                    "Usa `falta` como valor",
                    "Detiene el script si no está definida",
                ],
                correct_index: 2,
                explanation: "Para un valor por defecto se usa `:-`.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "linux-robustez",
        title: "Scripts que no fallan en silencio",
        summary: "Errores, limpieza y archivos a medias.",
        content_md: r#"# Scripts que no fallan en silencio

Errores, limpieza y archivos a medias.

## Conceptos

- **set -e**: termina si un comando falla.
- **set -u**: una variable sin definir es un error.
- **pipefail**: una tubería falla si falla cualquiera de sus partes.
- **trap**: ejecuta algo al salir.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["set -e", "set -u", "pipefail", "trap"],
        order_index: 24,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué evita `set -u`?",
                options: &[
                    "Los errores de sintaxis",
                    "Seguir con una variable mal escrita",
                    "Los nombres con espacios",
                ],
                correct_index: 1,
                explanation: r#"`rm -rf "$DIR/"` con `DIR` vacía sería un desastre."#,
            },
            QuestionSeed {
                prompt: "¿Cómo se borra siempre un temporal?",
                options: &[
                    "`rm` en la última línea",
                    r#"`trap 'rm -rf "$tmp"' EXIT`"#,
                    "`set -e`",
                ],
                correct_index: 1,
                explanation: "La última línea no se ejecuta si algo falla antes.",
            },
            QuestionSeed {
                prompt: "¿Qué detecta ShellCheck?",
                options: &[
                    "Errores típicos, como comillas que faltan",
                    "Virus",
                    "Scripts lentos",
                ],
                correct_index: 0,
                explanation: "`bash -n` solo comprueba la sintaxis.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "linux-paquetes",
        title: "Instalar y actualizar programas",
        summary: "Gestores de paquetes y otras formas.",
        content_md: r#"# Instalar y actualizar programas

Gestores de paquetes y otras formas.

## Conceptos

- **repositorio**: servidor con paquetes firmados.
- **dependencia**: paquete que otro necesita.
- **Flatpak**: aplicaciones iguales en todas las distribuciones.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["repositorio", "dependencia", "Flatpak"],
        order_index: 25,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué hace `apt update`?",
                options: &[
                    "Actualiza los programas",
                    "Actualiza la distribución",
                    "Actualiza la lista de paquetes",
                ],
                correct_index: 2,
                explanation: "Los programas los actualiza `apt upgrade`.",
            },
            QuestionSeed {
                prompt: "¿Por qué no conviene `pacman -Sy paquete`?",
                options: &[
                    "Borra la caché",
                    "Mezcla versiones nuevas con un sistema antiguo",
                    "No instala nada",
                ],
                correct_index: 1,
                explanation: "En Arch se actualiza todo junto: `-Syu`.",
            },
            QuestionSeed {
                prompt: "¿Qué riesgo tiene `curl … | sudo bash`?",
                options: &[
                    "Ejecuta como administrador algo que no has leído",
                    "Es más lento",
                    "Ninguno, si usa HTTPS",
                ],
                correct_index: 0,
                explanation: "Descárgalo, léelo y después ejecútalo.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "linux-servicios",
        title: "Servicios con systemd",
        summary: "Arrancar, detener y crear servicios.",
        content_md: r#"# Servicios con systemd

Arrancar, detener y crear servicios.

## Conceptos

- **systemctl**: controla los servicios.
- **unidad**: archivo que describe un servicio.
- **enable**: lo inicia en cada arranque.
- **daemon-reload**: relee las unidades cambiadas.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["systemctl", "unidad", "enable", "daemon-reload"],
        order_index: 26,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "Inicias un servicio con `start`. ¿Estará tras reiniciar?",
                options: &[
                    "Solo si además está activado con `enable`",
                    "Sí",
                    "No, nunca",
                ],
                correct_index: 0,
                explanation: "`enable --now` hace las dos cosas.",
            },
            QuestionSeed {
                prompt: "¿Qué falta tras editar una unidad?",
                options: &[
                    "Reiniciar el equipo",
                    "`systemctl enable`",
                    "`systemctl daemon-reload`",
                ],
                correct_index: 2,
                explanation: "Después hay que reiniciar el servicio.",
            },
            QuestionSeed {
                prompt: "¿Por qué falla `ExecStart=miapp | tee log`?",
                options: &[
                    "Falta `sudo`",
                    "`tee` no existe",
                    "No es una shell: no hay tuberías",
                ],
                correct_index: 2,
                explanation: "La salida ya va al diario.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "linux-registros",
        title: "Registros",
        summary: "Saber qué ha pasado con journalctl y /var/log.",
        content_md: r#"# Registros

Saber qué ha pasado con journalctl y /var/log.

## Conceptos

- **journalctl**: consulta el diario de systemd.
- **-u**: solo una unidad.
- **-b**: desde el arranque.
- **-p err**: errores o más graves.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["journalctl", "-u", "-b", "-p err"],
        order_index: 27,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Cómo se ven los mensajes de nginx según llegan?",
                options: &[
                    "`journalctl -u nginx -f`",
                    "`journalctl -b nginx`",
                    "`systemctl logs nginx`",
                ],
                correct_index: 0,
                explanation: "`-f` sigue el diario, como en `tail -f`.",
            },
            QuestionSeed {
                prompt: "¿Qué error se mira primero?",
                options: &["El primero que apareció", "El último", "El más largo"],
                correct_index: 0,
                explanation: "Los demás suelen ser consecuencias.",
            },
            QuestionSeed {
                prompt: "¿Qué muestra `journalctl -b -1`?",
                options: &["La última línea", "El último día", "El arranque anterior"],
                correct_index: 2,
                explanation: "Sirve para saber por qué se reinició el equipo.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "linux-programar",
        title: "Programar tareas",
        summary: "cron, temporizadores y cerrojos.",
        content_md: r#"# Programar tareas

cron, temporizadores y cerrojos.

## Conceptos

- **cron**: ejecuta tareas según cinco campos de fecha.
- **temporizador**: unidad `.timer` de systemd.
- **flock**: evita dos ejecuciones a la vez.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["cron", "temporizador", "flock"],
        order_index: 28,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Cuándo se ejecuta `*/10 8 * * *`?",
                options: &[
                    "Cada 10 minutos entre las 8:00 y las 8:50",
                    "A las 8:10",
                    "Cada 10 horas",
                ],
                correct_index: 0,
                explanation: "El primer campo son los minutos y el segundo, la hora.",
            },
            QuestionSeed {
                prompt: "Un script funciona a mano pero no en cron. ¿Qué se mira primero?",
                options: &[
                    "Las rutas: el `PATH` de cron es mínimo",
                    "La versión de Bash",
                    "El espacio en disco",
                ],
                correct_index: 0,
                explanation: "Usa rutas completas y guarda la salida en un archivo.",
            },
            QuestionSeed {
                prompt: "¿Qué aporta `Persistent=true`?",
                options: &[
                    "Ejecuta al encender lo que se perdió",
                    "Repite si falla",
                    "Mantiene el equipo encendido",
                ],
                correct_index: 0,
                explanation: "cron no recupera las ejecuciones perdidas.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "linux-discos",
        title: "Discos y montaje",
        summary: "Particiones, espacio y fstab.",
        content_md: r#"# Discos y montaje

Particiones, espacio y fstab.

## Conceptos

- **partición**: parte de un disco.
- **montar**: hacer visible un sistema de archivos en un directorio.
- **`/etc/fstab`**: qué se monta al arrancar.
- **UUID**: identificador que no cambia.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["partición", "montar", "/etc/fstab", "UUID"],
        order_index: 29,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Por qué se usa el UUID en `fstab`?",
                options: &[
                    "Es más corto",
                    "Es obligatorio",
                    "`sda` puede ser otro disco mañana",
                ],
                correct_index: 2,
                explanation: "Los nombres dependen del orden en que se detectan.",
            },
            QuestionSeed {
                prompt: "`df` dice que está lleno y `du` no encuentra nada. ¿Qué puede ser?",
                options: &[
                    "Un virus",
                    "Un archivo borrado que un proceso mantiene abierto",
                    "Falta desmontar",
                ],
                correct_index: 1,
                explanation: "Se ve con `lsof +L1`. También pueden faltar inodos.",
            },
            QuestionSeed {
                prompt: "¿Qué se hace tras editar `fstab`?",
                options: &[
                    "Comprobarlo con `findmnt --verify` antes de reiniciar",
                    "Reiniciar cuanto antes",
                    "Formatear",
                ],
                correct_index: 0,
                explanation: "Un error puede impedir el arranque.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "linux-inicio",
        title: "Cómo arranca Linux",
        summary: "De la UEFI al inicio de sesión, y cómo repararlo.",
        content_md: r#"# Cómo arranca Linux

De la UEFI al inicio de sesión, y cómo repararlo.

## Conceptos

- **UEFI**: firmware que busca el cargador.
- **initramfs**: sistema mínimo para montar el disco.
- **target**: estado al que llega el sistema.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["UEFI", "initramfs", "target"],
        order_index: 30,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Cuál es el orden de arranque?",
                options: &[
                    "Kernel, UEFI, systemd, gestor de arranque",
                    "UEFI, gestor de arranque, kernel, systemd",
                    "systemd, kernel, UEFI, gestor de arranque",
                ],
                correct_index: 1,
                explanation: "Saber dónde se para indica qué revisar.",
            },
            QuestionSeed {
                prompt: "¿Qué target usa un servidor sin escritorio?",
                options: &[
                    "`graphical.target`",
                    "`rescue.target`",
                    "`multi-user.target`",
                ],
                correct_index: 2,
                explanation: "`rescue` es para reparar.",
            },
            QuestionSeed {
                prompt: "Tras actualizar el kernel, ¿qué versión está en uso?",
                options: &["La nueva", "La anterior, hasta reiniciar", "Las dos"],
                correct_index: 1,
                explanation: "Se consulta con `uname -r`.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "linux-arranque",
        title: "Arranque dual",
        summary: "Convivir con otro sistema y reparar el arranque.",
        content_md: r#"# Arranque dual

Convivir con otro sistema y reparar el arranque.

## Conceptos

- **UEFI**: firmware moderno que guarda la lista de sistemas.
- **partición EFI**: donde están los cargadores de arranque.
- **gestor de arranque**: permite elegir sistema.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["UEFI", "partición EFI", "gestor de arranque"],
        order_index: 31,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué se hace antes de tocar las particiones?",
                options: &[
                    "Desactivar la red",
                    "Una copia de seguridad",
                    "Borrar Windows",
                ],
                correct_index: 1,
                explanation: "Un error puede dejar inaccesibles los dos sistemas.",
            },
            QuestionSeed {
                prompt: "¿Para qué se desactiva el inicio rápido de Windows?",
                options: &[
                    "Para que Linux vaya más rápido",
                    "Para que deje sus discos bien cerrados",
                    "Para liberar memoria",
                ],
                correct_index: 1,
                explanation: "Con él, Windows no se apaga del todo y su partición queda en uso.",
            },
            QuestionSeed {
                prompt: "Windows arranca solo tras una actualización. ¿Qué ha pasado?",
                options: &[
                    "Ha borrado Linux",
                    "Ha cambiado el orden de arranque",
                    "Se ha estropeado el disco",
                ],
                correct_index: 1,
                explanation: "Se corrige en la UEFI o con `efibootmgr`.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "linux-copias",
        title: "Comprimir y hacer copias",
        summary: "tar, rsync y copias con versiones.",
        content_md: r#"# Comprimir y hacer copias

tar, rsync y copias con versiones.

## Conceptos

- **tar**: reúne muchos archivos en uno.
- **rsync**: copia solo lo que cambia.
- **3-2-1**: tres copias, dos soportes, una fuera.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["tar", "rsync", "3-2-1"],
        order_index: 32,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué diferencia hay entre `rsync -a web/ c/` y `rsync -a web c/`?",
                options: &[
                    "Ninguna",
                    "La segunda crea `c/web`",
                    "La primera borra el origen",
                ],
                correct_index: 1,
                explanation: "La barra final significa «su contenido».",
            },
            QuestionSeed {
                prompt: "¿Por qué `rsync --delete` no basta como copia?",
                options: &[
                    "Un borrado por error también se copia",
                    "No copia permisos",
                    "No funciona por red",
                ],
                correct_index: 0,
                explanation: "Hacen falta versiones: `restic`, `borg` o copias con fecha.",
            },
            QuestionSeed {
                prompt: "¿Cuándo sabes que tienes una copia?",
                options: &[
                    "Cuando termina sin errores",
                    "Cuando la has restaurado",
                    "Cuando ocupa lo mismo",
                ],
                correct_index: 1,
                explanation: "Prueba a restaurar de vez en cuando.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "linux-recursos",
        title: "Rendimiento del sistema",
        summary: "Averiguar qué recurso falta.",
        content_md: r#"# Rendimiento del sistema

Averiguar qué recurso falta.

## Conceptos

- **carga**: procesos que se ejecutan o esperan.
- **available**: memoria que se puede usar sin problemas.
- **swap**: disco usado como memoria.
- **OOM**: el kernel mata un proceso al agotarse la memoria.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["carga", "available", "swap", "OOM"],
        order_index: 33,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "`free` está casi a 0 y `available` es alto. ¿Hay un problema?",
                options: &[
                    "Sí, falta memoria",
                    "No: Linux usa la memoria libre como caché",
                    "Sí, hay una fuga",
                ],
                correct_index: 1,
                explanation: "La caché se libera cuando hace falta.",
            },
            QuestionSeed {
                prompt: "Carga alta, poca CPU y mucho `wa`. ¿Dónde se mira?",
                options: &["En la red", "En la memoria de vídeo", "En el disco"],
                correct_index: 2,
                explanation: "`wa` es tiempo esperando al disco.",
            },
            QuestionSeed {
                prompt: "¿Es mucho una carga de 8?",
                options: &["Sí", "No", "Depende de los núcleos"],
                correct_index: 2,
                explanation: "Con 16 núcleos sobra; con 2, no.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "linux-red",
        title: "Direcciones, rutas y nombres",
        summary: "Cómo se llega a otro equipo y cómo diagnosticarlo.",
        content_md: r#"# Direcciones, rutas y nombres

Cómo se llega a otro equipo y cómo diagnosticarlo.

## Conceptos

- **IP**: dirección de un equipo.
- **puerta de enlace**: salida hacia otras redes.
- **DNS**: traduce nombres en direcciones.
- **puerto**: identifica el programa dentro del equipo.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["IP", "puerta de enlace", "DNS", "puerto"],
        order_index: 34,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "`ping 1.1.1.1` funciona y `ping example.com` no. ¿Qué falla?",
                options: &["El cable", "El router", "El DNS"],
                correct_index: 2,
                explanation: "Hay conexión, pero no se traduce el nombre.",
            },
            QuestionSeed {
                prompt: "¿Qué es `192.168.1.20`?",
                options: &[
                    "Una dirección privada",
                    "Una dirección pública",
                    "El propio equipo",
                ],
                correct_index: 0,
                explanation: "El propio equipo es `127.0.0.1`.",
            },
            QuestionSeed {
                prompt: "¿Qué indica una dirección `169.254.x.x`?",
                options: &[
                    "Que se usa una VPN",
                    "Que no se consiguió una por DHCP",
                    "Que es un servidor",
                ],
                correct_index: 1,
                explanation: "El equipo se la ha puesto solo.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "linux-redes",
        title: "LAN, Wi-Fi y Samba",
        summary: "Configurar y diagnosticar una conexión.",
        content_md: r#"# LAN, Wi-Fi y Samba

Configurar y diagnosticar una conexión.

## Conceptos

- **ip**: consulta y configura interfaces y rutas.
- **SSID**: nombre de una red Wi-Fi.
- **Samba**: comparte carpetas con Windows.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["ip", "SSID", "Samba"],
        order_index: 35,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué sustituye a `ifconfig`?",
                options: &["`ip address`", "`netstat`", "`ping`"],
                correct_index: 0,
                explanation: "`ifconfig` ya no se instala en muchas distribuciones.",
            },
            QuestionSeed {
                prompt: "¿Con qué se conecta a una Wi-Fi en la terminal si se usa NetworkManager?",
                options: &["`ss`", "`dig`", "`nmcli`"],
                correct_index: 2,
                explanation: "`nmcli device wifi list` muestra las redes.",
            },
            QuestionSeed {
                prompt: "¿Qué protocolo usa Samba?",
                options: &[
                    "HTTP",
                    "SSH",
                    "SMB, el de las carpetas compartidas de Windows",
                ],
                correct_index: 2,
                explanation: "Por eso ambos sistemas ven los mismos recursos.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "linux-conexiones",
        title: "Puertos, conexiones y curl",
        summary: "Qué escucha, quién conecta y qué responde.",
        content_md: r#"# Puertos, conexiones y curl

Qué escucha, quién conecta y qué responde.

## Conceptos

- **ss**: muestra puertos y conexiones.
- **curl**: hace peticiones HTTP.
- **0.0.0.0**: escucha en todas las interfaces.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["ss", "curl", "0.0.0.0"],
        order_index: 36,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "Una base de datos escucha en `127.0.0.1:5432`. ¿Quién puede conectar?",
                options: &[
                    "Toda la red local",
                    "Solo el propio equipo",
                    "Cualquiera de Internet",
                ],
                correct_index: 1,
                explanation: "Para eso escucharía en `0.0.0.0`.",
            },
            QuestionSeed {
                prompt: "¿Qué suele significar `Connection refused`?",
                options: &[
                    "El DNS falla",
                    "Se llega al equipo, pero nadie escucha en ese puerto",
                    "Un cortafuegos descarta los paquetes",
                ],
                correct_index: 1,
                explanation: "Si se descartan, se agota el tiempo: `timed out`.",
            },
            QuestionSeed {
                prompt: "¿Por qué se usa `curl -f` en scripts?",
                options: &[
                    "Para que un 404 cuente como fallo",
                    "Para que sea más rápido",
                    "Para seguir redirecciones",
                ],
                correct_index: 0,
                explanation: "Sin `-f`, `curl` termina con 0 aunque el servidor responda con un error.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "linux-ssh",
        title: "SSH",
        summary: "Claves, configuración, copias y túneles.",
        content_md: r#"# SSH

Claves, configuración, copias y túneles.

## Conceptos

- **clave privada**: no sale nunca de tu equipo.
- **clave pública**: se copia a los servidores.
- **`known_hosts`**: huellas de los servidores conocidos.
- **ProxyJump**: entra en un equipo pasando por otro.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["clave privada", "clave pública", "known_hosts", "ProxyJump"],
        order_index: 37,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué archivo se copia al servidor?",
                options: &["`id_ed25519`", "`id_ed25519.pub`", "`known_hosts`"],
                correct_index: 1,
                explanation: "El que no lleva `.pub` es la clave privada.",
            },
            QuestionSeed {
                prompt: "SSH avisa de que la huella ha cambiado. ¿Qué haces?",
                options: &[
                    "Borrar la línea y entrar",
                    "Averiguar por qué antes de seguir",
                    "Aceptar",
                ],
                correct_index: 1,
                explanation: "Puede ser una reinstalación o alguien interceptando la conexión.",
            },
            QuestionSeed {
                prompt: "¿Para qué sirve `ssh -L 5433:localhost:5432 web`?",
                options: &[
                    "Para abrir el puerto 5433 a Internet",
                    "Para usar un puerto del servidor como si fuera local",
                    "Para copiar archivos",
                ],
                correct_index: 1,
                explanation: "Es un túnel cifrado.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "linux-cortafuegos",
        title: "Cortafuegos con iptables",
        summary: "Decidir qué tráfico entra y sale.",
        content_md: r#"# Cortafuegos con iptables

Decidir qué tráfico entra y sale.

## Conceptos

- **tabla**: grupo de reglas según su función.
- **cadena**: lista de reglas que se recorre en orden.
- **regla**: qué tráfico y qué hacer con él.
- **política**: qué se hace si no encaja ninguna.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["tabla", "cadena", "regla", "política"],
        order_index: 38,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué regla se aplica si encajan varias?",
                options: &["La última", "La más concreta", "La primera"],
                correct_index: 2,
                explanation: "En `iptables`, el orden decide.",
            },
            QuestionSeed {
                prompt: "¿Qué se permite antes de bloquear lo demás en un servidor remoto?",
                options: &["HTTP", "DNS", "SSH"],
                correct_index: 2,
                explanation: "Si no, te quedas fuera.",
            },
            QuestionSeed {
                prompt: "¿Qué diferencia hay entre `DROP` y `REJECT`?",
                options: &[
                    "`DROP` avisa",
                    "`REJECT` avisa al otro lado; `DROP`, no",
                    "Ninguna",
                ],
                correct_index: 1,
                explanation: "Con `DROP`, quien conecta espera hasta agotar el tiempo.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "linux-seguridad",
        title: "Principios de seguridad",
        summary: "Confidencialidad, integridad y disponibilidad.",
        content_md: r#"# Principios de seguridad

Confidencialidad, integridad y disponibilidad.

## Conceptos

- **confidencialidad**: solo lee quien debe.
- **integridad**: nadie altera los datos sin que se note.
- **disponibilidad**: funciona cuando se necesita.
- **mínimo privilegio**: dar solo los permisos necesarios.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &[
            "confidencialidad",
            "integridad",
            "disponibilidad",
            "mínimo privilegio",
        ],
        order_index: 39,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué protege un hash?",
                options: &["La confidencialidad", "La disponibilidad", "La integridad"],
                correct_index: 2,
                explanation: "Detecta cambios, pero no oculta nada.",
            },
            QuestionSeed {
                prompt: "¿Qué objetivo ataca una denegación de servicio?",
                options: &["La integridad", "La confidencialidad", "La disponibilidad"],
                correct_index: 2,
                explanation: "El servicio deja de responder.",
            },
            QuestionSeed {
                prompt: "¿Qué hace quien aplica el mínimo privilegio?",
                options: &[
                    "Trabajar siempre como `root`",
                    "Poner contraseñas cortas",
                    "Dar a cada programa solo lo que necesita",
                ],
                correct_index: 2,
                explanation: "Así un fallo hace menos daño.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "linux-ciberseguridad",
        title: "Introducción a la ciberseguridad",
        summary: "Qué estudiar y en qué orden.",
        content_md: r#"# Introducción a la ciberseguridad

Qué estudiar y en qué orden.

## Conceptos

- **OSINT**: información obtenida de fuentes públicas.
- **phishing**: engañar para obtener datos.
- **laboratorio**: equipos propios donde practicar.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["OSINT", "phishing", "laboratorio"],
        order_index: 40,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Dónde se puede practicar un ataque?",
                options: &[
                    "En cualquier web pública",
                    "En equipos propios o con permiso escrito",
                    "En la red del trabajo, si nadie se entera",
                ],
                correct_index: 1,
                explanation: "Sin permiso es delito en muchos países.",
            },
            QuestionSeed {
                prompt: "¿Qué conviene aprender antes?",
                options: &[
                    "Herramientas de ataque",
                    "Criptografía avanzada",
                    "Redes, sistemas y programación",
                ],
                correct_index: 2,
                explanation: "Sin esa base, las herramientas no se entienden.",
            },
            QuestionSeed {
                prompt: "¿A quién pertenece `banco.com.acceso.net`?",
                options: &["A `banco.com`", "A los dos", "A quien tenga `acceso.net`"],
                correct_index: 2,
                explanation: "Un dominio se lee de derecha a izquierda.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "linux-hardening",
        title: "Hardening básico",
        summary: "Reducir la superficie de ataque.",
        content_md: r#"# Hardening básico

Reducir la superficie de ataque.

## Conceptos

- **hardening**: reducir las formas de atacar un sistema.
- **superficie de ataque**: todo lo que queda expuesto.
- **`sshd_config`**: la configuración del servidor SSH.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["hardening", "superficie de ataque", "sshd_config"],
        order_index: 41,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué se hace primero?",
                options: &[
                    "Cambiar el puerto de SSH",
                    "Ocultar el nombre del equipo",
                    "Mantener el sistema actualizado",
                ],
                correct_index: 2,
                explanation: "La mayoría de los ataques aprovechan fallos ya corregidos.",
            },
            QuestionSeed {
                prompt: "¿Cuándo se desactiva la contraseña en SSH?",
                options: &[
                    "Antes de copiar la clave",
                    "Nunca",
                    "Tras comprobar que se entra con la clave",
                ],
                correct_index: 2,
                explanation: "Si no, puedes quedarte fuera.",
            },
            QuestionSeed {
                prompt: "¿Qué se hace con los servicios que no se usan?",
                options: &[
                    "Desactivarlos",
                    "Dejarlos, no molestan",
                    "Cambiarles el puerto",
                ],
                correct_index: 0,
                explanation: "Lo que no está en marcha no se puede atacar.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "linux-cifrado",
        title: "Hashes, firmas y cifrado",
        summary: "Comprobar, proteger y demostrar quién.",
        content_md: r#"# Hashes, firmas y cifrado

Comprobar, proteger y demostrar quién.

## Conceptos

- **hash**: huella de un contenido; no se puede deshacer.
- **cifrado**: solo lee quien tiene la clave.
- **firma**: demuestra quién lo hizo.
- **LUKS**: cifra un disco entero.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["hash", "cifrado", "firma", "LUKS"],
        order_index: 42,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué comprueba `sha256sum -c`?",
                options: &[
                    "Quién los hizo",
                    "Que están cifrados",
                    "Que los archivos no han cambiado",
                ],
                correct_index: 2,
                explanation: "Para saber quién los hizo hace falta una firma.",
            },
            QuestionSeed {
                prompt: "¿Con qué clave se cifra un mensaje para Leo?",
                options: &[
                    "Con la pública de Leo",
                    "Con la privada de Leo",
                    "Con tu privada",
                ],
                correct_index: 0,
                explanation: "Solo su clave privada lo abre.",
            },
            QuestionSeed {
                prompt: "Una contraseña ha llegado a un repositorio público. ¿Qué se hace?",
                options: &[
                    "Cambiarla",
                    "Borrar el commit",
                    "Hacer privado el repositorio",
                ],
                correct_index: 0,
                explanation: "Puede haberse copiado: ya no es secreta.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "linux-contenedores",
        title: "Contenedores por dentro",
        summary: "Namespaces, cgroups y capas.",
        content_md: r#"# Contenedores por dentro

Namespaces, cgroups y capas.

## Conceptos

- **namespace**: limita lo que ve un proceso.
- **cgroup**: limita lo que puede usar.
- **capa**: parte de solo lectura de una imagen.
- **volumen**: donde se guardan los datos que deben durar.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["namespace", "cgroup", "capa", "volumen"],
        order_index: 43,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Qué comparte un contenedor con el equipo?",
                options: &["Los procesos que ve", "El kernel", "El sistema de archivos"],
                correct_index: 1,
                explanation: "Por eso aísla menos que una máquina virtual.",
            },
            QuestionSeed {
                prompt: "¿Qué indica el código 137?",
                options: &[
                    "Terminó bien",
                    "No encontró el programa",
                    "Terminó por `KILL`, a menudo por falta de memoria",
                ],
                correct_index: 2,
                explanation: "Es 128 + 9.",
            },
            QuestionSeed {
                prompt: "¿A qué equivale estar en el grupo `docker`?",
                options: &["A un usuario normal", "A no tener red", "A ser `root`"],
                correct_index: 2,
                explanation: "Se puede montar todo el disco en un contenedor.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "linux-proyecto-registros",
        title: "Analizar un registro web",
        summary: "De unas órdenes sueltas a una herramienta.",
        content_md: r#"# Analizar un registro web

De unas órdenes sueltas a una herramienta.

## Conceptos

- **explorar**: mirar unas líneas antes de escribir nada.
- **validar**: comprobar argumentos y archivos al empezar.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["explorar", "validar"],
        order_index: 44,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Cómo se construye un script de análisis?",
                options: &[
                    "Escribiéndolo entero y probando al final",
                    "Empezando por las opciones",
                    "Probando cada orden suelta y uniéndolas después",
                ],
                correct_index: 2,
                explanation: "Cada paso se comprueba con datos pequeños.",
            },
            QuestionSeed {
                prompt: "¿Por qué `head` puede hacer fallar un script con `pipefail`?",
                options: &[
                    "Devuelve siempre 1",
                    "Cierra la tubería antes de que el otro termine",
                    "No admite tuberías",
                ],
                correct_index: 1,
                explanation: "El comando anterior recibe `SIGPIPE`.",
            },
            QuestionSeed {
                prompt: "¿Dónde van los mensajes de uso y error?",
                options: &["A `stdout`", "A `stderr`", "A un archivo"],
                correct_index: 1,
                explanation: "Así el resultado se puede guardar limpio.",
            },
        ],
    },
    LessonSeed {
        path_slug: CONCEPTS,
        slug: "linux-proyecto-copias",
        title: "Copias con versiones",
        summary: "Un script fiable, comprobado y programado.",
        content_md: r#"# Copias con versiones

Un script fiable, comprobado y programado.

## Conceptos

- **copia atómica**: aparece completa o no aparece.
- **retención**: cuántas copias se conservan.
- **cerrojo**: impide dos ejecuciones a la vez.

La explicación completa, con ejemplos, está en el documento de la lección.
"#,
        concepts: &["copia atómica", "retención", "cerrojo"],
        order_index: 45,
        estimated_minutes: 5,
        questions: &[
            QuestionSeed {
                prompt: "¿Por qué se escribe primero en un temporal?",
                options: &[
                    "Para no dejar una copia a medias con nombre definitivo",
                    "Para ir más rápido",
                    "Para ocupar menos",
                ],
                correct_index: 0,
                explanation: "`mv` en el mismo disco es instantáneo.",
            },
            QuestionSeed {
                prompt: "¿Cuándo se borran las copias antiguas?",
                options: &["Antes de empezar", "Después de comprobar la nueva", "Nunca"],
                correct_index: 1,
                explanation: "Si la nueva falla, aún tienes las anteriores.",
            },
            QuestionSeed {
                prompt: "¿Basta con copiar a otra carpeta del mismo disco?",
                options: &[
                    "Sí",
                    "No: si el disco falla, se pierden las dos",
                    "Sí, si está comprimida",
                ],
                correct_index: 1,
                explanation: "Al menos una copia debe estar fuera del equipo.",
            },
        ],
    },
];
