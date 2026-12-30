//! Los mapas. El orden de las etapas y de los pasos es el de estudio.

use super::{Career, Need, StageSpec, StepSpec};

const fn need(
    need: Need,
    title: &'static str,
    technology: &'static str,
    modules: &'static [&'static str],
    why: &'static str,
) -> StepSpec {
    StepSpec {
        title,
        why,
        need,
        course: Some((technology, modules)),
    }
}

const fn core(
    title: &'static str,
    technology: &'static str,
    modules: &'static [&'static str],
    why: &'static str,
) -> StepSpec {
    need(Need::Core, title, technology, modules, why)
}

const fn choice(
    title: &'static str,
    technology: &'static str,
    modules: &'static [&'static str],
    why: &'static str,
) -> StepSpec {
    need(Need::Choice, title, technology, modules, why)
}

const fn optional(
    title: &'static str,
    technology: &'static str,
    modules: &'static [&'static str],
    why: &'static str,
) -> StepSpec {
    need(Need::Optional, title, technology, modules, why)
}

/// Lo pide la profesión, pero BASIC todavía no lo enseña.
const fn outside(title: &'static str, why: &'static str) -> StepSpec {
    StepSpec {
        title,
        why,
        need: Need::Core,
        course: None,
    }
}

const fn stage(title: &'static str, steps: &'static [StepSpec]) -> StageSpec {
    StageSpec { title, steps }
}

const ENGLISH: StepSpec = optional(
    "Inglés, en paralelo",
    "ingles",
    &[],
    "La documentación, los errores y muchas ofertas están en inglés. Un rato cada día rinde más que dejarlo para el final.",
);

const JS_LANGUAGE: StepSpec = core(
    "JavaScript: el lenguaje",
    "javascript",
    &[
        "fundamentos",
        "variables",
        "operadores",
        "condicionales",
        "bucles",
        "funciones",
        "arrays",
        "objetos",
    ],
    "Es el único lenguaje que ejecutan todos los navegadores. Aquí aprendes a programar: datos, decisiones, bucles y funciones.",
);

const JS_MODERN: StepSpec = core(
    "JavaScript moderno",
    "javascript",
    &[
        "destructuring",
        "errores",
        "poo",
        "asincronia",
        "promesas",
        "dom",
        "fetch",
        "modulos",
    ],
    "Cambiar la página, responder a los clics y pedir datos a un servidor sin bloquearla. Es la base de cualquier framework.",
);

const TYPESCRIPT: StepSpec = core(
    "TypeScript",
    "typescript",
    &[],
    "Los tipos encuentran errores antes de abrir el navegador. Casi todos los proyectos grandes de JavaScript lo usan.",
);

const HTML: StepSpec = core(
    "HTML",
    "html-css",
    &["fundamentos", "html-paginas"],
    "Es el contenido y la estructura de cualquier página, y de él depende que se pueda usar con teclado o lector de pantalla.",
);

const CSS: StepSpec = core(
    "CSS y maquetación",
    "html-css",
    &["css", "maquetacion"],
    "Colocar cada cosa en su sitio y que funcione igual en un móvil y en un monitor.",
);

const GIT_START: StepSpec = core(
    "Git: guardar tu trabajo",
    "git",
    &["fundamentos", "commits"],
    "Historial de cambios desde el primer proyecto. Se usa a diario en cualquier equipo.",
);

const GIT_TEAM: StepSpec = core(
    "Git y GitHub en equipo",
    "git",
    &["ramas", "deshacer", "github"],
    "Trabajar en ramas, revisar código y publicar tu portafolio, que es lo primero que miran en una entrevista.",
);

const SQL_START: StepSpec = core(
    "SQL: consultar y guardar",
    "sql",
    &["fundamentos", "consultar", "resumir", "datos"],
    "Casi toda aplicación guarda sus datos en una base relacional. Aprende a pedirlos, resumirlos y cambiarlos.",
);

