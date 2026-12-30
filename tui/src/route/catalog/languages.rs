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
        &[
            lesson(
                "variables",
                "Variables, tipos y conversiones",
                "Declarar valores, convertir texto en números y leer la entrada.",
                &["var", "int.Parse", "stdin"],
                &["variables y tipos", "variables", "tipos"],
            )
            .lab("variables-y-tipos")
            .practice(&["suma-dos-numeros", "saludo-nombre"]),
            lesson(
                "texto",
                "Texto",
                "Buscar, separar, dar formato y comparar.",
                &["string", "interpolación", "cultura"],
                &["development/csharp/texto.md"],
            ),
            lesson(
                "nulos",
                "Nulos",
                "Tratar lo que puede faltar antes de que falle.",
                &["?", "??", "required"],
                &["development/csharp/nulos.md"],
            ),
        ],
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
            &[
                "development/csharp/control_de_flujo.md",
                "control de flujo",
                "condicionales",
                "bucles",
            ],
        )
        .lab("control-de-flujo")
        .practice(&["numero-par"])],
    ),
    module(
        "metodos",
        "Métodos y colecciones",
        Basic,
        &[
            lesson(
                "metodos",
                "Métodos y colecciones",
                "Reutilizar código y trabajar con listas y diccionarios.",
                &["método", "List", "Dictionary"],
                &["metodos y colecciones", "metodos", "colecciones"],
            )
            .lab("metodos-y-colecciones")
            .practice(&["maximo-tres", "invertir-cadena"]),
            lesson(
                "colecciones",
                "Elegir la colección adecuada",
                "Conjuntos, diccionarios, colas y pilas.",
                &["HashSet", "Dictionary", "Queue"],
                &["development/csharp/colecciones.md"],
            ),
        ],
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
        "abstraccion",
        "Genéricos, patrones y eventos",
        Intermediate,
        &[
            lesson(
                "genericos",
                "Genéricos",
                "El mismo código para muchos tipos.",
                &["T", "where", "INumber"],
                &["development/csharp/genericos.md"],
            ),
            lesson(
                "patrones",
                "Reconocimiento de patrones",
                "Preguntar por la forma de un valor.",
                &["switch", "is", "record"],
                &["development/csharp/patrones.md"],
            ),
            lesson(
                "delegados",
                "Delegados, lambdas y eventos",
                "Pasar comportamiento y avisar a otros.",
                &["Func", "lambda", "event"],
                &["development/csharp/delegados_eventos.md"],
            ),
        ],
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
        "archivos",
        "Archivos y JSON",
        Intermediate,
        &[lesson(
            "archivos-json",
            "Archivos y JSON",
            "Guardar datos y volver a leerlos sin sorpresas.",
            &["File", "Path", "JsonSerializer"],
            &["development/csharp/archivos_json.md"],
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
        "calidad",
        "Pruebas y bases de datos",
        Advanced,
        &[
            lesson(
                "xunit",
                "Pruebas con xUnit",
                "Comprobar las reglas de forma automática.",
                &["Fact", "Theory", "doble"],
                &["development/csharp/pruebas_xunit.md"],
            ),
            lesson(
                "entity-framework",
                "Entity Framework Core",
                "De clases a tablas y de LINQ a SQL.",
                &["DbContext", "migración", "N+1"],
                &["development/csharp/entity_framework.md"],
            ),
        ],
    ),
    module(
        "proyectos",
        "Proyectos integradores",
        Projects,
        &[
            lesson(
                "gastos",
                "Control de gastos en la terminal",
                "Un programa completo que guarda y resume.",
                &["record", "LINQ", "JSON"],
                &["development/csharp/proyecto_gastos.md"],
            ),
            lesson(
                "api",
                "Una API con ASP.NET",
                "Servicio web con validación y persistencia.",
                &["controlador", "inyección de dependencias"],
                &["aspnet", "api"],
            ),
        ],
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
        "datos",
        "Trabajar con datos",
        Basic,
        &[
            lesson(
                "textos",
                "Trabajar con texto",
                "Letras y bytes, buscar, separar y dar formato.",
                &["mb_strlen", "sprintf", "preg_match"],
                &["development/php/textos.md"],
            ),
            lesson(
                "transformar-arreglos",
                "Transformar arreglos",
                "Filtrar, ordenar y agrupar datos.",
                &["array_map", "usort", "array_column"],
                &["development/php/arreglos.md"],
            ),
            lesson(
                "closures",
                "Funciones anónimas y argumentos",
                "Guardar funciones, nombrar argumentos y generar valores.",
                &["fn", "use", "yield"],
                &["development/php/closures.md"],
            ),
            lesson(
                "archivos",
                "Archivos, JSON y CSV",
                "Leer, escribir e intercambiar datos.",
                &["file_put_contents", "json_encode", "fgetcsv"],
                &["development/php/archivos_json.md"],
            ),
            lesson(
                "fechas",
                "Fechas",
                "Sumar, comparar y mostrar sin sorpresas.",
                &["DateTimeImmutable", "diff", "zona horaria"],
                &["development/php/fechas.md"],
            ),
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
            lesson(
                "subir-archivos",
                "Subir archivos",
                "Aceptar archivos ajenos sin abrir la puerta.",
                &["$_FILES", "finfo", "move_uploaded_file"],
                &["development/php/subir_archivos.md"],
            ),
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
                "interfaces",
                "Interfaces, herencia y traits",
                "Contratos y formas de compartir código.",
                &["interface", "abstract", "trait"],
                &["development/php/interfaces_y_traits.md"],
            ),
            lesson(
                "enums",
                "Enums y clases de solo lectura",
                "Valores limitados y objetos que no cambian.",
                &["enum", "match", "readonly"],
                &["development/php/enums.md"],
            ),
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
                &["development/php/composer.md", "composer"],
            ),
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
            lesson(
                "pruebas",
                "Pruebas con PHPUnit",
                "Comprobar las reglas de forma automática.",
                &["TestCase", "assertSame", "DataProvider"],
                &["development/php/pruebas.md"],
            ),
        ],
    ),
    module(
        "proyectos",
        "Proyectos integradores",
        Projects,
        &[
            lesson(
                "api-json",
                "Una API JSON sin framework",
                "Enrutador, controladores y errores uniformes.",
                &["enrutador", "php://input", "PDO"],
                &["development/php/api_json.md"],
            ),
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
                &["cpp/primeros_pasos.md", "codigofacilito", "introduccion"],
            )
            .lab("cpp-introduccion")
            .practice(&["cpp-hola", "cpp-dos-lineas"]),
            lesson(
                "entrada-salida",
                "Entrada y salida",
                "Leer palabras, líneas y números, y dar formato.",
                &["std::cin >> x", "std::getline", "std::ws", "std::format"],
                &["cpp/entrada_salida.md"],
            )
            .lab("cpp-entrada-salida")
            .practice(&["cpp-saludo", "cpp-precio-formato", "cpp-nombre-completo"]),
            lesson(
                "variables",
                "Variables y tipos",
                "Tipos básicos, inicialización y constantes.",
                &["tipo", "inicializar", "const", "auto"],
                &["cpp/variables.md", "variables"],
            )
            .lab("cpp-variables")
            .practice(&["cpp-segundos", "cpp-desbordamiento"]),
            lesson(
                "operadores",
                "Operadores y conversiones",
                "División entera, conversiones y decimales.",
                &["división entera", "static_cast", "cortocircuito"],
                &["cpp/operadores.md"],
            )
            .lab("cpp-operadores")
            .practice(&["cpp-minutos", "cpp-porcentaje", "cpp-bisiesto"]),
            lesson(
                "control",
                "Condicionales",
                "Decidir con if, switch y el operador condicional.",
                &["if", "operador condicional", "switch", "break"],
                &["cpp/condicionales.md", "condicionales"],
            )
            .lab("cpp-control")
            .practice(&["cpp-signo", "cpp-calculadora"]),
            lesson(
                "bucles",
                "Bucles",
                "Repetir y recorrer colecciones.",
                &["for de rango", "const auto&", "continue"],
                &["cpp/bucles.md", "bucles"],
            )
            .lab("cpp-bucles")
            .practice(&["cpp-tabla", "cpp-sumar-todo", "cpp-primo"]),
        ],
    ),
    module(
        "funciones",
        "Funciones y datos",
        Basic,
        &[
            lesson(
                "funciones",
                "Funciones",
                "Parámetros, resultados, sobrecarga y recursividad.",
                &["declaración", "definición", "sobrecarga", "caso base"],
                &["cpp/funciones.md", "funciones"],
            )
            .lab("cpp-funciones")
            .practice(&["cpp-funcion-area", "cpp-min-max"]),
            lesson(
                "referencias",
                "Referencias y paso de parámetros",
                "Copiar, compartir o solo leer.",
                &[
                    "paso por valor",
                    "paso por referencia",
                    "const &",
                    "referencia colgante",
                ],
                &["cpp/referencias.md"],
            )
            .lab("cpp-referencias")
            .practice(&["cpp-intercambiar", "cpp-colgante"]),
            lesson(
                "texto",
                "Texto con std::string",
                "Buscar, cortar, convertir y separar.",
                &["std::string", "substr", "npos", "std::stoi"],
                &["cpp/texto.md"],
            )
            .lab("cpp-texto")
            .practice(&["cpp-iniciales", "cpp-palindromo", "cpp-separar"]),
            lesson(
                "vectores",
                "vector y array",
                "La lista que usarás casi siempre.",
                &["std::vector", "push_back", "at", "std::array"],
                &["cpp/vectores.md", "vectores", "arrays"],
            )
            .lab("cpp-vectores")
            .practice(&["cpp-invertir", "cpp-fuera-de-limites", "cpp-traspuesta"]),
            lesson(
                "structs",
                "struct y enum class",
                "Tus propios tipos de datos.",
                &["struct", "enum class", "enlace estructurado"],
                &["cpp/structs.md"],
            )
            .lab("cpp-structs")
            .practice(&["cpp-struct-producto", "cpp-semaforo"]),
            lesson(
                "depurar",
                "Depurar y activar avisos",
                "Avisos, analizadores y depurador.",
                &["sanitizer", "depurador", "assert"],
                &["cpp/depurar.md"],
            )
            .lab("cpp-depurar")
            .practice(&["cpp-tres-fallos", "cpp-busqueda-binaria"]),
        ],
    ),
    module(
        "memoria",
        "Memoria",
        Intermediate,
        &[
            lesson(
                "memoria",
                "Pila, montón y tiempo de vida",
                "Dónde vive cada dato y cuándo se destruye.",
                &["pila", "montón", "destructor", "static"],
                &["cpp/memoria.md"],
            )
            .lab("cpp-memoria")
            .practice(&["cpp-contador-estatico", "cpp-orden-destruccion"]),
            lesson(
                "punteros",
                "Punteros",
                "Direcciones, nullptr, new y delete.",
                &["puntero", "&", "*", "nullptr"],
                &["cpp/punteros.md", "punteros"],
            )
            .lab("cpp-punteros")
            .practice(&[
                "cpp-puntero-suma",
                "cpp-buscar-puntero",
                "cpp-lista-enlazada",
            ]),
            lesson(
                "errores-memoria",
                "Errores de memoria",
                "Reconocerlos y evitarlos.",
                &[
                    "comportamiento indefinido",
                    "fuga",
                    "uso tras liberar",
                    "invalidación",
                ],
                &["cpp/errores_memoria.md"],
            )
            .lab("cpp-errores-memoria")
            .practice(&["cpp-referencia-invalida", "cpp-borrar-recorriendo"]),
        ],
    ),
    module(
        "clases",
        "Clases y recursos",
        Intermediate,
        &[
            lesson(
                "clases",
                "Clases",
                "Datos con reglas que siempre se cumplen.",
                &["clase", "invariante", "constructor", "método const"],
                &["cpp/clases.md", "clases"],
            )
            .lab("cpp-clases")
            .practice(&["cpp-cuenta", "cpp-temperatura"]),
            lesson(
                "constructores",
                "Construir y copiar objetos",
                "Constructores, copia y regla de cero.",
                &[
                    "lista de inicialización",
                    "= default",
                    "= delete",
                    "regla de cero",
                ],
                &["cpp/constructores.md"],
            )
            .lab("cpp-constructores")
            .practice(&["cpp-valores-por-defecto", "cpp-doble-liberacion"]),
            lesson(
                "raii",
                "RAII",
                "Recursos ligados a la vida de un objeto.",
                &["RAII", "recurso"],
                &["cpp/raii.md"],
            )
            .lab("cpp-raii")
            .practice(&["cpp-raii-conexion", "cpp-raii-restaurar"]),
            lesson(
                "smart-pointers",
                "Punteros inteligentes",
                "Propiedad explícita sin delete.",
                &["unique_ptr", "shared_ptr", "weak_ptr"],
                &["cpp/punteros_inteligentes.md", "punteros inteligentes"],
            )
            .lab("cpp-smart-pointers")
            .practice(&["cpp-make-unique", "cpp-ciclo", "cpp-arbol"]),
            lesson(
                "movimiento",
                "Semántica de movimiento",
                "Entregar en lugar de copiar.",
                &["copiar", "mover", "std::move", "noexcept"],
                &["cpp/movimiento.md"],
            )
            .lab("cpp-movimiento")
            .practice(&["cpp-mover-unico", "cpp-contar-copias"]),
            lesson(
                "operadores-propios",
                "Sobrecarga de operadores",
                "Sumar, comparar e imprimir tus tipos.",
                &["sobrecargar un operador", "<=>", "operador ()"],
                &["cpp/operadores_propios.md"],
            )
            .lab("cpp-operadores-propios")
            .practice(&["cpp-suma-vectores", "cpp-fraccion"]),
            lesson(
                "herencia",
                "Herencia y polimorfismo",
                "Tratar igual a objetos distintos.",
                &["virtual", "método puro", "override", "composición"],
                &["cpp/herencia.md"],
            )
            .lab("cpp-herencia")
            .practice(&["cpp-animales", "cpp-figuras"]),
        ],
    ),
    module(
        "biblioteca",
        "Biblioteca estándar",
        Intermediate,
        &[
            lesson(
                "contenedores",
                "Contenedores",
                "Mapas, conjuntos, pilas y colas.",
                &["std::map", "std::unordered_map", "std::set", "std::stack"],
                &["cpp/contenedores.md"],
            )
            .lab("cpp-contenedores")
            .practice(&["cpp-contar-palabras", "cpp-sin-crear", "cpp-parentesis"]),
            lesson(
                "iteradores",
                "Iteradores",
                "Posiciones, rangos y cuándo dejan de valer.",
                &["iterador", "end()", "rango"],
                &["cpp/iteradores.md"],
            )
            .lab("cpp-iteradores")
            .practice(&["cpp-posicion", "cpp-ordenar-parte"]),
            lesson(
                "lambdas",
                "Lambdas",
                "Funciones escritas donde se usan.",
                &["lambda", "captura", "std::function"],
                &["cpp/lambdas.md"],
            )
            .lab("cpp-lambdas")
            .practice(&["cpp-por-longitud", "cpp-captura", "cpp-fabrica"]),
            lesson(
                "algoritmos",
                "Algoritmos",
                "Ordenar, buscar, contar y transformar sin bucles.",
                &[
                    "std::accumulate",
                    "std::count_if",
                    "std::transform",
                    "std::back_inserter",
                ],
                &["cpp/algoritmos.md"],
            )
            .lab("cpp-algoritmos")
            .practice(&["cpp-suma-decimales", "cpp-unicos", "cpp-clasificacion"]),
            lesson(
                "ranges",
                "Ranges y vistas",
                "Encadenar pasos y ordenar por un campo.",
                &["vista", "proyección", "evaluación perezosa"],
                &["cpp/ranges.md"],
            )
            .lab("cpp-ranges")
            .practice(&["cpp-vista-pares", "cpp-proyeccion"]),
            lesson(
                "vocabulario",
                "optional, variant y vistas",
                "Decir con el tipo qué puede ocurrir.",
                &[
                    "std::optional",
                    "std::variant",
                    "std::string_view",
                    "std::span",
                ],
                &["cpp/vocabulario.md"],
            )
            .lab("cpp-vocabulario")
            .practice(&["cpp-optional", "cpp-variant"]),
        ],
    ),
    module(
        "generica",
        "Programación genérica",
        Advanced,
        &[
            lesson(
                "plantillas",
                "Plantillas",
                "Código para cualquier tipo.",
                &["plantilla", "instanciar", "parámetro no tipo"],
                &["cpp/plantillas.md", "plantillas", "templates"],
            )
            .lab("cpp-plantillas")
            .practice(&["cpp-plantilla-mayor", "cpp-cola-circular"]),
            lesson(
                "conceptos",
                "Conceptos",
                "Qué debe cumplir un tipo.",
                &["concepto", "requires", "std::integral"],
                &["cpp/conceptos.md"],
            )
            .lab("cpp-conceptos")
            .practice(&["cpp-concepto-numero", "cpp-concepto-propio"]),
            lesson(
                "constexpr",
                "Calcular al compilar",
                "constexpr, static_assert e if constexpr.",
                &["constexpr", "static_assert", "if constexpr"],
                &["cpp/constexpr.md"],
            )
            .lab("cpp-constexpr")
            .practice(&["cpp-constexpr-potencia", "cpp-if-constexpr"]),
        ],
    ),
    module(
        "proyectos-reales",
        "Programas reales",
        Advanced,
        &[
            lesson(
                "excepciones",
                "Errores y excepciones",
                "Lanzar, capturar y cuándo no hacerlo.",
                &["throw", "catch", "noexcept"],
                &["cpp/excepciones.md"],
            )
            .lab("cpp-excepciones")
            .practice(&["cpp-dividir", "cpp-edad-valida"]),
            lesson(
                "archivos",
                "Archivos",
                "Leer, escribir y recorrer carpetas.",
                &["std::ifstream", "std::ofstream", "std::filesystem"],
                &["cpp/archivos.md"],
            )
            .lab("cpp-archivos")
            .practice(&["cpp-contar-lineas", "cpp-guardar-leer", "cpp-csv"]),
            lesson(
                "varios-archivos",
                "Varios archivos",
                "Cabeceras, enlazado y espacios de nombres.",
                &["cabecera", "enlazador", "namespace", "#pragma once"],
                &["cpp/varios_archivos.md"],
            )
            .lab("cpp-varios-archivos")
            .practice(&["cpp-namespace", "cpp-declaracion-previa"]),
            lesson(
                "cmake",
                "CMake y dependencias",
                "Describir y construir un proyecto.",
                &["objetivo", "target_link_libraries", "Release", "ctest"],
                &["cpp/cmake.md"],
            )
            .lab("cpp-cmake")
            .practice(&["cpp-recompilar", "cpp-version"]),
            lesson(
                "pruebas",
                "Pruebas",
                "Comprobar los límites de forma automática.",
                &["prueba unitaria", "caso límite", "inyectar una dependencia"],
                &["cpp/pruebas.md"],
            )
            .lab("cpp-pruebas")
            .practice(&["cpp-limites", "cpp-inyectar-reloj"]),
        ],
    ),
    module(
        "concurrencia",
        "Concurrencia y rendimiento",
        Advanced,
        &[
            lesson(
                "hilos",
                "Hilos y tareas",
                "Hacer varias cosas a la vez.",
                &["hilo", "std::jthread", "std::async", "std::future"],
                &["cpp/hilos.md"],
            )
            .lab("cpp-hilos")
            .practice(&["cpp-hilos-cuadrados", "cpp-async"]),
            lesson(
                "sincronizacion",
                "Compartir datos entre hilos",
                "mutex, atomic y condiciones de carrera.",
                &["condición de carrera", "mutex", "atomic", "interbloqueo"],
                &["cpp/sincronizacion.md"],
            )
            .lab("cpp-sincronizacion")
            .practice(&["cpp-atomic", "cpp-mutex-banco"]),
            lesson(
                "rendimiento",
                "Rendimiento",
                "Medir, elegir el algoritmo y cuidar la memoria.",
                &["perfilar", "caché", "-O2"],
                &["cpp/rendimiento.md"],
            )
            .lab("cpp-rendimiento")
            .practice(&["cpp-repetido-rapido", "cpp-sumas-acumuladas"]),
        ],
    ),
    module(
        "proyectos",
        "Proyectos",
        Projects,
        &[
            lesson(
                "proyecto-inventario",
                "Inventario",
                "Clases, contenedores y errores en un programa completo.",
                &["separar responsabilidades", "validar antes de cambiar"],
                &["cpp/proyecto_inventario.md"],
            )
            .lab("cpp-proyecto-inventario")
            .practice(&["cpp-inventario-mover", "cpp-deshacer"]),
            lesson(
                "proyecto-planificador",
                "Planificador de tareas",
                "Un grafo de dependencias, en orden y en paralelo.",
                &["grafo", "ciclo", "orden topológico"],
                &["cpp/proyecto_planificador.md"],
            )
            .lab("cpp-proyecto-planificador")
            .practice(&["cpp-listas", "cpp-orden-tareas"]),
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
