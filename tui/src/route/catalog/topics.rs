//! Rutas de temas transversales: web, datos, APIs, arquitectura y blockchain.

use crate::route::Stage::{Advanced, Basic, Fundamentals, Intermediate, Projects};
use crate::route::{ModuleSpec, lesson, module};

pub const API: &[ModuleSpec] = &[
    module(
        "fundamentos",
        "Fundamentos",
        Fundamentals,
        &[
            lesson(
                "que-es",
                "Qué es una API",
                "Un contrato para que dos programas se entiendan.",
                &["cliente", "servidor", "contrato"],
                &[
                    "what is",
                    "que es una api",
                    "application programming interface",
                ],
            ),
            lesson(
                "codigos-http",
                "Códigos de estado HTTP",
                "Qué responde el servidor y qué significa.",
                &["2xx", "4xx", "5xx"],
                &["codigos http"],
            )
            .within("que-es", "codigos de estado"),
            lesson(
                "estilos",
                "Estilos de API",
                "REST, GraphQL, gRPC, SOAP y WebSocket.",
                &["REST", "GraphQL", "gRPC"],
                &["estilos"],
            ),
        ],
    ),
    module(
        "rest",
        "Diseño REST",
        Basic,
        &[
            lesson(
                "diseno-rest",
                "Rutas y recursos",
                "Sustantivos en plural y métodos con significado.",
                &["recurso", "GET", "idempotente"],
                &["diseno rest", "diseñar una api rest"],
            ),
            lesson(
                "errores",
                "Errores con formato uniforme",
                "Respuestas de error que se pueden procesar.",
                &["código", "mensaje", "detalle"],
                &["errores"],
            )
            .within("diseno-rest", "errores"),
            lesson(
                "paginacion",
                "Filtrar, ordenar y paginar",
                "Listas grandes sin devolverlo todo.",
                &["limit", "cursor", "sort"],
                &["paginacion"],
            )
            .within("diseno-rest", "paginar"),
        ],
    ),
    module(
        "seguridad",
        "Autenticación",
        Intermediate,
        &[
            lesson(
                "autenticacion",
                "Mecanismos de autenticación",
                "API key, sesión, JWT y OAuth.",
                &["API key", "cookie", "JWT"],
                &["autenticacion"],
            ),
            lesson(
                "oauth",
                "OAuth 2.0 y OpenID Connect",
                "Delegar el acceso sin compartir la contraseña.",
                &["OAuth", "scope", "OpenID"],
                &["oauth"],
            )
            .within("autenticacion", "oauth"),
            lesson(
                "contrasenas",
                "Guardar contraseñas",
                "Por qué se guarda un hash lento con sal.",
                &["hash", "sal", "argon2"],
                &["contraseñas", "contrasenas"],
            )
            .within("autenticacion", "guardar contraseñas"),
        ],
    ),
    module(
        "evolucion",
        "Evolucionar una API",
        Advanced,
        &[
            lesson(
                "versiones",
                "Versiones",
                "Cambiar sin romper a quien ya la usa.",
                &["versión", "compatibilidad"],
                &["versiones"],
            )
            .within("diseno-rest", "versiones"),
            lesson(
                "documentacion",
                "Documentar con OpenAPI",
                "Una descripción que se puede leer y ejecutar.",
                &["OpenAPI", "esquema"],
                &["openapi"],
            )
            .within("diseno-rest", "documentacion"),
        ],
    ),
];

