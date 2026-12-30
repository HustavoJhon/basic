<a id="readme-top"></a>

<div align="center">

<br />
<img src="./assets/ghost.svg" alt="Logo de basic" width="80" height="80" />
<h3>basic</h3>
<p>
  Vault de Markdown para aprendizaje y conocimiento personal,
  con una TUI propia para indexar, explorar, repasar y practicar código.
</p>

**Español** | [English](README.en.md)

[![stars](https://img.shields.io/github/stars/hustavojhon/basic?style=for-the-badge&logo=github&label=Stars&color=F5C518)](https://github.com/hustavojhon/basic/stargazers)
[![CI](https://img.shields.io/github/actions/workflow/status/hustavojhon/basic/ci.yml?branch=main&style=for-the-badge&label=CI)](https://github.com/hustavojhon/basic/actions/workflows/ci.yml)

<img src="./assets/demo/inicio.gif" alt="Recorrido por las cinco pantallas de BASIC: Inicio, Aprender, Code Lab, Roadmap y Teclado" width="900" />

</div>

---

## Tabla de contenidos

- [Acerca del proyecto](#acerca-del-proyecto)
- [Demostración](#demostración)
- [Inicio rápido](#inicio-rápido)
- [Qué incluye](#qué-incluye)
- [Estructura](#estructura)
- [Documentación](#documentación)
- [Tecnologías](#tecnologías)
- [Contenido por sección](#contenido-por-sección)
- [Recursos de aprendizaje](#recursos-de-aprendizaje)
- [Contacto](#contacto)

---

## Acerca del proyecto

Este repositorio es dos cosas a la vez:

1. **Un vault de Markdown** (compatible con Obsidian) donde guardo apuntes de
   arquitectura, desarrollo, Linux, herramientas y aprendizaje en general.
2. **BASIC**, una aplicación de terminal escrita en Rust que indexa ese vault,
   lo convierte en rutas de aprendizaje ordenadas por tecnología y ofrece búsqueda,
   repaso espaciado, Pomodoro, progreso y un laboratorio de código (Code Lab)
   con ejercicios reales de JavaScript, TypeScript, Python, C#, C++, Rust, Java,
   HTML/CSS, SQL y Linux, y una sección para practicar mecanografía.

El principio central es simple: **Markdown es la fuente de verdad; SQLite es
solo un índice y un registro de estado**. La aplicación nunca reescribe una
nota existente y la base de datos puede reconstruirse escaneando el vault.

---

## Demostración

Las grabaciones usan dos semanas de actividad de ejemplo, no datos reales.

### Aprender

Rutas ordenadas por tecnología. Cada lección enlaza su explicación y sus ejercicios.

<img src="./assets/demo/aprender.gif" alt="Elegir una tecnología, buscar SQL, recorrer su ruta y abrir una lección" width="900" />

### Code Lab

Filtrar por lenguaje y dificultad, escribir la solución y ejecutar los casos de prueba.

<img src="./assets/demo/codelab.gif" alt="Filtrar ejercicios de SQL, escribir una consulta con CASE y superar los casos de prueba" width="900" />

### Roadmap

Qué aprender para cada profesión, el dominio por tecnología y la actividad del año.

<img src="./assets/demo/roadmap.gif" alt="Mapas de carrera, progreso por tecnología y mapa de actividad" width="900" />

### Teclado

Mecanografía con teclado en pantalla, ritmo por tramos y teclas débiles. La sesión está acelerada.

<img src="./assets/demo/teclado.gif" alt="Sesión de mecanografía de 25 palabras y su resultado" width="900" />

---

## Inicio rápido

```bash
cd tui
cargo build --release
./target/release/basic config init
./target/release/basic index
./target/release/basic tui
```

La guía completa de comandos, atajos, configuración y arquitectura está en
[`tui/README.md`](tui/README.md). Para verificar el entorno sin abrir la
interfaz: `basic doctor --strict`.

---

## Qué incluye

### BASIC TUI (F2–F36)

- Interfaz Ratatui minimalista con tema Gruvbox Dark:
  barra de secciones, barra de estado contextual, búsqueda global, menú de acciones y
  ayuda por pantalla, adaptable de 160 a menos de 70 columnas.
- Indexado incremental con FTS5 e insensible a acentos.
- Explorador, búsqueda difusa y de contenido, visor Markdown y creación
  segura de notas.
- Rutas de aprendizaje para inglés y 17 tecnologías: módulos y lecciones numerados,
  enlazados con los documentos que ya existen y con los huecos a la vista.
- Mapas de carrera: qué aprender para ser frontend, backend, full stack, DevOps y más.
- Progreso y dominio por tecnología, Pomodoro con persistencia y heatmap.
- Repaso opcional tipo SM-2 para notas y conceptos.
- Curso de inglés: 85 lecciones con vocabulario por temas, lecturas con preguntas y práctica escribiendo.
- Mecanografía con textos en español, inglés y código, pruebas de 1 a 3 minutos, teclado en pantalla y teclas débiles.

### Code Lab

- Ejercicios de JavaScript, TypeScript, Python, C#, C++, Rust, Java, HTML/CSS, SQL y Linux vinculados a su lección, de fácil a difícil.
- Catálogo declarativo con semilla idempotente.
- Pantalla tipo IDE con editor resaltado, panel de salida plegable, borradores y ejecución síncrona con las herramientas instaladas
  (Node.js, Python, .NET, g++, rustc, JDK, Bash o Chromium) en un workspace temporal fuera del vault.
- Casos de prueba visibles y ocultos, timeouts y solución solo bajo petición.
- Dificultad, progreso de lecciones, intentos y conceptos con repaso SM-2.
- Notas enlazadas en el vault con navegación inversa al origen.
- Objetivos diarios configurables e informes Markdown/JSON.

Los detalles de cada fase están en [`docs/design/`](docs/design/).

---

## Estructura

```text
basic/
├── tui/                   # aplicación BASIC (Rust, Ratatui, SQLite)
│   ├── src/               # dominio, app, infra, ui y code_lab
│   ├── migrations/        # esquema SQLite versionado (v1–v8)
│   ├── tests/             # pruebas de extremo a extremo del CLI
│   └── README.md          # guía de uso y arquitectura
├── docs/design/           # auditorías y decisiones de cada fase
├── arquitecture/          # patrones y principios de arquitectura
├── development/           # lenguajes y frameworks
│   ├── api/               # diseño y consumo de APIs
│   ├── javascript/        # JavaScript moderno (ES6+)
│   ├── typescript/        # TypeScript: tipos, genéricos y asincronía
│   ├── html-css/          # HTML y CSS, con 12 lecciones de cada uno
│   ├── python/            # Python: fundamentos, colecciones y módulos
│   ├── csharp/            # C#: POO, LINQ, asincronía y ASP.NET
│   ├── cpp/               # C++20: 41 lecciones, de la memoria a los hilos
│   ├── java/              # Java: POO, colecciones, streams y concurrencia
│   ├── rust/              # Rust: ownership, traits y concurrencia
│   ├── sql/               # SQL: 38 lecciones, de SELECT a índices y diseño
│   ├── php/               # ejercicios y plantillas en PHP
│   └── rocketbot/         # automatización con Rocketbot
├── learning/              # tecnologías emergentes y especializadas
│   ├── blockchain/        # fundamentos de blockchain
│   └── latex/             # composición tipográfica
├── tools/                 # herramientas de desarrollo
│   ├── docker/            # contenedores y Docker Compose
│   ├── git/               # control de versiones
│   └── github/            # workflows y GitHub Actions
├── linux/                 # Linux: 45 lecciones, de la terminal a los contenedores
│   ├── terminal/          # rutas, archivos y comodines
│   ├── texto/             # tuberías, grep, sed, awk y find
│   ├── scripts/           # Bash, de la primera variable a scripts fiables
│   ├── sistema/           # permisos, servicios, discos y copias
│   ├── red/               # direcciones, puertos y SSH
│   ├── proyectos/         # analizar registros y hacer copias
│   ├── command/           # comandos esenciales
│   ├── security/          # seguridad en sistemas
│   └── vim/               # editor Vim/Neovim
├── resources/             # material de apoyo (notas, cursos, PDFs)
├── assets/                # imágenes del repositorio
└── .github/workflows/     # CI: fmt, clippy, tests y build release
```

---

## Documentación

| Documento | Contenido |
|---|---|
| [`tui/README.md`](tui/README.md) | Instalación, comandos, atajos, configuración y arquitectura |
| [`docs/README.md`](docs/README.md) | Índice de la documentación de diseño |
| [`docs/design/F0-audit.md`](docs/design/F0-audit.md) | Auditoría inicial y arquitectura aprobada |
| [`docs/design/F12-audit.md`](docs/design/F12-audit.md) | Estabilización y hoja de ruta |
| [`docs/design/`](docs/design/) | Diseño de las fases F13–F36 |

---

## Tecnologías

<div align="left">

![Rust](https://img.shields.io/badge/Rust-000000?style=flat-square&logo=rust&logoColor=white&labelColor=DEA584)
![SQLite](https://img.shields.io/badge/SQLite-003B57?style=flat-square&logo=sqlite&logoColor=white&labelColor=003B57)
![JavaScript](https://img.shields.io/badge/JavaScript-F7DF1E?style=flat-square&logo=javascript&logoColor=black&labelColor=F7DF1E)
![Java](https://img.shields.io/badge/Java-ED8B00?style=flat-square&logo=openjdk&logoColor=white&labelColor=ED8B00)
![Go](https://img.shields.io/badge/Go-00ADD8?style=flat-square&logo=go&logoColor=white&labelColor=00ADD8)
![C#](https://img.shields.io/badge/C%23-239120?style=flat-square&logo=csharp&logoColor=white&labelColor=239120)
![Bash](https://img.shields.io/badge/Bash-4EAA25?style=flat-square&logo=gnu-bash&logoColor=white&labelColor=4EAA25)

</div>

<div align="left">

![Ratatui](https://img.shields.io/badge/Ratatui-7B3FE4?style=flat-square&logo=ratatui&logoColor=white&labelColor=7B3FE4)
![Docker](https://img.shields.io/badge/Docker-2496ED?style=flat-square&logo=docker&logoColor=white&labelColor=2496ED)
![Git](https://img.shields.io/badge/Git-F05032?style=flat-square&logo=git&logoColor=white&labelColor=F05032)
![Vim](https://img.shields.io/badge/Vim-019733?style=flat-square&logo=vim&logoColor=white&labelColor=019733)
![Neovim](https://img.shields.io/badge/Neovim-57A64A?style=flat-square&logo=neovim&logoColor=white&labelColor=57A64A)
![Obsidian](https://img.shields.io/badge/Obsidian-7C3AED?style=flat-square&logo=obsidian&logoColor=white&labelColor=7C3AED)

</div>

---

## Contenido por sección

### Arquitecture

Guía numerada de las [11 arquitecturas más usadas](arquitecture/README.md), con
una tabla para elegir, principios SOLID y patrones de diseño.

### Development

| Tema | Descripción |
|---|---|
| **API** | Estilos, diseño REST y autenticación |
| **JavaScript** | Desde fundamentos hasta POO, asincronía y ejercicios (ES6+) |
| **TypeScript** | Tipos, uniones, genéricos, validación y asincronía |
| **HTML y CSS** | Estructura, formularios, accesibilidad, Flexbox, Grid y un portafolio |
| **Python** | Fundamentos, colecciones, clases, excepciones, pruebas y asyncio |
| **C#** | Fundamentos, POO, LINQ, asincronía y una API con ASP.NET |
| **C++** | C++20: memoria, clases, biblioteca estándar, plantillas, hilos y dos proyectos |
| **Java** | Fundamentos, POO, records, colecciones, streams y concurrencia |
| **Rust** | Ownership, enums, errores, traits, lifetimes y concurrencia |
| **SQL** | Consultas, `JOIN`, ventanas, diseño, transacciones, índices y dos proyectos |
| **PHP** | Fundamentos, PDO y una plantilla web de práctica |
| **Rocketbot** | Automatización de tareas y procesos |

### Learning

- **Blockchain**: hash, consenso, claves y un ejemplo práctico.
- **LaTeX**: composición tipográfica y documentación técnica.

### Tools

- **Docker**: contenedores, Dockerfile y Compose.
- **Git**: control de versiones, ramas y conflictos.
- **GitHub**: pull requests y Actions.

### Linux

- **Terminal y texto**: archivos, tuberías, `grep`, `sed`, `awk` y `find`.
- **Scripts**: Bash, de las variables a scripts que no fallan en silencio.
- **Sistema y red**: permisos, servicios, discos, copias, SSH y cortafuegos.
- **Seguridad**: hardening, cifrado, contenedores y buenas prácticas.
- **Vim/Neovim**: productividad en el editor.

> Cada sección tiene su propio índice en `README.md` dentro de su carpeta (`development/`, `linux/`, `tools/`, `learning/`, `resources/`, `arquitecture/`, `docs/`).

---

## Recursos de aprendizaje

- [Project Based Learning](https://github.com/practical-tutorials/project-based-learning) — aprende construyendo proyectos reales.
- [Coddy.tech](https://coddy.tech/) — cursos interactivos.
- [Guía de entrevistas de programación](https://github.com/DevCaress/guia-entrevistas-de-programacion) — preparación técnica.
- [Programación en Java](https://www.politecnicodecolombia.edu.co/diplomados-virtuales-gratis/escuela-de-informacion/programacion-en-java.html) — diplomados virtuales gratis.

---

## Contacto

[hustavojhon](https://github.com/hustavojhon)

<div align="center">

**[Volver arriba](#readme-top)**

</div>
