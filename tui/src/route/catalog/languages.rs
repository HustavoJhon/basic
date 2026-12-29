//! Rutas del resto de lenguajes de programación.

use crate::route::Stage::{Advanced, Basic, Fundamentals, Intermediate, Projects};
use crate::route::{ModuleSpec, lesson, module};

pub const CSHARP: &[ModuleSpec] = &[
    module(
        "fundamentos",
        "Fundamentos",
        Fundamentals,
        &[lesson(
            "primer-programa",
            "Tu primer programa",
            "Qué compone un proyecto de consola y dónde empieza a ejecutarse.",
            &["SDK", "proyecto", "punto de entrada"],
            &["primer programa", "introduccion"],
        )
        .lab("primer-programa")],
    ),
    module(
        "variables",
        "Variables y tipos de datos",
        Fundamentals,
        &[lesson(
            "variables",
            "Variables, tipos y conversiones",
            "Declarar valores, convertir texto en números y leer la entrada.",
            &["var", "int.Parse", "stdin"],
            &["variables y tipos", "variables", "tipos"],
        )
        .lab("variables-y-tipos")
        .practice(&["suma-dos-numeros", "saludo-nombre"])],
    ),
    module(
        "control",
        "Control de flujo",
        Basic,
        &[lesson(
            "control-de-flujo",
            "Condiciones y bucles",
            "Decidir y repetir con if, switch, for y foreach.",
            &["if", "switch", "foreach"],
            &["control de flujo", "condicionales", "bucles"],
        )
        .lab("control-de-flujo")
        .practice(&["numero-par"])],
    ),
    module(
        "metodos",
        "Métodos y colecciones",
        Basic,
        &[lesson(
            "metodos",
            "Métodos y colecciones",
            "Reutilizar código y trabajar con listas y diccionarios.",
            &["método", "List", "Dictionary"],
            &["metodos y colecciones", "metodos", "colecciones"],
        )
        .lab("metodos-y-colecciones")
        .practice(&["maximo-tres", "invertir-cadena"])],
    ),
    module(
        "pruebas",
        "Entradas y pruebas",
        Basic,
        &[lesson(
            "entradas",
            "Entradas y pruebas automáticas",
            "Escribir programas que otro programa pueda comprobar.",
            &["casos de prueba", "salida exacta"],
            &["pruebas automaticas", "entradas"],
        )
        .lab("entradas-y-pruebas")
        .practice(&["frecuencias-palabras"])],
    ),
    module(
        "poo",
        "Programación orientada a objetos",
        Intermediate,
        &[
            lesson(
                "clases",
                "Clases, propiedades y records",
                "Modelar datos y comportamiento.",
                &["class", "propiedades", "record"],
                &["clases", "poo"],
            ),
            lesson(
                "interfaces",
                "Herencia e interfaces",
                "Contratos y especialización.",
                &["interface", "override", "abstract"],
                &["interfaces", "herencia"],
            ),
        ],
    ),
    module(
        "errores",
        "Excepciones",
        Intermediate,
        &[lesson(
            "excepciones",
            "Excepciones",
            "Señalar y tratar los fallos.",
            &["try", "throw", "using"],
            &["excepciones"],
        )],
    ),
    module(
        "linq",
        "LINQ",
        Intermediate,
        &[lesson(
            "linq",
            "Consultas con LINQ",
            "Filtrar, agrupar y ordenar colecciones.",
            &["Where", "Select", "GroupBy"],
            &["linq"],
        )],
    ),
    module(
        "async",
        "Asincronía",
        Advanced,
        &[lesson(
            "async",
            "async, await y Task",
            "Esperar sin bloquear.",
            &["Task", "await", "CancellationToken"],
            &["async await", "asincronia"],
        )],
    ),
    module(
        "proyectos",
        "Proyectos integradores",
        Projects,
        &[lesson(
            "api",
            "Una API con ASP.NET",
            "Servicio web con validación y persistencia.",
            &["controlador", "inyección de dependencias"],
            &["aspnet", "api"],
        )],
    ),
];

