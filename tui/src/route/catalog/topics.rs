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
                "http",
                "HTTP por dentro",
                "Métodos, cabeceras y cuerpo de una petición real.",
                &["método", "cabecera", "cuerpo"],
                &["development/api/http.md"],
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
                &["development/api/paginacion.md", "paginacion"],
            ),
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
            lesson(
                "permisos",
                "Autorización: roles y permisos",
                "Decidir qué puede hacer quien ya ha entrado.",
                &["403", "rol", "dueño"],
                &["development/api/permisos.md"],
            ),
            lesson(
                "cors",
                "CORS",
                "Por qué el navegador bloquea lo que la terminal permite.",
                &["origen", "preflight", "Access-Control-Allow-Origin"],
                &["development/api/cors.md"],
            ),
        ],
    ),
    module(
        "fiabilidad",
        "Rendimiento y fiabilidad",
        Intermediate,
        &[
            lesson(
                "cache",
                "Caché HTTP",
                "La petición más rápida es la que no se hace.",
                &["Cache-Control", "ETag", "304"],
                &["development/api/cache_http.md"],
            ),
            lesson(
                "limites",
                "Límites, reintentos e idempotencia",
                "Protegerse de los abusos y repetir sin duplicar.",
                &["429", "Retry-After", "clave de idempotencia"],
                &["development/api/limites.md"],
            ),
            lesson(
                "webhooks",
                "Webhooks",
                "Que el otro sistema avise cuando pase algo.",
                &["firma", "duplicados", "evento"],
                &["development/api/webhooks.md"],
            ),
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
                &["development/api/openapi.md", "openapi"],
            ),
            lesson(
                "pruebas",
                "Probar una API",
                "Usarla como un cliente y comprobar lo que responde.",
                &["prueba de integración", "doble", "percentil"],
                &["development/api/pruebas.md"],
            ),
        ],
    ),
    module(
        "proyectos",
        "Proyectos integradores",
        Projects,
        &[lesson(
            "tareas",
            "Una API de tareas",
            "Validación, permisos, errores y paginación en un solo archivo.",
            &["contrato", "validación", "permisos"],
            &["development/api/proyecto_tareas.md"],
        )],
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
                "acoplamiento",
                "Acoplamiento y cohesión",
                "Las dos medidas que explican casi todos los demás consejos.",
                &["acoplamiento", "cohesión", "motivo de cambio"],
                &["arquitecture/acoplamiento.md"],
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
            lesson(
                "diagramas",
                "Dibujar la arquitectura con C4",
                "Un mapa del sistema en cuatro niveles.",
                &["contexto", "contenedor", "Mermaid"],
                &["arquitecture/diagramas_c4.md"],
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
                "inyeccion",
                "Inyección de dependencias",
                "Recibir lo que se necesita en lugar de crearlo dentro.",
                &["constructor", "raíz de composición", "doble"],
                &["arquitecture/inyeccion_dependencias.md"],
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
                "ddd",
                "Diseño guiado por el dominio",
                "Que el código hable el idioma del negocio.",
                &["lenguaje ubicuo", "agregado", "objeto de valor"],
                &["arquitecture/ddd.md"],
            ),
            lesson(
                "repositorio",
                "Repositorio y unidad de trabajo",
                "Guardar objetos sin que las reglas conozcan la base de datos.",
                &["repositorio", "transacción", "agregado"],
                &["arquitecture/repositorio.md"],
            ),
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
                "fallos",
                "Tolerar fallos en la red",
                "Qué hacer cuando no se sabe si la llamada llegó.",
                &["tiempo máximo", "reintento", "cortacircuitos"],
                &["arquitecture/tolerancia_fallos.md"],
            ),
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
            lesson(
                "escalado",
                "Escalar y usar caché",
                "Atender más carga sin rehacer el sistema.",
                &["sin estado", "caché", "réplica"],
                &["arquitecture/escalado_y_cache.md"],
            ),
        ],
    ),
    module(
        "decidir",
        "Decidir y documentar",
        Advanced,
        &[lesson(
            "adr",
            "Registrar decisiones con ADR",
            "Dejar escrito qué se decidió y por qué.",
            &["contexto", "alternativas", "consecuencias"],
            &["arquitecture/decisiones_adr.md"],
        )],
    ),
    module(
        "proyectos",
        "Proyectos integradores",
        Projects,
        &[lesson(
            "tienda",
            "Diseñar una tienda en línea",
            "Del encargo a los diagramas, con sus casos difíciles.",
            &["contextos", "existencias", "pago"],
            &["arquitecture/proyecto_tienda.md"],
        )],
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
                &[
                    "tabla",
                    "clave primaria",
                    "clave foránea",
                    "lenguaje declarativo",
                ],
                &[
                    "sql/modelo_relacional.md",
                    "modelo relacional",
                    "introduccion",
                ],
            )
            .lab("sql-modelo-relacional")
            .practice(&["sql-ver-tabla", "sql-seguir-clave"]),
            lesson(
                "primeros-pasos",
                "Primeros pasos",
                "Motores, la tienda de ejemplo y cómo se escribe SQL.",
                &["motor", "SQLite", "comillas simples", "comillas dobles"],
                &["sql/primeros_pasos.md"],
            )
            .lab("sql-primeros-pasos")
            .practice(&["sql-primera-consulta", "sql-comillas"]),
            lesson(
                "tipos",
                "Tipos de datos",
                "Números, texto, fechas, dinero y conversiones.",
                &["tipo exacto", "coma flotante", "CAST", "división entera"],
                &["sql/tipos.md"],
            )
            .lab("sql-tipos")
            .practice(&["sql-division", "sql-convertir-texto"]),
        ],
    ),
    module(
        "consultar",
        "Consultar una tabla",
        Fundamentals,
        &[
            lesson(
                "select",
                "Consultar con SELECT",
                "Elegir y calcular columnas, y quitar repetidos.",
                &["proyección", "alias", "DISTINCT", "orden lógico"],
                &["sql/select.md", "select", "consultas"],
            )
            .lab("sql-select")
            .practice(&["sql-columna-calculada", "sql-ciudades", "sql-etiqueta"]),
            lesson(
                "filtrar",
                "Filtrar con WHERE",
                "Comparaciones, listas, rangos y patrones.",
                &["WHERE", "IN", "BETWEEN", "LIKE"],
                &["sql/filtrar.md"],
            )
            .lab("sql-filtrar")
            .practice(&["sql-disponibles", "sql-parentesis", "sql-patron"]),
            lesson(
                "nulos",
                "NULL: el valor que falta",
                "Comparar, sustituir y evitar sus trampas.",
                &["NULL", "IS NULL", "lógica de tres valores", "COALESCE"],
                &["sql/nulos.md"],
            )
            .lab("sql-nulos")
            .practice(&["sql-sin-correo", "sql-contacto", "sql-distinto-con-nulos"]),
            lesson(
                "ordenar",
                "Ordenar y limitar",
                "Varios criterios y paginación.",
                &["ORDER BY", "desempate", "LIMIT", "OFFSET"],
                &["sql/ordenar.md"],
            )
            .lab("sql-ordenar")
            .practice(&["sql-mas-caros", "sql-dos-criterios", "sql-pagina"]),
            lesson(
                "funciones",
                "Texto y números",
                "Funciones que transforman cada valor.",
                &["función escalar", "substr", "trim", "round"],
                &["sql/funciones.md"],
            )
            .lab("sql-funciones")
            .practice(&["sql-iniciales", "sql-usuario-de-correo"]),
            lesson(
                "fechas",
                "Fechas",
                "Rangos, partes de una fecha y diferencias.",
                &["formato ISO", "rango semiabierto", "strftime", "UTC"],
                &["sql/fechas.md"],
            )
            .lab("sql-fechas")
            .practice(&["sql-pedidos-de-marzo", "sql-antiguedad"]),
            lesson(
                "condicionales",
                "Condiciones con CASE",
                "Elegir un valor y convertir filas en columnas.",
                &["CASE", "ELSE", "tabla dinámica"],
                &["sql/condicionales.md"],
            )
            .lab("sql-condicionales")
            .practice(&["sql-situacion", "sql-filas-a-columnas"]),
        ],
    ),
    module(
        "resumir",
        "Resumir y combinar",
        Basic,
        &[
            lesson(
                "agregacion",
                "Funciones de agregación",
                "Contar, sumar y calcular medias.",
                &["función de agregación", "count(*)", "count(columna)"],
                &["sql/agregacion.md"],
            )
            .lab("sql-agregacion")
            .practice(&["sql-resumen-sueldos", "sql-contar-bien", "sql-suma-segura"]),
            lesson(
                "agrupar",
                "Agrupar con GROUP BY",
                "Un resumen por grupo, y filtrar grupos.",
                &["GROUP BY", "HAVING", "grano"],
                &["sql/agrupar.md", "group by", "agrupar"],
            )
            .lab("sql-agrupar")
            .practice(&[
                "sql-clientes-por-ciudad",
                "sql-ventas-por-producto",
                "sql-filtrar-grupos",
                "sql-pedidos-por-mes",
            ]),
            lesson(
                "joins",
                "Combinar tablas con JOIN",
                "Reunir datos relacionados.",
                &["INNER JOIN", "condición de unión", "producto cartesiano"],
                &["sql/joins.md", "joins", "join"],
            )
            .lab("sql-joins")
            .practice(&[
                "sql-pedidos-con-nombre",
                "sql-productos-de-oficina",
                "sql-gasto-por-pedido",
            ]),
            lesson(
                "joins-externos",
                "JOIN externos",
                "Conservar y encontrar lo que no tiene pareja.",
                &["LEFT JOIN", "anti-join", "FULL JOIN"],
                &["sql/joins_externos.md"],
            )
            .lab("sql-joins-externos")
            .practice(&[
                "sql-todos-los-clientes",
                "sql-nunca-vendidos",
                "sql-condicion-en-on",
            ]),
            lesson(
                "joins-multiples",
                "Varios JOIN",
                "Muchas tablas sin multiplicar filas, y una consigo misma.",
                &[
                    "multiplicación de filas",
                    "resumir antes de unir",
                    "self join",
                ],
                &["sql/joins_multiples.md"],
            )
            .lab("sql-joins-multiples")
            .practice(&["sql-detalle-pedido", "sql-jefes", "sql-sin-multiplicar"]),
            lesson(
                "conjuntos",
                "UNION, INTERSECT y EXCEPT",
                "Juntar y comparar resultados.",
                &["UNION", "UNION ALL", "INTERSECT", "EXCEPT"],
                &["sql/conjuntos.md"],
            )
            .lab("sql-conjuntos")
            .practice(&["sql-agenda", "sql-los-dos-productos"]),
        ],
    ),
    module(
        "datos",
        "Modificar datos",
        Basic,
        &[
            lesson(
                "dml",
                "Insertar, actualizar y borrar",
                "Cambiar datos con seguridad.",
                &["INSERT", "UPDATE", "DELETE", "borrado lógico"],
                &["sql/modificar.md", "insert"],
            )
            .lab("sql-dml")
            .practice(&["sql-insertar", "sql-actualizar", "sql-borrar-cancelados"]),
            lesson(
                "upsert",
                "Upsert y RETURNING",
                "Insertar o actualizar, y recuperar lo cambiado.",
                &["upsert", "excluded", "RETURNING", "INSERT SELECT"],
                &["sql/upsert.md"],
            )
            .lab("sql-upsert")
            .practice(&["sql-recibir-stock", "sql-returning", "sql-copiar-filas"]),
        ],
    ),
    module(
        "subconsultas",
        "Consultas avanzadas",
        Intermediate,
        &[
            lesson(
                "subconsultas",
                "Subconsultas",
                "Una consulta dentro de otra.",
                &[
                    "subconsulta escalar",
                    "subconsulta de lista",
                    "tabla derivada",
                ],
                &["sql/subconsultas.md"],
            )
            .lab("sql-subconsultas")
            .practice(&[
                "sql-sobre-la-media",
                "sql-compradores",
                "sql-media-de-totales",
            ]),
            lesson(
                "exists",
                "EXISTS y correlacionadas",
                "Preguntar si hay alguna fila, o ninguna.",
                &["subconsulta correlacionada", "EXISTS", "NOT EXISTS"],
                &["sql/exists.md"],
            )
            .lab("sql-exists")
            .practice(&[
                "sql-con-entregas",
                "sql-categorias-vacias",
                "sql-todo-entregado",
            ]),
            lesson(
                "cte",
                "Pasos con WITH",
                "Dividir una consulta larga en partes con nombre.",
                &["CTE", "encadenar", "tabla temporal"],
                &["sql/cte.md", "cte"],
            )
            .lab("sql-cte")
            .practice(&["sql-with", "sql-dos-pasos"]),
            lesson(
                "recursivas",
                "Consultas recursivas",
                "Jerarquías, series y calendarios.",
                &[
                    "CTE recursiva",
                    "caso base",
                    "condición de parada",
                    "jerarquía",
                ],
                &["sql/recursivas.md"],
            )
            .lab("sql-recursivas")
            .practice(&["sql-serie", "sql-equipo", "sql-dias-sin-pedidos"]),
            lesson(
                "ventanas",
                "Funciones de ventana",
                "Clasificar y comparar con el grupo sin perder filas.",
                &["función de ventana", "PARTITION BY", "rank", "row_number"],
                &["sql/ventanas.md", "funciones de ventana"],
            )
            .lab("sql-ventanas")
            .practice(&[
                "sql-comparar-con-grupo",
                "sql-clasificacion",
                "sql-mejores-por-grupo",
            ]),
            lesson(
                "acumulados",
                "Acumulados y comparaciones",
                "Totales que avanzan, fila anterior y medias móviles.",
                &["lag", "marco", "ROWS", "RANGE"],
                &["sql/acumulados.md"],
            )
            .lab("sql-acumulados")
            .practice(&["sql-acumulado", "sql-dias-entre-pedidos", "sql-media-movil"]),
        ],
    ),
    module(
        "diseno",
        "Diseño",
        Intermediate,
        &[
            lesson(
                "crear-tablas",
                "Crear tablas",
                "Columnas, tipos y restricciones.",
                &["restricción", "CHECK", "UNIQUE", "DEFAULT"],
                &["sql/crear_tablas.md", "create table"],
            )
            .lab("sql-crear-tablas")
            .practice(&["sql-crear-tabla", "sql-clave-compuesta"]),
            lesson(
                "relaciones",
                "Relaciones y claves foráneas",
                "Uno a muchos, muchos a muchos y qué pasa al borrar.",
                &[
                    "uno a muchos",
                    "muchos a muchos",
                    "ON DELETE CASCADE",
                    "integridad referencial",
                ],
                &["sql/relaciones.md"],
            )
            .lab("sql-relaciones")
            .practice(&["sql-uno-a-muchos", "sql-muchos-a-muchos"]),
            lesson(
                "normalizacion",
                "Normalización",
                "Evitar datos repetidos y contradictorios.",
                &[
                    "normalizar",
                    "redundancia",
                    "primera forma normal",
                    "tercera forma normal",
                ],
                &["sql/normalizacion.md", "normalizacion"],
            )
            .lab("sql-normalizacion")
            .practice(&["sql-separar-tabla", "sql-lista-en-celda"]),
            lesson(
                "cambios",
                "Cambiar la estructura",
                "ALTER TABLE y migraciones.",
                &["ALTER TABLE", "migración", "ampliar y reducir"],
                &["sql/cambiar_esquema.md", "alter table"],
            )
            .lab("sql-cambios")
            .practice(&["sql-nueva-columna", "sql-rehacer-tabla"]),
            lesson(
                "vistas",
                "Vistas y disparadores",
                "Consultas con nombre y reacciones automáticas.",
                &["vista", "vista materializada", "disparador"],
                &["sql/vistas.md"],
            )
            .lab("sql-vistas")
            .practice(&["sql-crear-vista", "sql-auditoria"]),
        ],
    ),
    module(
        "avanzado",
        "Fiabilidad y rendimiento",
        Advanced,
        &[
            lesson(
                "transacciones",
                "Transacciones",
                "Todo o nada.",
                &["transacción", "COMMIT", "ROLLBACK", "ACID"],
                &["sql/transacciones.md", "transacciones"],
            )
            .lab("sql-transacciones")
            .practice(&["sql-transferir", "sql-savepoint"]),
            lesson(
                "concurrencia",
                "Concurrencia y aislamiento",
                "Varios cambios a la vez sin pisarse.",
                &[
                    "actualización perdida",
                    "bloqueo optimista",
                    "aislamiento",
                    "interbloqueo",
                ],
                &["sql/concurrencia.md"],
            )
            .lab("sql-concurrencia")
            .practice(&["sql-descuento-seguro", "sql-version"]),
            lesson(
                "indices",
                "Índices",
                "Encontrar filas sin recorrer la tabla.",
                &["índice", "índice compuesto", "índice parcial"],
                &["sql/indices.md", "indices"],
            )
            .lab("sql-indices")
            .practice(&[
                "sql-crear-indice",
                "sql-indice-compuesto",
                "sql-indice-unico-parcial",
            ]),
            lesson(
                "planes",
                "Planes de ejecución",
                "Averiguar por qué una consulta es lenta.",
                &["plan de ejecución", "SCAN", "SEARCH", "N+1"],
                &["sql/planes.md"],
            )
            .lab("sql-planes")
            .practice(&["sql-usar-indice", "sql-indice-cobertura"]),
            lesson(
                "json",
                "JSON",
                "Leer, desplegar y crear documentos.",
                &["->>", "json_each", "jsonb"],
                &["sql/json.md"],
            )
            .lab("sql-json")
            .practice(&["sql-leer-json", "sql-json-a-filas"]),
            lesson(
                "seguridad",
                "Seguridad",
                "Inyección, permisos y copias.",
                &["inyección SQL", "parámetro", "mínimo privilegio"],
                &["sql/seguridad.md"],
            )
            .lab("sql-seguridad")
            .practice(&["sql-vista-sin-sueldos", "sql-anonimizar"]),
            lesson(
                "motores",
                "De SQLite a PostgreSQL y MySQL",
                "Qué cambia de un motor a otro.",
                &["dialecto", "cliente y servidor", "tipado estricto"],
                &["sql/motores.md"],
            )
            .lab("sql-motores")
            .practice(&["sql-portable", "sql-tabla-estricta"]),
        ],
    ),
    module(
        "proyectos",
        "Proyectos",
        Projects,
        &[
            lesson(
                "informe",
                "Informe de ventas",
                "De la pregunta a unas cifras que cuadran.",
                &["métrica", "cuadrar"],
                &["sql/informe.md"],
            )
            .lab("sql-informe")
            .practice(&[
                "sql-ventas-mensuales",
                "sql-crecimiento",
                "sql-clientes-clave",
            ]),
            lesson(
                "proyecto",
                "Diseñar una biblioteca",
                "De los requisitos al esquema y sus consultas.",
                &["requisito", "entidad", "índice único parcial"],
                &["sql/proyecto.md"],
            )
            .lab("sql-proyecto")
            .practice(&["sql-esquema-biblioteca", "sql-libros-libres"]),
        ],
    ),
];