const API_REST: StepSpec = core(
    "API REST",
    "api",
    &["fundamentos", "rest"],
    "Es la puerta por la que otros programas usan el tuyo: recursos, verbos, códigos de estado y errores claros.",
);

const API_AUTH: StepSpec = core(
    "Autenticación",
    "api",
    &["seguridad"],
    "Saber quién llama y qué puede hacer. Un fallo aquí expone los datos de todos.",
);

const FRONTEND: Career = Career {
    slug: "frontend",
    name: "Frontend",
    summary: "Construyes lo que la gente ve y toca en el navegador.",
    goal: "Llevar un diseño a una web accesible y rápida, conectada a una API.",
    stages: &[
        stage("La página", &[HTML, CSS, GIT_START, ENGLISH]),
        stage("Programar", &[JS_LANGUAGE, JS_MODERN]),
        stage(
            "Aplicaciones",
            &[
                TYPESCRIPT,
                GIT_TEAM,
                outside(
                    "Un framework: React",
                    "Divide la interfaz en componentes. React es el más pedido; Vue y Angular resuelven lo mismo. Empieza cuando domines JavaScript, no antes.",
                ),
                outside(
                    "Pruebas de interfaz",
                    "Comprobar componentes y recorridos completos de forma automática. Busca Vitest, Testing Library y Playwright.",
                ),
            ],
        ),
        stage(
            "Nivel profesional",
            &[
                core(
                    "CSS avanzado",
                    "html-css",
                    &["avanzado", "proyectos"],
                    "Temas, animaciones y una página completa hecha por ti para enseñar.",
                ),
                core(
                    "JavaScript a fondo",
                    "javascript",
                    &["avanzado", "proyectos"],
                    "Entender closures, el bucle de eventos y el rendimiento, y demostrarlo con proyectos.",
                ),
                optional(
                    "API REST",
                    "api",
                    &["fundamentos", "rest"],
                    "Consumirás API todos los días; entender cómo se diseñan ahorra malentendidos con el backend.",
                ),
            ],
        ),
    ],
};

const BACKEND: Career = Career {
    slug: "backend",
    name: "Backend",
    summary: "Construyes lo que no se ve: servidores, datos y reglas de negocio.",
    goal: "Diseñar, proteger y desplegar un servicio con su base de datos.",
    stages: &[
        stage(
            "La base",
            &[
                core(
                    "Terminal de Linux",
                    "linux",
                    &["fundamentos", "texto", "archivos"],
                    "Los servidores se manejan desde la terminal: moverse, leer registros, permisos y procesos.",
                ),
                GIT_START,
                ENGLISH,
            ],
        ),
        stage(
            "Tu lenguaje",
            &[
                choice(
                    "Python",
                    "python",
                    &[],
                    "El más sencillo para empezar. Django y FastAPI para servicios; también sirve para datos y automatización.",
                ),
                choice(
                    "JavaScript con Node.js",
                    "javascript",
                    &[],
                    "Un solo lenguaje para navegador y servidor. Buena elección si también te atrae el frontend.",
                ),
                choice(
                    "Java",
                    "java",
                    &[],
                    "Muy presente en bancos y grandes empresas, casi siempre con Spring Boot.",
                ),
                choice(
                    "C#",
                    "csharp",
                    &[],
                    "El lenguaje de .NET: servicios con ASP.NET, y además escritorio y juegos.",
                ),
                choice(
                    "PHP",
                    "php",
                    &[],
                    "Mueve gran parte de la web. Laravel es su framework más usado.",
                ),
            ],
        ),
        stage(
            "Datos y servicios",
            &[
                SQL_START,
                core(
                    "SQL: diseñar la base",
                    "sql",
                    &["subconsultas", "diseno"],
                    "Tablas bien relacionadas y consultas complejas. Un mal diseño se paga durante años.",
                ),
                API_REST,
                API_AUTH,
                outside(
                    "El framework de tu lenguaje",
                    "Rutas, validación y acceso a datos ya resueltos. Django o FastAPI, Express o NestJS, Spring Boot, ASP.NET o Laravel, según lo que hayas elegido.",
                ),
                outside(
                    "Pruebas automáticas",
                    "Pruebas unitarias y de integración que permiten cambiar código sin miedo. Busca la herramienta de tu lenguaje: pytest, Jest, JUnit, xUnit o PHPUnit.",
                ),
            ],
        ),
        stage(
            "Nivel profesional",
            &[
                GIT_TEAM,
                core(
                    "Docker",
                    "docker",
                    &[],
                    "Tu servicio corre igual en tu equipo y en el servidor, con su base de datos al lado.",
                ),
                core(
                    "Arquitectura",
                    "arquitectura",
                    &["fundamentos", "organizacion", "dominio"],
                    "Separar las reglas de negocio de los detalles, para que el proyecto crezca sin enredarse.",
                ),
                core(
                    "SQL: rendimiento",
                    "sql",
                    &["avanzado"],
                    "Índices, transacciones y consultas lentas: la causa más común de un servicio que no aguanta.",
                ),
                optional(
                    "Evolucionar una API",
                    "api",
                    &["fiabilidad", "evolucion"],
                    "Que aguante carga y fallos, y cambiarla sin romper a quien ya la usa.",
                ),
                optional(
                    "Sistemas distribuidos",
                    "arquitectura",
                    &["distribuidos"],
                    "Qué cambia cuando hay varios servicios y la red falla.",
                ),
                outside(
                    "Caché y colas",
                    "Responder más rápido y dejar trabajo para después. Busca Redis y RabbitMQ.",
                ),
            ],
        ),
    ],
};