pub const PHP: &[ModuleSpec] = &[
    module(
        "fundamentos",
        "Fundamentos",
        Fundamentals,
        &[
            lesson(
                "fundamentos",
                "PHP y cómo se ejecuta",
                "Qué es PHP y cómo probarlo en la terminal y en el navegador.",
                &["servidor", "CLI", "<?php"],
                &["fundamentos"],
            ),
            lesson(
                "variables",
                "Variables y tipos",
                "El signo $, los tipos y la interpolación de texto.",
                &["$variable", "tipos", "interpolación"],
                &["variables"],
            )
            .within("fundamentos", "variables y tipos"),
            lesson(
                "comparar",
                "Comparar valores",
                "Diferencias entre == y ===.",
                &["===", "conversión implícita"],
                &["comparar", "operadores"],
            )
            .within("fundamentos", "comparar"),
        ],
    ),
    module(
        "control",
        "Control de flujo",
        Basic,
        &[
            lesson(
                "condicionales",
                "Condicionales",
                "if, match y valores por defecto.",
                &["if", "match", "??"],
                &["condicionales"],
            )
            .within("fundamentos", "condicionales"),
            lesson(
                "arreglos",
                "Arreglos",
                "Listas y arreglos asociativos con foreach.",
                &["array", "clave", "foreach"],
                &["arreglos", "arrays"],
            )
            .within("fundamentos", "arreglos"),
            lesson(
                "funciones",
                "Funciones",
                "Parámetros con tipo y valores de retorno.",
                &["function", "tipos", "return"],
                &["funciones"],
            )
            .within("fundamentos", "funciones"),
        ],
    ),
    module(
        "web",
        "PHP en la web",
        Intermediate,
        &[
            lesson(
                "formularios",
                "Recibir un formulario",
                "Leer, validar y escapar lo que envía el usuario.",
                &["$_POST", "validación", "htmlspecialchars"],
                &["web y datos", "formularios"],
            ),
            lesson(
                "pdo",
                "Base de datos con PDO",
                "Conectar y consultar con sentencias preparadas.",
                &["PDO", "prepare", "inyección SQL"],
                &["pdo", "base de datos"],
            )
            .within("formularios", "pdo"),
            lesson(
                "crud",
                "CRUD",
                "Crear, leer, actualizar y borrar registros.",
                &["insert", "update", "delete"],
                &["crud"],
            )
            .within("formularios", "crud"),
            lesson(
                "sesiones",
                "Contraseñas y sesión",
                "Guardar el hash y recordar al usuario.",
                &["password_hash", "$_SESSION"],
                &["sesiones", "encriptacion contrasenas"],
            )
            .within("formularios", "sesion"),
        ],
    ),
    module(
        "poo",
        "Clases y errores",
        Intermediate,
        &[
            lesson(
                "clases",
                "Clases",
                "Propiedades, constructor y visibilidad.",
                &["class", "private", "constructor"],
                &["clases", "poo"],
            )
            .within("fundamentos", "clases"),
            lesson(
                "errores",
                "Errores y excepciones",
                "Capturar fallos y registrar lo ocurrido.",
                &["try", "catch", "Throwable"],
                &["errores"],
            )
            .within("fundamentos", "errores"),
            lesson(
                "composer",
                "Composer",
                "Dependencias y carga automática.",
                &["composer.json", "autoload"],
                &["composer"],
            )
            .within("fundamentos", "composer"),
        ],
    ),
    module(
        "seguridad",
        "Seguridad y transacciones",
        Advanced,
        &[
            lesson(
                "seguridad",
                "Los fallos de seguridad más típicos",
                "Inyección SQL, XSS y CSRF.",
                &["XSS", "CSRF", "inyección"],
                &["seguridad"],
            )
            .within("formularios", "seguridad"),
            lesson(
                "transacciones",
                "Transacciones",
                "Varias operaciones que se cumplen todas o ninguna.",
                &["beginTransaction", "commit", "rollBack"],
                &["transacciones"],
            )
            .within("formularios", "transacciones"),
        ],
    ),
    module(
        "proyectos",
        "Proyectos integradores",
        Projects,
        &[
            lesson(
                "tienda-mvc",
                "Tienda con MVC, login y carrito",
                "Un proyecto completo: rutas, controladores, modelos y base de datos.",
                &["MVC", "sesión", "carrito"],
                &["template zay shop", "task"],
            ),
            lesson(
                "tienda-codigo",
                "El código del proyecto por dentro",
                "Informes técnicos y guías del proyecto de la tienda.",
                &["controlador", "modelo", "vista"],
                &[
                    "code explanations",
                    "implementation summary",
                    "guia comandos db docker",
                    "verificar compra simple",
                ],
            ),
        ],
    ),
];