pub const ARCHITECTURE: &[ModuleSpec] = &[
    module(
        "fundamentos",
        "Principios",
        Fundamentals,
        &[
            lesson(
                "introduccion",
                "Qué es la arquitectura",
                "Decisiones que cuesta cambiar y cómo compararlas.",
                &["acoplamiento", "cohesión", "compromiso"],
                &["arquitecture/README.md", "introduccion"],
            ),
            lesson(
                "solid",
                "Principios SOLID",
                "Cinco criterios para que el código admita cambios.",
                &["responsabilidad única", "abierto/cerrado", "inversión"],
                &["solid"],
            ),
            lesson(
                "cliente-servidor",
                "Cliente-servidor",
                "Quién pide y quién responde.",
                &["cliente", "servidor", "petición"],
                &["cliente servidor"],
            ),
        ],
    ),
    module(
        "organizacion",
        "Organizar una aplicación",
        Basic,
        &[
            lesson(
                "capas",
                "Arquitectura por capas",
                "Separar presentación, negocio y datos.",
                &["capa", "dependencia"],
                &["capas"],
            ),
            lesson(
                "mvc",
                "MVC",
                "Modelo, vista y controlador.",
                &["modelo", "vista", "controlador"],
                &["mvc"],
            ),
            lesson(
                "patrones",
                "Patrones de diseño",
                "Soluciones con nombre a problemas repetidos.",
                &["creacionales", "estructurales", "comportamiento"],
                &["patrones de diseño", "patrones diseno"],
            ),
        ],
    ),
    module(
        "dominio",
        "Proteger el dominio",
        Intermediate,
        &[
            lesson(
                "hexagonal",
                "Arquitectura hexagonal",
                "El dominio en el centro, con puertos y adaptadores.",
                &["puerto", "adaptador", "dominio"],
                &["hexagonal"],
            ),
            lesson(
                "clean",
                "Clean Architecture y Onion",
                "Las dependencias apuntan hacia dentro.",
                &["caso de uso", "entidad", "regla de dependencia"],
                &["clean"],
            ),
            lesson(
                "monolito",
                "Monolito y monolito modular",
                "Un solo despliegue bien dividido.",
                &["módulo", "límite"],
                &["monolito"],
            ),
        ],
    ),
    module(
        "distribuidos",
        "Sistemas distribuidos",
        Advanced,
        &[
            lesson(
                "microservicios",
                "Microservicios",
                "Servicios independientes y su coste real.",
                &["servicio", "despliegue", "observabilidad"],
                &["microservicios"],
            ),
            lesson(
                "serverless",
                "Serverless",
                "Funciones bajo demanda.",
                &["función", "arranque en frío"],
                &["serverless"],
            ),
            lesson(
                "eventos",
                "Arquitectura orientada a eventos",
                "Reaccionar a lo que ocurre sin conocerse.",
                &["evento", "cola", "consistencia eventual"],
                &["eventos"],
            ),
            lesson(
                "cqrs",
                "CQRS",
                "Separar escritura y lectura.",
                &["comando", "consulta", "proyección"],
                &["cqrs"],
            ),
        ],
    ),
];

pub const SQL: &[ModuleSpec] = &[
    module(
        "fundamentos",
        "Fundamentos",
        Fundamentals,
        &[
            lesson(
                "modelo-relacional",
                "El modelo relacional",
                "Tablas, filas, claves y relaciones.",
                &["tabla", "clave primaria", "clave foránea"],
                &["modelo relacional", "introduccion"],
            ),
            lesson(
                "select",
                "Consultar con SELECT",
                "Elegir columnas, filtrar y ordenar.",
                &["SELECT", "WHERE", "ORDER BY"],
                &["select", "consultas"],
            ),
        ],
    ),
    module(
        "datos",
        "Combinar y modificar",
        Basic,
        &[
            lesson(
                "dml",
                "Insertar, actualizar y borrar",
                "Cambiar datos con seguridad.",
                &["INSERT", "UPDATE", "DELETE"],
                &["insert"],
            ),
            lesson(
                "joins",
                "Combinar tablas con JOIN",
                "Reunir datos relacionados.",
                &["INNER JOIN", "LEFT JOIN"],
                &["joins", "join"],
            ),
            lesson(
                "agrupar",
                "Agrupar y resumir",
                "Totales y promedios por grupo.",
                &["GROUP BY", "HAVING", "COUNT"],
                &["group by", "agrupar"],
            ),
        ],
    ),
    module(
        "diseno",
        "Diseño",
        Intermediate,
        &[
            lesson(
                "normalizacion",
                "Normalización",
                "Evitar datos repetidos y contradictorios.",
                &["forma normal", "redundancia"],
                &["normalizacion"],
            ),
            lesson(
                "transacciones",
                "Transacciones",
                "Todo o nada, y qué ven los demás.",
                &["ACID", "aislamiento"],
                &["transacciones"],
            ),
        ],
    ),
    module(
        "avanzado",
        "Rendimiento",
        Advanced,
        &[
            lesson(
                "indices",
                "Índices y planes de ejecución",
                "Encontrar por qué una consulta es lenta.",
                &["índice", "EXPLAIN"],
                &["indices"],
            ),
            lesson(
                "ventanas",
                "Funciones de ventana y CTE",
                "Cálculos sobre filas relacionadas.",
                &["OVER", "WITH"],
                &["funciones de ventana", "cte"],
            ),
        ],
    ),
];