const FULL_STACK: Career = Career {
    slug: "full-stack",
    name: "Full stack",
    summary: "Construyes una aplicación entera, de la pantalla a la base de datos.",
    goal: "Crear y publicar por tu cuenta un producto completo.",
    stages: &[
        stage("La página", &[HTML, CSS, GIT_START, ENGLISH]),
        stage("Programar", &[JS_LANGUAGE, JS_MODERN, TYPESCRIPT]),
        stage(
            "El servidor",
            &[
                core(
                    "Terminal de Linux",
                    "linux",
                    &["fundamentos", "archivos"],
                    "Lo justo para moverte por un servidor y entender permisos y procesos.",
                ),
                SQL_START,
                core(
                    "SQL: diseñar la base",
                    "sql",
                    &["subconsultas", "diseno"],
                    "Tablas bien relacionadas: el esqueleto de tu aplicación.",
                ),
                API_REST,
                API_AUTH,
                outside(
                    "Node.js con un framework",
                    "Usa en el servidor el lenguaje que ya sabes. Express para entenderlo y NestJS para proyectos grandes.",
                ),
            ],
        ),
        stage(
            "El producto",
            &[
                outside(
                    "React y Next.js",
                    "React para la interfaz y Next.js para unirla con el servidor en un mismo proyecto.",
                ),
                GIT_TEAM,
                core(
                    "Docker",
                    "docker",
                    &["fundamentos", "uso", "imagenes", "compose"],
                    "Levantar la aplicación y su base de datos con una sola orden, y publicarla.",
                ),
                core(
                    "JavaScript a fondo",
                    "javascript",
                    &["avanzado", "proyectos"],
                    "Proyectos integradores para tu portafolio.",
                ),
                optional(
                    "Arquitectura",
                    "arquitectura",
                    &["fundamentos", "organizacion"],
                    "Ordenar el código cuando el proyecto deja de caber en la cabeza.",
                ),
            ],
        ),
    ],
};