pub const PYTHON: &[ModuleSpec] = &[
    module(
        "fundamentos",
        "Fundamentos",
        Fundamentals,
        &[
            lesson(
                "primeros-pasos",
                "Primeros pasos",
                "Intérprete, scripts y entornos virtuales.",
                &["intérprete", "venv", "indentación"],
                &["introduccion", "primeros pasos"],
            )
            .practice(&["py-saludo"]),
            lesson(
                "variables",
                "Variables y tipos",
                "Números, texto, booleanos y conversiones.",
                &["int", "str", "bool"],
                &["variables"],
            )
            .practice(&["py-media-con-decimales", "py-iniciales", "py-palindromo"]),
        ],
    ),
    module(
        "control",
        "Control de flujo",
        Basic,
        &[
            lesson(
                "condicionales",
                "Condicionales y bucles",
                "if, for, while y range.",
                &["if", "for", "range"],
                &["condicionales", "bucles"],
            )
            .practice(&[
                "py-calificacion",
                "py-tabla-de-multiplicar",
                "py-piedra-papel-tijera",
                "py-busqueda-binaria",
            ]),
            lesson(
                "funciones",
                "Funciones",
                "Argumentos, valores por defecto y retorno.",
                &["def", "return", "*args"],
                &["funciones"],
            )
            .practice(&[
                "py-valor-por-defecto",
                "py-extremos",
                "py-suma-de-cifras",
                "py-ordenar-productos",
            ]),
            lesson(
                "colecciones",
                "Listas, diccionarios y conjuntos",
                "Elegir la colección adecuada y recorrerla.",
                &["list", "dict", "comprehension"],
                &["listas", "colecciones"],
            )
            .practice(&[
                "py-sin-repetidos",
                "py-en-comun",
                "py-pares-al-cuadrado",
                "py-contar-palabras",
                "py-agrupar-por-inicial",
            ]),
        ],
    ),
    module(
        "estructura",
        "Módulos, errores y clases",
        Intermediate,
        &[
            lesson(
                "modulos",
                "Módulos y paquetes",
                "Organizar el código e instalar dependencias.",
                &["import", "pip"],
                &["modulos"],
            )
            .practice(&[
                "py-hipotenusa",
                "py-sumar-numeros-del-texto",
                "py-dias-entre-fechas",
            ]),
            lesson(
                "errores",
                "Excepciones y archivos",
                "Tratar fallos y cerrar recursos.",
                &["try", "with"],
                &["excepciones"],
            )
            .practice(&[
                "py-division-segura",
                "py-sumar-validos",
                "py-excepcion-propia",
                "py-leer-csv",
            ]),
            lesson(
                "clases",
                "Clases",
                "Modelar datos con comportamiento.",
                &["class", "__init__", "dataclass"],
                &["clases", "poo"],
            )
            .practice(&[
                "py-rectangulo",
                "py-cuenta-bancaria",
                "py-figuras",
                "py-biblioteca",
            ]),
        ],
    ),
    module(
        "avanzado",
        "Conceptos avanzados",
        Advanced,
        &[
            lesson(
                "generadores",
                "Generadores y decoradores",
                "Secuencias perezosas y funciones que envuelven a otras.",
                &["yield", "decorador"],
                &["generadores", "decoradores"],
            )
            .practice(&["py-cuenta-atras", "py-lotes", "py-decorador-contador"]),
            lesson(
                "asyncio",
                "Concurrencia con asyncio",
                "Muchas esperas a la vez en un solo hilo.",
                &["async", "await"],
                &["asyncio"],
            )
            .practice(&[
                "py-primera-corrutina",
                "py-todas-a-la-vez",
                "py-limite-de-tiempo",
            ]),
        ],
    ),
    module(
        "proyectos",
        "Proyectos integradores",
        Projects,
        &[lesson(
            "flask-kubernetes",
            "Flask en Azure Kubernetes",
            "Empaquetar una aplicación web y desplegarla en un clúster.",
            &["Flask", "contenedor", "Kubernetes"],
            &["flask azure kubernetes", "flask"],
        )],
    ),
];

