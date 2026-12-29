//! Ejercicios de Linux.

use super::PRACTICE;
use crate::code_lab::catalog::{ExerciseSeed, case, example};
use crate::code_lab::domain::Difficulty;

pub const EXERCISES: &[ExerciseSeed] = &[
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-hola",
        title: "Tu primer comando",
        difficulty: Difficulty::Easy,
        topic: "shell",
        level: 1,
        concepts: &["echo"],
        description_md: "Escribe `Hola, Linux`.",
        examples: &[example("", "Hola, Linux")],
        constraints: &[],
        hints: &["`echo` muestra lo que le pases."],
        starter_code: "#!/usr/bin/env bash\n# TODO: escribe el saludo\n",
        reference_solution: r#"#!/usr/bin/env bash
echo "Hola, Linux"
"#,
        test_cases: &[case("ejemplo", "", "Hola, Linux\n", true)],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-distribucion",
        title: "¿Qué distribución es?",
        difficulty: Difficulty::Easy,
        topic: "sistema",
        level: 1,
        concepts: &["/etc/os-release", "source"],
        description_md: "`/etc/os-release` describe la distribución con líneas `NOMBRE=valor`. El script recibe un archivo con ese formato. Muestra el valor de `PRETTY_NAME`, sin comillas.",
        examples: &[example(
            r#"printf 'ID=debian
PRETTY_NAME="Debian GNU/Linux 12"
' > os-release
$ script.sh os-release"#,
            "Debian GNU/Linux 12",
        )],
        constraints: &[],
        hints: &[
            r#"El archivo son asignaciones de shell: puedes leerlo con `source "$1"`."#,
            r#"Después, `echo "$PRETTY_NAME"`."#,
        ],
        starter_code: r#"#!/usr/bin/env bash
cat "$1"
"#,
        reference_solution: r#"#!/usr/bin/env bash
source "$1"
echo "$PRETTY_NAME"
"#,
        test_cases: &[
            case(
                "Debian",
                r#"printf 'ID=debian
PRETTY_NAME="Debian GNU/Linux 12"
' > os-release
$ script.sh os-release
"#,
                "Debian GNU/Linux 12\n",
                true,
            ),
            case(
                "Arch",
                r#"printf 'NAME="Arch Linux"
PRETTY_NAME="Arch Linux"
ID=arch
' > os-release
$ script.sh os-release
"#,
                "Arch Linux\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-resultado",
        title: "¿Ha ido bien?",
        difficulty: Difficulty::Easy,
        topic: "terminal",
        level: 1,
        concepts: &["$?", "código de salida"],
        description_md: "Ejecuta el comando que recibe el script como argumentos y escribe en la última línea `código N`, con su resultado.",
        examples: &[example("$ script.sh echo hola", "hola\ncódigo 0")],
        constraints: &[],
        hints: &[
            r#"`"$@"` es el comando completo, con sus argumentos."#,
            "`$?` hay que leerlo justo después.",
        ],
        starter_code: r#"#!/usr/bin/env bash
"$@"
echo "código"
"#,
        reference_solution: r#"#!/usr/bin/env bash
"$@"
echo "código $?"
"#,
        test_cases: &[
            case("bien", "$ script.sh echo hola\n", "hola\ncódigo 0\n", true),
            case("falla", "$ script.sh false\n", "código 1\n", false),
            case(
                "otro",
                "$ script.sh bash -c 'exit 7'\n",
                "código 7\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-tipo-comando",
        title: "¿Qué es cada comando?",
        difficulty: Difficulty::Easy,
        topic: "terminal",
        level: 1,
        concepts: &["type"],
        description_md: "Para cada nombre recibido, escribe `nombre: tipo`, donde el tipo es el que da `type -t` (`builtin`, `file`, `keyword`…) o `no existe`.",
        examples: &[example(
            "$ script.sh cd mkdir if",
            "cd: builtin\nmkdir: file\nif: keyword",
        )],
        constraints: &[],
        hints: &[
            "`type -t cd` escribe `builtin`, y falla si el nombre no existe.",
            r#"`$(type -t "$c" || echo "no existe")`."#,
        ],
        starter_code: r#"#!/usr/bin/env bash
for c in "$@"; do
    echo "$c: file"
done
"#,
        reference_solution: r#"#!/usr/bin/env bash
for c in "$@"; do
    echo "$c: $(type -t "$c" || echo "no existe")"
done
"#,
        test_cases: &[
            case(
                "tres",
                "$ script.sh cd mkdir if\n",
                "cd: builtin\nmkdir: file\nif: keyword\n",
                true,
            ),
            case(
                "inexistente",
                "$ script.sh nohaycomando echo\n",
                "nohaycomando: no existe\necho: builtin\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-partes-ruta",
        title: "Partes de una ruta",
        difficulty: Difficulty::Easy,
        topic: "rutas",
        level: 1,
        concepts: &["dirname", "basename"],
        description_md: "Recibe una ruta y escribe dos líneas: el directorio y el nombre.",
        examples: &[example(
            "$ script.sh /home/ana/foto.jpg",
            "/home/ana\nfoto.jpg",
        )],
        constraints: &[],
        hints: &[r#"`dirname` y `basename`. No olvides las comillas en `"$1"`."#],
        starter_code: r#"#!/usr/bin/env bash
echo "$1"
"#,
        reference_solution: r#"#!/usr/bin/env bash
dirname "$1"
basename "$1"
"#,
        test_cases: &[
            case(
                "normal",
                "$ script.sh /home/ana/foto.jpg\n",
                "/home/ana\nfoto.jpg\n",
                true,
            ),
            case(
                "con espacios",
                r#"$ script.sh "/srv/mis fotos/playa 1.jpg"
"#,
                "/srv/mis fotos\nplaya 1.jpg\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-ir-y-volver",
        title: "Ir y volver",
        difficulty: Difficulty::Medium,
        topic: "rutas",
        level: 2,
        concepts: &["cd", "pwd"],
        description_md: "Crea un archivo vacío `aqui.txt` dentro del directorio recibido y otro `vuelta.txt` en el directorio desde el que se llamó al script. Usa `cd`.",
        examples: &[example(
            "mkdir docs\n$ script.sh docs\nfind . -type f | sort",
            "./docs/aqui.txt\n./vuelta.txt",
        )],
        constraints: &[],
        hints: &[
            "`cd -` vuelve al anterior, pero escribe la ruta: redirígela a `/dev/null`.",
            r#"Otra opción: entrar en un subshell, `( cd "$1" && … )`, y así no hay que volver."#,
        ],
        starter_code: r#"#!/usr/bin/env bash
cd "$1"
touch aqui.txt
touch vuelta.txt
"#,
        reference_solution: r#"#!/usr/bin/env bash
cd "$1" || exit 1
touch aqui.txt
cd - > /dev/null || exit 1
touch vuelta.txt
"#,
        test_cases: &[
            case(
                "directo",
                "mkdir docs\n$ script.sh docs\nfind . -type f | sort\n",
                "./docs/aqui.txt\n./vuelta.txt\n",
                true,
            ),
            case(
                "con espacio",
                r#"mkdir -p "a b/c"
$ script.sh "a b/c"
find . -type f | sort
"#,
                "./a b/c/aqui.txt\n./vuelta.txt\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-ocultos",
        title: "También los ocultos",
        difficulty: Difficulty::Easy,
        topic: "comandos",
        level: 1,
        concepts: &["ls -A"],
        description_md: "Muestra, uno por línea, el contenido del directorio recibido, incluidos los archivos ocultos pero no `.` ni `..`.",
        examples: &[example(
            "mkdir d; touch d/uno d/.config\n$ script.sh d",
            ".config\nuno",
        )],
        constraints: &[],
        hints: &["`ls -a` incluye `.` y `..`; `ls -A`, no."],
        starter_code: r#"#!/usr/bin/env bash
ls "$1"
"#,
        reference_solution: r#"#!/usr/bin/env bash
ls -A "$1"
"#,
        test_cases: &[
            case(
                "mezcla",
                "mkdir d; touch d/uno d/.config\n$ script.sh d\n",
                ".config\nuno\n",
                true,
            ),
            case(
                "solo ocultos",
                "mkdir d; touch d/.a d/.b\n$ script.sh d\n",
                ".a\n.b\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-mas-grande",
        title: "El más grande",
        difficulty: Difficulty::Medium,
        topic: "comandos",
        level: 2,
        concepts: &["ls -S", "head"],
        description_md: "Escribe solo el nombre del archivo más grande del directorio recibido.",
        examples: &[example(
            "mkdir d; printf 'a' > d/a; printf 'aaaaaaaaaa' > d/m; printf 'aaa' > d/z\n$ script.sh d",
            "m",
        )],
        constraints: &[],
        hints: &[
            "`ls -S` ordena por tamaño, primero el mayor.",
            "`head -n 1` se queda con la primera línea.",
        ],
        starter_code: r#"#!/usr/bin/env bash
ls "$1" | head -n 1
"#,
        reference_solution: r#"#!/usr/bin/env bash
ls -S "$1" | head -n 1
"#,
        test_cases: &[
            case(
                "tres",
                "mkdir d; printf 'a' > d/a; printf 'aaaaaaaaaa' > d/m; printf 'aaa' > d/z\n$ script.sh d\n",
                "m\n",
                true,
            ),
            case(
                "otro",
                "mkdir d; printf 'aa' > d/1; printf 'a' > d/2; printf 'aaaa' > d/con.txt\n$ script.sh d\n",
                "con.txt\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-crear-arbol",
        title: "Crear una estructura",
        difficulty: Difficulty::Easy,
        topic: "archivos",
        level: 1,
        concepts: &["mkdir -p", "touch"],
        description_md: "Dentro del directorio recibido, que puede no existir, crea `src/main.c`, `docs/` y `tests/datos/`.",
        examples: &[example(
            "$ script.sh app\nfind . | sort",
            ".\n./app\n./app/docs\n./app/src\n./app/src/main.c\n./app/tests\n./app/tests/datos",
        )],
        constraints: &[],
        hints: &[
            "`mkdir -p` crea todo el camino.",
            "Los directorios antes que el archivo.",
        ],
        starter_code: r#"#!/usr/bin/env bash
mkdir "$1"
"#,
        reference_solution: r#"#!/usr/bin/env bash
mkdir -p "$1/src" "$1/docs" "$1/tests/datos"
touch "$1/src/main.c"
"#,
        test_cases: &[
            case(
                "nuevo",
                "$ script.sh app\nfind . | sort\n",
                ".\n./app\n./app/docs\n./app/src\n./app/src/main.c\n./app/tests\n./app/tests/datos\n",
                true,
            ),
            case(
                "ruta larga",
                r#"$ script.sh "mis cosas/app"
find . | sort
"#,
                r#".
./mis cosas
./mis cosas/app
./mis cosas/app/docs
./mis cosas/app/src
./mis cosas/app/src/main.c
./mis cosas/app/tests
./mis cosas/app/tests/datos
"#,
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-renombrar",
        title: "Cambiar la extensión",
        difficulty: Difficulty::Medium,
        topic: "archivos",
        level: 2,
        concepts: &["mv", "bucle"],
        description_md: "Cambia la extensión de todos los `.txt` del directorio actual a `.md`. Puede haber nombres con espacios, y el contenido debe conservarse.",
        examples: &[example(
            r#"echo 1 > a.txt; echo 2 > "b c.txt"; echo 3 > d.csv
$ script.sh
grep -r . . | sort"#,
            "./a.md:1\n./b c.md:2\n./d.csv:3",
        )],
        constraints: &[],
        hints: &[
            "Recorre `*.txt` con `for`.",
            r#"`"${f%.txt}.md"` es el nombre nuevo."#,
        ],
        starter_code: r#"#!/usr/bin/env bash
for f in *.txt; do
    echo "$f"
done
"#,
        reference_solution: r#"#!/usr/bin/env bash
for f in *.txt; do
    mv -- "$f" "${f%.txt}.md"
done
"#,
        test_cases: &[
            case(
                "dos",
                r#"echo 1 > a.txt; echo 2 > "b c.txt"; echo 3 > d.csv
$ script.sh
grep -r . . | sort
"#,
                "./a.md:1\n./b c.md:2\n./d.csv:3\n",
                true,
            ),
            case(
                "punto",
                "echo x > v1.2.txt\n$ script.sh\ngrep -r . . | sort\n",
                "./v1.2.md:x\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-enlace-version",
        title: "Cambiar de versión con un enlace",
        difficulty: Difficulty::Medium,
        topic: "archivos",
        level: 2,
        concepts: &["ln -s", "enlace simbólico"],
        description_md: "`actual` es un enlace al directorio de la versión en uso, y puede existir ya. Haz que apunte al directorio recibido.",
        examples: &[example(
            "mkdir v1 v2; ln -s v1 actual\n$ script.sh v2\nreadlink actual; ls v1",
            "v2",
        )],
        constraints: &[],
        hints: &[
            "`ln -s destino nombre` falla si el enlace ya existe: `-f` lo reemplaza.",
            "Si `actual` apunta a un directorio, `ln -sf` crearía el enlace **dentro**. Se evita con `-n`.",
        ],
        starter_code: r#"#!/usr/bin/env bash
ln -s "$1" actual
"#,
        reference_solution: r#"#!/usr/bin/env bash
ln -sfn "$1" actual
"#,
        test_cases: &[
            case(
                "ya existía",
                "mkdir v1 v2; ln -s v1 actual\n$ script.sh v2\nreadlink actual; ls v1\n",
                "v2\n",
                true,
            ),
            case(
                "nuevo",
                "mkdir v1\n$ script.sh v1\nreadlink actual; ls v1\n",
                "v1\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-comodin-fotos",
        title: "Solo algunas fotos",
        difficulty: Difficulty::Easy,
        topic: "comodines",
        level: 1,
        concepts: &["*", "[ ]"],
        description_md: "Muestra con `echo` los archivos que empiezan por `foto`, siguen con **un solo** dígito y terminan en `.jpg`. Siempre hay alguno.",
        examples: &[example(
            "touch foto1.jpg foto2.jpg foto10.jpg fotos.jpg foto3.png",
            "foto1.jpg foto2.jpg",
        )],
        constraints: &[],
        hints: &["`[0-9]` es exactamente un dígito."],
        starter_code: "#!/usr/bin/env bash\necho foto*.jpg\n",
        reference_solution: "#!/usr/bin/env bash\necho foto[0-9].jpg\n",
        test_cases: &[
            case(
                "varios",
                "touch foto1.jpg foto2.jpg foto10.jpg fotos.jpg foto3.png\n",
                "foto1.jpg foto2.jpg\n",
                true,
            ),
            case(
                "uno",
                "touch foto7.jpg fotoA.jpg foto77.jpg\n",
                "foto7.jpg\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-comillas",
        title: "El nombre que se parte",
        difficulty: Difficulty::Easy,
        topic: "comodines",
        level: 1,
        concepts: &["comillas"],
        description_md: "El script cuenta las líneas de cada archivo recibido, pero falla si el nombre tiene espacios. Corrígelo.",
        examples: &[example(
            r#"printf 'a
b
' > "mis notas.txt"; echo x > otro.txt
$ script.sh "mis notas.txt" otro.txt"#,
            "2 mis notas.txt\n1 otro.txt",
        )],
        constraints: &[],
        hints: &["Faltan comillas en dos sitios: en `$@` y en `$f`."],
        starter_code: r#"#!/usr/bin/env bash
for f in $@; do
    echo "$(wc -l < $f) $f"
done
"#,
        reference_solution: r#"#!/usr/bin/env bash
for f in "$@"; do
    echo "$(wc -l < "$f") $f"
done
"#,
        test_cases: &[
            case(
                "con espacio",
                r#"printf 'a
b
' > "mis notas.txt"; echo x > otro.txt
$ script.sh "mis notas.txt" otro.txt
"#,
                "2 mis notas.txt\n1 otro.txt\n",
                true,
            ),
            case(
                "dos espacios",
                r#"echo x > "a  b"
$ script.sh "a  b"
"#,
                "1 a  b\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-lineas-centro",
        title: "Un trozo del archivo",
        difficulty: Difficulty::Easy,
        topic: "leer archivos",
        level: 1,
        concepts: &["sed -n"],
        description_md: "Recibe un archivo, una línea inicial y una final. Muestra solo esas líneas, las dos incluidas.",
        examples: &[example(
            "printf 'uno\ndos\ntres\ncuatro\ncinco\n' > f.txt\n$ script.sh f.txt 2 4",
            "dos\ntres\ncuatro",
        )],
        constraints: &[],
        hints: &[
            "`sed -n '3,5p' archivo` muestra de la 3 a la 5.",
            r#"Con variables hacen falta comillas dobles: `"$2,$3p"` no vale, porque `$3p` se lee distinto; escribe `"$2,${3}p"`."#,
        ],
        starter_code: r#"#!/usr/bin/env bash
head -n "$3" "$1"
"#,
        reference_solution: r#"#!/usr/bin/env bash
sed -n "$2,${3}p" "$1"
"#,
        test_cases: &[
            case(
                "dos a cuatro",
                "printf 'uno\ndos\ntres\ncuatro\ncinco\n' > f.txt\n$ script.sh f.txt 2 4\n",
                "dos\ntres\ncuatro\n",
                true,
            ),
            case(
                "una",
                "printf 'uno\ndos\ntres\ncuatro\ncinco\n' > f.txt\n$ script.sh f.txt 5 5\n",
                "cinco\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-quitar-cr",
        title: "Archivos de Windows",
        difficulty: Difficulty::Medium,
        topic: "leer archivos",
        level: 2,
        concepts: &["sed -i", r#"\r"#],
        description_md: r#"Los archivos recibidos vienen de Windows y cada línea termina en `\r`. Quítalo de los propios archivos, y solo al final de la línea."#,
        examples: &[example(
            r#"printf 'a\r\nb\r\n' > a.txt; printf 'c\r\n' > b.txt
$ script.sh a.txt b.txt
od -c a.txt; od -c b.txt"#,
            r#"0000000   a  \n   b  \n
0000004
0000000   c  \n
0000002"#,
        )],
        constraints: &[],
        hints: &[r#"`sed -i 's/\r$//'` modifica el archivo."#],
        starter_code: r#"#!/usr/bin/env bash
cat "$@"
"#,
        reference_solution: r#"#!/usr/bin/env bash
sed -i 's/\r$//' "$@"
"#,
        test_cases: &[
            case(
                "dos",
                r#"printf 'a\r\nb\r\n' > a.txt; printf 'c\r\n' > b.txt
$ script.sh a.txt b.txt
od -c a.txt; od -c b.txt
"#,
                r#"0000000   a  \n   b  \n
0000004
0000000   c  \n
0000002
"#,
                true,
            ),
            case(
                "en medio",
                r#"printf 'a\rb\r\n' > a.txt
$ script.sh a.txt
od -c a.txt
"#,
                r#"0000000   a  \r   b  \n
0000004
"#,
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-separar-errores",
        title: "Errores a su archivo",
        difficulty: Difficulty::Easy,
        topic: "redirecciones",
        level: 1,
        concepts: &["2>"],
        description_md: "Ejecuta `./programa` guardando su salida en `salida.txt` y sus errores en `errores.txt`. No debe verse nada.",
        examples: &[example(
            r#"printf '#!/bin/bash
echo resultado
echo aviso >&2
echo "$DATO"
' > programa; chmod +x programa
export DATO=fin
$ script.sh
echo "salida: $(cat salida.txt)"; echo "errores: $(cat errores.txt)""#,
            "salida: resultado\nfin\nerrores: aviso",
        )],
        constraints: &[],
        hints: &["`>` es la salida normal y `2>`, la de errores."],
        starter_code: "#!/usr/bin/env bash\n./programa\n",
        reference_solution: "#!/usr/bin/env bash\n./programa > salida.txt 2> errores.txt\n",
        test_cases: &[
            case(
                "uno",
                r#"printf '#!/bin/bash
echo resultado
echo aviso >&2
echo "$DATO"
' > programa; chmod +x programa
export DATO=fin
$ script.sh
echo "salida: $(cat salida.txt)"; echo "errores: $(cat errores.txt)"
"#,
                "salida: resultado\nfin\nerrores: aviso\n",
                true,
            ),
            case(
                "otro",
                r#"printf '#!/bin/bash
echo resultado
echo aviso >&2
echo "$DATO"
' > programa; chmod +x programa
export DATO=42
$ script.sh
echo "salida: $(cat salida.txt)"; echo "errores: $(cat errores.txt)"
"#,
                "salida: resultado\n42\nerrores: aviso\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-tee",
        title: "Guardar y seguir",
        difficulty: Difficulty::Medium,
        topic: "redirecciones",
        level: 2,
        concepts: &["tee"],
        description_md: "Ordena la entrada estándar, guarda el resultado en el archivo recibido y escribe cuántas líneas son. Hazlo en una sola tubería, con `tee`.",
        examples: &[example(
            r#"$ printf 'c\na\nb\n' | script.sh orden.txt
cat orden.txt"#,
            "3\na\nb\nc",
        )],
        constraints: &[],
        hints: &["`sort | tee archivo | wc -l`."],
        starter_code: r#"#!/usr/bin/env bash
sort > "$1"
"#,
        reference_solution: r#"#!/usr/bin/env bash
sort | tee "$1" | wc -l
"#,
        test_cases: &[
            case(
                "tres",
                r#"$ printf 'c\na\nb\n' | script.sh orden.txt
cat orden.txt
"#,
                "3\na\nb\nc\n",
                true,
            ),
            case(
                "una",
                "$ echo hola | script.sh orden.txt\ncat orden.txt\n",
                "1\nhola\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-orden-redireccion",
        title: "Todo al mismo archivo",
        difficulty: Difficulty::Medium,
        topic: "redirecciones",
        level: 2,
        concepts: &["2>&1"],
        description_md: "Debe **añadir** a `todo.log` tanto la salida como los errores de `./programa`. Ahora los errores se pierden y el contenido anterior también.",
        examples: &[example(
            r#"printf '#!/bin/bash
echo bien
echo mal >&2
' > programa; chmod +x programa
echo anterior > todo.log
$ script.sh
cat todo.log"#,
            "anterior\nbien\nmal",
        )],
        constraints: &[],
        hints: &[
            "`>>` añade.",
            "`2>&1` va después de redirigir la salida: copia el destino que tenga en ese momento.",
        ],
        starter_code: "#!/usr/bin/env bash\n./programa 2>&1 > todo.log 2>/dev/null\n",
        reference_solution: "#!/usr/bin/env bash\n./programa >> todo.log 2>&1\n",
        test_cases: &[
            case(
                "con anterior",
                r#"printf '#!/bin/bash
echo bien
echo mal >&2
' > programa; chmod +x programa
echo anterior > todo.log
$ script.sh
cat todo.log
"#,
                "anterior\nbien\nmal\n",
                true,
            ),
            case(
                "desde cero",
                r#"printf '#!/bin/bash
echo bien
echo mal >&2
' > programa; chmod +x programa
$ script.sh
cat todo.log
"#,
                "bien\nmal\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-grep-contar",
        title: "Contar errores",
        difficulty: Difficulty::Easy,
        topic: "grep",
        level: 1,
        concepts: &["-i", "-c"],
        description_md: "Escribe cuántas líneas del archivo recibido contienen `error`, en mayúsculas o minúsculas.",
        examples: &[example(
            "printf 'ERROR red\nok\nError disco\nerror x error\n' > app.log\n$ script.sh app.log",
            "3",
        )],
        constraints: &[],
        hints: &["`-i` ignora mayúsculas y `-c` cuenta líneas."],
        starter_code: r#"#!/usr/bin/env bash
grep error "$1"
"#,
        reference_solution: r#"#!/usr/bin/env bash
grep -ic error "$1"
"#,
        test_cases: &[
            case(
                "tres",
                "printf 'ERROR red\nok\nError disco\nerror x error\n' > app.log\n$ script.sh app.log\n",
                "3\n",
                true,
            ),
            case(
                "ninguno",
                "printf 'ok\nbien\n' > app.log\n$ script.sh app.log\n",
                "0\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-grep-ip",
        title: "Sacar las direcciones IP",
        difficulty: Difficulty::Medium,
        topic: "grep",
        level: 2,
        concepts: &["-o", "-E"],
        description_md: "Escribe, sin repetir y ordenadas con `sort -u`, las direcciones IPv4 que aparezcan en el archivo recibido. Basta con cuatro números de una a tres cifras separados por puntos.",
        examples: &[example(
            r#"printf 'de 10.0.0.5 a 10.0.0.9
versión 1.2.3
otra vez 10.0.0.5:80
' > red.log
$ script.sh red.log"#,
            "10.0.0.5\n10.0.0.9",
        )],
        constraints: &[],
        hints: &[
            "`-o` muestra solo lo que encaja y `-E` activa `{1,3}`.",
            r#"El punto se escribe `\.`."#,
        ],
        starter_code: r#"#!/usr/bin/env bash
grep -o '[0-9]*' "$1" | sort -u
"#,
        reference_solution: r#"#!/usr/bin/env bash
grep -oE '[0-9]{1,3}(\.[0-9]{1,3}){3}' "$1" | sort -u
"#,
        test_cases: &[
            case(
                "dos",
                r#"printf 'de 10.0.0.5 a 10.0.0.9
versión 1.2.3
otra vez 10.0.0.5:80
' > red.log
$ script.sh red.log
"#,
                "10.0.0.5\n10.0.0.9\n",
                true,
            ),
            case(
                "una",
                "printf 'src=192.168.1.34 dst=\n' > red.log\n$ script.sh red.log\n",
                "192.168.1.34\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-grep-config",
        title: "La configuración sin ruido",
        difficulty: Difficulty::Medium,
        topic: "grep",
        level: 2,
        concepts: &["-v", "^", "$"],
        description_md: "Muestra el archivo recibido sin las líneas vacías ni los comentarios, que empiezan por `#`, quizá con espacios delante. Conserva los `#` que estén dentro de una línea.",
        examples: &[example(
            "printf '# título\n\ncolor=#fff\n   # otro\npuerto=80\n  \n' > app.conf\n$ script.sh app.conf",
            "color=#fff\npuerto=80",
        )],
        constraints: &[],
        hints: &[
            "`-v` muestra lo que no encaja.",
            "`^[[:space:]]*(#|$)` cubre los dos casos.",
        ],
        starter_code: r#"#!/usr/bin/env bash
grep -v '#' "$1"
"#,
        reference_solution: r#"#!/usr/bin/env bash
grep -vE '^[[:space:]]*(#|$)' "$1"
"#,
        test_cases: &[
            case(
                "completo",
                "printf '# título\n\ncolor=#fff\n   # otro\npuerto=80\n  \n' > app.conf\n$ script.sh app.conf\n",
                "color=#fff\npuerto=80\n",
                true,
            ),
            case(
                "sin nada que quitar",
                "printf 'a=1\n  b=2\n' > app.conf\n$ script.sh app.conf\n",
                "a=1\n  b=2\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-frecuentes",
        title: "Los más frecuentes",
        difficulty: Difficulty::Easy,
        topic: "filtros",
        level: 1,
        concepts: &["sort", "uniq -c"],
        description_md: "Escribe las dos líneas más repetidas de la entrada, de más a menos, como las muestra `uniq -c`. No habrá empates.",
        examples: &[example(
            r#"$ printf 'pera\nkiwi\npera\nuva\npera\nkiwi\n' | script.sh"#,
            "      3 pera\n      2 kiwi",
        )],
        constraints: &[],
        hints: &[
            "`uniq` solo cuenta las que van seguidas: ordena antes.",
            "`sort | uniq -c | sort -rn | head -n 2`",
        ],
        starter_code: "#!/usr/bin/env bash\nuniq -c | head -n 2\n",
        reference_solution: "#!/usr/bin/env bash\nsort | uniq -c | sort -rn | head -n 2\n",
        test_cases: &[
            case(
                "fruta",
                r#"$ printf 'pera\nkiwi\npera\nuva\npera\nkiwi\n' | script.sh
"#,
                "      3 pera\n      2 kiwi\n",
                true,
            ),
            case(
                "números",
                r#"$ printf '7\n7\n7\n8\n9\n9\n' | script.sh
"#,
                "      3 7\n      2 9\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-ordenar-columna",
        title: "Ordenar por una columna",
        difficulty: Difficulty::Medium,
        topic: "filtros",
        level: 2,
        concepts: &["sort -t -k -n"],
        description_md: "El archivo recibido tiene líneas `nombre,zona,total`. Muéstralas de mayor a menor total.",
        examples: &[example(
            "printf 'ana,norte,120\nleo,sur,95\neva,norte,1040\n' > v.csv\n$ script.sh v.csv",
            "eva,norte,1040\nana,norte,120\nleo,sur,95",
        )],
        constraints: &[],
        hints: &["`-t,` indica el separador, `-k3,3` la columna y `nr`, numérico e inverso."],
        starter_code: r#"#!/usr/bin/env bash
sort -r "$1"
"#,
        reference_solution: r#"#!/usr/bin/env bash
sort -t, -k3,3nr "$1"
"#,
        test_cases: &[
            case(
                "tres",
                "printf 'ana,norte,120\nleo,sur,95\neva,norte,1040\n' > v.csv\n$ script.sh v.csv\n",
                "eva,norte,1040\nana,norte,120\nleo,sur,95\n",
                true,
            ),
            case(
                "otros",
                "printf 'z,a,9\nb,c,10\na,a,8\n' > v.csv\n$ script.sh v.csv\n",
                "b,c,10\nz,a,9\na,a,8\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-solo-en-uno",
        title: "Los que faltan",
        difficulty: Difficulty::Medium,
        topic: "filtros",
        level: 2,
        concepts: &["comm", "sort"],
        description_md: "Recibe dos archivos con nombres desordenados. Escribe, en orden alfabético, los que están en el primero y no en el segundo.",
        examples: &[example(
            "printf 'leo\nana\neva\n' > a; printf 'ana\nluz\n' > b\n$ script.sh a b",
            "eva\nleo",
        )],
        constraints: &[],
        hints: &[
            "`comm -23` muestra lo que solo está en el primero, pero necesita archivos ordenados.",
            r#"`<(sort "$1")` pasa la salida de un comando como si fuera un archivo."#,
        ],
        starter_code: r#"#!/usr/bin/env bash
comm "$1" "$2"
"#,
        reference_solution: r#"#!/usr/bin/env bash
comm -23 <(sort "$1") <(sort "$2")
"#,
        test_cases: &[
            case(
                "dos faltan",
                "printf 'leo\nana\neva\n' > a; printf 'ana\nluz\n' > b\n$ script.sh a b\n",
                "eva\nleo\n",
                true,
            ),
            case(
                "uno",
                "printf 'z\ny\nx\n' > a; printf 'x\nz\n' > b\n$ script.sh a b\n",
                "y\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-sed-puerto",
        title: "Cambiar un ajuste",
        difficulty: Difficulty::Easy,
        topic: "sed",
        level: 1,
        concepts: &["s///", "sed -i"],
        description_md: "Cambia en el propio `app.conf` el valor de `puerto` por el número recibido. No toques otros ajustes que contengan `puerto`.",
        examples: &[example(
            "printf 'host=a\npuerto=80\naeropuerto=MAD\n' > app.conf\n$ script.sh 9000\ncat app.conf",
            "host=a\npuerto=9000\naeropuerto=MAD",
        )],
        constraints: &[],
        hints: &[
            "`^puerto=` exige que la línea empiece así.",
            "Con comillas dobles se sustituye `$1`.",
        ],
        starter_code: r#"#!/usr/bin/env bash
sed "s/puerto=.*/puerto=$1/" app.conf
"#,
        reference_solution: r#"#!/usr/bin/env bash
sed -i "s/^puerto=.*/puerto=$1/" app.conf
"#,
        test_cases: &[
            case(
                "nueve mil",
                "printf 'host=a\npuerto=80\naeropuerto=MAD\n' > app.conf\n$ script.sh 9000\ncat app.conf\n",
                "host=a\npuerto=9000\naeropuerto=MAD\n",
                true,
            ),
            case(
                "otro",
                "printf 'host=a\npuerto=80\naeropuerto=MAD\n' > app.conf\n$ script.sh 443\ncat app.conf\n",
                "host=a\npuerto=443\naeropuerto=MAD\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-sed-fechas",
        title: "Dar la vuelta a las fechas",
        difficulty: Difficulty::Medium,
        topic: "sed",
        level: 2,
        concepts: &["-E", "grupos"],
        description_md: "Convierte todas las fechas `2024-05-17` de la entrada en `17/05/2024`. Puede haber varias en una línea.",
        examples: &[example(
            r#"$ echo "del 2024-05-17 al 2024-06-01" | script.sh"#,
            "del 17/05/2024 al 01/06/2024",
        )],
        constraints: &[],
        hints: &[
            r#"Guarda cada parte con paréntesis y úsalas como `\3`, `\2` y `\1`."#,
            "Con `|` como separador no hay que escapar las barras. Falta la `g` para cambiarlas todas.",
        ],
        starter_code: r#"#!/usr/bin/env bash
sed 's/-/\//g'
"#,
        reference_solution: r#"#!/usr/bin/env bash
sed -E 's|([0-9]{4})-([0-9]{2})-([0-9]{2})|\3/\2/\1|g'
"#,
        test_cases: &[
            case(
                "dos",
                r#"$ echo "del 2024-05-17 al 2024-06-01" | script.sh
"#,
                "del 17/05/2024 al 01/06/2024\n",
                true,
            ),
            case(
                "con guion",
                r#"$ echo "vuelo A-1: 2025-12-31" | script.sh
"#,
                "vuelo A-1: 31/12/2025\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-awk-suma",
        title: "Sumar una columna",
        difficulty: Difficulty::Easy,
        topic: "awk",
        level: 1,
        concepts: &["END", "$NF"],
        description_md: "Escribe la suma de la última columna de la entrada. Las columnas van separadas por espacios.",
        examples: &[example(
            r#"$ printf 'a 10\nb x 20\nc 5\n' | script.sh"#,
            "35",
        )],
        constraints: &[],
        hints: &[
            "`$NF` es la última columna.",
            "`END { print total }` se ejecuta al terminar.",
        ],
        starter_code: "#!/usr/bin/env bash\nawk '{ print $NF }'\n",
        reference_solution: "#!/usr/bin/env bash\nawk '{ total += $NF } END { print total }'\n",
        test_cases: &[
            case(
                "tres",
                r#"$ printf 'a 10\nb x 20\nc 5\n' | script.sh
"#,
                "35\n",
                true,
            ),
            case(
                "una",
                r#"$ echo "7 8 9" | script.sh
"#,
                "9\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-awk-grupos",
        title: "Total por zona",
        difficulty: Difficulty::Medium,
        topic: "awk",
        level: 2,
        concepts: &["arrays", "-F"],
        description_md: "El archivo recibido es un CSV con cabecera: `nombre,zona,total`. Escribe `zona total` por cada zona, en orden alfabético.",
        examples: &[example(
            "printf 'nombre,zona,total\nana,sur,1\nleo,norte,95\neva,sur,80\n' > v.csv\n$ script.sh v.csv",
            "norte 95\nsur 81",
        )],
        constraints: &[],
        hints: &[
            "Salta la cabecera con `NR > 1`.",
            "`t[$2] += $3` acumula por zona; el orden lo pone `sort`.",
        ],
        starter_code: r#"#!/usr/bin/env bash
awk -F, '{ print $2, $3 }' "$1"
"#,
        reference_solution: r#"#!/usr/bin/env bash
awk -F, 'NR > 1 { t[$2] += $3 } END { for (z in t) print z, t[z] }' "$1" | sort
"#,
        test_cases: &[
            case(
                "dos zonas",
                "printf 'nombre,zona,total\nana,sur,1\nleo,norte,95\neva,sur,80\n' > v.csv\n$ script.sh v.csv\n",
                "norte 95\nsur 81\n",
                true,
            ),
            case(
                "una",
                "printf 'nombre,zona,total\na,este,2\nb,este,3\n' > v.csv\n$ script.sh v.csv\n",
                "este 5\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-awk-unir",
        title: "Cruzar dos archivos",
        difficulty: Difficulty::Hard,
        topic: "awk",
        level: 3,
        concepts: &["NR==FNR", "arrays"],
        description_md: "`precios.txt` tiene `producto precio` y `ventas.txt`, `producto unidades`. Escribe el importe de cada venta como `producto importe`, en el orden de las ventas, y omite los productos sin precio.",
        examples: &[example(
            "printf 'pera 2\nuva 3\n' > precios.txt; printf 'uva 5\nkiwi 1\npera 4\nuva 1\n' > ventas.txt",
            "uva 15\npera 8\nuva 3",
        )],
        constraints: &[],
        hints: &[
            "Al leer dos archivos, `NR == FNR` solo es cierto en el primero.",
            "`NR == FNR { p[$1] = $2; next }` guarda los precios.",
        ],
        starter_code: "#!/usr/bin/env bash\nawk '{ print $1, $2 }' ventas.txt\n",
        reference_solution: r#"#!/usr/bin/env bash
awk 'NR == FNR { p[$1] = $2; next } $1 in p { print $1, $2 * p[$1] }' precios.txt ventas.txt
"#,
        test_cases: &[
            case(
                "con uno sin precio",
                "printf 'pera 2\nuva 3\n' > precios.txt; printf 'uva 5\nkiwi 1\npera 4\nuva 1\n' > ventas.txt\n",
                "uva 15\npera 8\nuva 3\n",
                true,
            ),
            case(
                "decimales",
                "printf 'pan 1.5\n' > precios.txt; printf 'pan 3\n' > ventas.txt\n",
                "pan 4.5\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-find-extension",
        title: "Buscar por nombre",
        difficulty: Difficulty::Easy,
        topic: "find",
        level: 1,
        concepts: &["-name", "-type"],
        description_md: "Escribe, ordenadas con `sort`, las rutas de los **archivos** `.log` que haya en el directorio recibido o en sus subdirectorios.",
        examples: &[example(
            "mkdir -p d/a/b d/viejo.log; touch d/x.log d/a/b/y.log d/z.txt\n$ script.sh d",
            "d/a/b/y.log\nd/x.log",
        )],
        constraints: &[],
        hints: &[
            r#"`find "$1" -type f -name '*.log'`."#,
            "El patrón lleva comillas para que no lo sustituya la shell.",
        ],
        starter_code: r#"#!/usr/bin/env bash
ls "$1"/*.log
"#,
        reference_solution: r#"#!/usr/bin/env bash
find "$1" -type f -name '*.log' | sort
"#,
        test_cases: &[
            case(
                "anidados",
                "mkdir -p d/a/b d/viejo.log; touch d/x.log d/a/b/y.log d/z.txt\n$ script.sh d\n",
                "d/a/b/y.log\nd/x.log\n",
                true,
            ),
            case(
                "con espacio",
                r#"mkdir -p "d/a b"; touch "d/a b/1.log"
$ script.sh d
"#,
                "d/a b/1.log\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-find-viejos",
        title: "Borrar lo antiguo",
        difficulty: Difficulty::Medium,
        topic: "find",
        level: 2,
        concepts: &["-mtime", "-delete"],
        description_md: "Borra del directorio recibido los archivos `.tmp` modificados hace más de 30 días, también en subdirectorios, y nada más.",
        examples: &[example(
            r#"mkdir -p d/s; touch d/nuevo.tmp d/s/n2.tmp; touch -d '60 days ago' d/viejo.tmp d/s/v2.tmp d/viejo.txt
$ script.sh d
find d -type f | sort"#,
            "d/nuevo.tmp\nd/s/n2.tmp\nd/viejo.txt",
        )],
        constraints: &[],
        hints: &[
            "`-mtime +30` es «hace más de 30 días».",
            "`-delete` va al final. Pruébalo antes sin él.",
        ],
        starter_code: r#"#!/usr/bin/env bash
find "$1" -name '*.tmp' -delete
"#,
        reference_solution: r#"#!/usr/bin/env bash
find "$1" -type f -name '*.tmp' -mtime +30 -delete
"#,
        test_cases: &[
            case(
                "básico",
                r#"mkdir -p d/s; touch d/nuevo.tmp d/s/n2.tmp; touch -d '60 days ago' d/viejo.tmp d/s/v2.tmp d/viejo.txt
$ script.sh d
find d -type f | sort
"#,
                "d/nuevo.tmp\nd/s/n2.tmp\nd/viejo.txt\n",
                true,
            ),
            case(
                "subdirectorio",
                r#"mkdir -p d/s; touch d/nuevo.tmp d/s/n2.tmp; touch -d '60 days ago' d/viejo.tmp d/s/v2.tmp d/viejo.txt
$ script.sh d/s
find d -type f | sort
"#,
                "d/nuevo.tmp\nd/s/n2.tmp\nd/viejo.tmp\nd/viejo.txt\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-find-xargs",
        title: "Nombres con espacios",
        difficulty: Difficulty::Medium,
        topic: "find",
        level: 2,
        concepts: &["-print0", "xargs -0"],
        description_md: "Escribe la suma de las líneas de todos los `.txt` del directorio recibido y sus subdirectorios. Falla con los nombres que tienen espacios. Hay al menos uno.",
        examples: &[example(
            r#"mkdir -p "d/x y"; printf '1
2
' > "d/a b.txt"; echo 3 > d/c.txt; echo 4 > "d/x y/e.txt"
$ script.sh d"#,
            "4",
        )],
        constraints: &[],
        hints: &[
            "`-print0` y `xargs -0` separan con un carácter que no puede estar en un nombre.",
            "Con `cat` se juntan todos: `… | xargs -0 cat | wc -l`.",
        ],
        starter_code: r#"#!/usr/bin/env bash
find "$1" -name '*.txt' | xargs cat 2>/dev/null | wc -l
"#,
        reference_solution: r#"#!/usr/bin/env bash
find "$1" -name '*.txt' -print0 | xargs -0 cat | wc -l
"#,
        test_cases: &[
            case(
                "tres",
                r#"mkdir -p "d/x y"; printf '1
2
' > "d/a b.txt"; echo 3 > d/c.txt; echo 4 > "d/x y/e.txt"
$ script.sh d
"#,
                "4\n",
                true,
            ),
            case(
                "uno",
                r#"mkdir d; printf '1
2
3
' > "d/mi lista.txt"
$ script.sh d
"#,
                "3\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-usuarios-reales",
        title: "Las personas del sistema",
        difficulty: Difficulty::Easy,
        topic: "usuarios",
        level: 1,
        concepts: &["/etc/passwd", "awk -F"],
        description_md: "Recibe un archivo con el formato de `/etc/passwd`. Escribe el nombre de los usuarios con número (tercer campo) de 1000 a 59999.",
        examples: &[example(
            r#"printf 'root:x:0:0::/root:/bin/bash
ana:x:1000:1000::/home/ana:/bin/bash
nobody:x:65534:65534::/:/usr/bin/nologin
leo:x:1001:1001::/home/leo:/bin/zsh
' > passwd
$ script.sh passwd"#,
            "ana\nleo",
        )],
        constraints: &[],
        hints: &["`awk -F: '$3 >= 1000 { print $1 }'` y añade el límite superior con `&&`."],
        starter_code: r#"#!/usr/bin/env bash
cut -d: -f1 "$1"
"#,
        reference_solution: r#"#!/usr/bin/env bash
awk -F: '$3 >= 1000 && $3 < 60000 { print $1 }' "$1"
"#,
        test_cases: &[
            case(
                "dos",
                r#"printf 'root:x:0:0::/root:/bin/bash
ana:x:1000:1000::/home/ana:/bin/bash
nobody:x:65534:65534::/:/usr/bin/nologin
leo:x:1001:1001::/home/leo:/bin/zsh
' > passwd
$ script.sh passwd
"#,
                "ana\nleo\n",
                true,
            ),
            case(
                "una",
                r#"printf 'daemon:x:2:2::/:/usr/bin/nologin
eva:x:1500:1500::/home/eva:/bin/bash
' > passwd
$ script.sh passwd
"#,
                "eva\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-en-grupo",
        title: "¿Está en el grupo?",
        difficulty: Difficulty::Medium,
        topic: "usuarios",
        level: 2,
        concepts: &["/etc/group", "grep -q"],
        description_md: "Recibe un archivo como `/etc/group`, un grupo y un usuario. Escribe `si` o `no` según el usuario esté en la lista del cuarto campo, separada por comas. `ana` no es `mariana`.",
        examples: &[example(
            r#"printf 'wheel:x:998:ana,leo
devs:x:1002:mariana,eva
ana:x:1000:
' > group
$ script.sh group devs ana"#,
            "no",
        )],
        constraints: &[],
        hints: &[
            r#"Saca la lista: `awk -F: -v g="$2" '$1 == g { print $4 }'`."#,
            r#"`tr ',' '\n' | grep -qxF "$3"` busca la línea exacta."#,
        ],
        starter_code: r#"#!/usr/bin/env bash
if grep "$2" "$1" | grep -q "$3"; then
    echo si
else
    echo no
fi
"#,
        reference_solution: r#"#!/usr/bin/env bash
if awk -F: -v g="$2" '$1 == g { print $4 }' "$1" | tr ',' '\n' | grep -qxF "$3"; then
    echo si
else
    echo no
fi
"#,
        test_cases: &[
            case(
                "parecido",
                r#"printf 'wheel:x:998:ana,leo
devs:x:1002:mariana,eva
ana:x:1000:
' > group
$ script.sh group devs ana
"#,
                "no\n",
                true,
            ),
            case(
                "sí está",
                r#"printf 'wheel:x:998:ana,leo
devs:x:1002:mariana,eva
ana:x:1000:
' > group
$ script.sh group wheel leo
"#,
                "si\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-chmod-privado",
        title: "Solo para mí",
        difficulty: Difficulty::Easy,
        topic: "permisos",
        level: 1,
        concepts: &["chmod 600"],
        description_md: "Haz que el archivo recibido solo lo pueda leer y modificar su dueño.",
        examples: &[example(
            "touch clave; chmod 644 clave\n$ script.sh clave\nstat -c '%a' clave",
            "600",
        )],
        constraints: &[],
        hints: &["`rw-` es 6; nada es 0."],
        starter_code: r#"#!/usr/bin/env bash
chmod 644 "$1"
"#,
        reference_solution: r#"#!/usr/bin/env bash
chmod 600 "$1"
"#,
        test_cases: &[
            case(
                "abierto",
                "touch clave; chmod 644 clave\n$ script.sh clave\nstat -c '%a' clave\n",
                "600\n",
                true,
            ),
            case(
                "ejecutable",
                "touch clave; chmod 777 clave\n$ script.sh clave\nstat -c '%a' clave\n",
                "600\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-chmod-arbol",
        title: "Un árbol bien puesto",
        difficulty: Difficulty::Medium,
        topic: "permisos",
        level: 2,
        concepts: &["chmod -R", "X"],
        description_md: "Deja todo el directorio recibido con 755 en los directorios y 644 en los archivos, salvo los que terminen en `.sh`, que van con 755.",
        examples: &[example(
            r#"mkdir -p web/js; touch web/a.html web/js/b.js web/run.sh; chmod 777 web/a.html web/js; chmod 600 web/run.sh
$ script.sh web
find web -printf '%m %p\n' | sort -k2"#,
            "755 web\n644 web/a.html\n755 web/js\n644 web/js/b.js\n755 web/run.sh",
        )],
        constraints: &[],
        hints: &[
            "`find … -type d -exec chmod 755 {} +` y lo mismo con `-type f`.",
            "Ajusta los `.sh` al final.",
        ],
        starter_code: r#"#!/usr/bin/env bash
chmod -R 755 "$1"
"#,
        reference_solution: r#"#!/usr/bin/env bash
find "$1" -type d -exec chmod 755 {} +
find "$1" -type f -exec chmod 644 {} +
find "$1" -type f -name '*.sh' -exec chmod 755 {} +
"#,
        test_cases: &[
            case(
                "mezcla",
                r#"mkdir -p web/js; touch web/a.html web/js/b.js web/run.sh; chmod 777 web/a.html web/js; chmod 600 web/run.sh
$ script.sh web
find web -printf '%m %p\n' | sort -k2
"#,
                "755 web\n644 web/a.html\n755 web/js\n644 web/js/b.js\n755 web/run.sh\n",
                true,
            ),
            case(
                "espacios",
                r#"mkdir -p "web/x y"; touch "web/x y/a b.txt"; chmod 700 "web/x y"
$ script.sh web
find web -printf '%m %p\n' | sort -k2
"#,
                "755 web\n755 web/x y\n644 web/x y/a b.txt\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-umask",
        title: "Un archivo que nace privado",
        difficulty: Difficulty::Easy,
        topic: "permisos especiales",
        level: 1,
        concepts: &["umask"],
        description_md: "Crea `secreto.txt` con el texto recibido, de forma que **desde el principio** solo lo pueda leer su dueño. No uses `chmod`.",
        examples: &[example(
            "$ script.sh abc123\nstat -c '%a' secreto.txt; cat secreto.txt",
            "600\nabc123",
        )],
        constraints: &[],
        hints: &["`umask 077` quita todos los permisos a grupo y otros."],
        starter_code: r#"#!/usr/bin/env bash
echo "$1" > secreto.txt
"#,
        reference_solution: r#"#!/usr/bin/env bash
umask 077
echo "$1" > secreto.txt
"#,
        test_cases: &[
            case(
                "clave",
                "$ script.sh abc123\nstat -c '%a' secreto.txt; cat secreto.txt\n",
                "600\nabc123\n",
                true,
            ),
            case(
                "otra",
                r#"$ script.sh "dos palabras"
stat -c '%a' secreto.txt; cat secreto.txt
"#,
                "600\ndos palabras\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-compartido",
        title: "Directorio compartido",
        difficulty: Difficulty::Medium,
        topic: "permisos especiales",
        level: 2,
        concepts: &["setgid", "sticky"],
        description_md: "Crea el directorio recibido para un equipo: dueño y grupo con todos los permisos, los demás sin ninguno, con *setgid* (hereda el grupo) y *sticky* (nadie borra lo de otros).",
        examples: &[example(
            "$ script.sh equipo\nstat -c '%A %n' equipo*",
            "drwxrws--T equipo",
        )],
        constraints: &[],
        hints: &[
            "setgid vale 2 y sticky, 1: juntos son 3, y van delante.",
            "`chmod 3770`.",
        ],
        starter_code: r#"#!/usr/bin/env bash
mkdir -p "$1"
chmod 770 "$1"
"#,
        reference_solution: r#"#!/usr/bin/env bash
mkdir -p "$1"
chmod 3770 "$1"
"#,
        test_cases: &[
            case(
                "nuevo",
                "$ script.sh equipo\nstat -c '%A %n' equipo*\n",
                "drwxrws--T equipo\n",
                true,
            ),
            case(
                "existente",
                "mkdir equipo2; chmod 755 equipo2\n$ script.sh equipo2\nstat -c '%A %n' equipo*\n",
                "drwxrws--T equipo2\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-segundo-plano",
        title: "Dos a la vez",
        difficulty: Difficulty::Easy,
        topic: "procesos",
        level: 1,
        concepts: &["&", "wait"],
        description_md: "Los dos trabajos se ejecutan uno tras otro. Lánzalos en segundo plano y espera a que terminen los dos antes de escribir `listo`.",
        examples: &[example(
            r#"printf '#!/bin/bash
sleep $2
echo "$1 termina"
' > trabajo; chmod +x trabajo"#,
            "b termina\na termina\nlisto",
        )],
        constraints: &[],
        hints: &["`&` al final de la línea.", "`wait` espera a todos."],
        starter_code: "#!/usr/bin/env bash\n./trabajo a 0.4\n./trabajo b 0.1\necho listo\n",
        reference_solution: "#!/usr/bin/env bash\n./trabajo a 0.4 &\n./trabajo b 0.1 &\nwait\necho listo\n",
        test_cases: &[case(
            "ejemplo",
            r#"printf '#!/bin/bash
sleep $2
echo "$1 termina"
' > trabajo; chmod +x trabajo
"#,
            "b termina\na termina\nlisto\n",
            true,
        )],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-terminar",
        title: "Terminar con educación",
        difficulty: Difficulty::Medium,
        topic: "procesos",
        level: 2,
        concepts: &["kill", "trap", "wait"],
        description_md: "Lanza `./servicio` en segundo plano, espera a que exista `listo` y pídele que termine con la señal `TERM`. Después espera a que acabe y escribe `código N`. Ahora usa `KILL` y el servicio no puede despedirse.",
        examples: &[example(
            r#"printf '#!/bin/bash
trap "echo guardando; exit $FIN" TERM
touch listo
while :; do sleep 0.05; done
' > servicio; chmod +x servicio
export FIN=0"#,
            "guardando\ncódigo 0",
        )],
        constraints: &[],
        hints: &[
            "`$!` es el PID del último proceso lanzado.",
            r#"`wait "$pid"` devuelve su código de salida."#,
        ],
        starter_code: r#"#!/usr/bin/env bash
./servicio &
pid=$!
until [[ -e listo ]]; do sleep 0.05; done
kill -KILL "$pid"
wait "$pid" 2> /dev/null
echo "código $?"
"#,
        reference_solution: r#"#!/usr/bin/env bash
./servicio &
pid=$!
until [[ -e listo ]]; do sleep 0.05; done
kill -TERM "$pid"
wait "$pid"
echo "código $?"
"#,
        test_cases: &[
            case(
                "sale con 0",
                r#"printf '#!/bin/bash
trap "echo guardando; exit $FIN" TERM
touch listo
while :; do sleep 0.05; done
' > servicio; chmod +x servicio
export FIN=0
"#,
                "guardando\ncódigo 0\n",
                true,
            ),
            case(
                "sale con 3",
                r#"printf '#!/bin/bash
trap "echo guardando; exit $FIN" TERM
touch listo
while :; do sleep 0.05; done
' > servicio; chmod +x servicio
export FIN=3
"#,
                "guardando\ncódigo 3\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-vim-sustituir",
        title: "De Vim a sed",
        difficulty: Difficulty::Easy,
        topic: "vim",
        level: 1,
        concepts: &[":%s"],
        description_md: "En Vim, `:%s/viejo/nuevo/g` cambia todo el archivo; `sed` usa la misma orden. Haz lo mismo con el archivo recibido: cambia todos los `var ` por `let `, y guárdalo.",
        examples: &[example(
            "printf 'var a = 1; var b = 2;\nvar c;\n' > a.js\n$ script.sh a.js\ncat a.js",
            "let a = 1; let b = 2;\nlet c;",
        )],
        constraints: &[],
        hints: &["En `sed` no hace falta el `%`: ya actúa en todas las líneas."],
        starter_code: r#"#!/usr/bin/env bash
sed -i 's/var /let /' "$1"
"#,
        reference_solution: r#"#!/usr/bin/env bash
sed -i 's/var /let /g' "$1"
"#,
        test_cases: &[
            case(
                "dos en una línea",
                "printf 'var a = 1; var b = 2;\nvar c;\n' > a.js\n$ script.sh a.js\ncat a.js\n",
                "let a = 1; let b = 2;\nlet c;\n",
                true,
            ),
            case(
                "una",
                "printf 'x();\n  var y;\n' > a.js\n$ script.sh a.js\ncat a.js\n",
                "x();\n  let y;\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-vimrc",
        title: "Un ajuste que no se repite",
        difficulty: Difficulty::Medium,
        topic: "vim",
        level: 2,
        concepts: &["grep -qxF", "idempotencia"],
        description_md: "Añade la línea recibida al final de `vimrc`, pero solo si no está ya. El archivo puede no existir.",
        examples: &[example(
            r#"printf 'set number
syntax on
' > vimrc
$ script.sh "set number"
cat vimrc"#,
            "set number\nsyntax on",
        )],
        constraints: &[],
        hints: &[
            r#"`grep -qxF -- "$1" vimrc` busca la línea exacta."#,
            r#"`|| echo "$1" >> vimrc`."#,
        ],
        starter_code: r#"#!/usr/bin/env bash
echo "$1" >> vimrc
"#,
        reference_solution: r#"#!/usr/bin/env bash
grep -qxF -- "$1" vimrc 2> /dev/null || echo "$1" >> vimrc
"#,
        test_cases: &[
            case(
                "ya estaba",
                r#"printf 'set number
syntax on
' > vimrc
$ script.sh "set number"
cat vimrc
"#,
                "set number\nsyntax on\n",
                true,
            ),
            case(
                "parecida",
                r#"printf 'set relativenumber
' > vimrc
$ script.sh "set number"
cat vimrc
"#,
                "set relativenumber\nset number\n",
                false,
            ),
            case(
                "sin archivo",
                r#"$ script.sh "syntax on"
cat vimrc
"#,
                "syntax on\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-script-variables",
        title: "Variables y comandos",
        difficulty: Difficulty::Easy,
        topic: "scripts",
        level: 1,
        concepts: &["variables", "$( )"],
        description_md: "Recibe un nombre y escribe `Hola, NOMBRE. Aquí hay N archivos.`, contando lo que muestra `ls` en el directorio actual.",
        examples: &[example(
            "touch a b c\n$ script.sh Ana",
            "Hola, Ana. Aquí hay 3 archivos.",
        )],
        constraints: &[],
        hints: &[
            "Guarda la cuenta: `total=$(ls | wc -l)`.",
            "No pongas espacios alrededor de `=`.",
        ],
        starter_code: r#"#!/usr/bin/env bash
nombre=$1
total=0
echo "Hola, $nombre. Aquí hay $total archivos."
"#,
        reference_solution: r#"#!/usr/bin/env bash
nombre=$1
total=$(ls | wc -l)
echo "Hola, $nombre. Aquí hay $total archivos."
"#,
        test_cases: &[
            case(
                "tres",
                "touch a b c\n$ script.sh Ana\n",
                "Hola, Ana. Aquí hay 3 archivos.\n",
                true,
            ),
            case(
                "dos",
                r#"touch "x y" z
$ script.sh "Leo Gil"
"#,
                "Hola, Leo Gil. Aquí hay 2 archivos.\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-aritmetica",
        title: "Minutos a horas",
        difficulty: Difficulty::Easy,
        topic: "scripts",
        level: 1,
        concepts: &["$(( ))"],
        description_md: "Recibe una cantidad de minutos y escríbela como `2 h 5 min`.",
        examples: &[example("$ script.sh 125", "2 h 5 min")],
        constraints: &[],
        hints: &["Dentro de `$(( ))`, `/` es la división entera y `%`, el resto."],
        starter_code: r#"#!/usr/bin/env bash
echo "$1 / 60 h $1 % 60 min"
"#,
        reference_solution: r#"#!/usr/bin/env bash
echo "$(( $1 / 60 )) h $(( $1 % 60 )) min"
"#,
        test_cases: &[
            case(
                "ciento veinticinco",
                "$ script.sh 125\n",
                "2 h 5 min\n",
                true,
            ),
            case("cuarenta", "$ script.sh 40\n", "0 h 40 min\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-exportar",
        title: "Que lo herede el programa",
        difficulty: Difficulty::Medium,
        topic: "scripts",
        level: 2,
        concepts: &["export", "entorno"],
        description_md: "`./saluda` usa la variable `IDIOMA`, pero no la recibe. Pásale el valor del primer argumento.",
        examples: &[example(
            r#"printf '#!/bin/bash
case $IDIOMA in es) echo Hola;; en) echo Hello;; *) echo "?";; esac
' > saluda; chmod +x saluda
$ script.sh es"#,
            "Hola",
        )],
        constraints: &[],
        hints: &[
            "Una variable normal no pasa a los programas: usa `export`.",
            "También vale `IDIOMA=$1 ./saluda`.",
        ],
        starter_code: "#!/usr/bin/env bash\nIDIOMA=$1\n./saluda\n",
        reference_solution: "#!/usr/bin/env bash\nexport IDIOMA=$1\n./saluda\n",
        test_cases: &[
            case(
                "español",
                r#"printf '#!/bin/bash
case $IDIOMA in es) echo Hola;; en) echo Hello;; *) echo "?";; esac
' > saluda; chmod +x saluda
$ script.sh es
"#,
                "Hola\n",
                true,
            ),
            case(
                "inglés",
                r#"printf '#!/bin/bash
case $IDIOMA in es) echo Hola;; en) echo Hello;; *) echo "?";; esac
' > saluda; chmod +x saluda
$ script.sh en
"#,
                "Hello\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-que-es",
        title: "¿Archivo o directorio?",
        difficulty: Difficulty::Easy,
        topic: "condiciones",
        level: 1,
        concepts: &["[[ -f ]]", "[[ -d ]]"],
        description_md: "Recibe una ruta y escribe `archivo`, `directorio` o `no existe`.",
        examples: &[example(
            r#"mkdir "mis docs"; touch "a b.txt"
$ script.sh nada"#,
            "no existe",
        )],
        constraints: &[],
        hints: &[
            "`if [[ -d $1 ]]; then … elif [[ -f $1 ]]; then … else … fi`. Los espacios son obligatorios.",
        ],
        starter_code: "#!/usr/bin/env bash\nif [[ -d $1 ]]; then\n    echo directorio\nelse\n    echo archivo\nfi\n",
        reference_solution: r#"#!/usr/bin/env bash
if [[ -d $1 ]]; then
    echo directorio
elif [[ -f $1 ]]; then
    echo archivo
else
    echo "no existe"
fi
"#,
        test_cases: &[
            case(
                "nada",
                r#"mkdir "mis docs"; touch "a b.txt"
$ script.sh nada
"#,
                "no existe\n",
                true,
            ),
            case(
                "archivo",
                r#"mkdir "mis docs"; touch "a b.txt"
$ script.sh "a b.txt"
"#,
                "archivo\n",
                false,
            ),
            case(
                "directorio",
                r#"mkdir "mis docs"; touch "a b.txt"
$ script.sh "mis docs"
"#,
                "directorio\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-comparar-numeros",
        title: "Comparar números",
        difficulty: Difficulty::Medium,
        topic: "condiciones",
        level: 2,
        concepts: &["(( ))", "=~"],
        description_md: "Recibe un valor y escribe `alto` si es mayor que 80, `normal` si no, o `no es un número` si contiene algo que no sean dígitos.",
        examples: &[example("$ script.sh 9", "normal")],
        constraints: &[],
        hints: &[
            "Dentro de `[[ ]]`, `>` compara textos: para números, `(( $1 > 80 ))`.",
            "`[[ $1 =~ ^[0-9]+$ ]]` comprueba que solo haya dígitos.",
        ],
        starter_code: "#!/usr/bin/env bash\nif [[ $1 > 80 ]]; then\n    echo alto\nelse\n    echo normal\nfi\n",
        reference_solution: r#"#!/usr/bin/env bash
if ! [[ $1 =~ ^[0-9]+$ ]]; then
    echo "no es un número"
elif (( 10#$1 > 80 )); then
    echo alto
else
    echo normal
fi
"#,
        test_cases: &[
            case("nueve", "$ script.sh 9\n", "normal\n", true),
            case("cien", "$ script.sh 100\n", "alto\n", false),
            case("texto", "$ script.sh 90a\n", "no es un número\n", false),
            case("límite", "$ script.sh 80\n", "normal\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-case-extension",
        title: "Elegir con case",
        difficulty: Difficulty::Medium,
        topic: "condiciones",
        level: 2,
        concepts: &["case"],
        description_md: "Escribe qué es el archivo recibido según su nombre: `.jpg` o `.png`, `imagen`; `.tar.gz` o `.zip`, `comprimido`; cualquier otro, `otro`. No distingas mayúsculas.",
        examples: &[example("$ script.sh FOTO.PNG", "imagen")],
        constraints: &[],
        hints: &[
            "`${1,,}` pasa el texto a minúsculas.",
            "Varias opciones se separan con `|`: `*.jpg | *.png)`.",
        ],
        starter_code: "#!/usr/bin/env bash\ncase $1 in\n    *.jpg) echo imagen ;;\n    *) echo otro ;;\nesac\n",
        reference_solution: r#"#!/usr/bin/env bash
case ${1,,} in
    *.jpg) echo imagen ;;
    *.png) echo imagen ;;
    *.tar.gz | *.zip) echo comprimido ;;
    *) echo otro ;;
esac
"#,
        test_cases: &[
            case("mayúsculas", "$ script.sh FOTO.PNG\n", "imagen\n", true),
            case(
                "comprimido",
                r#"$ script.sh "copia 1.tar.gz"
"#,
                "comprimido\n",
                false,
            ),
            case("solo gz", "$ script.sh a.gz\n", "otro\n", false),
            case("jpg", "$ script.sh a.jpg\n", "imagen\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-for-archivos",
        title: "Recorrer archivos",
        difficulty: Difficulty::Easy,
        topic: "bucles",
        level: 1,
        concepts: &["for", "comodines"],
        description_md: "Escribe `→ nombre` por cada `.txt` del directorio actual. Si no hay ninguno, no escribas nada salvo la línea final `fin`.",
        examples: &[example(
            r#"touch "a b.txt" c.txt d.md"#,
            "→ a b.txt\n→ c.txt\nfin",
        )],
        constraints: &[],
        hints: &[
            "No uses `$(ls)`: parte los nombres con espacios.",
            "`[[ -e $f ]] || continue` evita el patrón sin resolver.",
        ],
        starter_code: r#"#!/usr/bin/env bash
for f in $(ls *.txt); do
    echo "→ $f"
done
echo fin
"#,
        reference_solution: r#"#!/usr/bin/env bash
for f in *.txt; do
    [[ -e $f ]] || continue
    echo "→ $f"
done
echo fin
"#,
        test_cases: &[
            case(
                "con espacio",
                r#"touch "a b.txt" c.txt d.md
"#,
                "→ a b.txt\n→ c.txt\nfin\n",
                true,
            ),
            case("ninguno", "touch d.md\n", "fin\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-while-read",
        title: "Leer línea a línea",
        difficulty: Difficulty::Medium,
        topic: "bucles",
        level: 2,
        concepts: &["while read"],
        description_md: "`personas.txt` tiene `nombre edad` en cada línea. Escribe los nombres de quienes tengan 18 o más y, al final, `mayores: N`. El contador sale siempre 0: averigua por qué.",
        examples: &[example(
            "printf 'ana 30\nleo 12\neva 18\n' > personas.txt",
            "ana\neva\nmayores: 2",
        )],
        constraints: &[],
        hints: &[
            "Cada parte de una tubería se ejecuta en otra shell y sus variables se pierden.",
            "Redirige el archivo al final: `done < personas.txt`.",
        ],
        starter_code: r#"#!/usr/bin/env bash
n=0
cat personas.txt | while read -r nombre edad; do
    if (( edad >= 18 )); then
        echo "$nombre"
        n=$((n + 1))
    fi
done
echo "mayores: $n"
"#,
        reference_solution: r#"#!/usr/bin/env bash
n=0
while read -r nombre edad; do
    if (( edad >= 18 )); then
        echo "$nombre"
        n=$((n + 1))
    fi
done < personas.txt
echo "mayores: $n"
"#,
        test_cases: &[
            case(
                "dos",
                "printf 'ana 30\nleo 12\neva 18\n' > personas.txt\n",
                "ana\neva\nmayores: 2\n",
                true,
            ),
            case(
                "ninguno",
                "printf 'leo 12\n' > personas.txt\n",
                "mayores: 0\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-reintentar",
        title: "Reintentar",
        difficulty: Difficulty::Hard,
        topic: "bucles",
        level: 3,
        concepts: &["until", "código de salida"],
        description_md: "Ejecuta el comando recibido hasta que vaya bien, con un máximo de 3 intentos. Escribe `intento N` antes de cada uno. Si ninguno va bien, el script termina con código 1.",
        examples: &[example(
            r#"printf '#!/bin/bash
echo x >> veces
[ $(wc -l < veces) -ge $1 ]
' > falla; chmod +x falla
$ script.sh ./falla 2; echo "código $?""#,
            "intento 1\nintento 2\ncódigo 0",
        )],
        constraints: &[],
        hints: &[
            r#"`for n in 1 2 3; do … "$@" && exit 0; done`."#,
            "Tras el bucle, `exit 1`.",
        ],
        starter_code: r#"#!/usr/bin/env bash
echo "intento 1"
"$@"
"#,
        reference_solution: r#"#!/usr/bin/env bash
for n in 1 2 3; do
    echo "intento $n"
    "$@" && exit 0
done
exit 1
"#,
        test_cases: &[
            case(
                "a la segunda",
                r#"printf '#!/bin/bash
echo x >> veces
[ $(wc -l < veces) -ge $1 ]
' > falla; chmod +x falla
$ script.sh ./falla 2; echo "código $?"
"#,
                "intento 1\nintento 2\ncódigo 0\n",
                true,
            ),
            case(
                "nunca",
                r#"printf '#!/bin/bash
echo x >> veces
[ $(wc -l < veces) -ge $1 ]
' > falla; chmod +x falla
$ script.sh ./falla 9; echo "código $?"
"#,
                "intento 1\nintento 2\nintento 3\ncódigo 1\n",
                false,
            ),
            case(
                "a la primera",
                r#"printf '#!/bin/bash
echo x >> veces
[ $(wc -l < veces) -ge $1 ]
' > falla; chmod +x falla
$ script.sh ./falla 1; echo "código $?"
"#,
                "intento 1\ncódigo 0\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-comprobar-argumentos",
        title: "Comprobar los argumentos",
        difficulty: Difficulty::Easy,
        topic: "argumentos",
        level: 1,
        concepts: &["$#", "exit"],
        description_md: "Escribe la suma de los dos números recibidos. Si no son exactamente dos argumentos, manda `uso: suma a b` a la salida de errores y termina con código 2.",
        examples: &[example(
            r#"$ script.sh 1 2>errores; echo "código $?"
cat errores"#,
            "código 2\nuso: suma a b",
        )],
        constraints: &[],
        hints: &["`(( $# != 2 ))`.", "`>&2` manda el mensaje a los errores."],
        starter_code: "#!/usr/bin/env bash\necho $(( $1 + $2 ))\n",
        reference_solution: r#"#!/usr/bin/env bash
if (( $# != 2 )); then
    echo "uso: suma a b" >&2
    exit 2
fi
echo $(( $1 + $2 ))
"#,
        test_cases: &[
            case(
                "falta uno",
                r#"$ script.sh 1 2>errores; echo "código $?"
cat errores
"#,
                "código 2\nuso: suma a b\n",
                true,
            ),
            case(
                "dos",
                r#"$ script.sh 2 3; echo "código $?"
"#,
                "5\ncódigo 0\n",
                false,
            ),
            case(
                "sobra uno",
                r#"$ script.sh 1 2 3 2>errores; echo "código $?"
"#,
                "código 2\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-funcion-local",
        title: "Una función que estorba",
        difficulty: Difficulty::Medium,
        topic: "funciones",
        level: 2,
        concepts: &["local", "$( )"],
        description_md: "`duplicar` cambia sin querer la variable `n` de fuera. Corrígela sin cambiar el nombre de las variables. La última línea debe mostrar el valor original.",
        examples: &[example("$ script.sh 5", "doble: 10\noriginal: 5")],
        constraints: &[],
        hints: &["`local n=…` crea una variable propia de la función."],
        starter_code: r#"#!/usr/bin/env bash
n=$1

duplicar() {
    n=$(( $1 * 2 ))
    echo "doble: $n"
}

duplicar "$n"
echo "original: $n"
"#,
        reference_solution: r#"#!/usr/bin/env bash
n=$1

duplicar() {
    local n=$(( $1 * 2 ))
    echo "doble: $n"
}

duplicar "$n"
echo "original: $n"
"#,
        test_cases: &[
            case("cinco", "$ script.sh 5\n", "doble: 10\noriginal: 5\n", true),
            case(
                "doce",
                "$ script.sh 12\n",
                "doble: 24\noriginal: 12\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-getopts",
        title: "Opciones con getopts",
        difficulty: Difficulty::Hard,
        topic: "argumentos",
        level: 3,
        concepts: &["getopts", "shift"],
        description_md: "Escribe el texto recibido. Con `-m`, en mayúsculas; con `-r N`, repetido N veces, una por línea. Las opciones se pueden combinar.",
        examples: &[example(
            r#"$ script.sh -m -r 2 "hola mundo""#,
            "HOLA MUNDO\nHOLA MUNDO",
        )],
        constraints: &[],
        hints: &[
            r#"`getopts "mr:" opcion`: los dos puntos indican que `-r` lleva un valor, que llega en `$OPTARG`."#,
            "`shift $((OPTIND - 1))` deja el texto en `$1`.",
            "`${texto^^}` pasa a mayúsculas.",
        ],
        starter_code: r#"#!/usr/bin/env bash
veces=1
mayusculas=no
while getopts "m" opcion; do
    case $opcion in
        m) mayusculas=sí ;;
        *) exit 2 ;;
    esac
done
texto=$1
echo "$texto"
"#,
        reference_solution: r#"#!/usr/bin/env bash
veces=1
mayusculas=no
while getopts "mr:" opcion; do
    case $opcion in
        m) mayusculas=sí ;;
        r) veces=$OPTARG ;;
        *) exit 2 ;;
    esac
done
shift $((OPTIND - 1))
texto=$1
[[ $mayusculas == sí ]] && texto=${texto^^}
for (( i = 0; i < veces; i++ )); do
    echo "$texto"
done
"#,
        test_cases: &[
            case(
                "las dos",
                r#"$ script.sh -m -r 2 "hola mundo"
"#,
                "HOLA MUNDO\nHOLA MUNDO\n",
                true,
            ),
            case("sin opciones", "$ script.sh hola\n", "hola\n", false),
            case("solo repetir", "$ script.sh -r 3 a\n", "a\na\na\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-extension",
        title: "Nombre y extensión",
        difficulty: Difficulty::Easy,
        topic: "expansiones",
        level: 1,
        concepts: &["${v%}", "${v##}"],
        description_md: "Recibe una ruta y escribe el nombre sin directorio ni extensión, y en otra línea la extensión. Usa expansiones, sin otros programas.",
        examples: &[example("$ script.sh /home/ana/playa.jpg", "playa\njpg")],
        constraints: &[],
        hints: &[
            "`${1##*/}` quita hasta la última barra.",
            "`${nombre%.*}` quita la extensión y `${nombre##*.}` la deja sola.",
        ],
        starter_code: r#"#!/usr/bin/env bash
nombre=$1
echo "$nombre"
"#,
        reference_solution: r#"#!/usr/bin/env bash
nombre=${1##*/}
echo "${nombre%.*}"
echo "${nombre##*.}"
"#,
        test_cases: &[
            case(
                "normal",
                "$ script.sh /home/ana/playa.jpg\n",
                "playa\njpg\n",
                true,
            ),
            case(
                "varios puntos",
                r#"$ script.sh "docs.d/informe v1.2.pdf"
"#,
                "informe v1.2\npdf\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-lista-argumentos",
        title: "Una lista de opciones",
        difficulty: Difficulty::Medium,
        topic: "expansiones",
        level: 2,
        concepts: &["arrays", r#""${a[@]}""#],
        description_md: "Prepara las opciones en una lista y llama a `./muestra` con ellas: siempre `--titulo` y el primer argumento; y `--detalle` solo si el segundo es `si`.",
        examples: &[example(
            r#"printf '#!/bin/bash
for x in "$@"; do echo "[$x]"; done
' > muestra; chmod +x muestra
$ script.sh "Mi informe" si"#,
            "[--titulo]\n[Mi informe]\n[--detalle]",
        )],
        constraints: &[],
        hints: &[
            r#"`opciones=(--titulo "$1")` y `opciones+=(--detalle)`."#,
            r#"Al usarla: `"${opciones[@]}"`, con comillas."#,
        ],
        starter_code: r#"#!/usr/bin/env bash
opciones="--titulo $1"
./muestra $opciones
"#,
        reference_solution: r#"#!/usr/bin/env bash
opciones=(--titulo "$1")
[[ ${2:-} == si ]] && opciones+=(--detalle)
./muestra "${opciones[@]}"
"#,
        test_cases: &[
            case(
                "con detalle",
                r#"printf '#!/bin/bash
for x in "$@"; do echo "[$x]"; done
' > muestra; chmod +x muestra
$ script.sh "Mi informe" si
"#,
                "[--titulo]\n[Mi informe]\n[--detalle]\n",
                true,
            ),
            case(
                "sin detalle",
                r#"printf '#!/bin/bash
for x in "$@"; do echo "[$x]"; done
' > muestra; chmod +x muestra
$ script.sh Notas
"#,
                "[--titulo]\n[Notas]\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-diccionario",
        title: "Contar con un diccionario",
        difficulty: Difficulty::Medium,
        topic: "expansiones",
        level: 2,
        concepts: &["declare -A"],
        description_md: "Cuenta cuántos archivos hay de cada extensión entre los nombres recibidos y escribe `ext N`, en orden alfabético. Todos tienen extensión.",
        examples: &[example(
            r#"$ script.sh a.txt b.jpg "c d.txt" e.md f.txt"#,
            "jpg 1\nmd 1\ntxt 3",
        )],
        constraints: &[],
        hints: &[
            "`declare -A n` crea el diccionario.",
            "`e=${f##*.}` y `n[$e]=$(( ${n[$e]:-0} + 1 ))`.",
        ],
        starter_code: r#"#!/usr/bin/env bash
declare -A n
for f in "$@"; do
    n[$f]=1
done
for e in "${!n[@]}"; do echo "$e ${n[$e]}"; done | sort
"#,
        reference_solution: r#"#!/usr/bin/env bash
declare -A n
for f in "$@"; do
    e=${f##*.}
    n[$e]=$(( ${n[$e]:-0} + 1 ))
done
for e in "${!n[@]}"; do echo "$e ${n[$e]}"; done | sort
"#,
        test_cases: &[
            case(
                "tres tipos",
                r#"$ script.sh a.txt b.jpg "c d.txt" e.md f.txt
"#,
                "jpg 1\nmd 1\ntxt 3\n",
                true,
            ),
            case("uno", "$ script.sh x.sh y.sh\n", "sh 2\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-set-e",
        title: "Parar en el primer error",
        difficulty: Difficulty::Easy,
        topic: "robustez",
        level: 1,
        concepts: &["set -euo pipefail"],
        description_md: "Si falla la descarga, el script publica igual y dice que todo ha ido bien. Haz que se detenga con el código del comando que falle.",
        examples: &[example(
            r#"printf '#!/bin/bash
echo descargando
exit $FALLO
' > descargar; chmod +x descargar
export FALLO=4
$ script.sh; echo "código $?""#,
            "descargando\ncódigo 4",
        )],
        constraints: &[],
        hints: &["`set -euo pipefail` después de la primera línea."],
        starter_code: "#!/usr/bin/env bash\n./descargar\necho publicado\n",
        reference_solution: "#!/usr/bin/env bash\nset -euo pipefail\n\n./descargar\necho publicado\n",
        test_cases: &[
            case(
                "falla",
                r#"printf '#!/bin/bash
echo descargando
exit $FALLO
' > descargar; chmod +x descargar
export FALLO=4
$ script.sh; echo "código $?"
"#,
                "descargando\ncódigo 4\n",
                true,
            ),
            case(
                "bien",
                r#"printf '#!/bin/bash
echo descargando
exit $FALLO
' > descargar; chmod +x descargar
export FALLO=0
$ script.sh; echo "código $?"
"#,
                "descargando\npublicado\ncódigo 0\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-trap",
        title: "Limpiar siempre",
        difficulty: Difficulty::Medium,
        topic: "robustez",
        level: 2,
        concepts: &["trap EXIT", "mktemp"],
        description_md: "El script deja su directorio temporal si `./proceso` falla. Haz que lo borre siempre, conservando el código de salida.",
        examples: &[example(
            r#"printf '#!/bin/bash
echo dato > "$1/a"
cat "$1/a"
exit $FALLO
' > proceso; chmod +x proceso
export FALLO=3
$ script.sh; echo "código $?"
ls"#,
            "dato\ncódigo 3\nproceso",
        )],
        constraints: &[],
        hints: &[r#"`trap 'rm -rf "$tmp"' EXIT`, justo después de crearlo."#],
        starter_code: r#"#!/usr/bin/env bash
set -euo pipefail
tmp=$(mktemp -d ./tmp.XXXXXX)
./proceso "$tmp"
rm -rf "$tmp"
"#,
        reference_solution: r#"#!/usr/bin/env bash
set -euo pipefail
tmp=$(mktemp -d ./tmp.XXXXXX)
trap 'rm -rf "$tmp"' EXIT
./proceso "$tmp"
"#,
        test_cases: &[
            case(
                "falla",
                r#"printf '#!/bin/bash
echo dato > "$1/a"
cat "$1/a"
exit $FALLO
' > proceso; chmod +x proceso
export FALLO=3
$ script.sh; echo "código $?"
ls
"#,
                "dato\ncódigo 3\nproceso\n",
                true,
            ),
            case(
                "bien",
                r#"printf '#!/bin/bash
echo dato > "$1/a"
cat "$1/a"
exit $FALLO
' > proceso; chmod +x proceso
export FALLO=0
$ script.sh; echo "código $?"
ls
"#,
                "dato\ncódigo 0\nproceso\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-escritura-segura",
        title: "Sin archivos a medias",
        difficulty: Difficulty::Hard,
        topic: "robustez",
        level: 3,
        concepts: &["mv", "temporal"],
        description_md: "Guarda en `datos.txt` la salida de `./generar`. Si falla a la mitad, `datos.txt` debe quedarse como estaba, sin archivos sobrantes, y el script termina con código 1.",
        examples: &[example(
            r#"echo anterior > datos.txt; printf '#!/bin/bash
echo nuevo
exit $FALLO
' > generar; chmod +x generar
export FALLO=5
$ script.sh; echo "código $?"
cat datos.txt; ls"#,
            "código 1\nanterior\ndatos.txt\ngenerar",
        )],
        constraints: &[],
        hints: &[
            "Escribe en un temporal y usa `mv` solo si ha ido bien.",
            r#"`if ./generar > "$tmp"; then mv …; else rm …; exit 1; fi`"#,
        ],
        starter_code: "#!/usr/bin/env bash\n./generar > datos.txt\n",
        reference_solution: r#"#!/usr/bin/env bash
tmp=$(mktemp ./datos.XXXXXX)
if ./generar > "$tmp"; then
    mv "$tmp" datos.txt
else
    rm -f "$tmp"
    exit 1
fi
"#,
        test_cases: &[
            case(
                "falla",
                r#"echo anterior > datos.txt; printf '#!/bin/bash
echo nuevo
exit $FALLO
' > generar; chmod +x generar
export FALLO=5
$ script.sh; echo "código $?"
cat datos.txt; ls
"#,
                "código 1\nanterior\ndatos.txt\ngenerar\n",
                true,
            ),
            case(
                "bien",
                r#"echo anterior > datos.txt; printf '#!/bin/bash
echo nuevo
exit $FALLO
' > generar; chmod +x generar
export FALLO=0
$ script.sh; echo "código $?"
cat datos.txt; ls
"#,
                "código 0\nnuevo\ndatos.txt\ngenerar\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-gestor-paquetes",
        title: "¿Qué gestor hay?",
        difficulty: Difficulty::Easy,
        topic: "paquetes",
        level: 1,
        concepts: &["command -v"],
        description_md: "Escribe el primero de estos programas que exista: `apt`, `dnf`, `pacman`. Si no hay ninguno, `ninguno`. El script solo ve los programas de la carpeta `bin`.",
        examples: &[example(
            r#"mkdir bin; crear() { printf '#!/bin/sh
' > "bin/$1"; chmod +x "bin/$1"; }
crear pacman"#,
            "pacman",
        )],
        constraints: &[],
        hints: &[
            "`command -v pacman` devuelve 0 si existe. Descarta su salida.",
            "Al encontrarlo, escríbelo y termina con `exit`.",
        ],
        starter_code: r#"#!/usr/bin/env bash
PATH=$PWD/bin
for gestor in apt dnf pacman; do
    echo "$gestor"
done
"#,
        reference_solution: r#"#!/usr/bin/env bash
PATH=$PWD/bin
for gestor in apt dnf pacman; do
    if command -v "$gestor" > /dev/null; then
        echo "$gestor"
        exit
    fi
done
echo ninguno
"#,
        test_cases: &[
            case(
                "pacman",
                r#"mkdir bin; crear() { printf '#!/bin/sh
' > "bin/$1"; chmod +x "bin/$1"; }
crear pacman
"#,
                "pacman\n",
                true,
            ),
            case(
                "varios",
                r#"mkdir bin; crear() { printf '#!/bin/sh
' > "bin/$1"; chmod +x "bin/$1"; }
crear pacman; crear dnf
"#,
                "dnf\n",
                false,
            ),
            case(
                "ninguno",
                r#"mkdir bin; crear() { printf '#!/bin/sh
' > "bin/$1"; chmod +x "bin/$1"; }
crear vim
"#,
                "ninguno\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-actualizables",
        title: "Comparar versiones",
        difficulty: Difficulty::Medium,
        topic: "paquetes",
        level: 2,
        concepts: &["sort -V"],
        description_md: "Cada línea de la entrada es `paquete instalada disponible`. Escribe los paquetes cuya versión disponible sea más nueva. `1.10` es posterior a `1.9`.",
        examples: &[example(
            r#"$ printf 'vim 9.1 9.1\ngit 2.9 2.45\ncurl 8.10 8.9\n' | script.sh"#,
            "git",
        )],
        constraints: &[],
        hints: &[
            r#"`printf '%s\n' "$a" "$b" | sort -V | tail -n 1` da la más nueva."#,
            "Descarta antes las que sean iguales.",
        ],
        starter_code: r#"#!/usr/bin/env bash
while read -r paquete a b; do
    if [[ $b > $a ]]; then
        echo "$paquete"
    fi
done
"#,
        reference_solution: r#"#!/usr/bin/env bash
while read -r paquete a b; do
    [[ $a != "$b" ]] || continue
    if [[ $(printf '%s\n' "$a" "$b" | sort -V | tail -n 1) == "$b" ]]; then
        echo "$paquete"
    fi
done
"#,
        test_cases: &[
            case(
                "mezcla",
                r#"$ printf 'vim 9.1 9.1\ngit 2.9 2.45\ncurl 8.10 8.9\n' | script.sh
"#,
                "git\n",
                true,
            ),
            case(
                "mayor",
                r#"$ printf 'bash 5.2.9 5.2.21\nsed 4.9 4.10\n' | script.sh
"#,
                "bash\nsed\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-unidad",
        title: "Escribir una unidad",
        difficulty: Difficulty::Easy,
        topic: "servicios",
        level: 1,
        concepts: &["systemd", "here-document"],
        description_md: "Recibe el nombre de un programa y crea `NOMBRE.service`, con la descripción `Servicio NOMBRE`, el ejecutable `/usr/local/bin/NOMBRE`, reinicio si falla y activación en `multi-user.target`. Completa las líneas que faltan, sin espacios alrededor de `=`.",
        examples: &[example(
            "$ script.sh miapp\ncat *.service",
            r#"[Unit]
Description=Servicio miapp

[Service]
ExecStart=/usr/local/bin/miapp
Restart=on-failure

[Install]
WantedBy=multi-user.target"#,
        )],
        constraints: &[],
        hints: &[
            "`Restart=on-failure` va en `[Service]`.",
            "`WantedBy=multi-user.target` va en `[Install]`.",
        ],
        starter_code: r#"#!/usr/bin/env bash
cat > "$1.service" <<FIN
[Unit]
Description=Servicio $1

[Service]
ExecStart=

[Install]
WantedBy=
FIN
"#,
        reference_solution: r#"#!/usr/bin/env bash
cat > "$1.service" <<FIN
[Unit]
Description=Servicio $1

[Service]
ExecStart=/usr/local/bin/$1
Restart=on-failure

[Install]
WantedBy=multi-user.target
FIN
"#,
        test_cases: &[
            case(
                "miapp",
                "$ script.sh miapp\ncat *.service\n",
                r#"[Unit]
Description=Servicio miapp

[Service]
ExecStart=/usr/local/bin/miapp
Restart=on-failure

[Install]
WantedBy=multi-user.target
"#,
                true,
            ),
            case(
                "web",
                "$ script.sh web\ncat *.service\n",
                r#"[Unit]
Description=Servicio web

[Service]
ExecStart=/usr/local/bin/web
Restart=on-failure

[Install]
WantedBy=multi-user.target
"#,
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-servicios-fallidos",
        title: "Los que han fallado",
        difficulty: Difficulty::Medium,
        topic: "servicios",
        level: 2,
        concepts: &["systemctl", "awk"],
        description_md: "La entrada es la salida de `systemctl list-units --plain --no-legend`: unidad, `loaded`, estado, subestado y descripción. Escribe el nombre de los servicios en estado `failed`, sin `.service`. Ignora las unidades que no sean servicios.",
        examples: &[example(
            r#"cat > u.txt <<'F'
nginx.service loaded active running Servidor web
copia.service loaded failed failed Copia diaria
datos.mount loaded failed failed /mnt/datos
aviso.service loaded active running Avisa si algo ha failed
F
$ script.sh < u.txt"#,
            "copia",
        )],
        constraints: &[],
        hints: &[
            "El estado es la tercera columna.",
            r#"En `awk`, `sub(/\.service$/, "", $1)` cambia algo y devuelve 1 solo si encaja."#,
        ],
        starter_code: "#!/usr/bin/env bash\nawk '/failed/ { print $1 }'\n",
        reference_solution: r#"#!/usr/bin/env bash
awk '$3 == "failed" && sub(/\.service$/, "", $1) { print $1 }'
"#,
        test_cases: &[
            case(
                "uno",
                r#"cat > u.txt <<'F'
nginx.service loaded active running Servidor web
copia.service loaded failed failed Copia diaria
datos.mount loaded failed failed /mnt/datos
aviso.service loaded active running Avisa si algo ha failed
F
$ script.sh < u.txt
"#,
                "copia\n",
                true,
            ),
            case(
                "dos",
                r#"cat > u.txt <<'F'
nginx.service loaded active running Servidor web
copia.service loaded failed failed Copia diaria
datos.mount loaded failed failed /mnt/datos
aviso.service loaded active running Avisa si algo ha failed
F
echo 'red.service loaded failed failed Red' >> u.txt
$ script.sh < u.txt
"#,
                "copia\nred\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-log-horas",
        title: "Errores por hora",
        difficulty: Difficulty::Easy,
        topic: "registros",
        level: 1,
        concepts: &["cut", "uniq -c"],
        description_md: "Cada línea del archivo recibido empieza por `2024-05-17T10:01:12`. Escribe cuántos `ERROR` hubo en cada hora, como `10 2`, en orden.",
        examples: &[example(
            r#"printf '2024-05-17T10:01:12 ERROR a
2024-05-17T10:07:00 INFO b
2024-05-17T10:09:00 ERROR c
2024-05-17T14:00:00 ERROR d
' > app.log
$ script.sh app.log"#,
            "10 2\n14 1",
        )],
        constraints: &[],
        hints: &[
            "`cut -c12-13` da la hora.",
            "`uniq -c` pone antes la cuenta: dales la vuelta con `awk '{ print $2, $1 }'`.",
        ],
        starter_code: r#"#!/usr/bin/env bash
grep -c ERROR "$1"
"#,
        reference_solution: r#"#!/usr/bin/env bash
grep ERROR "$1" | cut -c12-13 | sort | uniq -c | awk '{ print $2, $1 }'
"#,
        test_cases: &[
            case(
                "dos horas",
                r#"printf '2024-05-17T10:01:12 ERROR a
2024-05-17T10:07:00 INFO b
2024-05-17T10:09:00 ERROR c
2024-05-17T14:00:00 ERROR d
' > app.log
$ script.sh app.log
"#,
                "10 2\n14 1\n",
                true,
            ),
            case(
                "una",
                r#"printf '2024-05-17T23:59:59 ERROR a
2024-05-18T00:00:01 INFO b
' > app.log
$ script.sh app.log
"#,
                "23 1\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-fuerza-bruta",
        title: "Intentos de entrada",
        difficulty: Difficulty::Medium,
        topic: "registros",
        level: 2,
        concepts: &["awk", "umbral"],
        description_md: "El archivo recibido es un registro de SSH. Escribe `IP intentos` de las direcciones con tantos `Failed password` como el segundo argumento, o más, ordenadas por intentos de mayor a menor.",
        examples: &[example(
            r#"f() { for i in $(seq $2); do echo "sshd[$i]: Failed password for $3 from $1 port 4$i ssh2"; done; }; { f 203.0.113.7 5 root; f 10.0.0.9 1 leo; f 198.51.100.2 3 "invalid user bob"; echo "sshd[9]: Accepted publickey for ana from 10.0.0.8 port 50 ssh2"; } > auth.log
$ script.sh auth.log 3"#,
            "203.0.113.7 5\n198.51.100.2 3",
        )],
        constraints: &[],
        hints: &[
            "La IP es la cuarta columna empezando por el final: `$(NF-3)`.",
            "`sort -k2,2nr`.",
        ],
        starter_code: r#"#!/usr/bin/env bash
grep 'Failed password' "$1"
"#,
        reference_solution: r#"#!/usr/bin/env bash
awk -v min="$2" '/Failed password/ { n[$(NF-3)]++ }
    END { for (ip in n) if (n[ip] >= min) print ip, n[ip] }' "$1" | sort -k2,2nr
"#,
        test_cases: &[
            case(
                "tres o más",
                r#"f() { for i in $(seq $2); do echo "sshd[$i]: Failed password for $3 from $1 port 4$i ssh2"; done; }; { f 203.0.113.7 5 root; f 10.0.0.9 1 leo; f 198.51.100.2 3 "invalid user bob"; echo "sshd[9]: Accepted publickey for ana from 10.0.0.8 port 50 ssh2"; } > auth.log
$ script.sh auth.log 3
"#,
                "203.0.113.7 5\n198.51.100.2 3\n",
                true,
            ),
            case(
                "todas",
                r#"f() { for i in $(seq $2); do echo "sshd[$i]: Failed password for $3 from $1 port 4$i ssh2"; done; }; { f 203.0.113.7 5 root; f 10.0.0.9 1 leo; f 198.51.100.2 3 "invalid user bob"; echo "sshd[9]: Accepted publickey for ana from 10.0.0.8 port 50 ssh2"; } > auth.log
$ script.sh auth.log 1
"#,
                "203.0.113.7 5\n198.51.100.2 3\n10.0.0.9 1\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-cron-linea",
        title: "Una línea de cron",
        difficulty: Difficulty::Easy,
        topic: "programar",
        level: 1,
        concepts: &["crontab"],
        description_md: "Recibe una hora como `03:30` y un comando, y escribe la línea de cron que lo ejecuta cada día a esa hora. Sin ceros a la izquierda: `30 3 * * * comando`.",
        examples: &[example(
            "$ script.sh 03:30 /home/ana/copia.sh",
            "30 3 * * * /home/ana/copia.sh",
        )],
        constraints: &[],
        hints: &[
            "`${1%:*}` es la hora y `${1#*:}`, los minutos.",
            "`$((10#$h))` quita el cero; sin `10#`, `08` se lee como octal y falla.",
            "Pon comillas para que los `*` no se conviertan en nombres de archivo.",
        ],
        starter_code: "#!/usr/bin/env bash\nh=${1%:*}\nm=${1#*:}\necho $h $m * * * $2\n",
        reference_solution: r#"#!/usr/bin/env bash
h=${1%:*}
m=${1#*:}
echo "$((10#$m)) $((10#$h)) * * * $2"
"#,
        test_cases: &[
            case(
                "madrugada",
                "$ script.sh 03:30 /home/ana/copia.sh\n",
                "30 3 * * * /home/ana/copia.sh\n",
                true,
            ),
            case(
                "ocho",
                r#"$ script.sh 08:05 "/bin/aviso hola"
"#,
                "5 8 * * * /bin/aviso hola\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-flock",
        title: "Solo uno a la vez",
        difficulty: Difficulty::Medium,
        topic: "programar",
        level: 2,
        concepts: &["flock"],
        description_md: "Si ya hay otra copia en marcha, el script debe escribir `ocupado` y terminar con código 1. Usa `flock` con el archivo `cerrojo`.",
        examples: &[example(
            r#"( flock 8; touch ya; sleep 1 ) 8> cerrojo & until [ -e ya ]; do sleep 0.02; done
$ script.sh; echo "código $?""#,
            "ocupado\ncódigo 1",
        )],
        constraints: &[],
        hints: &[
            "`exec 9> cerrojo` abre el archivo y `flock -n 9` intenta bloquearlo sin esperar.",
        ],
        starter_code: "#!/usr/bin/env bash\n# TODO: comprueba que no haya otra\necho copiando\n",
        reference_solution: r#"#!/usr/bin/env bash
exec 9> cerrojo
if ! flock -n 9; then
    echo ocupado
    exit 1
fi
echo copiando
"#,
        test_cases: &[
            case(
                "ocupado",
                r#"( flock 8; touch ya; sleep 1 ) 8> cerrojo & until [ -e ya ]; do sleep 0.02; done
$ script.sh; echo "código $?"
"#,
                "ocupado\ncódigo 1\n",
                true,
            ),
            case(
                "libre",
                r#"$ script.sh; echo "código $?"
"#,
                "copiando\ncódigo 0\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-disco-lleno",
        title: "Avisar si se llena",
        difficulty: Difficulty::Easy,
        topic: "discos",
        level: 1,
        concepts: &["df", "awk"],
        description_md: "La entrada es la salida de `df -P`: la quinta columna es el uso, como `91%`, y la sexta, el montaje. Escribe `MONTAJE USO` de los que estén al 90 % o más.",
        examples: &[example(
            r#"cat > df.txt <<'F'
Filesystem 1024-blocks Used Available Capacity Mounted
/dev/sda1 1000 910 90 91% /
/dev/sdb1 1000 90 910 9% /datos
F
$ script.sh < df.txt"#,
            "/ 91%",
        )],
        constraints: &[],
        hints: &[
            "`$5 + 0` convierte `91%` en el número 91.",
            "`NR > 1` salta la cabecera.",
        ],
        starter_code: "#!/usr/bin/env bash\nawk '{ print $6, $5 }'\n",
        reference_solution: "#!/usr/bin/env bash\nawk 'NR > 1 && $5 + 0 >= 90 { print $6, $5 }'\n",
        test_cases: &[
            case(
                "uno",
                r#"cat > df.txt <<'F'
Filesystem 1024-blocks Used Available Capacity Mounted
/dev/sda1 1000 910 90 91% /
/dev/sdb1 1000 90 910 9% /datos
F
$ script.sh < df.txt
"#,
                "/ 91%\n",
                true,
            ),
            case(
                "dos",
                r#"cat > df.txt <<'F'
Filesystem 1024-blocks Used Available Capacity Mounted
/dev/sda1 1000 910 90 91% /
/dev/sdb1 1000 90 910 9% /datos
F
echo '/dev/sdc1 100 100 0 100% /copia' >> df.txt
$ script.sh < df.txt
"#,
                "/ 91%\n/copia 100%\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-ocupacion",
        title: "Lo que más ocupa",
        difficulty: Difficulty::Medium,
        topic: "discos",
        level: 2,
        concepts: &["du", "sort -n"],
        description_md: "Escribe el nombre del subdirectorio que más ocupa dentro del directorio recibido, contando el tamaño real de los archivos.",
        examples: &[example(
            r#"mkdir -p d/a d/b d/z; head -c 90000 /dev/zero > d/a/x; head -c 50000 /dev/zero > d/b/x
$ script.sh d"#,
            "a",
        )],
        constraints: &[],
        hints: &[
            r#"`du -sb "$1"/*/` da los bytes de cada uno."#,
            "Ordena con `sort -n` y quédate con el último. `basename` quita la ruta.",
        ],
        starter_code: r#"#!/usr/bin/env bash
ls "$1" | tail -n 1
"#,
        reference_solution: r#"#!/usr/bin/env bash
basename "$(du -sb "$1"/*/ | sort -n | tail -n 1 | cut -f2)"
"#,
        test_cases: &[
            case(
                "el primero",
                r#"mkdir -p d/a d/b d/z; head -c 90000 /dev/zero > d/a/x; head -c 50000 /dev/zero > d/b/x
$ script.sh d
"#,
                "a\n",
                true,
            ),
            case(
                "con espacio",
                r#"mkdir -p "d/mis fotos" d/z; head -c 9000 /dev/zero > "d/mis fotos/x"; head -c 100 /dev/zero > d/z/x
$ script.sh d
"#,
                "mis fotos\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-fstab",
        title: "Revisar fstab",
        difficulty: Difficulty::Hard,
        topic: "discos",
        level: 3,
        concepts: &["/etc/fstab", "awk"],
        description_md: "Un error en `fstab` puede impedir el arranque. Revisa el archivo recibido y escribe, para cada línea que no tenga exactamente 6 campos o cuyo montaje no empiece por `/` ni sea `none`, `línea N`. Si todo está bien, escribe `correcto`. Ignora comentarios y líneas vacías.",
        examples: &[example(
            r#"printf '# discos
UUID=1 / ext4 defaults 0 1
UUID=2 datos ext4 defaults 0 2

UUID=3 /mnt ext4 defaults,nofail 0
' > fstab
$ script.sh fstab"#,
            "línea 3\nlínea 5",
        )],
        constraints: &[],
        hints: &[
            "`NF` es el número de campos, `NR` el de línea y `next` pasa a la siguiente.",
            "Marca con una variable si ha habido algún fallo y compruébala en `END`.",
        ],
        starter_code: r#"#!/usr/bin/env bash
awk 'NF != 6 { print "línea " NR }' "$1"
"#,
        reference_solution: r#"#!/usr/bin/env bash
awk '/^[[:space:]]*(#|$)/ { next }
     NF != 6 || ($2 !~ /^\// && $2 != "none") { print "línea " NR; mal = 1 }
     END { if (!mal) print "correcto" }' "$1"
"#,
        test_cases: &[
            case(
                "dos fallos",
                r#"printf '# discos
UUID=1 / ext4 defaults 0 1
UUID=2 datos ext4 defaults 0 2

UUID=3 /mnt ext4 defaults,nofail 0
' > fstab
$ script.sh fstab
"#,
                "línea 3\nlínea 5\n",
                true,
            ),
            case(
                "correcto",
                "printf '\nUUID=1 / ext4 defaults 0 1\nUUID=2 none swap sw 0 0\n' > fstab\n$ script.sh fstab\n",
                "correcto\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-cmdline",
        title: "Las opciones del kernel",
        difficulty: Difficulty::Easy,
        topic: "arranque",
        level: 1,
        concepts: &["/proc/cmdline"],
        description_md: "Las opciones con las que arrancó el kernel van en una línea, separadas por espacios. Escribe el valor de `root=` del archivo recibido.",
        examples: &[example(
            "echo 'BOOT_IMAGE=/vmlinuz root=UUID=6f1c-0b9e rw quiet' > cmdline\n$ script.sh cmdline",
            "UUID=6f1c-0b9e",
        )],
        constraints: &[],
        hints: &[
            r#"Pon cada opción en su línea con `tr ' ' '\n'`."#,
            "`sed -n 's/^root=//p'` muestra solo la que encaja, sin el nombre. El valor puede llevar otro `=`.",
        ],
        starter_code: r#"#!/usr/bin/env bash
cat "$1"
"#,
        reference_solution: r#"#!/usr/bin/env bash
tr ' ' '\n' < "$1" | sed -n 's/^root=//p'
"#,
        test_cases: &[
            case(
                "con UUID",
                "echo 'BOOT_IMAGE=/vmlinuz root=UUID=6f1c-0b9e rw quiet' > cmdline\n$ script.sh cmdline\n",
                "UUID=6f1c-0b9e\n",
                true,
            ),
            case(
                "al final",
                "echo 'quiet notroot=x root=/dev/sda2' > cmdline\n$ script.sh cmdline\n",
                "/dev/sda2\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-arranque-lento",
        title: "Lo que más tarda",
        difficulty: Difficulty::Medium,
        topic: "arranque",
        level: 2,
        concepts: &["systemd-analyze blame"],
        description_md: "La entrada tiene el formato de `systemd-analyze blame`: `1.204s red.service` o `850ms disco.service`. Escribe el total en milisegundos.",
        examples: &[example(
            r#"$ printf ' 1.204s red.service\n  850ms disco.service\n   6ms x.mount\n' | script.sh"#,
            "2060",
        )],
        constraints: &[],
        hints: &[
            r#"Quita la unidad con `sub(/ms$/, "", $1)`; si no había `ms`, eran segundos."#,
            "En `awk`, `sub` devuelve 1 si ha cambiado algo.",
        ],
        starter_code: "#!/usr/bin/env bash\nawk '{ t += $1 } END { print t }'\n",
        reference_solution: r#"#!/usr/bin/env bash
awk '{ if (sub(/ms$/, "", $1)) t += $1; else { sub(/s$/, "", $1); t += $1 * 1000 } }
     END { print t }'
"#,
        test_cases: &[
            case(
                "mezcla",
                r#"$ printf ' 1.204s red.service\n  850ms disco.service\n   6ms x.mount\n' | script.sh
"#,
                "2060\n",
                true,
            ),
            case(
                "segundos",
                r#"$ printf '2.5s a.service\n1s b.service\n' | script.sh
"#,
                "3500\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-particiones",
        title: "Leer la tabla de particiones",
        difficulty: Difficulty::Easy,
        topic: "arranque dual",
        level: 1,
        concepts: &["lsblk", "UEFI"],
        description_md: "Antes de instalar otro sistema hay que saber qué partición es cada una. La entrada es la salida de `lsblk -nr -o NAME,FSTYPE,SIZE`. Escribe el nombre y el tamaño de las que usan `ntfs`, el sistema de Windows.",
        examples: &[example(
            r#"$ printf 'nvme0n1p1 vfat 100M\nnvme0n1p3 ntfs 237G\nnvme0n1p5 ext4 200G\n' | script.sh"#,
            "nvme0n1p3 237G",
        )],
        constraints: &[],
        hints: &["El tipo es la segunda columna."],
        starter_code: "#!/usr/bin/env bash\ngrep -v ntfs\n",
        reference_solution: r#"#!/usr/bin/env bash
awk '$2 == "ntfs" { print $1, $3 }'
"#,
        test_cases: &[
            case(
                "una",
                r#"$ printf 'nvme0n1p1 vfat 100M\nnvme0n1p3 ntfs 237G\nnvme0n1p5 ext4 200G\n' | script.sh
"#,
                "nvme0n1p3 237G\n",
                true,
            ),
            case(
                "dos",
                r#"$ printf 'sda1 ntfs 500M\nsda2 ntfs 400G\nsdantfs ext4 1G\n' | script.sh
"#,
                "sda1 500M\nsda2 400G\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-copia-previa",
        title: "Copiar antes de cambiar",
        difficulty: Difficulty::Medium,
        topic: "arranque dual",
        level: 2,
        concepts: &["cp -a", "configuración"],
        description_md: "Antes de tocar el arranque se guarda una copia. Copia el archivo recibido como `ARCHIVO.bak`, conservando su fecha y permisos. Si la copia ya existe, no la reemplaces y escribe `ya había copia`.",
        examples: &[example(
            r#"echo nuevo > grub; chmod 600 grub; touch -d '2024-05-17 10:00' grub
$ script.sh grub
cat grub.bak; stat -c '%a %y' grub.bak | cut -c1-20"#,
            "nuevo\n600 2024-05-17 10:00",
        )],
        constraints: &[],
        hints: &[
            "`cp -a` conserva fecha y permisos.",
            "Comprueba antes con `[[ -e $1.bak ]]`.",
        ],
        starter_code: r#"#!/usr/bin/env bash
cp "$1" "$1.bak"
"#,
        reference_solution: r#"#!/usr/bin/env bash
if [[ -e $1.bak ]]; then
    echo "ya había copia"
else
    cp -a "$1" "$1.bak"
fi
"#,
        test_cases: &[
            case(
                "primera vez",
                r#"echo nuevo > grub; chmod 600 grub; touch -d '2024-05-17 10:00' grub
$ script.sh grub
cat grub.bak; stat -c '%a %y' grub.bak | cut -c1-20
"#,
                "nuevo\n600 2024-05-17 10:00\n",
                true,
            ),
            case(
                "ya existe",
                r#"echo nuevo > grub; chmod 600 grub; touch -d '2024-05-17 10:00' grub
echo viejo > grub.bak; touch -d '2020-01-01' grub.bak
$ script.sh grub
cat grub.bak; stat -c '%a %y' grub.bak | cut -c1-20
"#,
                "ya había copia\nviejo\n644 2020-01-01 00:00\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-tar-crear",
        title: "Empaquetar",
        difficulty: Difficulty::Easy,
        topic: "copias",
        level: 1,
        concepts: &["tar -czf", "-C"],
        description_md: "Crea `copia.tar.gz` con el directorio recibido. Dentro debe aparecer solo el nombre del directorio, no la ruta completa.",
        examples: &[example(
            r#"mkdir -p srv/datos/web; echo x > srv/datos/web/a.html
$ script.sh srv/datos/web
tar -tzf copia.tar.gz | sort"#,
            "web/\nweb/a.html",
        )],
        constraints: &[],
        hints: &[
            "`tar -C DIRECTORIO` cambia de sitio antes de empaquetar.",
            r#"`tar -czf copia.tar.gz -C "$(dirname "$1")" "$(basename "$1")"`"#,
        ],
        starter_code: r#"#!/usr/bin/env bash
tar -czf copia.tar.gz "$1"
"#,
        reference_solution: r#"#!/usr/bin/env bash
tar -czf copia.tar.gz -C "$(dirname "$1")" "$(basename "$1")"
"#,
        test_cases: &[
            case(
                "anidado",
                r#"mkdir -p srv/datos/web; echo x > srv/datos/web/a.html
$ script.sh srv/datos/web
tar -tzf copia.tar.gz | sort
"#,
                "web/\nweb/a.html\n",
                true,
            ),
            case(
                "con espacio",
                r#"mkdir -p "x/mis docs"; echo x > "x/mis docs/a"
$ script.sh "x/mis docs"
tar -tzf copia.tar.gz | sort
"#,
                "mis docs/\nmis docs/a\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-verificar-copia",
        title: "¿Es fiel la copia?",
        difficulty: Difficulty::Medium,
        topic: "copias",
        level: 2,
        concepts: &["sha256sum", "diff -r"],
        description_md: "Recibe un directorio y su copia. Escribe `igual` o `distinta`, comparando también los subdirectorios y el contenido.",
        examples: &[example(
            "mkdir -p a/s; echo 1 > a/x; echo 2 > a/s/y; cp -r a b\necho 3 > b/s/y\n$ script.sh a b",
            "distinta",
        )],
        constraints: &[],
        hints: &["`diff -rq a b` termina con 0 solo si son iguales. Descarta su salida."],
        starter_code: r#"#!/usr/bin/env bash
if [[ $(ls "$1") == "$(ls "$2")" ]]; then
    echo igual
else
    echo distinta
fi
"#,
        reference_solution: r#"#!/usr/bin/env bash
if diff -rq "$1" "$2" > /dev/null; then
    echo igual
else
    echo distinta
fi
"#,
        test_cases: &[
            case(
                "contenido cambiado",
                "mkdir -p a/s; echo 1 > a/x; echo 2 > a/s/y; cp -r a b\necho 3 > b/s/y\n$ script.sh a b\n",
                "distinta\n",
                true,
            ),
            case(
                "igual",
                "mkdir -p a/s; echo 1 > a/x; echo 2 > a/s/y; cp -r a b\n$ script.sh a b\n",
                "igual\n",
                false,
            ),
            case(
                "falta uno",
                "mkdir -p a/s; echo 1 > a/x; echo 2 > a/s/y; cp -r a b\nrm b/s/y\n$ script.sh a b\n",
                "distinta\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-rotar",
        title: "Conservar las últimas",
        difficulty: Difficulty::Hard,
        topic: "copias",
        level: 3,
        concepts: &["arrays", "rotación"],
        description_md: "En el directorio recibido hay copias `copia-AAAAMMDD.tar`. Borra las más antiguas y deja solo tantas como diga el segundo argumento. Si hay menos, no borres nada.",
        examples: &[example(
            r#"mkdir "mis copias"; for d in 20240301 20231231 20240115 20240517; do touch "mis copias/copia-$d.tar"; done; touch "mis copias/leeme"
$ script.sh "mis copias" 2
ls "mis copias""#,
            "copia-20240301.tar\ncopia-20240517.tar\nleeme",
        )],
        constraints: &[],
        hints: &[
            r#"`copias=("$1"/copia-*.tar)` ya viene ordenado por fecha."#,
            "Sobran `${#copias[@]} - $2`; recorre esas primeras con un `for`.",
        ],
        starter_code: r#"#!/usr/bin/env bash
copias=("$1"/copia-*.tar)
rm -- "${copias[0]}"
"#,
        reference_solution: r#"#!/usr/bin/env bash
copias=("$1"/copia-*.tar)
sobran=$(( ${#copias[@]} - $2 ))
for (( i = 0; i < sobran; i++ )); do
    rm -- "${copias[i]}"
done
"#,
        test_cases: &[
            case(
                "deja dos",
                r#"mkdir "mis copias"; for d in 20240301 20231231 20240115 20240517; do touch "mis copias/copia-$d.tar"; done; touch "mis copias/leeme"
$ script.sh "mis copias" 2
ls "mis copias"
"#,
                "copia-20240301.tar\ncopia-20240517.tar\nleeme\n",
                true,
            ),
            case(
                "hay menos",
                r#"mkdir "mis copias"; for d in 20240301 20231231 20240115 20240517; do touch "mis copias/copia-$d.tar"; done; touch "mis copias/leeme"
$ script.sh "mis copias" 9
ls "mis copias"
"#,
                "copia-20231231.tar\ncopia-20240115.tar\ncopia-20240301.tar\ncopia-20240517.tar\nleeme\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-memoria",
        title: "Memoria disponible",
        difficulty: Difficulty::Easy,
        topic: "recursos",
        level: 1,
        concepts: &["/proc/meminfo", "awk"],
        description_md: "El archivo recibido tiene el formato de `/proc/meminfo`, en kB. Escribe el porcentaje de memoria **disponible** (`MemAvailable` entre `MemTotal`) sin decimales, cortando los que sobren.",
        examples: &[example(
            r#"printf 'MemTotal:       16000000 kB
MemFree:         1000000 kB
MemAvailable:    9000000 kB
' > meminfo
$ script.sh meminfo"#,
            "56%",
        )],
        constraints: &[],
        hints: &[
            "`awk '/^MemTotal:/ { t = $2 }'` guarda un valor.",
            r#"En `END`, `printf "%d%%\n", …`: `%%` escribe un signo de porcentaje."#,
        ],
        starter_code: r#"#!/usr/bin/env bash
awk '/^MemFree:/ { print $2 }' "$1"
"#,
        reference_solution: r#"#!/usr/bin/env bash
awk '/^MemTotal:/ { t = $2 } /^MemAvailable:/ { d = $2 }
     END { printf "%d%%\n", d * 100 / t }' "$1"
"#,
        test_cases: &[
            case(
                "mitad",
                r#"printf 'MemTotal:       16000000 kB
MemFree:         1000000 kB
MemAvailable:    9000000 kB
' > meminfo
$ script.sh meminfo
"#,
                "56%\n",
                true,
            ),
            case(
                "poca",
                r#"printf 'MemTotal: 8000 kB
MemFree: 100 kB
MemAvailable: 900 kB
' > meminfo
$ script.sh meminfo
"#,
                "11%\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-proceso-goloso",
        title: "El que más consume",
        difficulty: Difficulty::Medium,
        topic: "recursos",
        level: 2,
        concepts: &["ps", "sort"],
        description_md: "La entrada es la salida de `ps -eo user,pcpu,comm`, con cabecera. Escribe la suma de CPU de cada usuario, como `ana 35.5`, de mayor a menor.",
        examples: &[example(
            r#"$ printf 'USER %%CPU COMMAND\nroot 1.0 systemd\nana 30.0 firefox\nana 5.5 bash\nweb 12.5 nginx\n' | script.sh"#,
            "ana 35.5\nweb 12.5\nroot 1.0",
        )],
        constraints: &[],
        hints: &[
            "Acumula en `awk` por la primera columna, saltando la cabecera.",
            r#"`printf "%s %.1f\n"` y `sort -k2,2nr`."#,
        ],
        starter_code: "#!/usr/bin/env bash\nsort -k2 -r\n",
        reference_solution: r#"#!/usr/bin/env bash
awk 'NR > 1 { c[$1] += $2 } END { for (u in c) printf "%s %.1f\n", u, c[u] }' | sort -k2,2nr
"#,
        test_cases: &[
            case(
                "tres usuarios",
                r#"$ printf 'USER %%CPU COMMAND\nroot 1.0 systemd\nana 30.0 firefox\nana 5.5 bash\nweb 12.5 nginx\n' | script.sh
"#,
                "ana 35.5\nweb 12.5\nroot 1.0\n",
                true,
            ),
            case(
                "dos",
                r#"$ printf 'USER %%CPU COMMAND\na 9.5 x\nb 10.0 y\n' | script.sh
"#,
                "b 10.0\na 9.5\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-hosts",
        title: "Resolver un nombre",
        difficulty: Difficulty::Easy,
        topic: "redes",
        level: 1,
        concepts: &["/etc/hosts", "awk"],
        description_md: "Busca en el archivo recibido, con formato de `/etc/hosts`, la dirección de un nombre. Una línea puede tener varios nombres. Si no está, escribe `no encontrado`. Ignora los comentarios, que empiezan por `#`.",
        examples: &[example(
            r#"printf '# casa
#10.0.0.1 nas
127.0.0.1 localhost
192.168.1.20 nas.casa nas
192.168.1.21 nas2
' > hosts
$ script.sh hosts nas"#,
            "192.168.1.20",
        )],
        constraints: &[],
        hints: &[
            "En `awk`, recorre las columnas desde la 2 con `for (i = 2; i <= NF; i++)`.",
            "Al encontrarlo, escribe `$1`, márcalo en una variable y usa `exit`: `END` se ejecuta igualmente.",
        ],
        starter_code: r#"#!/usr/bin/env bash
grep "$2" "$1" | cut -d' ' -f1
"#,
        reference_solution: r#"#!/usr/bin/env bash
awk -v n="$2" '/^#/ { next }
    { for (i = 2; i <= NF; i++) if ($i == n) { print $1; visto = 1; exit } }
    END { if (!visto) print "no encontrado" }' "$1"
"#,
        test_cases: &[
            case(
                "alias",
                r#"printf '# casa
#10.0.0.1 nas
127.0.0.1 localhost
192.168.1.20 nas.casa nas
192.168.1.21 nas2
' > hosts
$ script.sh hosts nas
"#,
                "192.168.1.20\n",
                true,
            ),
            case(
                "no está",
                r#"printf '# casa
#10.0.0.1 nas
127.0.0.1 localhost
192.168.1.20 nas.casa nas
192.168.1.21 nas2
' > hosts
$ script.sh hosts casa
"#,
                "no encontrado\n",
                false,
            ),
            case(
                "otro",
                r#"printf '# casa
#10.0.0.1 nas
127.0.0.1 localhost
192.168.1.20 nas.casa nas
192.168.1.21 nas2
' > hosts
$ script.sh hosts nas2
"#,
                "192.168.1.21\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-ip-valida",
        title: "¿Es una IP válida?",
        difficulty: Difficulty::Medium,
        topic: "redes",
        level: 2,
        concepts: &["IFS", "read -a"],
        description_md: "Recibe un texto y escribe `válida` si es una dirección IPv4: cuatro números de 0 a 255 separados por puntos. Si no, `no válida`.",
        examples: &[example("$ script.sh 192.168.1.300", "no válida")],
        constraints: &[],
        hints: &[
            r#"Comprueba primero la forma con `=~ ^([0-9]{1,3}\.){3}[0-9]{1,3}$`."#,
            r#"`IFS=. read -ra partes <<< "$1"` separa los números; comprueba cada uno con `10#$p`."#,
        ],
        starter_code: r#"#!/usr/bin/env bash
if ! [[ $1 =~ ^([0-9]{1,3}\.){3}[0-9]{1,3}$ ]]; then
    echo "no válida"
    exit
fi
echo "válida"
"#,
        reference_solution: r#"#!/usr/bin/env bash
if ! [[ $1 =~ ^([0-9]{1,3}\.){3}[0-9]{1,3}$ ]]; then
    echo "no válida"
    exit
fi
IFS=. read -ra partes <<< "$1"
for p in "${partes[@]}"; do
    if (( 10#$p > 255 )); then
        echo "no válida"
        exit
    fi
done
echo "válida"
"#,
        test_cases: &[
            case(
                "demasiado grande",
                "$ script.sh 192.168.1.300\n",
                "no válida\n",
                true,
            ),
            case("válida", "$ script.sh 192.168.1.34\n", "válida\n", false),
            case("tres partes", "$ script.sh 10.0.1\n", "no válida\n", false),
            case("límite", "$ script.sh 255.255.255.255\n", "válida\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-interfaces",
        title: "Interfaces activas",
        difficulty: Difficulty::Easy,
        topic: "LAN",
        level: 1,
        concepts: &["ip -br address"],
        description_md: "La entrada es la salida de `ip -br address`: nombre, estado y direcciones. Escribe `NOMBRE IP` de las que están en estado `UP`, con la primera dirección y sin la máscara (`/24`).",
        examples: &[example(
            r#"$ printf 'lo UNKNOWN 127.0.0.1/8 ::1/128\neth0 DOWN\nwlan0 UP 192.168.1.34/24 fe80::1/64\n' | script.sh"#,
            "wlan0 192.168.1.34",
        )],
        constraints: &[],
        hints: &[
            "Las columnas son `$1`, `$2` y `$3`.",
            r#"`sub(/\/.*/, "", $3)` quita desde la barra."#,
        ],
        starter_code: "#!/usr/bin/env bash\nawk '{ print $1, $3 }'\n",
        reference_solution: r#"#!/usr/bin/env bash
awk '$2 == "UP" { sub(/\/.*/, "", $3); print $1, $3 }'
"#,
        test_cases: &[
            case(
                "wifi",
                r#"$ printf 'lo UNKNOWN 127.0.0.1/8 ::1/128\neth0 DOWN\nwlan0 UP 192.168.1.34/24 fe80::1/64\n' | script.sh
"#,
                "wlan0 192.168.1.34\n",
                true,
            ),
            case(
                "dos",
                r#"$ printf 'eth0 UP 10.0.0.5/8\nwlan0 UP 192.168.1.2/24\n' | script.sh
"#,
                "eth0 10.0.0.5\nwlan0 192.168.1.2\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-samba-recursos",
        title: "Carpetas compartidas",
        difficulty: Difficulty::Medium,
        topic: "Samba",
        level: 2,
        concepts: &["smb.conf", "awk"],
        description_md: "En `smb.conf`, cada recurso es una sección `[nombre]` con una línea `path = ruta`. Escribe `nombre → ruta` de cada recurso del archivo recibido. `[global]` no tiene ruta y no debe salir.",
        examples: &[example(
            r#"printf '[global]
   workgroup = CASA
[fotos]
   path = /srv/fotos
   read only = yes
[docs]
   path = /srv/mis docs
' > smb.conf
$ script.sh smb.conf"#,
            "fotos → /srv/fotos\ndocs → /srv/mis docs",
        )],
        constraints: &[],
        hints: &[
            "Guarda el nombre de la sección al ver una línea que empieza por `[`.",
            "Con `-F' *= *'` la ruta es `$2`, aunque tenga espacios.",
        ],
        starter_code: r#"#!/usr/bin/env bash
grep path "$1"
"#,
        reference_solution: r#"#!/usr/bin/env bash
awk -F' *= *' '
    /^\[/ { nombre = substr($0, 2, index($0, "]") - 2) }
    /^ *path/ { print nombre " → " $2 }' "$1"
"#,
        test_cases: &[
            case(
                "dos",
                r#"printf '[global]
   workgroup = CASA
[fotos]
   path = /srv/fotos
   read only = yes
[docs]
   path = /srv/mis docs
' > smb.conf
$ script.sh smb.conf
"#,
                "fotos → /srv/fotos\ndocs → /srv/mis docs\n",
                true,
            ),
            case(
                "uno",
                "printf '[global]\n[cine]\n   guest ok = no\n   path=/cine\n' > smb.conf\n$ script.sh smb.conf\n",
                "cine → /cine\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-puertos-abiertos",
        title: "Puertos expuestos",
        difficulty: Difficulty::Easy,
        topic: "conexiones",
        level: 1,
        concepts: &["ss -tln", "awk"],
        description_md: "La entrada es la salida de `ss -tlnH`, sin cabecera; la cuarta columna es la dirección local, como `0.0.0.0:80`. Escribe, ordenados como números, los puertos que **no** escuchan solo en `127.0.0.1` ni en `[::1]`, sin repetir.",
        examples: &[example(
            r#"cat > ss.txt <<'F'
LISTEN 0 244 127.0.0.1:5432 0.0.0.0:*
LISTEN 0 511 0.0.0.0:443 0.0.0.0:*
LISTEN 0 511 0.0.0.0:80 0.0.0.0:*
LISTEN 0 511 [::]:80 [::]:*
LISTEN 0 10 [::1]:631 [::]:*
F
$ script.sh < ss.txt"#,
            "80\n443",
        )],
        constraints: &[],
        hints: &[
            r#"`$4 !~ /^(127\.0\.0\.1|\[::1\]):/` descarta los locales."#,
            r#"`sub(/.*:/, "", $4)` deja solo el puerto. Termina con `sort -nu`."#,
        ],
        starter_code: "#!/usr/bin/env bash\nawk '{ print $4 }'\n",
        reference_solution: r#"#!/usr/bin/env bash
awk '$4 !~ /^(127\.0\.0\.1|\[::1\]):/ { sub(/.*:/, "", $4); print $4 }' | sort -nu
"#,
        test_cases: &[
            case(
                "dos",
                r#"cat > ss.txt <<'F'
LISTEN 0 244 127.0.0.1:5432 0.0.0.0:*
LISTEN 0 511 0.0.0.0:443 0.0.0.0:*
LISTEN 0 511 0.0.0.0:80 0.0.0.0:*
LISTEN 0 511 [::]:80 [::]:*
LISTEN 0 10 [::1]:631 [::]:*
F
$ script.sh < ss.txt
"#,
                "80\n443\n",
                true,
            ),
            case(
                "con todas",
                r#"cat > ss.txt <<'F'
LISTEN 0 244 127.0.0.1:5432 0.0.0.0:*
LISTEN 0 511 0.0.0.0:443 0.0.0.0:*
LISTEN 0 511 0.0.0.0:80 0.0.0.0:*
LISTEN 0 511 [::]:80 [::]:*
LISTEN 0 10 [::1]:631 [::]:*
F
echo 'LISTEN 0 5 *:9 *:*' >> ss.txt
$ script.sh < ss.txt
"#,
                "9\n80\n443\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-cabeceras-http",
        title: "Leer una respuesta HTTP",
        difficulty: Difficulty::Medium,
        topic: "conexiones",
        level: 2,
        concepts: &["curl -I", "tr"],
        description_md: r#"La entrada son las cabeceras que muestra `curl -I`; las líneas terminan en `\\r`. Escribe el código de estado y, en otra línea, el valor de `Location` si existe. El nombre de la cabecera puede venir en minúsculas."#,
        examples: &[example(
            r#"$ printf 'HTTP/2 301\r\nserver: nginx\r\nlocation: https://a.com/\r\n\r\n' | script.sh | cat -A"#,
            "301$\nhttps://a.com/$",
        )],
        constraints: &[],
        hints: &[
            r#"Quita los `\r` con `tr -d '\r'`."#,
            r#"`NR == 1 { print $2 }` da el código; `tolower($1) == "location:"` encuentra la cabecera."#,
        ],
        starter_code: "#!/usr/bin/env bash\nhead -n 1\n",
        reference_solution: r#"#!/usr/bin/env bash
tr -d '\r' | awk 'NR == 1 { print $2 } tolower($1) == "location:" { print $2 }'
"#,
        test_cases: &[
            case(
                "redirección",
                r#"$ printf 'HTTP/2 301\r\nserver: nginx\r\nlocation: https://a.com/\r\n\r\n' | script.sh | cat -A
"#,
                "301$\nhttps://a.com/$\n",
                true,
            ),
            case(
                "sin destino",
                r#"$ printf 'HTTP/1.1 200 OK\r\nServer: x\r\n\r\n' | script.sh | cat -A
"#,
                "200$\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-ssh-config",
        title: "Añadir un servidor",
        difficulty: Difficulty::Easy,
        topic: "SSH",
        level: 1,
        concepts: &["~/.ssh/config"],
        description_md: "Recibe un alias, un equipo y un usuario. Añade a `config` un bloque `Host` con `HostName` y `User` y deja el archivo con permisos 600.",
        examples: &[example(
            r#"printf 'Host casa
    HostName 10.0.0.2
' > config
$ script.sh web 203.0.113.10 ana
cat config; stat -c %a config"#,
            "Host casa\n    HostName 10.0.0.2\nHost web\n    HostName 203.0.113.10\n    User ana\n600",
        )],
        constraints: &[],
        hints: &[
            "`>>` añade y `<<FIN` escribe varias líneas.",
            "El permiso se pone con `chmod 600 config`.",
        ],
        starter_code: "#!/usr/bin/env bash\ncat > config <<FIN\nHost $1\n    HostName\n    User\nFIN\n",
        reference_solution: r#"#!/usr/bin/env bash
cat >> config <<FIN
Host $1
    HostName $2
    User $3
FIN
chmod 600 config
"#,
        test_cases: &[
            case(
                "con anterior",
                r#"printf 'Host casa
    HostName 10.0.0.2
' > config
$ script.sh web 203.0.113.10 ana
cat config; stat -c %a config
"#,
                "Host casa\n    HostName 10.0.0.2\nHost web\n    HostName 203.0.113.10\n    User ana\n600\n",
                true,
            ),
            case(
                "nuevo",
                "$ script.sh nas nas.local leo\ncat config; stat -c %a config\n",
                "Host nas\n    HostName nas.local\n    User leo\n600\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-ssh-permisos",
        title: "SSH rechaza la clave",
        difficulty: Difficulty::Medium,
        topic: "SSH",
        level: 2,
        concepts: &["chmod", ".ssh"],
        description_md: "SSH ignora las claves con permisos demasiado abiertos. Arregla el directorio recibido: 700 para él, 644 para los `.pub` y 600 para los demás archivos.",
        examples: &[example(
            r#"mkdir -p k; touch k/id_ed25519 k/id_ed25519.pub k/config; chmod 777 k k/*
$ script.sh k
find k -printf '%m %p\n' | sort -k2"#,
            "700 k\n600 k/config\n600 k/id_ed25519\n644 k/id_ed25519.pub",
        )],
        constraints: &[],
        hints: &[
            "Pon 600 a todos y después 644 a los `.pub`.",
            "Con `find … -type f -exec chmod 600 {} +` no importa si hay archivos ocultos.",
        ],
        starter_code: r#"#!/usr/bin/env bash
chmod -R 600 "$1"
"#,
        reference_solution: r#"#!/usr/bin/env bash
chmod 700 "$1"
find "$1" -type f -exec chmod 600 {} +
find "$1" -type f -name '*.pub' -exec chmod 644 {} +
"#,
        test_cases: &[
            case(
                "normal",
                r#"mkdir -p k; touch k/id_ed25519 k/id_ed25519.pub k/config; chmod 777 k k/*
$ script.sh k
find k -printf '%m %p\n' | sort -k2
"#,
                "700 k\n600 k/config\n600 k/id_ed25519\n644 k/id_ed25519.pub\n",
                true,
            ),
            case(
                "oculto",
                r#"mkdir -p k; touch k/id_ed25519 k/id_ed25519.pub k/config; chmod 777 k k/*
touch k/.viejo; chmod 666 k/.viejo
$ script.sh k
find k -printf '%m %p\n' | sort -k2
"#,
                "700 k\n600 k/.viejo\n600 k/config\n600 k/id_ed25519\n644 k/id_ed25519.pub\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-reglas-puertos",
        title: "Generar reglas",
        difficulty: Difficulty::Easy,
        topic: "cortafuegos",
        level: 1,
        concepts: &["ufw", "bucle"],
        description_md: "Recibe una lista de puertos y escribe las órdenes de `ufw`, sin ejecutarlas: primero `ufw default deny incoming`, luego `ufw allow N/tcp` por cada uno y al final `ufw enable`.",
        examples: &[example(
            "$ script.sh 22 80 443",
            "ufw default deny incoming\nufw allow 22/tcp\nufw allow 80/tcp\nufw allow 443/tcp\nufw enable",
        )],
        constraints: &[],
        hints: &[
            r#"`for p in "$@"`."#,
            "El orden importa: si se activa antes de permitir SSH, te quedas fuera.",
        ],
        starter_code: r#"#!/usr/bin/env bash
echo "ufw default deny incoming"
echo "ufw enable"
echo "ufw allow $1/tcp"
"#,
        reference_solution: r#"#!/usr/bin/env bash
echo "ufw default deny incoming"
for p in "$@"; do
    echo "ufw allow $p/tcp"
done
echo "ufw enable"
"#,
        test_cases: &[
            case(
                "web",
                "$ script.sh 22 80 443\n",
                "ufw default deny incoming\nufw allow 22/tcp\nufw allow 80/tcp\nufw allow 443/tcp\nufw enable\n",
                true,
            ),
            case(
                "solo ssh",
                "$ script.sh 2222\n",
                "ufw default deny incoming\nufw allow 2222/tcp\nufw enable\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-primera-regla",
        title: "Gana la primera",
        difficulty: Difficulty::Hard,
        topic: "cortafuegos",
        level: 3,
        concepts: &["iptables", "orden de reglas"],
        description_md: "Un cortafuegos aplica la **primera** regla que encaja. Cada línea de `reglas` es `ACCIÓN PUERTO`, y el puerto puede ser `*`. Escribe la acción para el puerto recibido, o `DROP` si no encaja ninguna.",
        examples: &[example(
            "printf 'ACCEPT 22\nREJECT *\nACCEPT 80\n' > reglas\n$ script.sh 22",
            "ACCEPT",
        )],
        constraints: &[],
        hints: &[
            "Lee con `while read -r accion puerto` y sal en cuanto una encaje.",
            r#"`[[ $puerto == '*' || $puerto == "$1" ]]`: con comillas, `*` es un asterisco de verdad."#,
        ],
        starter_code: r#"#!/usr/bin/env bash
resultado=DROP
while read -r accion puerto; do
    if [[ $puerto == '*' || $puerto == "$1" ]]; then
        resultado=$accion
    fi
done < reglas
echo "$resultado"
"#,
        reference_solution: r#"#!/usr/bin/env bash
resultado=DROP
while read -r accion puerto; do
    if [[ $puerto == '*' || $puerto == "$1" ]]; then
        resultado=$accion
        break
    fi
done < reglas
echo "$resultado"
"#,
        test_cases: &[
            case(
                "antes de la general",
                "printf 'ACCEPT 22\nREJECT *\nACCEPT 80\n' > reglas\n$ script.sh 22\n",
                "ACCEPT\n",
                true,
            ),
            case(
                "tapada",
                "printf 'ACCEPT 22\nREJECT *\nACCEPT 80\n' > reglas\n$ script.sh 80\n",
                "REJECT\n",
                false,
            ),
            case(
                "ninguna",
                "printf 'ACCEPT 22\nACCEPT 443\nACCEPT 443\n' > reglas\n$ script.sh 80\n",
                "DROP\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-escribibles",
        title: "Archivos que cualquiera modifica",
        difficulty: Difficulty::Easy,
        topic: "seguridad",
        level: 1,
        concepts: &["find -perm"],
        description_md: "Escribe, ordenados, los archivos del directorio recibido que **cualquier** usuario puede modificar.",
        examples: &[example(
            r#"mkdir -p d/s; touch d/a d/b d/s/c; chmod 666 d/a; chmod 777 d/s/c; chmod 664 d/b
$ script.sh d"#,
            "d/a\nd/s/c",
        )],
        constraints: &[],
        hints: &["`find … -type f -perm -002`: el 2 del final es la escritura de «otros»."],
        starter_code: r#"#!/usr/bin/env bash
find "$1" -type f | sort
"#,
        reference_solution: r#"#!/usr/bin/env bash
find "$1" -type f -perm -002 | sort
"#,
        test_cases: &[
            case(
                "dos",
                r#"mkdir -p d/s; touch d/a d/b d/s/c; chmod 666 d/a; chmod 777 d/s/c; chmod 664 d/b
$ script.sh d
"#,
                "d/a\nd/s/c\n",
                true,
            ),
            case(
                "con espacio",
                r#"mkdir d; touch "d/x y" d/z; chmod 646 "d/x y"
$ script.sh d
"#,
                "d/x y\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-integridad",
        title: "Detectar cambios",
        difficulty: Difficulty::Medium,
        topic: "seguridad",
        level: 2,
        concepts: &["sha256sum -c", "integridad"],
        description_md: "`sumas.txt` contiene los hashes de unos archivos. Escribe los nombres de los que han cambiado o ya no están, o `todo igual`.",
        examples: &[example(
            r#"echo 1 > a.txt; echo 2 > b.txt; echo 3 > c.txt; sha256sum *.txt > sumas.txt
echo x > a.txt; rm c.txt"#,
            "a.txt\nc.txt",
        )],
        constraints: &[],
        hints: &[
            "`sha256sum -c --quiet sumas.txt` solo muestra los que fallan, como `a.txt: FAILED`.",
            "Quédate con lo que hay antes de `: `, sin los errores.",
        ],
        starter_code: "#!/usr/bin/env bash\nsha256sum -c sumas.txt\n",
        reference_solution: r#"#!/usr/bin/env bash
malos=$(sha256sum -c --quiet sumas.txt 2> /dev/null | sed 's/: FAILED.*//')
echo "${malos:-todo igual}"
"#,
        test_cases: &[
            case(
                "cambiado y borrado",
                r#"echo 1 > a.txt; echo 2 > b.txt; echo 3 > c.txt; sha256sum *.txt > sumas.txt
echo x > a.txt; rm c.txt
"#,
                "a.txt\nc.txt\n",
                true,
            ),
            case(
                "igual",
                "echo 1 > a.txt; echo 2 > b.txt; echo 3 > c.txt; sha256sum *.txt > sumas.txt\n",
                "todo igual\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-secretos",
        title: "Secretos olvidados",
        difficulty: Difficulty::Easy,
        topic: "ciberseguridad",
        level: 1,
        concepts: &["grep -rnE"],
        description_md: "Antes de publicar un proyecto conviene buscar contraseñas. Escribe `archivo:línea` de cada línea del directorio recibido que contenga `password=`, `token=` o `secret=` seguido de algo, sin distinguir mayúsculas y en orden. No muestres el secreto.",
        examples: &[example(
            r#"mkdir -p p/src; printf 'a=1
PASSWORD=abc
' > p/.env; printf 'token=
' > p/vacio; echo 'x; api_token=99' > p/src/a.js
$ script.sh p"#,
            "p/.env:2\np/src/a.js:1",
        )],
        constraints: &[],
        hints: &[
            r#"`grep -rniE '(password|token|secret)=.+' "$1"`."#,
            "`cut -d: -f1,2` quita el contenido.",
        ],
        starter_code: r#"#!/usr/bin/env bash
grep -rn password "$1"
"#,
        reference_solution: r#"#!/usr/bin/env bash
grep -rniE '(password|token|secret)=.+' "$1" | cut -d: -f1,2 | sort
"#,
        test_cases: &[
            case(
                "dos",
                r#"mkdir -p p/src; printf 'a=1
PASSWORD=abc
' > p/.env; printf 'token=
' > p/vacio; echo 'x; api_token=99' > p/src/a.js
$ script.sh p
"#,
                "p/.env:2\np/src/a.js:1\n",
                true,
            ),
            case(
                "una",
                "mkdir p; echo 'Secret=s' > p/c.ini\n$ script.sh p\n",
                "p/c.ini:1\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-cabeceras-correo",
        title: "¿De quién es el correo?",
        difficulty: Difficulty::Medium,
        topic: "ciberseguridad",
        level: 2,
        concepts: &["phishing", "sed"],
        description_md: "Un correo sospechoso muestra un nombre y usa otro dominio. Recibe un archivo con una línea `From: Nombre <usuario@dominio>` y un dominio esperado. Escribe `coincide` o `sospechoso: DOMINIO`. `banco.com.malo.net` no es `banco.com`.",
        examples: &[example(
            r#"printf 'To: ana@casa.es
From: Tu Banco <aviso@banco.com.malo.net>

Pulsa aquí
' > correo.txt
$ script.sh correo.txt banco.com"#,
            "sospechoso: banco.com.malo.net",
        )],
        constraints: &[],
        hints: &[
            r#"`sed -n 's/^From:.*@\(.*\)>.*/\1/p'` extrae el dominio."#,
            "Compara el texto completo, no si lo contiene.",
        ],
        starter_code: r#"#!/usr/bin/env bash
if grep -q "$2" "$1"; then
    echo coincide
else
    echo sospechoso
fi
"#,
        reference_solution: r#"#!/usr/bin/env bash
dominio=$(sed -n 's/^From:.*@\(.*\)>.*/\1/p' "$1")
if [[ $dominio == "$2" ]]; then
    echo coincide
else
    echo "sospechoso: $dominio"
fi
"#,
        test_cases: &[
            case(
                "parecido",
                r#"printf 'To: ana@casa.es
From: Tu Banco <aviso@banco.com.malo.net>

Pulsa aquí
' > correo.txt
$ script.sh correo.txt banco.com
"#,
                "sospechoso: banco.com.malo.net\n",
                true,
            ),
            case(
                "bueno",
                r#"printf 'From: Tu Banco <aviso@banco.com>

Hola
' > correo.txt
$ script.sh correo.txt banco.com
"#,
                "coincide\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-sshd-revisar",
        title: "Revisar sshd_config",
        difficulty: Difficulty::Easy,
        topic: "hardening",
        level: 1,
        concepts: &["grep", "sshd_config"],
        description_md: "El archivo recibido es un `sshd_config`. Escribe `bien` si tiene las líneas `PermitRootLogin no` y `PasswordAuthentication no` sin comentar. Si no, escribe `falta AJUSTE` por cada una, en ese orden.",
        examples: &[example(
            r#"printf 'Port 22
#PermitRootLogin no
PasswordAuthentication no
' > sshd_config
$ script.sh sshd_config"#,
            "falta PermitRootLogin",
        )],
        constraints: &[],
        hints: &[
            r#"`grep -qx "PermitRootLogin no"` busca la línea completa, así que no cuenta las comentadas."#,
            "Recorre los dos ajustes con un `for`.",
        ],
        starter_code: r#"#!/usr/bin/env bash
bien=sí
for ajuste in PermitRootLogin PasswordAuthentication; do
    if ! grep -q "$ajuste" "$1"; then
        echo "falta $ajuste"
        bien=no
    fi
done
[[ $bien == no ]] || echo bien
"#,
        reference_solution: r#"#!/usr/bin/env bash
bien=sí
for ajuste in PermitRootLogin PasswordAuthentication; do
    if ! grep -qx "$ajuste no" "$1"; then
        echo "falta $ajuste"
        bien=no
    fi
done
[[ $bien == no ]] || echo bien
"#,
        test_cases: &[
            case(
                "comentada",
                r#"printf 'Port 22
#PermitRootLogin no
PasswordAuthentication no
' > sshd_config
$ script.sh sshd_config
"#,
                "falta PermitRootLogin\n",
                true,
            ),
            case(
                "bien",
                r#"printf 'PermitRootLogin no
PasswordAuthentication no
' > sshd_config
$ script.sh sshd_config
"#,
                "bien\n",
                false,
            ),
            case(
                "ninguna",
                r#"printf 'PermitRootLogin yes
PasswordAuthentication yes
' > sshd_config
$ script.sh sshd_config
"#,
                "falta PermitRootLogin\nfalta PasswordAuthentication\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-hardening-config",
        title: "Cambiar un ajuste con cuidado",
        difficulty: Difficulty::Hard,
        topic: "hardening",
        level: 3,
        concepts: &["sed", "idempotencia"],
        description_md: "Recibe un archivo, un ajuste y un valor. Si el ajuste existe, comentado o no, reemplaza la primera de esas líneas por `AJUSTE VALOR` y elimina las demás. Si no existe, añádelo al final. Repetirlo no debe cambiar nada más.",
        examples: &[example(
            r#"printf 'Port 22
#X11Forwarding yes
UsePAM yes
X11Forwarding yes
' > c
$ script.sh c X11Forwarding no
script.sh c X11Forwarding no; cat c"#,
            "Port 22\nX11Forwarding no\nUsePAM yes",
        )],
        constraints: &[],
        hints: &[
            r##"En `awk`, `$1 == a || $1 == "#" a` reconoce los dos casos."##,
            "Usa una variable para saber si ya lo has escrito y compruébala en `END`.",
            "`awk` no modifica el archivo: escribe en un temporal y usa `mv`.",
        ],
        starter_code: r#"#!/usr/bin/env bash
echo "$2 $3" >> "$1"
"#,
        reference_solution: r##"#!/usr/bin/env bash
awk -v a="$2" -v v="$3" '
    $1 == a || $1 == "#" a { if (!hecho) print a, v; hecho = 1; next }
    { print }
    END { if (!hecho) print a, v }' "$1" > "$1.nuevo" && mv "$1.nuevo" "$1"
"##,
        test_cases: &[
            case(
                "comentado y repetido",
                r#"printf 'Port 22
#X11Forwarding yes
UsePAM yes
X11Forwarding yes
' > c
$ script.sh c X11Forwarding no
script.sh c X11Forwarding no; cat c
"#,
                "Port 22\nX11Forwarding no\nUsePAM yes\n",
                true,
            ),
            case(
                "no existe",
                r#"printf 'Port 22
NoX11Forwarding x
' > c
$ script.sh c X11Forwarding no
script.sh c X11Forwarding no; cat c
"#,
                "Port 22\nNoX11Forwarding x\nX11Forwarding no\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-verificar-descarga",
        title: "Comprobar una descarga",
        difficulty: Difficulty::Easy,
        topic: "cifrado",
        level: 1,
        concepts: &["sha256sum"],
        description_md: "Recibe un archivo y el hash SHA-256 que publica la web. Escribe `correcto` o `no coincide`.",
        examples: &[example(
            r#"echo hola > programa.iso
echo hola > copia; suma=$(sha256sum < copia | cut -d' ' -f1); echo x >> programa.iso
$ script.sh programa.iso "$suma""#,
            "no coincide",
        )],
        constraints: &[],
        hints: &[
            r#"`sha256sum "$1" | cut -d' ' -f1` da solo el hash."#,
            r#"Compara con `[[ $hash == "$2" ]]`."#,
        ],
        starter_code: r#"#!/usr/bin/env bash
if [[ -n $2 ]]; then
    echo correcto
else
    echo "no coincide"
fi
"#,
        reference_solution: r#"#!/usr/bin/env bash
hash=$(sha256sum "$1" | cut -d' ' -f1)
if [[ $hash == "$2" ]]; then
    echo correcto
else
    echo "no coincide"
fi
"#,
        test_cases: &[
            case(
                "alterado",
                r#"echo hola > programa.iso
echo hola > copia; suma=$(sha256sum < copia | cut -d' ' -f1); echo x >> programa.iso
$ script.sh programa.iso "$suma"
"#,
                "no coincide\n",
                true,
            ),
            case(
                "correcto",
                r#"echo hola > programa.iso
suma=$(sha256sum < programa.iso | cut -d' ' -f1)
$ script.sh programa.iso "$suma"
"#,
                "correcto\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-contrasena",
        title: "Generar una contraseña",
        difficulty: Difficulty::Medium,
        topic: "cifrado",
        level: 2,
        concepts: &["/dev/urandom", "tr"],
        description_md: "Escribe una contraseña aleatoria con tantos caracteres como el argumento recibido, solo con letras sin tilde y dígitos.",
        examples: &[example(
            r#"$ a=$(script.sh 20); b=$(script.sh 20)
echo "longitud ${#a}"; [[ $a =~ ^[A-Za-z0-9]+$ ]] && echo "caracteres válidos"; [[ $a != "$b" ]] && echo distintas"#,
            "longitud 20\ncaracteres válidos\ndistintas",
        )],
        constraints: &["No uses `$RANDOM`: no es seguro para secretos."],
        hints: &[
            "`/dev/urandom` da bytes aleatorios sin fin.",
            r#"`LC_ALL=C tr -dc 'A-Za-z0-9' < /dev/urandom | head -c "$1"`, y después `echo`."#,
        ],
        starter_code: r#"#!/usr/bin/env bash
echo "1234"
"#,
        reference_solution: r#"#!/usr/bin/env bash
LC_ALL=C tr -dc 'A-Za-z0-9' < /dev/urandom 2> /dev/null | head -c "$1"
echo
"#,
        test_cases: &[
            case(
                "veinte",
                r#"$ a=$(script.sh 20); b=$(script.sh 20)
echo "longitud ${#a}"; [[ $a =~ ^[A-Za-z0-9]+$ ]] && echo "caracteres válidos"; [[ $a != "$b" ]] && echo distintas
"#,
                "longitud 20\ncaracteres válidos\ndistintas\n",
                true,
            ),
            case(
                "treinta y dos",
                r#"$ a=$(script.sh 32); b=$(script.sh 32)
echo "longitud ${#a}"; [[ $a =~ ^[A-Za-z0-9]+$ ]] && echo "caracteres válidos"; [[ $a != "$b" ]] && echo distintas
"#,
                "longitud 32\ncaracteres válidos\ndistintas\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-oomkilled",
        title: "¿Por qué terminó?",
        difficulty: Difficulty::Easy,
        topic: "contenedores",
        level: 1,
        concepts: &["128 + señal"],
        description_md: "Un código de salida mayor que 128 indica que una señal terminó el proceso: es 128 más su número. Recibe un código y escribe `bien` si es 0, `error N` hasta 128, o `señal NOMBRE` si es mayor, por ejemplo `señal KILL` para 137.",
        examples: &[example("$ script.sh 137", "señal KILL")],
        constraints: &[],
        hints: &[
            "`kill -l 9` escribe `KILL`.",
            "Dentro de `(( ))` puedes restar 128.",
        ],
        starter_code: r#"#!/usr/bin/env bash
if (( $1 == 0 )); then
    echo bien
else
    echo "error $1"
fi
"#,
        reference_solution: r#"#!/usr/bin/env bash
if (( $1 == 0 )); then
    echo bien
elif (( $1 <= 128 )); then
    echo "error $1"
else
    echo "señal $(kill -l $(( $1 - 128 )))"
fi
"#,
        test_cases: &[
            case("memoria agotada", "$ script.sh 137\n", "señal KILL\n", true),
            case("terminado", "$ script.sh 143\n", "señal TERM\n", false),
            case("error", "$ script.sh 2\n", "error 2\n", false),
            case("bien", "$ script.sh 0\n", "bien\n", false),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-cgroup",
        title: "Límite de memoria",
        difficulty: Difficulty::Medium,
        topic: "contenedores",
        level: 2,
        concepts: &["cgroups", "memory.max"],
        description_md: "En un *cgroup*, `memory.max` tiene el límite en bytes, o `max` si no hay, y `memory.current`, el uso. Recibe un directorio con esos archivos y escribe `sin límite` o el porcentaje usado, como `75%`, sin decimales.",
        examples: &[example(
            "mkdir g; echo 268435456 > g/memory.max; echo 201326592 > g/memory.current\n$ script.sh g",
            "75%",
        )],
        constraints: &[],
        hints: &[
            "`$(< archivo)` lee un archivo corto.",
            "Comprueba `max` antes de dividir.",
        ],
        starter_code: r#"#!/usr/bin/env bash
limite=$(< "$1/memory.max")
uso=$(< "$1/memory.current")
echo "$uso"
"#,
        reference_solution: r#"#!/usr/bin/env bash
limite=$(< "$1/memory.max")
uso=$(< "$1/memory.current")
if [[ $limite == max ]]; then
    echo "sin límite"
else
    echo "$(( uso * 100 / limite ))%"
fi
"#,
        test_cases: &[
            case(
                "tres cuartos",
                "mkdir g; echo 268435456 > g/memory.max; echo 201326592 > g/memory.current\n$ script.sh g\n",
                "75%\n",
                true,
            ),
            case(
                "sin límite",
                "mkdir g; echo max > g/memory.max; echo 5 > g/memory.current\n$ script.sh g\n",
                "sin límite\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-resumen-estados",
        title: "Peticiones por estado",
        difficulty: Difficulty::Easy,
        topic: "proyecto",
        level: 1,
        concepts: &["awk", "agrupar"],
        description_md: "La novena columna del registro recibido es el estado HTTP. Escribe `2xx N`, `4xx N`… agrupando por la primera cifra y en orden.",
        examples: &[example(
            r#"f() { echo "10.0.0.$1 - - [17/May/2024:10:0$1:00 +0000] \"GET /p$1 HTTP/1.1\" $2 100"; }
{ f 1 200; f 2 404; f 3 204; f 4 500; f 5 401; f 6 200; } > acceso.log
$ script.sh acceso.log"#,
            "2xx 3\n4xx 2\n5xx 1",
        )],
        constraints: &[],
        hints: &[r#"`substr($9, 1, 1) "xx"` da el grupo."#],
        starter_code: r#"#!/usr/bin/env bash
awk '{ print $9 }' "$1"
"#,
        reference_solution: r#"#!/usr/bin/env bash
awk '{ n[substr($9, 1, 1) "xx"]++ } END { for (g in n) print g, n[g] }' "$1" | sort
"#,
        test_cases: &[
            case(
                "tres grupos",
                r#"f() { echo "10.0.0.$1 - - [17/May/2024:10:0$1:00 +0000] \"GET /p$1 HTTP/1.1\" $2 100"; }
{ f 1 200; f 2 404; f 3 204; f 4 500; f 5 401; f 6 200; } > acceso.log
$ script.sh acceso.log
"#,
                "2xx 3\n4xx 2\n5xx 1\n",
                true,
            ),
            case(
                "uno",
                r#"f() { echo "10.0.0.$1 - - [17/May/2024:10:0$1:00 +0000] \"GET /p$1 HTTP/1.1\" $2 100"; }
{ f 1 301; f 2 302; } > acceso.log
$ script.sh acceso.log
"#,
                "3xx 2\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-informe-registro",
        title: "Un informe completo",
        difficulty: Difficulty::Hard,
        topic: "proyecto",
        level: 3,
        concepts: &["validar", "awk"],
        description_md: "Recibe un registro con el mismo formato (columna 1 la IP, 7 la ruta, 9 el estado y 10 los bytes). Escribe tres líneas: `peticiones: N`, `visitantes: N` (IP distintas) y `errores: P%`, con las respuestas de 400 o más, sin decimales. Si el archivo no se puede leer, escribe `no puedo leer ARCHIVO` en los errores y termina con 1. Si está vacío, escribe `sin datos`.",
        examples: &[example(
            r#"f() { echo "10.0.0.$1 - - [17/May/2024:10:00:00 +0000] \"GET /p HTTP/1.1\" $2 100"; }
{ f 1 200; f 2 404; f 1 500; } > a.log
$ script.sh a.log"#,
            "peticiones: 3\nvisitantes: 2\nerrores: 66%",
        )],
        constraints: &[],
        hints: &[
            "`if (!($1 in ip)) { ip[$1]; v++ }` cuenta las distintas.",
            "En `END`, comprueba `NR == 0` antes de dividir.",
        ],
        starter_code: r#"#!/usr/bin/env bash
set -euo pipefail
echo "peticiones: $(wc -l < "$1")"
"#,
        reference_solution: r#"#!/usr/bin/env bash
set -euo pipefail
if [[ ! -r $1 ]]; then
    echo "no puedo leer $1" >&2
    exit 1
fi
awk '
    { if (!($1 in ip)) { ip[$1]; v++ } }
    $9 >= 400 { e++ }
    END {
        if (NR == 0) { print "sin datos"; exit }
        print "peticiones: " NR
        print "visitantes: " v
        printf "errores: %d%%\n", e * 100 / NR
    }' "$1"
"#,
        test_cases: &[
            case(
                "normal",
                r#"f() { echo "10.0.0.$1 - - [17/May/2024:10:00:00 +0000] \"GET /p HTTP/1.1\" $2 100"; }
{ f 1 200; f 2 404; f 1 500; } > a.log
$ script.sh a.log
"#,
                "peticiones: 3\nvisitantes: 2\nerrores: 66%\n",
                true,
            ),
            case(
                "vacío",
                r#"f() { echo "10.0.0.$1 - - [17/May/2024:10:00:00 +0000] \"GET /p HTTP/1.1\" $2 100"; }
: > a.log
$ script.sh a.log
"#,
                "sin datos\n",
                false,
            ),
            case(
                "no existe",
                r#"f() { echo "10.0.0.$1 - - [17/May/2024:10:00:00 +0000] \"GET /p HTTP/1.1\" $2 100"; }
$ script.sh "mi log" 2>errores; echo "código $?"
cat errores
"#,
                "código 1\nno puedo leer mi log\n",
                false,
            ),
            case(
                "sin errores",
                r#"f() { echo "10.0.0.$1 - - [17/May/2024:10:00:00 +0000] \"GET /p HTTP/1.1\" $2 100"; }
f 1 200 > a.log
$ script.sh a.log
"#,
                "peticiones: 1\nvisitantes: 1\nerrores: 0%\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-copia-fecha",
        title: "Una copia con fecha",
        difficulty: Difficulty::Easy,
        topic: "proyecto",
        level: 1,
        concepts: &["tar", "variables"],
        description_md: "Recibe un directorio y una fecha, y crea `NOMBRE-FECHA.tar.gz`. Escribe el nombre del archivo creado.",
        examples: &[example(
            "mkdir docs; echo 1 > docs/a\n$ script.sh docs 20240517\ntar -tzf *.tar.gz | sort",
            "docs-20240517.tar.gz\ndocs/\ndocs/a",
        )],
        constraints: &[],
        hints: &[
            r#"`nombre=$(basename "$1")`."#,
            "El nombre del archivo, entre comillas: puede tener espacios.",
        ],
        starter_code: r#"#!/usr/bin/env bash
nombre=$(basename "$1")
archivo="$nombre.tar.gz"
echo "$archivo"
"#,
        reference_solution: r#"#!/usr/bin/env bash
nombre=$(basename "$1")
archivo="$nombre-$2.tar.gz"
tar -czf "$archivo" -C "$(dirname "$1")" "$nombre"
echo "$archivo"
"#,
        test_cases: &[
            case(
                "docs",
                "mkdir docs; echo 1 > docs/a\n$ script.sh docs 20240517\ntar -tzf *.tar.gz | sort\n",
                "docs-20240517.tar.gz\ndocs/\ndocs/a\n",
                true,
            ),
            case(
                "con espacio",
                r#"mkdir -p "s/mis docs"; echo 1 > "s/mis docs/a"
$ script.sh "s/mis docs" 20250101
tar -tzf *.tar.gz | sort
"#,
                "mis docs-20250101.tar.gz\nmis docs/\nmis docs/a\n",
                false,
            ),
        ],
    },
    ExerciseSeed {
        path_slug: PRACTICE,
        lesson_slug: None,
        slug: "linux-copia-incremental",
        title: "Copiar solo lo nuevo",
        difficulty: Difficulty::Hard,
        topic: "proyecto",
        level: 3,
        concepts: &["find -newer", "cp --parents"],
        description_md: "Copia al destino solo los archivos del origen modificados después de la última copia, que marca la fecha del archivo `ultima`. Conserva los subdirectorios y actualiza `ultima` al terminar. Si `ultima` no existe, copia todo. Recibe el origen y el destino.",
        examples: &[example(
            r#"mkdir -p src/sub; echo 1 > src/viejo; echo 2 > src/nuevo; echo 3 > "src/sub/nuevo 2"; touch -d '2024-01-01' src/viejo
touch -d '2024-03-01' ultima
$ script.sh src dst
find dst -type f | sort; [[ ultima -nt src/nuevo ]] && echo "marca al día""#,
            "dst/nuevo\ndst/sub/nuevo 2\nmarca al día",
        )],
        constraints: &[],
        hints: &[
            "`find . -type f -newer ultima` da los más recientes.",
            "Entra en el origen con `cd` en un subshell y guarda antes las rutas absolutas del destino y de `ultima`.",
            "`cp --parents` recrea los subdirectorios.",
        ],
        starter_code: r#"#!/usr/bin/env bash
set -euo pipefail
marca=$PWD/ultima
mkdir -p "$2"
destino=$(realpath "$2")
cp -r "$1"/. "$destino"
touch "$marca"
"#,
        reference_solution: r#"#!/usr/bin/env bash
set -euo pipefail
marca=$PWD/ultima
mkdir -p "$2"
destino=$(realpath "$2")
filtro=()
if [[ -e $marca ]]; then
    filtro=(-newer "$marca")
fi
(cd "$1" && find . -type f ${filtro[@]+"${filtro[@]}"} -exec cp --parents -t "$destino" {} +)
touch "$marca"
"#,
        test_cases: &[
            case(
                "con marca",
                r#"mkdir -p src/sub; echo 1 > src/viejo; echo 2 > src/nuevo; echo 3 > "src/sub/nuevo 2"; touch -d '2024-01-01' src/viejo
touch -d '2024-03-01' ultima
$ script.sh src dst
find dst -type f | sort; [[ ultima -nt src/nuevo ]] && echo "marca al día"
"#,
                "dst/nuevo\ndst/sub/nuevo 2\nmarca al día\n",
                true,
            ),
            case(
                "primera vez",
                r#"mkdir -p src/sub; echo 1 > src/viejo; echo 2 > src/nuevo; echo 3 > "src/sub/nuevo 2"; touch -d '2024-01-01' src/viejo
touch -d '2024-03-01' src/nuevo
$ script.sh src dst
find dst -type f | sort; [[ ultima -nt src/nuevo ]] && echo "marca al día"
"#,
                "dst/nuevo\ndst/sub/nuevo 2\ndst/viejo\nmarca al día\n",
                false,
            ),
        ],
    },
];
