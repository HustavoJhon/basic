//! Rutas de herramientas y sistemas.

use crate::route::Stage::{Advanced, Basic, Fundamentals, Intermediate, Projects};
use crate::route::{ModuleSpec, lesson, module};

pub const GIT: &[ModuleSpec] = &[
    module(
        "fundamentos",
        "Fundamentos",
        Fundamentals,
        &[
            lesson(
                "control-versiones",
                "Control de versiones",
                "Qué problema resuelve y qué tipos hay.",
                &["versión", "centralizado", "distribuido"],
                &["control version", "control de versiones"],
            ),
            lesson(
                "que-es-git",
                "Qué es Git",
                "Las zonas de trabajo y los comandos esenciales.",
                &["working tree", "staging", "repositorio"],
                &[
                    "what is git",
                    "que es git",
                    "curso de git y github",
                    "git github",
                ],
            ),
            lesson(
                "configuracion",
                "Configurar Git e iniciar un repositorio",
                "Identidad, editor y git init.",
                &["git config", "git init"],
                &["config init", "configuracion de git", "config"],
            ),
        ],
    ),
    module(
        "commits",
        "Guardar cambios",
        Basic,
        &[
            lesson(
                "commits",
                "add, commit y log",
                "Preparar, guardar y consultar el historial.",
                &["add", "commit", "log"],
                &["command basic git", "comandos basicos de git", "commits"],
            ),
            lesson(
                "mensajes",
                "Buenos mensajes de commit",
                "Explicar qué cambia y por qué.",
                &["asunto", "commit atómico"],
                &["mensajes de commit"],
            )
            .within("ramas-flujo", "mensajes de commit"),
            lesson(
                "gitignore",
                "Ignorar archivos",
                "Qué no debe entrar en el repositorio.",
                &[".gitignore", "patrones"],
                &["gitignore"],
            )
            .within("ramas-flujo", "gitignore"),
        ],
    ),
    module(
        "ramas",
        "Ramas",
        Basic,
        &[
            lesson(
                "ramas",
                "branch, merge y switch",
                "Trabajar en paralelo y volver a unir.",
                &["branch", "switch", "merge"],
                &["ramas fusion", "ramas y fusion"],
            ),
            lesson(
                "ramas-flujo",
                "Flujo de trabajo con ramas",
                "El ciclo diario y las estrategias de equipo.",
                &["rebase", "flujo diario"],
                &["ramas y flujo"],
            ),
            lesson(
                "conflictos",
                "Resolver conflictos",
                "Leer las marcas y decidir el resultado.",
                &["conflicto", "marcas"],
                &["conflictos"],
            )
            .within("ramas-flujo", "resolver un conflicto"),
        ],
    ),
    module(
        "deshacer",
        "Deshacer cambios",
        Intermediate,
        &[lesson(
            "reset-revert",
            "reset y revert",
            "Volver atrás sin perder trabajo ajeno.",
            &["reset", "revert", "HEAD"],
            &["reset revert"],
        )],
    ),
    module(
        "github",
        "GitHub",
        Intermediate,
        &[
            lesson(
                "github",
                "Qué es GitHub",
                "En qué se diferencia de Git y qué añade.",
                &["remoto", "fork", "issue"],
                &["github"],
            ),
            lesson(
                "pull-requests",
                "Pull requests",
                "Proponer, revisar y fusionar cambios.",
                &["pull request", "revisión", "squash"],
                &["pull requests"],
            ),
            lesson(
                "readme",
                "Escribir un buen README",
                "Formato y contenido de la portada de un proyecto.",
                &["Markdown", "insignias"],
                &["style", "estilo para readmes"],
            ),
        ],
    ),
    module(
        "automatizar",
        "Automatización",
        Advanced,
        &[
            lesson(
                "actions",
                "GitHub Actions",
                "Validar cada cambio de forma automática.",
                &["workflow", "job", "secreto"],
                &["actions"],
            )
            .within("pull-requests", "github actions"),
            lesson(
                "historial",
                "Reescribir el historial",
                "Cuándo es seguro y cuándo no.",
                &["amend", "rebase -i", "force-with-lease"],
                &["reescribir historial"],
            )
            .within("control-versiones", "reescribir historial"),
        ],
    ),
];