pub const CPP: &[ModuleSpec] = &[
    module(
        "fundamentos",
        "Fundamentos",
        Fundamentals,
        &[
            lesson(
                "introduccion",
                "Qué es C++ y sus herramientas",
                "Características, compilador y estructura de un programa.",
                &["compilador", "main", "#include"],
                &["codigofacilito", "introduccion"],
            ),
            lesson(
                "variables",
                "Variables y tipos",
                "Tipos básicos, inicialización y constantes.",
                &["int", "auto", "const"],
                &["variables"],
            ),
        ],
    ),
    module(
        "control",
        "Control de flujo",
        Basic,
        &[
            lesson(
                "control",
                "Condicionales y bucles",
                "Decidir y repetir.",
                &["if", "for", "while"],
                &["condicionales", "bucles"],
            ),
            lesson(
                "funciones",
                "Funciones",
                "Paso por valor y por referencia.",
                &["referencia &", "sobrecarga"],
                &["funciones"],
            ),
            lesson(
                "vectores",
                "Arrays, vector y string",
                "Colecciones de la biblioteca estándar.",
                &["std::vector", "std::string"],
                &["vectores", "arrays"],
            ),
        ],
    ),
    module(
        "memoria",
        "Memoria y objetos",
        Intermediate,
        &[
            lesson(
                "punteros",
                "Punteros y memoria",
                "Direcciones, montón y pila.",
                &["puntero", "new", "delete"],
                &["punteros"],
            ),
            lesson(
                "clases",
                "Clases y RAII",
                "Recursos ligados a la vida de un objeto.",
                &["constructor", "destructor", "RAII"],
                &["clases"],
            ),
        ],
    ),
    module(
        "avanzado",
        "Conceptos avanzados",
        Advanced,
        &[
            lesson(
                "smart-pointers",
                "Punteros inteligentes y movimiento",
                "Propiedad explícita sin delete.",
                &["unique_ptr", "shared_ptr", "std::move"],
                &["punteros inteligentes"],
            ),
            lesson(
                "plantillas",
                "Plantillas y STL",
                "Código genérico y algoritmos estándar.",
                &["template", "algorithm"],
                &["plantillas", "templates"],
            ),
        ],
    ),
];

pub const RUST: &[ModuleSpec] = &[
    module(
        "fundamentos",
        "Fundamentos",
        Fundamentals,
        &[
            lesson(
                "cargo",
                "Cargo y el primer programa",
                "Crear, compilar y ejecutar un proyecto.",
                &["cargo", "crate", "main"],
                &["cargo", "primeros pasos", "introduccion"],
            )
            .practice(&["rs-saludo", "rs-formato"]),
            lesson(
                "variables",
                "Variables, mutabilidad y tipos",
                "let, mut y los tipos escalares.",
                &["let", "mut", "inferencia"],
                &["variables"],
            )
            .practice(&["rs-fahrenheit", "rs-suma-segura"]),
            lesson(
                "control",
                "Control de flujo y funciones",
                "if como expresión, bucles y retorno.",
                &["if", "loop", "fn"],
                &["control de flujo", "funciones"],
            )
            .practice(&["rs-fizzbuzz", "rs-primos"]),
        ],
    ),
    module(
        "ownership",
        "Ownership",
        Basic,
        &[
            lesson(
                "ownership",
                "Ownership",
                "Cada valor tiene un dueño y se libera con él.",
                &["dueño", "move", "drop"],
                &["ownership"],
            )
            .practice(&["rs-valor-movido", "rs-orden-de-cierre"]),
            lesson(
                "borrowing",
                "Préstamos y slices",
                "Usar un valor sin quedárselo.",
                &["&", "&mut", "slice"],
                &["borrowing", "prestamos"],
            )
            .practice(&["rs-duplicar", "rs-palabra-larga"]),
        ],
    ),
    module(
        "tipos",
        "Modelar datos",
        Basic,
        &[
            lesson(
                "structs",
                "Structs y métodos",
                "Agrupar datos y darles comportamiento.",
                &["struct", "impl"],
                &["structs"],
            )
            .practice(&["rs-rectangulo", "rs-cuenta"]),
            lesson(
                "enums",
                "Enums y pattern matching",
                "Estados imposibles que no compilan.",
                &["enum", "match", "Option"],
                &["enums", "pattern matching"],
            )
            .practice(&["rs-semaforo", "rs-dominio", "rs-ordenes"]),
        ],
    ),
    module(
        "errores",
        "Errores y colecciones",
        Intermediate,
        &[
            lesson(
                "errores",
                "Result y el operador ?",
                "Errores como valores.",
                &["Result", "?", "panic"],
                &["errores"],
            )
            .practice(&["rs-sumar-textos", "rs-error-propio"]),
            lesson(
                "colecciones",
                "Vec, String y HashMap",
                "Colecciones de la biblioteca estándar.",
                &["Vec", "String", "HashMap"],
                &["colecciones"],
            )
            .practice(&["rs-pares-al-cuadrado", "rs-contar-palabras"]),
            lesson(
                "traits",
                "Traits y genéricos",
                "Comportamiento compartido con tipos distintos.",
                &["trait", "genérico", "dyn"],
                &["traits"],
            )
            .practice(&["rs-display", "rs-figuras", "rs-mayor-generico"]),
        ],
    ),
    module(
        "avanzado",
        "Conceptos avanzados",
        Advanced,
        &[
            lesson(
                "lifetimes",
                "Lifetimes",
                "Cuánto vive una referencia.",
                &["'a", "elisión"],
                &["lifetimes"],
            )
            .practice(&["rs-mas-largo", "rs-analizador"]),
            lesson(
                "concurrencia",
                "Concurrencia y async",
                "Hilos, canales y futuros.",
                &["Send", "Arc", "async"],
                &["concurrencia", "async"],
            )
            .practice(&["rs-dos-hilos", "rs-canal", "rs-contador-compartido"]),
        ],
    ),
];

