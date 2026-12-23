//! Ruta de JavaScript: del primer programa a los proyectos integradores.

use crate::route::Stage::{Advanced, Basic, Fundamentals, Intermediate, Projects};
use crate::route::{ModuleSpec, lesson, module};

pub const MODULES: &[ModuleSpec] = &[
    module(
        "fundamentos",
        "Fundamentos",
        Fundamentals,
        &[
            lesson(
                "que-es",
                "Qué es JavaScript",
                "De dónde viene, dónde se ejecuta y para qué se usa.",
                &["navegador", "Node.js", "motor"],
                &["acerca del lenguaje", "introduccion"],
            ),
            lesson(
                "ecmascript",
                "ECMAScript y sus versiones",
                "El estándar que define el lenguaje y cómo evoluciona.",
                &["estándar", "versiones", "compatibilidad"],
                &["ecmascript"],
            ),
            lesson(
                "gramatica",
                "Características y gramática",
                "Cómo se escribe el código: sentencias, bloques, comentarios y palabras reservadas.",
                &["sentencias", "bloques", "palabras reservadas"],
                &["caracteristicas y gramatica", "gramatica", "sintaxis"],
            ),
        ],
    ),
    module(
        "variables",
        "Variables y tipos de datos",
        Fundamentals,
        &[
            lesson(
                "variables",
                "Variables",
                "Guardar un valor con un nombre para usarlo después.",
                &["declarar", "asignar", "ámbito"],
                &["variables", "fundamentals"],
            )
            .practice(&["js-intercambiar-valores"]),
            lesson(
                "let",
                "let",
                "Variables que pueden cambiar y viven solo en su bloque.",
                &["reasignación", "ámbito de bloque"],
                &["let"],
            ),
            lesson(
                "const",
                "const",
                "Referencias que no se reasignan; la opción por defecto.",
                &["constante", "referencia fija"],
                &["const", "constante", "constantes"],
            ),
            lesson(
                "primitivos",
                "Tipos primitivos",
                "number, string, boolean, undefined y null.",
                &["number", "string", "boolean", "undefined"],
                &["primitivos", "tipos de datos"],
            )
            .practice(&["js-tipo-de-dato"]),
            lesson(
                "compuestos",
                "Tipos compuestos",
                "Valores que agrupan otros valores y se manejan por referencia.",
                &["referencia", "colecciones"],
                &["compuestos"],
            ),
        ],
    ),
    module(
        "operadores",
        "Operadores",
        Fundamentals,
        &[
            lesson(
                "operadores",
                "Visión general y typeof",
                "Qué hace un operador y cómo preguntar el tipo de un valor.",
                &["operando", "typeof"],
                &["operadores"],
            ),
            lesson(
                "aritmeticos",
                "Operadores aritméticos",
                "Calcular, incrementar y obtener el resto de una división.",
                &["suma", "resto", "incremento", "precedencia"],
                &["aritmeticos"],
            )
            .practice(&["js-cociente-y-resto"]),
            lesson(
                "booleanos",
                "Igualdad y comparación",
                "Comparar valores y por qué === es la opción segura.",
                &["===", "comparación", "negación"],
                &["booleanos", "comparacion"],
            ),
            lesson(
                "logicos",
                "Operadores lógicos",
                "Combinar condiciones con AND y OR, y su evaluación en cortocircuito.",
                &["&&", "||", "cortocircuito"],
                &["logicos"],
            )
            .practice(&["js-acceso-permitido"]),
        ],
    ),
    module(
        "condicionales",
        "Condicionales",
        Basic,
        &[lesson(
            "condicionales",
            "if, else y switch",
            "Ejecutar un camino u otro según una condición.",
            &["if", "else if", "switch", "ternario"],
            &[
                "condicionales",
                "estructuras de control",
                "control structure",
            ],
        )
        .practice(&["js-clasificar-nota", "js-anio-bisiesto"])],
    ),
    module(
        "bucles",
        "Bucles",
        Basic,
        &[
            lesson(
                "ciclos",
                "for, while y for…of",
                "Repetir un bloque y elegir el bucle adecuado.",
                &["for", "while", "for…of", "contador"],
                &["ciclos", "bucles"],
            )
            .practice(&["js-tabla-de-multiplicar", "js-fizzbuzz"]),
            lesson(
                "break-continue",
                "break y continue",
                "Salir antes de un bucle o saltar una vuelta.",
                &["break", "continue"],
                &["break"],
            )
            .practice(&["js-primer-multiplo"]),
        ],
    ),
    module(
        "funciones",
        "Funciones",
        Basic,
        &[
            lesson(
                "funciones",
                "Declarar y usar funciones",
                "Dar nombre a un trozo de código, pasarle datos y recibir un resultado.",
                &["parámetros", "return", "declaración"],
                &["funciones"],
            )
            .practice(&["js-area-rectangulo", "js-es-primo"]),
            lesson(
                "arrow",
                "Arrow functions",
                "La forma corta y su diferencia con this.",
                &["=>", "return implícito", "this léxico"],
                &["arrow functions", "arrow"],
            )
            .practice(&["js-doble-de-cada-uno"]),
            lesson(
                "closures",
                "Ámbito y closures",
                "Funciones que recuerdan las variables del lugar donde nacieron.",
                &["scope", "closure", "estado privado"],
                &["closures", "scope", "ambito"],
            )
            .within("funciones", "closures")
            .practice(&["js-contador"]),
            lesson(
                "recursividad",
                "Recursividad",
                "Una función que se llama a sí misma hasta un caso base.",
                &["caso base", "pila de llamadas"],
                &["recursividad", "recursion"],
            )
            .within("funciones", "recursividad")
            .practice(&["js-factorial"]),
        ],
    ),
    module(
        "arrays",
        "Arrays",
        Basic,
        &[
            lesson(
                "arreglos",
                "Crear, leer y modificar",
                "Listas ordenadas: índices, añadir y quitar elementos.",
                &["índice", "push", "length"],
                &["arreglos", "arrays"],
            )
            .practice(&["js-suma-de-arreglo"]),
            lesson(
                "metodos-array",
                "Métodos: map, filter y reduce",
                "Transformar, filtrar y resumir sin escribir el bucle.",
                &["map", "filter", "reduce"],
                &["metodos de arreglos", "metodos de arrays"],
            )
            .within("arreglos", "metodos principales")
            .practice(&["js-filtrar-pares", "js-agrupar-por-letra"]),
        ],
    ),
    module(
        "objetos",
        "Objetos",
        Basic,
        &[
            lesson(
                "objetos",
                "Propiedades y referencias",
                "Agrupar datos con nombre, recorrerlos y copiarlos bien.",
                &["propiedad", "clave", "referencia"],
                &["objetos"],
            )
            .practice(&["js-contar-propiedades", "js-inventario"]),
            lesson(
                "objetos-literales",
                "Objetos literales mejorados",
                "Atajos para propiedades, métodos y claves calculadas.",
                &["shorthand", "claves calculadas"],
                &["objetos literales"],
            ),
            lesson(
                "json",
                "JSON",
                "Convertir objetos en texto y recuperarlos.",
                &["parse", "stringify"],
                &["json"],
            )
            .within("objetos", "json"),
        ],
    ),
    module(
        "destructuring",
        "Destructuring y spread/rest",
        Intermediate,
        &[
            lesson(
                "destructuring",
                "Destructuring",
                "Extraer valores de objetos y arrays en una línea.",
                &["desestructurar", "valores por defecto"],
                &["destructuracion", "destructuring", "desestructuracion"],
            ),
            lesson(
                "rest-spread",
                "Rest y spread",
                "Reunir argumentos y expandir colecciones con ….",
                &["rest", "spread", "copia superficial"],
                &["operadores spread", "operador spread", "spread", "rest"],
            )
            .practice(&["js-combinar-configuracion"]),
        ],
    ),
    module(
        "errores",
        "Manejo de errores",
        Intermediate,
        &[
            lesson(
                "errores",
                "try, catch y throw",
                "Anticipar fallos y responder sin que el programa se caiga.",
                &["try", "catch", "finally", "throw"],
                &["manejo de errores"],
            )
            .practice(&["js-dividir-seguro", "js-validar-json"]),
            lesson(
                "errores-propios",
                "Errores personalizados",
                "Crear tipos de error que expliquen qué ha pasado.",
                &["extends Error", "instanceof"],
                &["errores personalizados"],
            )
            .within("errores", "error personalizado"),
        ],
    ),
    module(
        "poo",
        "Programación orientada a objetos",
        Intermediate,
        &[
            lesson(
                "clases",
                "Clases y objetos",
                "Un molde con datos y comportamiento.",
                &["class", "constructor", "instancia"],
                &["poo", "orientada a objetos", "clases"],
            )
            .practice(&["js-cuenta-bancaria"]),
            lesson(
                "encapsulamiento",
                "Encapsulamiento",
                "Proteger los datos internos con campos privados.",
                &["#privado", "getter", "setter"],
                &["encapsulamiento"],
            )
            .within("clases", "encapsulamiento"),
            lesson(
                "herencia",
                "Herencia y polimorfismo",
                "Partir de otra clase y responder cada una a su manera.",
                &["extends", "super", "polimorfismo"],
                &["herencia"],
            )
            .within("clases", "herencia")
            .practice(&["js-figuras"]),
            lesson(
                "prototipos",
                "Prototipos",
                "Lo que hay debajo de las clases.",
                &["prototype", "cadena de prototipos"],
                &["prototipos"],
            )
            .within("clases", "prototipos"),
        ],
    ),
    module(
        "asincronia",
        "Asincronía",
        Intermediate,
        &[
            lesson(
                "asincronia",
                "Código asíncrono y callbacks",
                "Por qué JavaScript no espera y la primera forma de manejarlo.",
                &["bloqueante", "callback"],
                &["asincronia", "callbacks"],
            ),
            lesson(
                "event-loop",
                "El event loop",
                "En qué orden se ejecuta lo que queda pendiente.",
                &["pila", "cola de tareas", "microtareas"],
                &["event loop"],
            )
            .within("asincronia", "event loop"),
        ],
    ),
    module(
        "promesas",
        "Promesas y async/await",
        Intermediate,
        &[
            lesson(
                "promesas",
                "Promesas",
                "Un valor que llegará más tarde, o un error.",
                &["then", "catch", "Promise.all"],
                &["promesas"],
            )
            .within("asincronia", "promesas")
            .practice(&["js-suma-con-promesas"]),
            lesson(
                "async-await",
                "async/await",
                "Leer código asíncrono como si fuera secuencial.",
                &["async", "await", "try/catch"],
                &["async await"],
            )
            .within("asincronia", "async await")
            .practice(&["js-tareas-en-orden", "js-reintentos"]),
        ],
    ),
    module(
        "dom",
        "DOM y eventos",
        Intermediate,
        &[
            lesson(
                "dom",
                "Seleccionar y modificar el DOM",
                "Leer y cambiar la página desde el código.",
                &["querySelector", "textContent", "classList"],
                &["dom"],
            ),
            lesson(
                "eventos",
                "Eventos",
                "Reaccionar a clics, teclas y formularios.",
                &["addEventListener", "propagación", "preventDefault"],
                &["eventos"],
            ),
        ],
    ),
    module(
        "fetch",
        "APIs y Fetch",
        Intermediate,
        &[lesson(
            "fetch",
            "Pedir datos con fetch",
            "Consultar un servicio, comprobar la respuesta y leer su JSON.",
            &["fetch", "response.ok", "JSON"],
            &["fetch", "consumir apis"],
        )
        .within("asincronia", "fetch")],
    ),
    module(
        "modulos",
        "Módulos",
        Intermediate,
        &[lesson(
            "modulos",
            "import y export",
            "Repartir el código en archivos con dependencias explícitas.",
            &["import", "export", "módulo"],
            &["modulos es", "import y export"],
        )],
    ),
    module(
        "avanzado",
        "Conceptos avanzados",
        Advanced,
        &[
            lesson(
                "core",
                "Clases core: Object, Number, Math, Array y String",
                "Lo que ya trae el lenguaje y conviene no reescribir.",
                &["Object", "Math", "String"],
                &["clases core"],
            )
            .practice(&["js-palabras-unicas"]),
            lesson(
                "iteradores",
                "Iteradores y generadores",
                "Producir secuencias bajo demanda.",
                &["Symbol.iterator", "function*", "yield"],
                &["iteradores", "generadores"],
            ),
            lesson(
                "rendimiento",
                "Memoria y rendimiento",
                "Medir antes de optimizar y evitar fugas.",
                &["recolector de basura", "perfilado", "debounce"],
                &["rendimiento"],
            ),
        ],
    ),
    module(
        "proyectos",
        "Proyectos integradores",
        Projects,
        &[
            lesson(
                "logica",
                "Taller de lógica",
                "Combinar lo aprendido en problemas pequeños.",
                &["descomponer", "probar"],
                &["logica de programacion", "curso practico platzi"],
            ),
            lesson(
                "porcentajes",
                "Porcentajes y descuentos",
                "Una calculadora con reglas de negocio reales.",
                &["porcentaje", "redondeo"],
                &["porcentajes y descuentos", "porcentajes"],
            )
            .practice(&["js-precio-con-descuento"]),
            lesson(
                "estadistica",
                "Promedio, moda y mediana",
                "Análisis de datos con arrays y objetos.",
                &["promedio", "mediana", "moda"],
                &["promedio", "mediana", "moda"],
            )
            .practice(&["js-promedio", "js-mediana", "js-moda"]),
        ],
    ),
];