pub const DOCKER: &[ModuleSpec] = &[
    module(
        "fundamentos",
        "Fundamentos",
        Fundamentals,
        &[
            lesson(
                "areas",
                "Construir, distribuir y ejecutar",
                "Los tres problemas del desarrollo que Docker aborda.",
                &["construir", "distribuir", "ejecutar"],
                &["tres areas", "todo lo que aprenderas"],
            ),
            lesson(
                "virtualizacion",
                "Virtualización y contenedores",
                "En qué se diferencia una máquina virtual de un contenedor.",
                &["hipervisor", "contenedor", "kernel"],
                &["virtualizacion"],
            ),
            lesson(
                "conceptos",
                "Imágenes y contenedores",
                "Los conceptos básicos y el primer contenedor.",
                &["imagen", "contenedor", "registro"],
                &["tools/docker/README.md", "conceptos"],
            ),
        ],
    ),
    module(
        "uso",
        "Uso diario",
        Basic,
        &[
            lesson(
                "comandos",
                "Comandos frecuentes",
                "Crear, inspeccionar y limpiar contenedores.",
                &["run", "ps", "logs", "exec"],
                &["cheat", "comandos"],
            ),
            lesson(
                "volumenes",
                "Datos que sobreviven",
                "Volúmenes y montajes.",
                &["volumen", "bind mount"],
                &["volumenes"],
            )
            .within("dockerfile", "datos que sobreviven"),
        ],
    ),
    module(
        "imagenes",
        "Construir imágenes",
        Intermediate,
        &[
            lesson(
                "dockerfile",
                "Dockerfile",
                "Describir una imagen paso a paso.",
                &["FROM", "COPY", "CMD", "capas"],
                &["dockerfile y compose", "dockerfile"],
            ),
            lesson(
                "etapas",
                "Construcción en etapas",
                "Imágenes finales pequeñas.",
                &["multi-stage", "AS build"],
                &["multi stage"],
            )
            .within("dockerfile", "construccion en etapas"),
        ],
    ),
    module(
        "compose",
        "Docker Compose",
        Intermediate,
        &[lesson(
            "compose",
            "Varios servicios con Compose",
            "Levantar aplicación y base de datos juntas.",
            &["services", "depends_on", "red"],
            &["compose"],
        )
        .within("dockerfile", "compose")],
    ),
    module(
        "produccion",
        "Producción",
        Advanced,
        &[
            lesson(
                "seguridad",
                "Seguridad y límites",
                "Usuario sin privilegios, recursos y análisis de imágenes.",
                &["USER", "límites", "escaneo"],
                &["seguridad"],
            ),
            lesson(
                "orquestacion",
                "Orquestación",
                "Muchos contenedores en varios servidores.",
                &["réplica", "servicio", "Kubernetes"],
                &["orquestacion", "kubernetes", "swarm"],
            ),
        ],
    ),
];

pub const LINUX: &[ModuleSpec] = &[
    module(
        "fundamentos",
        "Fundamentos",
        Fundamentals,
        &[
            lesson(
                "sistema",
                "Las piezas de un sistema Linux",
                "Kernel, distribución, shell y directorios principales.",
                &["kernel", "distribución", "/etc"],
                &["linux/README.md", "distribuciones"],
            ),
            lesson(
                "comandos",
                "Comandos esenciales",
                "Información del sistema, archivos y búsqueda.",
                &["ls", "cp", "find"],
                &["linux/command/README.md", "comandos"],
            ),
        ],
    ),
    module(
        "archivos",
        "Permisos y procesos",
        Basic,
        &[
            lesson(
                "permisos",
                "Permisos",
                "Quién puede leer, escribir y ejecutar.",
                &["rwx", "chmod", "chown"],
                &["permisos"],
            ),
            lesson(
                "procesos",
                "Procesos",
                "Ver y controlar lo que se está ejecutando.",
                &["ps", "kill", "señal"],
                &["procesos"],
            )
            .within("permisos", "procesos"),
            lesson(
                "tuberias",
                "Tuberías y redirecciones",
                "Encadenar comandos pequeños.",
                &["|", ">", "stdin"],
                &["tuberias"],
            )
            .within("permisos", "tuberias y redirecciones"),
        ],
    ),
    module(
        "editor",
        "Editar en la terminal",
        Basic,
        &[lesson(
            "vim",
            "Vim",
            "Modos, movimientos y el lenguaje verbo + objeto.",
            &["modo normal", "movimiento", "operador"],
            &["vim"],
        )],
    ),
    module(
        "administracion",
        "Administración",
        Intermediate,
        &[
            lesson(
                "servicios",
                "Servicios con systemd",
                "Arrancar, detener y consultar servicios.",
                &["systemctl", "journalctl", "unidad"],
                &["servicios", "systemd"],
            )
            .within("permisos", "servicios con systemd"),
            lesson(
                "arranque",
                "Arranque dual",
                "Convivir con otro sistema y reparar el arranque.",
                &["UEFI", "partición", "gestor de arranque"],
                &["dual boot"],
            ),
        ],
    ),
    module(
        "redes",
        "Redes",
        Intermediate,
        &[
            lesson(
                "redes",
                "LAN, Wi-Fi y Samba",
                "Configurar y diagnosticar una conexión.",
                &["ip", "Wi-Fi", "Samba"],
                &["lan wi fi samba", "redes"],
            ),
            lesson(
                "cortafuegos",
                "Cortafuegos con iptables",
                "Decidir qué tráfico entra y sale.",
                &["tabla", "cadena", "regla"],
                &["iptables", "cortafuegos"],
            ),
        ],
    ),
    module(
        "seguridad",
        "Seguridad",
        Advanced,
        &[
            lesson(
                "seguridad",
                "Principios de seguridad",
                "Confidencialidad, integridad y disponibilidad.",
                &["tríada CIA", "ataque", "mínimo privilegio"],
                &["security/README.md", "seguridad"],
            ),
            lesson(
                "ciberseguridad",
                "Introducción a la ciberseguridad",
                "Qué estudiar y en qué orden.",
                &["OSINT", "redes", "laboratorio"],
                &[
                    "introduccionciberseguridad",
                    "introduccion a ciberseguridad",
                    "ciberseguridad",
                ],
            ),
            lesson(
                "hardening",
                "Hardening básico",
                "Reducir la superficie de ataque de un equipo.",
                &["SSH", "ufw", "copias"],
                &["hardening"],
            ),
        ],
    ),
];