pub const TYPESCRIPT: &[ModuleSpec] = &[
    module(
        "fundamentos",
        "Fundamentos",
        Fundamentals,
        &[
            lesson(
                "introduccion",
                "Qué aporta TypeScript",
                "Compilar, comprobar y configurar un proyecto.",
                &["tsc", "tsconfig", "strict"],
                &["introduccion", "primeros pasos"],
            )
            .practice(&["ts-saludo", "ts-area"]),
            lesson(
                "tipos",
                "Tipos básicos e inferencia",
                "Anotar solo lo necesario.",
                &["string", "number", "inferencia"],
                &["tipos"],
            )
            .practice(&["ts-apodo", "ts-describir"]),
            lesson(
                "arreglos",
                "Arreglos, tuplas y literales",
                "Colecciones y listas cerradas de opciones.",
                &["readonly", "tupla", "as const"],
                &["arreglos", "tuplas"],
            )
            .practice(&["ts-aprobadas", "ts-tallas"]),
        ],
    ),
    module(
        "modelar",
        "Modelar datos",
        Basic,
        &[
            lesson(
                "interfaces",
                "Interfaces y type",
                "Describir la forma de un objeto.",
                &["interface", "type", "opcional"],
                &["interfaces"],
            )
            .practice(&["ts-ficha", "ts-carrito"]),
            lesson(
                "uniones",
                "Uniones y narrowing",
                "Valores que pueden ser de varios tipos.",
                &["unión", "typeof", "discriminante"],
                &["uniones"],
            )
            .practice(&["ts-identificador", "ts-figuras"]),
            lesson(
                "funciones",
                "Tipar funciones",
                "Parámetros, retorno y sobrecargas.",
                &["parámetros", "void"],
                &["funciones"],
            )
            .practice(&["ts-precio-final", "ts-operaciones"]),
        ],
    ),
    module(
        "genericos",
        "Reutilizar código",
        Intermediate,
        &[
            lesson(
                "clases",
                "Clases",
                "Visibilidad, contratos y herencia.",
                &["class", "implements", "#campo"],
                &["clases", "poo"],
            )
            .practice(&["ts-contador", "ts-almacen"]),
            lesson(
                "genericos",
                "Genéricos y utilidades",
                "Tipos que dependen de otros tipos.",
                &["<T>", "Partial", "Pick"],
                &["genericos"],
            )
            .practice(&["ts-ultimo", "ts-agrupar"]),
            lesson(
                "modulos",
                "Módulos y configuración",
                "Repartir el código y ajustar tsconfig.",
                &["import type", "@types", "tsconfig"],
                &["modulos"],
            )
            .practice(&["ts-import-type", "ts-configuracion"]),
        ],
    ),
    module(
        "robustez",
        "Errores y asincronía",
        Intermediate,
        &[
            lesson(
                "errores",
                "Errores y validación",
                "Tratar fallos y comprobar los datos externos.",
                &["unknown", "Result", "validar"],
                &["errores"],
            )
            .practice(&["ts-json-seguro", "ts-validar-usuario", "ts-result"]),
            lesson(
                "asincronia",
                "Asincronía",
                "Promesas con tipo y varias esperas a la vez.",
                &["Promise<T>", "await", "Promise.all"],
                &["asincronia"],
            )
            .practice(&["ts-esperar", "ts-a-la-vez", "ts-algunas-fallan"]),
        ],
    ),
    module(
        "avanzado",
        "Conceptos avanzados",
        Advanced,
        &[lesson(
            "tipos-avanzados",
            "Tipos condicionales y mapeados",
            "Calcular tipos a partir de otros.",
            &["infer", "keyof", "satisfies"],
            &["tipos avanzados"],
        )
        .practice(&["ts-traducir", "ts-errores-formulario"])],
    ),
];

