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
                "diferencias",
                "Ver qué ha cambiado",
                "status y diff antes de cada commit.",
                &["status", "diff", "--staged"],
                &["tools/git/diferencias.md"],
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
                &["tools/git/conflictos.md", "conflictos"],
            ),
            lesson(
                "stash",
                "Guardar cambios a medias",
                "Apartar el trabajo para atender otra cosa.",
                &["stash", "pop", "worktree"],
                &["tools/git/stash.md"],
            ),
        ],
    ),
    module(
        "deshacer",
        "Deshacer cambios",
        Intermediate,
        &[
            lesson(
                "reset-revert",
                "reset y revert",
                "Volver atrás sin perder trabajo ajeno.",
                &["reset", "revert", "HEAD"],
                &["reset revert"],
            ),
            lesson(
                "recuperar",
                "Recuperar trabajo perdido",
                "Encontrar commits que parecían borrados.",
                &["reflog", "restore", "detached HEAD"],
                &["tools/git/recuperar.md"],
            ),
        ],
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
                "remotos",
                "Remotos: fetch, pull y push",
                "Compartir commits sin pisar los de otros.",
                &["origin", "fetch", "push"],
                &["tools/git/remotos.md"],
            ),
            lesson(
                "pull-requests",
                "Pull requests",
                "Proponer, revisar y fusionar cambios.",
                &["pull request", "revisión", "squash"],
                &["pull requests"],
            ),
            lesson(
                "etiquetas",
                "Etiquetas y versiones",
                "Marcar qué código se publicó.",
                &["tag", "versionado semántico", "release"],
                &["tools/git/etiquetas.md"],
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
                &["tools/github/actions.md", "actions"],
            ),
            lesson(
                "hooks",
                "Hooks",
                "Comprobaciones automáticas en tu equipo.",
                &["pre-commit", "commit-msg", "hooksPath"],
                &["tools/git/hooks.md"],
            ),
        ],
    ),
    module(
        "historial",
        "Dominar el historial",
        Advanced,
        &[
            lesson(
                "buscar",
                "Investigar el historial",
                "Quién cambió algo, cuándo y qué commit lo rompió.",
                &["log -S", "blame", "bisect"],
                &["tools/git/buscar.md"],
            ),
            lesson(
                "historial",
                "Reescribir el historial",
                "Cuándo es seguro y cuándo no.",
                &["amend", "rebase -i", "force-with-lease"],
                &["tools/git/historial.md", "reescribir historial"],
            ),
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
                &["tools/docker/volumenes.md", "volumenes"],
            ),
            lesson(
                "redes",
                "Puertos y redes",
                "Publicar un servicio y unir contenedores por su nombre.",
                &["-p", "red", "0.0.0.0"],
                &["tools/docker/redes.md"],
            ),
            lesson(
                "depurar",
                "Encontrar fallos",
                "Por qué se cierra, no responde o llena el disco.",
                &["código de salida", "exec", "inspect"],
                &["tools/docker/depurar.md"],
            ),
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
            lesson(
                "optimizar",
                "Imágenes pequeñas y rápidas",
                "Aprovechar la caché y dejar fuera lo que sobra.",
                &["capa", ".dockerignore", "imagen base"],
                &["tools/docker/optimizar_imagenes.md"],
            ),
        ],
    ),
    module(
        "compose",
        "Docker Compose",
        Intermediate,
        &[
            lesson(
                "compose",
                "Varios servicios con Compose",
                "Levantar aplicación y base de datos juntas.",
                &["services", "depends_on", "red"],
                &["tools/docker/compose.md", "compose"],
            ),
            lesson(
                "configuracion",
                "Configuración y secretos",
                "La misma imagen en todas partes, con datos distintos.",
                &["ENV", "ARG", "secreto"],
                &["tools/docker/configuracion.md"],
            ),
        ],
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
                &["tools/docker/seguridad.md", "seguridad"],
            ),
            lesson(
                "registros",
                "Publicar imágenes",
                "Etiquetas, registros y varias arquitecturas.",
                &["registro", "etiqueta", "digest"],
                &["tools/docker/registros.md"],
            ),
            lesson(
                "orquestacion",
                "Orquestación",
                "Muchos contenedores en varios servidores.",
                &["réplica", "servicio", "Kubernetes"],
                &[
                    "tools/docker/orquestacion.md",
                    "orquestacion",
                    "kubernetes",
                    "swarm",
                ],
            ),
        ],
    ),
    module(
        "proyectos",
        "Proyectos integradores",
        Projects,
        &[lesson(
            "proyecto",
            "Una API con su base de datos",
            "Imagen, salud, secretos y datos que sobreviven.",
            &["healthcheck", "volumen", "secreto"],
            &["tools/docker/proyecto.md"],
        )],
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
                &["kernel", "distribución", "/etc", "/var"],
                &["linux/README.md", "distribuciones"],
            )
            .lab("linux-sistema")
            .practice(&["linux-hola", "linux-distribucion"]),
            lesson(
                "terminal",
                "La terminal y la ayuda",
                "Partes de un comando, manuales y teclas útiles.",
                &["shell", "opción", "man", "código de salida"],
                &["linux/terminal/terminal.md"],
            )
            .lab("linux-terminal")
            .practice(&["linux-resultado", "linux-tipo-comando"]),
            lesson(
                "rutas",
                "Rutas y directorios",
                "Moverse por el sistema de archivos.",
                &["ruta absoluta", "ruta relativa", "~", ".."],
                &["linux/terminal/rutas.md"],
            )
            .lab("linux-rutas")
            .practice(&["linux-partes-ruta", "linux-ir-y-volver"]),
            lesson(
                "comandos",
                "Comandos esenciales",
                "Información del sistema, archivos y búsqueda.",
                &["ls", "cp", "find"],
                &["linux/command/README.md", "comandos"],
            )
            .lab("linux-comandos")
            .practice(&["linux-ocultos", "linux-mas-grande"]),
            lesson(
                "archivos",
                "Crear, copiar, mover y borrar",
                "Trabajar con archivos y enlaces.",
                &["mv", "rm -r", "enlace simbólico", "enlace duro"],
                &["linux/terminal/archivos.md"],
            )
            .lab("linux-archivos")
            .practice(&[
                "linux-crear-arbol",
                "linux-renombrar",
                "linux-enlace-version",
            ]),
            lesson(
                "comodines",
                "Comodines y comillas",
                "Lo que hace la shell antes de ejecutar.",
                &["*", "?", "comillas dobles", "comillas simples"],
                &["linux/terminal/comodines.md"],
            )
            .lab("linux-comodines")
            .practice(&["linux-comodin-fotos", "linux-comillas"]),
            lesson(
                "leer",
                "Leer archivos",
                "Ver, seguir y comparar su contenido.",
                &["less", "tail -f", r#"\r"#],
                &["linux/terminal/leer.md"],
            )
            .lab("linux-leer")
            .practice(&["linux-lineas-centro", "linux-quitar-cr"]),
        ],
    ),
    module(
        "texto",
        "Procesar texto",
        Basic,
        &[
            lesson(
                "tuberias",
                "Tuberías y redirecciones",
                "Encadenar comandos pequeños.",
                &["stdin, stdout, stderr", "|", ">", "2>"],
                &["linux/texto/tuberias.md", "tuberias"],
            )
            .lab("linux-tuberias")
            .practice(&[
                "linux-separar-errores",
                "linux-tee",
                "linux-orden-redireccion",
            ]),
            lesson(
                "grep",
                "Buscar con grep",
                "Encontrar líneas y expresiones regulares.",
                &["grep", "-v", "-r", "expresión regular"],
                &["linux/texto/grep.md"],
            )
            .lab("linux-grep")
            .practice(&["linux-grep-contar", "linux-grep-ip", "linux-grep-config"]),
            lesson(
                "filtros",
                "Ordenar, contar y recortar",
                "sort, uniq, cut, tr y comm.",
                &["sort", "uniq", "cut", "tr"],
                &["linux/texto/filtros.md"],
            )
            .lab("linux-filtros")
            .practice(&[
                "linux-frecuentes",
                "linux-ordenar-columna",
                "linux-solo-en-uno",
            ]),
            lesson(
                "sed",
                "Cambiar texto con sed",
                "Sustituir, borrar y seleccionar líneas.",
                &["s/a/b/", "g", "-i"],
                &["linux/texto/sed.md"],
            )
            .lab("linux-sed")
            .practice(&["linux-sed-puerto", "linux-sed-fechas"]),
            lesson(
                "awk",
                "Columnas con awk",
                "Filtrar, sumar y agrupar por columnas.",
                &["$1", "$NF", "NR", "END"],
                &["linux/texto/awk.md"],
            )
            .lab("linux-awk")
            .practice(&["linux-awk-suma", "linux-awk-grupos", "linux-awk-unir"]),
            lesson(
                "find",
                "Encontrar archivos",
                "Buscar y actuar con find y xargs.",
                &["-type f", "-mtime +30", "-exec", "xargs"],
                &["linux/texto/find.md"],
            )
            .lab("linux-find")
            .practice(&[
                "linux-find-extension",
                "linux-find-viejos",
                "linux-find-xargs",
            ]),
        ],
    ),
    module(
        "archivos",
        "Permisos y procesos",
        Basic,
        &[
            lesson(
                "usuarios",
                "Usuarios, grupos y sudo",
                "Quién eres y qué puedes hacer.",
                &["root", "grupo", "sudo", "/etc/passwd"],
                &["linux/sistema/usuarios.md"],
            )
            .lab("linux-usuarios")
            .practice(&["linux-usuarios-reales", "linux-en-grupo"]),
            lesson(
                "permisos",
                "Permisos",
                "Quién puede leer, escribir y ejecutar.",
                &["rwx", "chmod", "chown"],
                &[
                    "linux/sistema/permisos.md",
                    "linux/command/permisos_y_procesos.md",
                    "permisos",
                ],
            )
            .lab("linux-permisos")
            .practice(&["linux-chmod-privado", "linux-chmod-arbol"]),
            lesson(
                "permisos-especiales",
                "Permisos especiales",
                "umask, setuid, directorios compartidos y ACL.",
                &["umask", "setuid", "sticky", "ACL"],
                &["linux/sistema/permisos_especiales.md"],
            )
            .lab("linux-permisos-especiales")
            .practice(&["linux-umask", "linux-compartido"]),
            lesson(
                "procesos",
                "Procesos",
                "Ver y controlar lo que se está ejecutando.",
                &["PID", "señal", "TERM", "KILL"],
                &["linux/sistema/procesos.md", "procesos"],
            )
            .lab("linux-procesos")
            .practice(&["linux-segundo-plano", "linux-terminar"]),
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
            &["modo normal", "modo insertar", "operador", "movimiento"],
            &["vim"],
        )
        .lab("linux-vim")
        .practice(&["linux-vim-sustituir", "linux-vimrc"])],
    ),
    module(
        "scripts",
        "Scripts de Bash",
        Intermediate,
        &[
            lesson(
                "script",
                "Tu primer script",
                "Variables, cuentas y entorno.",
                &["#!", "$( )", "export", "PATH"],
                &["linux/scripts/primer_script.md"],
            )
            .lab("linux-script")
            .practice(&[
                "linux-script-variables",
                "linux-aritmetica",
                "linux-exportar",
            ]),
            lesson(
                "condiciones",
                "Condiciones",
                "Decidir con if, [[ ]] y case.",
                &["[[ ]]", "(( ))", "-f, -d", "case"],
                &["linux/scripts/condiciones.md"],
            )
            .lab("linux-condiciones")
            .practice(&[
                "linux-que-es",
                "linux-comparar-numeros",
                "linux-case-extension",
            ]),
            lesson(
                "bucles",
                "Bucles",
                "Repetir con archivos, líneas y números.",
                &["for", "while read", "break"],
                &["linux/scripts/bucles.md"],
            )
            .lab("linux-bucles")
            .practice(&["linux-for-archivos", "linux-while-read", "linux-reintentar"]),
            lesson(
                "funciones",
                "Argumentos y funciones",
                "Recibir datos y repartir el trabajo.",
                &["$1, $#", r#""$@""#, "local", "getopts"],
                &["linux/scripts/funciones.md"],
            )
            .lab("linux-funciones")
            .practice(&[
                "linux-comprobar-argumentos",
                "linux-funcion-local",
                "linux-getopts",
            ]),
            lesson(
                "expansiones",
                "Texto y listas en Bash",
                "Cortar textos, listas y diccionarios.",
                &["${v%.txt}", "${v##*/}", "${v:-x}", "array"],
                &["linux/scripts/expansiones.md"],
            )
            .lab("linux-expansiones")
            .practice(&[
                "linux-extension",
                "linux-lista-argumentos",
                "linux-diccionario",
            ]),
            lesson(
                "robustez",
                "Scripts que no fallan en silencio",
                "Errores, limpieza y archivos a medias.",
                &["set -e", "set -u", "pipefail", "trap"],
                &["linux/scripts/robustos.md"],
            )
            .lab("linux-robustez")
            .practice(&["linux-set-e", "linux-trap", "linux-escritura-segura"]),
        ],
    ),
    module(
        "administracion",
        "Administración",
        Intermediate,
        &[
            lesson(
                "paquetes",
                "Instalar y actualizar programas",
                "Gestores de paquetes y otras formas.",
                &["repositorio", "dependencia", "Flatpak"],
                &["linux/sistema/paquetes.md"],
            )
            .lab("linux-paquetes")
            .practice(&["linux-gestor-paquetes", "linux-actualizables"]),
            lesson(
                "servicios",
                "Servicios con systemd",
                "Arrancar, detener y crear servicios.",
                &["systemctl", "unidad", "enable", "daemon-reload"],
                &["linux/sistema/servicios.md", "servicios", "systemd"],
            )
            .lab("linux-servicios")
            .practice(&["linux-unidad", "linux-servicios-fallidos"]),
            lesson(
                "registros",
                "Registros",
                "Saber qué ha pasado con journalctl y /var/log.",
                &["journalctl", "-u", "-b", "-p err"],
                &["linux/sistema/registros.md"],
            )
            .lab("linux-registros")
            .practice(&["linux-log-horas", "linux-fuerza-bruta"]),
            lesson(
                "programar",
                "Programar tareas",
                "cron, temporizadores y cerrojos.",
                &["cron", "temporizador", "flock"],
                &["linux/sistema/programar.md"],
            )
            .lab("linux-programar")
            .practice(&["linux-cron-linea", "linux-flock"]),
            lesson(
                "discos",
                "Discos y montaje",
                "Particiones, espacio y fstab.",
                &["partición", "montar", "/etc/fstab", "UUID"],
                &["linux/sistema/discos.md"],
            )
            .lab("linux-discos")
            .practice(&["linux-disco-lleno", "linux-ocupacion", "linux-fstab"]),
            lesson(
                "inicio",
                "Cómo arranca Linux",
                "De la UEFI al inicio de sesión, y cómo repararlo.",
                &["UEFI", "initramfs", "target"],
                &["linux/sistema/arranque.md"],
            )
            .lab("linux-inicio")
            .practice(&["linux-cmdline", "linux-arranque-lento"]),
            lesson(
                "arranque",
                "Arranque dual",
                "Convivir con otro sistema y reparar el arranque.",
                &["UEFI", "partición EFI", "gestor de arranque"],
                &["dual boot"],
            )
            .lab("linux-arranque")
            .practice(&["linux-particiones", "linux-copia-previa"]),
            lesson(
                "copias",
                "Comprimir y hacer copias",
                "tar, rsync y copias con versiones.",
                &["tar", "rsync", "3-2-1"],
                &["linux/sistema/copias.md"],
            )
            .lab("linux-copias")
            .practice(&["linux-tar-crear", "linux-verificar-copia", "linux-rotar"]),
            lesson(
                "recursos",
                "Rendimiento del sistema",
                "Averiguar qué recurso falta.",
                &["carga", "available", "swap", "OOM"],
                &["linux/sistema/recursos.md"],
            )
            .lab("linux-recursos")
            .practice(&["linux-memoria", "linux-proceso-goloso"]),
        ],
    ),
    module(
        "redes",
        "Redes",
        Intermediate,
        &[
            lesson(
                "red",
                "Direcciones, rutas y nombres",
                "Cómo se llega a otro equipo y cómo diagnosticarlo.",
                &["IP", "puerta de enlace", "DNS", "puerto"],
                &["linux/red/basica.md"],
            )
            .lab("linux-red")
            .practice(&["linux-hosts", "linux-ip-valida"]),
            lesson(
                "redes",
                "LAN, Wi-Fi y Samba",
                "Configurar y diagnosticar una conexión.",
                &["ip", "SSID", "Samba"],
                &["lan wi fi samba", "redes"],
            )
            .lab("linux-redes")
            .practice(&["linux-interfaces", "linux-samba-recursos"]),
            lesson(
                "conexiones",
                "Puertos, conexiones y curl",
                "Qué escucha, quién conecta y qué responde.",
                &["ss", "curl", "0.0.0.0"],
                &["linux/red/conexiones.md"],
            )
            .lab("linux-conexiones")
            .practice(&["linux-puertos-abiertos", "linux-cabeceras-http"]),
            lesson(
                "ssh",
                "SSH",
                "Claves, configuración, copias y túneles.",
                &["clave privada", "clave pública", "known_hosts", "ProxyJump"],
                &["linux/red/ssh.md"],
            )
            .lab("linux-ssh")
            .practice(&["linux-ssh-config", "linux-ssh-permisos"]),
            lesson(
                "cortafuegos",
                "Cortafuegos con iptables",
                "Decidir qué tráfico entra y sale.",
                &["tabla", "cadena", "regla", "política"],
                &["iptables", "cortafuegos"],
            )
            .lab("linux-cortafuegos")
            .practice(&["linux-reglas-puertos", "linux-primera-regla"]),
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
                &[
                    "confidencialidad",
                    "integridad",
                    "disponibilidad",
                    "mínimo privilegio",
                ],
                &["security/README.md", "seguridad"],
            )
            .lab("linux-seguridad")
            .practice(&["linux-escribibles", "linux-integridad"]),
            lesson(
                "ciberseguridad",
                "Introducción a la ciberseguridad",
                "Qué estudiar y en qué orden.",
                &["OSINT", "phishing", "laboratorio"],
                &[
                    "introduccionciberseguridad",
                    "introduccion a ciberseguridad",
                    "ciberseguridad",
                ],
            )
            .lab("linux-ciberseguridad")
            .practice(&["linux-secretos", "linux-cabeceras-correo"]),
            lesson(
                "hardening",
                "Hardening básico",
                "Reducir la superficie de ataque.",
                &["hardening", "superficie de ataque", "sshd_config"],
                &["hardening"],
            )
            .lab("linux-hardening")
            .practice(&["linux-sshd-revisar", "linux-hardening-config"]),
            lesson(
                "cifrado",
                "Hashes, firmas y cifrado",
                "Comprobar, proteger y demostrar quién.",
                &["hash", "cifrado", "firma", "LUKS"],
                &["linux/sistema/cifrado.md"],
            )
            .lab("linux-cifrado")
            .practice(&["linux-verificar-descarga", "linux-contrasena"]),
            lesson(
                "contenedores",
                "Contenedores por dentro",
                "Namespaces, cgroups y capas.",
                &["namespace", "cgroup", "capa", "volumen"],
                &["linux/sistema/contenedores.md"],
            )
            .lab("linux-contenedores")
            .practice(&["linux-oomkilled", "linux-cgroup"]),
        ],
    ),
    module(
        "proyectos",
        "Proyectos",
        Projects,
        &[
            lesson(
                "proyecto-registros",
                "Analizar un registro web",
                "De unas órdenes sueltas a una herramienta.",
                &["explorar", "validar"],
                &["linux/proyectos/analizar_registros.md"],
            )
            .lab("linux-proyecto-registros")
            .practice(&["linux-resumen-estados", "linux-informe-registro"]),
            lesson(
                "proyecto-copias",
                "Copias con versiones",
                "Un script fiable, comprobado y programado.",
                &["copia atómica", "retención", "cerrojo"],
                &["linux/proyectos/copias_seguridad.md"],
            )
            .lab("linux-proyecto-copias")
            .practice(&["linux-copia-fecha", "linux-copia-incremental"]),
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
                "formato",
                "Texto y formato",
                "Énfasis, caracteres reservados y espacios.",
                &["\\emph", "párrafo", "verbatim"],
                &["learning/latex/formato.md"],
            ),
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
                &["learning/latex/matematicas.md", "matematicas"],
            ),
            lesson(
                "tablas",
                "Tablas",
                "Filas, columnas y líneas que ayudan a leer.",
                &["tabular", "booktabs", "multicolumn"],
                &["learning/latex/tablas.md"],
            ),
            lesson(
                "figuras",
                "Imágenes y figuras",
                "Elementos flotantes con título y referencia.",
                &["figure", "\\includegraphics", "\\caption"],
                &["learning/latex/figuras.md", "imagenes"],
            ),
        ],
    ),
    module(
        "documentos",
        "Documentos largos",
        Intermediate,
        &[
            lesson(
                "ecuaciones",
                "Varias ecuaciones, matrices y teoremas",
                "Alinear pasos y numerar resultados.",
                &["align", "pmatrix", "newtheorem"],
                &["learning/latex/ecuaciones.md"],
            ),
            lesson(
                "referencias",
                "Referencias cruzadas y enlaces",
                "Que LaTeX escriba los números.",
                &["\\label", "\\ref", "hyperref"],
                &["learning/latex/referencias.md"],
            ),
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
                &["learning/latex/bibliografia.md", "bibliografia"],
            ),
        ],
    ),
    module(
        "avanzado",
        "Más allá del texto",
        Advanced,
        &[
            lesson(
                "comandos",
                "Órdenes propias y paquetes",
                "Escribir una vez lo que se repite.",
                &["\\newcommand", "entorno", "paquete"],
                &["learning/latex/comandos.md"],
            ),
            lesson(
                "tikz",
                "Diagramas con TikZ",
                "Dibujos y gráficas escritos con código.",
                &["node", "draw", "pgfplots"],
                &["learning/latex/tikz.md"],
            ),
            lesson(
                "beamer",
                "Presentaciones con Beamer",
                "Diapositivas con las mismas herramientas.",
                &["frame", "overlay", "tema"],
                &["learning/latex/beamer.md"],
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
            &["learning/latex/informe.md", "informe", "tesis"],
        )],
    ),
];