pub const LATEX: &[ModuleSpec] = &[
    module(
        "fundamentos",
        "Fundamentos",
        Fundamentals,
        &[
            lesson(
                "introduccion",
                "Qué son TeX y LaTeX",
                "Un documento descrito con texto y compilado.",
                &["TeX", "distribución", "compilar"],
                &["latex/README.md", "introduccion"],
            ),
            lesson(
                "primer-documento",
                "Hola LaTeX",
                "El documento mínimo que compila.",
                &["\\documentclass", "\\begin{document}"],
                &["primer documento"],
            )
            .within("introduccion", "hola latex"),
            lesson(
                "compilacion",
                "Compilación",
                "Del .tex al PDF.",
                &["pdflatex", "latexmk"],
                &["compilacion"],
            )
            .within("introduccion", "compilacion"),
        ],
    ),
    module(
        "contenido",
        "Escribir contenido",
        Basic,
        &[
            lesson(
                "estructura",
                "Estructura de un documento",
                "Secciones, índice y preámbulo.",
                &["\\section", "preámbulo", "paquete"],
                &["estructura"],
            )
            .within("introduccion", "estructura de un documento"),
            lesson(
                "listas",
                "Listas",
                "Numeradas, con viñetas y anidadas.",
                &["itemize", "enumerate"],
                &["listas"],
            )
            .within("introduccion", "listas"),
            lesson(
                "matematicas",
                "Matemáticas",
                "Fórmulas en línea y destacadas.",
                &["$…$", "equation", "\\frac"],
                &["matematicas"],
            )
            .within("introduccion", "matematicas"),
            lesson(
                "figuras",
                "Imágenes y tablas",
                "Elementos flotantes con título y referencia.",
                &["figure", "tabular", "\\label"],
                &["imagenes", "tablas"],
            )
            .within("introduccion", "imagenes y tablas"),
        ],
    ),
    module(
        "documentos",
        "Documentos largos",
        Intermediate,
        &[
            lesson(
                "errores",
                "Errores comunes",
                "Leer el registro y encontrar la causa.",
                &["log", "entorno sin cerrar"],
                &["errores"],
            )
            .within("introduccion", "errores comunes"),
            lesson(
                "bibliografia",
                "Bibliografía y citas",
                "Referencias consistentes y automáticas.",
                &["BibTeX", "\\cite"],
                &["bibliografia"],
            ),
        ],
    ),
    module(
        "proyectos",
        "Proyectos integradores",
        Projects,
        &[lesson(
            "informe",
            "Un informe completo",
            "Portada, índice, figuras y bibliografía en un mismo documento.",
            &["plantilla", "archivos múltiples"],
            &["informe", "tesis"],
        )],
    ),
];