pub const JAVA: &[ModuleSpec] = &[
    module(
        "fundamentos",
        "Fundamentos",
        Fundamentals,
        &[
            lesson(
                "jvm",
                "La JVM y el primer programa",
                "Compilar, ejecutar y estructura de una clase.",
                &["JDK", "JVM", "main"],
                &["introduccion", "jvm", "primeros pasos"],
            )
            .practice(&["java-saludo", "java-forma-clasica"]),
            lesson(
                "variables",
                "Variables y tipos",
                "Primitivos, objetos y texto.",
                &["int", "String", "final"],
                &["variables"],
            )
            .practice(&["java-media", "java-minutos", "java-factura"]),
        ],
    ),
    module(
        "control",
        "Control de flujo",
        Basic,
        &[
            lesson(
                "control",
                "Condicionales y bucles",
                "Decidir y repetir.",
                &["if", "switch", "for"],
                &["condicionales", "bucles"],
            )
            .practice(&[
                "java-calificacion",
                "java-dias-del-mes",
                "java-suma-de-cifras",
            ]),
            lesson(
                "metodos",
                "Métodos",
                "Parámetros, sobrecarga y recursividad.",
                &["return", "sobrecarga", "recursividad"],
                &["metodos"],
            )
            .practice(&["java-es-par", "java-sobrecarga", "java-mcd"]),
            lesson(
                "arreglos",
                "Arreglos y texto",
                "Datos de tamaño fijo y manejo de cadenas.",
                &["int[]", "String", "StringBuilder"],
                &["arreglos", "arrays"],
            )
            .practice(&["java-mayor", "java-capitalizar"]),
        ],
    ),
    module(
        "poo",
        "Orientación a objetos",
        Intermediate,
        &[
            lesson(
                "clases",
                "Clases y objetos",
                "Constructores, encapsulación y static.",
                &["class", "private", "static"],
                &["clases", "poo"],
            )
            .practice(&["java-rectangulo", "java-cuenta"]),
            lesson(
                "interfaces",
                "Herencia e interfaces",
                "Modelar con contratos.",
                &["interface", "extends", "abstract"],
                &["interfaces", "herencia"],
            )
            .practice(&["java-animales", "java-sueldos"]),
            lesson(
                "records",
                "Records y enums",
                "Datos que no cambian y opciones cerradas.",
                &["record", "enum", "sealed"],
                &["records", "enums"],
            )
            .practice(&["java-punto", "java-prioridad", "java-pagos"]),
        ],
    ),
    module(
        "datos",
        "Colecciones y errores",
        Intermediate,
        &[
            lesson(
                "colecciones",
                "Colecciones y genéricos",
                "List, Map y Set con tipos seguros.",
                &["List", "Map", "genérico"],
                &["colecciones"],
            )
            .practice(&["java-sin-repetidos", "java-agrupar", "java-pila"]),
            lesson(
                "excepciones",
                "Excepciones y archivos",
                "Comprobadas y no comprobadas, y cerrar recursos.",
                &["try", "throws", "Files"],
                &["excepciones"],
            )
            .practice(&["java-entero-seguro", "java-stock", "java-csv"]),
        ],
    ),
    module(
        "avanzado",
        "Conceptos avanzados",
        Advanced,
        &[
            lesson(
                "streams",
                "Streams y lambdas",
                "Procesar colecciones de forma declarativa.",
                &["stream", "lambda", "Optional"],
                &["streams", "lambdas"],
            )
            .practice(&["java-palabras-largas", "java-ventas", "java-optional"]),
            lesson(
                "concurrencia",
                "Concurrencia",
                "Hilos, ejecutores e hilos virtuales.",
                &["Thread", "ExecutorService"],
                &["concurrencia"],
            )
            .practice(&["java-dos-tareas", "java-visitas"]),
        ],
    ),
];