const DEVOPS: Career = Career {
    slug: "devops",
    name: "DevOps",
    summary: "Haces que el software llegue a producción y se mantenga en pie.",
    goal: "Automatizar el camino del código al servidor y saber qué pasa en él.",
    stages: &[
        stage(
            "El sistema",
            &[
                core(
                    "Terminal de Linux",
                    "linux",
                    &["fundamentos", "texto", "archivos", "editor"],
                    "Es tu herramienta principal: casi todo lo que administres será Linux.",
                ),
                GIT_START,
                ENGLISH,
            ],
        ),
        stage(
            "Automatizar",
            &[
                core(
                    "Scripts de Bash",
                    "linux",
                    &["scripts"],
                    "Lo que haces dos veces a mano se convierte en un script.",
                ),
                core(
                    "Python",
                    "python",
                    &["fundamentos", "control", "estructura"],
                    "Para cuando un script de Bash se queda corto: hablar con API y procesar datos.",
                ),
                GIT_TEAM,
            ],
        ),
        stage(
            "Servidores",
            &[
                core(
                    "Administrar Linux",
                    "linux",
                    &["administracion"],
                    "Usuarios, paquetes, servicios, discos y registros.",
                ),
                core(
                    "Redes",
                    "linux",
                    &["redes"],
                    "Puertos, DNS y SSH: la mitad de los problemas de producción están aquí.",
                ),
                core(
                    "Seguridad",
                    "linux",
                    &["seguridad"],
                    "Reducir lo que queda expuesto y detectar lo que no debería estar pasando.",
                ),
            ],
        ),
        stage(
            "Entregar",
            &[
                core(
                    "Docker",
                    "docker",
                    &[],
                    "Empaquetar cada servicio con todo lo que necesita.",
                ),
                core(
                    "GitHub Actions",
                    "git",
                    &["automatizar"],
                    "Probar y desplegar solo con subir el código: integración y entrega continuas.",
                ),
                outside(
                    "Kubernetes",
                    "Repartir contenedores entre varias máquinas y reponer los que caen. Aprende antes Docker a fondo.",
                ),
                outside(
                    "La nube y Terraform",
                    "Servidores alquilados y descritos como código. Elige un proveedor, AWS, Azure o Google Cloud, y quédate con él.",
                ),
                outside(
                    "Observabilidad",
                    "Métricas, registros y avisos para enterarte antes que tus usuarios. Busca Prometheus y Grafana.",
                ),
            ],
        ),
    ],
};

const DATA: Career = Career {
    slug: "datos",
    name: "Datos",
    summary: "Conviertes datos en respuestas y en decisiones.",
    goal: "Tomar datos reales, limpiarlos, analizarlos y explicar qué dicen.",
    stages: &[
        stage(
            "La base",
            &[
                core(
                    "Python",
                    "python",
                    &["fundamentos", "control"],
                    "Es el lenguaje habitual del análisis de datos, y de los más fáciles para empezar.",
                ),
                SQL_START,
                ENGLISH,
            ],
        ),
        stage(
            "Trabajar con datos",
            &[
                core(
                    "SQL para analizar",
                    "sql",
                    &["subconsultas"],
                    "Responder preguntas complejas donde están los datos, sin descargarlos.",
                ),
                core(
                    "Python: programas de verdad",
                    "python",
                    &["estructura", "avanzado"],
                    "Leer archivos, manejar errores y organizar el código en módulos.",
                ),
                GIT_START,
                outside(
                    "Estadística",
                    "Medias, variación, muestras y correlación. Sin ella es fácil sacar conclusiones falsas de datos buenos.",
                ),
                outside(
                    "NumPy y pandas",
                    "Las tablas de Python: cargar, limpiar, agrupar y cruzar datos.",
                ),
            ],
        ),
        stage(
            "Contar y predecir",
            &[
                outside(
                    "Visualización",
                    "Un buen gráfico explica más que una tabla. Busca Matplotlib y, para paneles, Power BI o Metabase.",
                ),
                outside(
                    "Aprendizaje automático",
                    "Modelos que aprenden de ejemplos. Empieza por scikit-learn y por problemas pequeños.",
                ),
                core(
                    "Diseñar bases de datos",
                    "sql",
                    &["diseno", "avanzado"],
                    "Entender cómo se guardan los datos y por qué una consulta tarda.",
                ),
                optional(
                    "LaTeX",
                    "latex",
                    &[],
                    "Informes con fórmulas y gráficos cuidados, sobre todo si vas hacia la investigación.",
                ),
            ],
        ),
    ],
};