pub const HTML_CSS: &[ModuleSpec] = &[
    module(
        "fundamentos",
        "HTML: el contenido",
        Fundamentals,
        &[
            lesson(
                "estructura",
                "Estructura de una página",
                "Documento, cabecera y etiquetas básicas.",
                &["doctype", "head", "body"],
                &["estructura", "introduccion"],
            )
            .practice(&["html-primera-pagina", "html-idioma-y-anidado"]),
            lesson(
                "texto",
                "Texto y títulos",
                "Párrafos, énfasis, citas y código.",
                &["h1", "p", "strong"],
                &["texto y titulos"],
            )
            .practice(&["html-receta", "html-enfasis"]),
            lesson(
                "enlaces",
                "Enlaces y rutas",
                "Moverse entre páginas y secciones.",
                &["href", "ruta relativa", "ancla"],
                &["enlaces"],
            )
            .practice(&["html-enlaces", "html-enlace-externo"]),
            lesson(
                "imagenes",
                "Imágenes",
                "Texto alternativo, tamaños y formatos.",
                &["alt", "srcset", "picture"],
                &["imagenes"],
            )
            .practice(&["html-imagen", "html-figura"]),
            lesson(
                "listas",
                "Listas",
                "Con orden, sin orden y de descripción.",
                &["ul", "ol", "dl"],
                &["listas"],
            )
            .practice(&["html-listas", "html-lista-anidada"]),
            lesson(
                "tablas",
                "Tablas",
                "Datos en filas y columnas.",
                &["th", "scope", "caption"],
                &["tablas"],
            )
            .practice(&["html-tabla", "html-tabla-accesible"]),
        ],
    ),
    module(
        "html-paginas",
        "HTML: páginas completas",
        Basic,
        &[
            lesson(
                "semantica",
                "HTML semántico",
                "Etiquetas que dicen qué es cada cosa.",
                &["main", "article", "section"],
                &["semantica", "semantico"],
            )
            .practice(&["html-regiones", "html-articulo"]),
            lesson(
                "formularios",
                "Formularios",
                "Pedir datos con campos y etiquetas.",
                &["label", "input", "name"],
                &["formularios"],
            )
            .practice(&["html-etiquetas", "html-opciones"]),
            lesson(
                "validacion",
                "Validación de formularios",
                "Reglas que comprueba el navegador.",
                &["required", "pattern", "setCustomValidity"],
                &["validacion de formularios"],
            )
            .practice(&["html-obligatorio", "html-patron"]),
            lesson(
                "multimedia",
                "Multimedia y contenido incrustado",
                "Audio, vídeo, iframe y SVG.",
                &["video", "track", "iframe"],
                &["multimedia"],
            )
            .practice(&["html-video", "html-subtitulos"]),
            lesson(
                "accesibilidad",
                "Accesibilidad",
                "Páginas que puede usar cualquiera.",
                &["foco", "ARIA", "contraste"],
                &["accesibilidad"],
            )
            .practice(&["html-boton-de-verdad", "html-formulario-accesible"]),
            lesson(
                "metadatos",
                "Metadatos y SEO",
                "Buscadores, redes y carga de recursos.",
                &["title", "description", "defer"],
                &["metadatos", "seo"],
            )
            .practice(&["html-cabecera", "html-compartir"]),
        ],
    ),
    module(
        "css",
        "CSS",
        Basic,
        &[
            lesson(
                "css-primeros-pasos",
                "Primeros pasos con CSS",
                "Enlazar una hoja de estilos y escribir reglas.",
                &["regla", "link", "inspector"],
                &["primeros pasos", "html-css/css/README.md"],
            )
            .practice(&["css-primera-regla", "css-cascada"]),
            lesson(
                "selectores",
                "Selectores y cascada",
                "Qué regla gana y por qué.",
                &["selector", "especificidad", "herencia"],
                &["selectores"],
            )
            .practice(&["css-clases", "css-pseudoclases"]),
            lesson(
                "colores",
                "Colores y unidades",
                "Elegir colores legibles y medidas relativas.",
                &["oklch", "rem", "clamp"],
                &["colores"],
            )
            .practice(&["css-colores", "css-medidas"]),
            lesson(
                "tipografia",
                "Tipografía",
                "Fuentes, tamaños y texto cómodo de leer.",
                &["font-family", "line-height", "ch"],
                &["tipografia"],
            )
            .practice(&["css-parrafo", "css-recortar"]),
            lesson(
                "caja",
                "Modelo de caja",
                "Tamaños, márgenes y rellenos.",
                &["margin", "padding", "box-sizing"],
                &["modelo de caja"],
            )
            .practice(&["css-caja", "css-tamano-real"]),
        ],
    ),
    module(
        "maquetacion",
        "Maquetación",
        Intermediate,
        &[
            lesson(
                "posicionamiento",
                "Posicionamiento",
                "Superponer elementos y fijarlos al desplazarse.",
                &["absolute", "sticky", "z-index"],
                &["posicionamiento"],
            )
            .practice(&["css-insignia", "css-cabecera-fija"]),
            lesson(
                "flexbox",
                "Flexbox",
                "Distribuir en una dimensión.",
                &["flex", "justify-content"],
                &["flexbox"],
            )
            .practice(&["css-barra", "css-lateral"]),
            lesson(
                "grid",
                "Grid",
                "Distribuir en dos dimensiones.",
                &["grid-template", "fr"],
                &["grid"],
            )
            .practice(&["css-galeria", "css-areas"]),
            lesson(
                "responsive",
                "Diseño adaptable",
                "Una página para cualquier ancho.",
                &["media query", "unidades relativas"],
                &["responsive"],
            )
            .practice(&["css-dos-columnas", "css-fluido"]),
        ],
    ),
    module(
        "avanzado",
        "Temas y movimiento",
        Advanced,
        &[
            lesson(
                "temas",
                "Variables y temas",
                "Valores reutilizables y modo oscuro.",
                &["--variable", "light-dark", "color-scheme"],
                &["variables y temas"],
            )
            .practice(&["css-variables", "css-tema-oscuro"]),
            lesson(
                "animaciones",
                "Transiciones y animaciones",
                "Movimiento que explica un cambio.",
                &["transition", "@keyframes", "prefers-reduced-motion"],
                &["animaciones"],
            )
            .practice(&["css-transicion", "css-girar"]),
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
        )
        .practice(&["css-presentacion", "css-proyectos"])],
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
            lesson(
                "merkle",
                "Árboles de Merkle",
                "Demostrar que algo está en un bloque sin descargarlo.",
                &["raíz", "prueba", "cliente ligero"],
                &["learning/blockchain/arbol_merkle.md"],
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
                "Transacciones y saldos",
                "De la firma a la confirmación.",
                &["nonce", "UTXO", "mempool"],
                &["learning/blockchain/transacciones.md", "transacciones"],
            ),
            lesson(
                "claves",
                "Claves y carteras",
                "Quién puede mover los fondos.",
                &["clave privada", "clave pública", "frase semilla"],
                &[
                    "learning/blockchain/claves_y_firmas.md",
                    "claves",
                    "carteras",
                ],
            ),
            lesson(
                "consenso",
                "Consenso",
                "Cómo se ponen de acuerdo los nodos.",
                &["prueba de trabajo", "prueba de participación"],
                &["learning/blockchain/consenso.md", "consenso"],
            ),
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
        "Ethereum y contratos",
        Advanced,
        &[
            lesson(
                "ethereum",
                "Ethereum, gas y la EVM",
                "Un ordenador lento, caro y que nadie puede apagar solo.",
                &["cuenta", "gas", "evento"],
                &["learning/blockchain/ethereum.md"],
            ),
            lesson(
                "contratos",
                "Contratos inteligentes",
                "Programas que se ejecutan en la red.",
                &["contrato", "despliegue", "oráculo"],
                &[
                    "learning/blockchain/contratos_inteligentes.md",
                    "contratos inteligentes",
                    "smart contracts",
                ],
            ),
            lesson(
                "solidity",
                "Primeros pasos con Solidity",
                "El lenguaje de los contratos de Ethereum.",
                &["mapping", "payable", "revert"],
                &["learning/blockchain/solidity.md"],
            ),
            lesson(
                "tokens",
                "Tokens: ERC-20 y NFT",
                "Una fila en la tabla de un contrato.",
                &["ERC-20", "approve", "ERC-721"],
                &["learning/blockchain/tokens.md"],
            ),
            lesson(
                "seguridad",
                "Seguridad en contratos",
                "Los fallos que vacían un contrato y cómo evitarlos.",
                &["reentrada", "control de acceso", "auditoría"],
                &["learning/blockchain/seguridad.md"],
            ),
            lesson(
                "escalado",
                "Segundas capas",
                "Más transacciones sin perder la seguridad de la cadena.",
                &["rollup", "canal", "puente"],
                &["learning/blockchain/escalado.md"],
            ),
        ],
    ),
    module(
        "proyectos",
        "Proyectos integradores",
        Projects,
        &[lesson(
            "cadena",
            "Tu propia blockchain",
            "Firmas, bloques, minería y saldos en cien líneas.",
            &["bloque", "minería", "validación"],
            &["learning/blockchain/proyecto.md"],
        )],
    ),
];