pub const HTML_CSS: &[ModuleSpec] = &[
    module(
        "fundamentos",
        "HTML",
        Fundamentals,
        &[
            lesson(
                "estructura",
                "Estructura de una página",
                "Documento, cabecera y etiquetas básicas.",
                &["doctype", "head", "body"],
                &["estructura", "introduccion"],
            ),
            lesson(
                "semantica",
                "HTML semántico",
                "Etiquetas que dicen qué es cada cosa.",
                &["main", "article", "accesibilidad"],
                &["semantica"],
            ),
            lesson(
                "formularios",
                "Formularios",
                "Pedir datos con etiquetas y validación.",
                &["label", "input", "required"],
                &["formularios"],
            ),
        ],
    ),
    module(
        "css",
        "CSS",
        Basic,
        &[
            lesson(
                "selectores",
                "Selectores y cascada",
                "Qué regla gana y por qué.",
                &["selector", "especificidad", "herencia"],
                &["selectores"],
            ),
            lesson(
                "caja",
                "Modelo de caja",
                "Tamaños, márgenes y rellenos.",
                &["margin", "padding", "box-sizing"],
                &["modelo de caja"],
            ),
        ],
    ),
    module(
        "maquetacion",
        "Maquetación",
        Intermediate,
        &[
            lesson(
                "flexbox",
                "Flexbox",
                "Distribuir en una dimensión.",
                &["flex", "justify-content"],
                &["flexbox"],
            ),
            lesson(
                "grid",
                "Grid",
                "Distribuir en dos dimensiones.",
                &["grid-template", "fr"],
                &["grid"],
            ),
            lesson(
                "responsive",
                "Diseño adaptable",
                "Una página para cualquier ancho.",
                &["media query", "unidades relativas"],
                &["responsive"],
            ),
        ],
    ),
    module(
        "proyectos",
        "Proyectos integradores",
        Projects,
        &[lesson(
            "portafolio",
            "Una página personal",
            "Semántica, estilos y diseño adaptable juntos.",
            &["maquetar", "publicar"],
            &["portafolio", "landing"],
        )],
    ),
];

pub const BLOCKCHAIN: &[ModuleSpec] = &[
    module(
        "fundamentos",
        "Fundamentos",
        Fundamentals,
        &[
            lesson(
                "introduccion",
                "Qué es una blockchain",
                "Un registro compartido que nadie puede cambiar solo.",
                &["registro", "descentralización"],
                &["blockchain/README.md", "introduccion"],
            ),
            lesson(
                "hash",
                "El hash y la cadena",
                "Cómo se enlazan los bloques.",
                &["hash", "bloque"],
                &["como funciona"],
            ),
        ],
    ),
    module(
        "funcionamiento",
        "Funcionamiento",
        Basic,
        &[
            lesson(
                "transacciones",
                "Una transacción, paso a paso",
                "De la firma a la confirmación.",
                &["firma", "mempool"],
                &["transacciones"],
            )
            .within("hash", "una transaccion"),
            lesson(
                "consenso",
                "Consenso",
                "Cómo se ponen de acuerdo los nodos.",
                &["prueba de trabajo", "prueba de participación"],
                &["consenso"],
            )
            .within("hash", "consenso"),
            lesson(
                "claves",
                "Claves y carteras",
                "Quién puede mover los fondos.",
                &["clave privada", "clave pública", "frase semilla"],
                &["claves", "carteras"],
            )
            .within("hash", "claves y carteras"),
        ],
    ),
    module(
        "criterio",
        "Criterio",
        Intermediate,
        &[
            lesson(
                "redes",
                "Tipos de red",
                "Públicas, privadas y de consorcio.",
                &["pública", "consorcio"],
                &["tipos de red"],
            )
            .within("hash", "tipos de red"),
            lesson(
                "cuando",
                "¿Hace falta una blockchain?",
                "Cuándo aporta y cuándo basta una base de datos.",
                &["confianza", "coste"],
                &["hace falta"],
            )
            .within("hash", "hace falta"),
        ],
    ),
    module(
        "avanzado",
        "Contratos inteligentes",
        Advanced,
        &[lesson(
            "contratos",
            "Contratos inteligentes",
            "Programas que se ejecutan en la red.",
            &["contrato", "gas", "Solidity"],
            &["contratos inteligentes", "smart contracts"],
        )],
    ),
];