const SYSTEMS: Career = Career {
    slug: "sistemas",
    name: "Sistemas",
    summary: "Escribes software que exprime la máquina: motores, herramientas y dispositivos.",
    goal: "Construir programas rápidos y fiables, entendiendo qué pasa debajo.",
    stages: &[
        stage(
            "El entorno",
            &[
                core(
                    "Terminal de Linux",
                    "linux",
                    &["fundamentos", "texto", "archivos"],
                    "Compiladores, depuradores y perfiladores se usan desde aquí.",
                ),
                GIT_START,
                ENGLISH,
            ],
        ),
        stage(
            "Tu lenguaje",
            &[
                choice(
                    "C++",
                    "cpp",
                    &[],
                    "Control total de la memoria. Domina motores de juegos, navegadores y sistemas con décadas de código.",
                ),
                choice(
                    "Rust",
                    "rust",
                    &[],
                    "El compilador impide los errores de memoria. Cada vez más usado en herramientas y sistemas nuevos.",
                ),
            ],
        ),
        stage(
            "Por debajo",
            &[
                core(
                    "Scripts de Bash",
                    "linux",
                    &["scripts"],
                    "Automatizar compilaciones y pruebas.",
                ),
                core(
                    "Redes",
                    "linux",
                    &["redes"],
                    "Qué viaja por el cable cuando dos programas hablan.",
                ),
                GIT_TEAM,
                outside(
                    "Estructuras y algoritmos",
                    "Elegir bien la estructura importa más que cualquier truco. Listas, tablas hash, árboles, grafos y su coste.",
                ),
                outside(
                    "Sistemas operativos",
                    "Procesos, memoria virtual y archivos por dentro. Un buen comienzo es el libro libre «Operating Systems: Three Easy Pieces».",
                ),
            ],
        ),
    ],
};

const BLOCKCHAIN: Career = Career {
    slug: "blockchain",
    name: "Blockchain",
    summary: "Creas contratos inteligentes y las aplicaciones que los usan.",
    goal: "Publicar un contrato probado y seguro, con una interfaz que lo use.",
    stages: &[
        stage(
            "Programar",
            &[JS_LANGUAGE, JS_MODERN, TYPESCRIPT, GIT_START, ENGLISH],
        ),
        stage(
            "Entender la cadena",
            &[
                core(
                    "Cómo funciona",
                    "blockchain",
                    &["fundamentos", "funcionamiento"],
                    "Bloques, claves y consenso: qué garantiza la cadena y qué no.",
                ),
                core(
                    "Cuándo tiene sentido",
                    "blockchain",
                    &["criterio"],
                    "Muchas ideas funcionan mejor con una base de datos. Saber distinguirlas ahorra meses.",
                ),
            ],
        ),
        stage(
            "Contratos",
            &[
                core(
                    "Contratos inteligentes",
                    "blockchain",
                    &["avanzado"],
                    "Programas que mueven valor y que, una vez publicados, no se corrigen fácilmente.",
                ),
                outside(
                    "Solidity y sus pruebas",
                    "El lenguaje de los contratos de Ethereum. Practica en redes de prueba con Foundry o Hardhat.",
                ),
                outside(
                    "Seguridad de contratos",
                    "Reentrada, permisos y precios manipulados. Estudia ataques reales antes de guardar dinero de otros.",
                ),
                optional(
                    "Rust",
                    "rust",
                    &[],
                    "El lenguaje de los contratos de Solana y de muchas herramientas.",
                ),
            ],
        ),
    ],
};

/// Todos los mapas, en el orden en que se presentan.
pub const CAREERS: &[Career] = &[
    FRONTEND, BACKEND, FULL_STACK, DEVOPS, DATA, SYSTEMS, BLOCKCHAIN,
];
