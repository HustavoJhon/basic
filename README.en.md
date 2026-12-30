<a id="readme-top"></a>

<div align="center">

<br />
<img src="./assets/ghost.svg" alt="basic logo" width="80" height="80" />
<h3>basic</h3>
<p>
  A Markdown vault for learning and personal knowledge,
  with its own TUI to index, explore, review and practise code.
</p>

[Español](README.md) | **English**

[![stars](https://img.shields.io/github/stars/hustavojhon/basic?style=for-the-badge&logo=github&label=Stars&color=F5C518)](https://github.com/hustavojhon/basic/stargazers)
[![CI](https://img.shields.io/github/actions/workflow/status/hustavojhon/basic/ci.yml?branch=main&style=for-the-badge&label=CI)](https://github.com/hustavojhon/basic/actions/workflows/ci.yml)

<img src="./assets/demo/inicio.gif" alt="Tour of the five BASIC screens: Home, Learn, Code Lab, Roadmap and Typing" width="900" />

</div>

---

## Table of contents

- [About the project](#about-the-project)
- [Demo](#demo)
- [Quick start](#quick-start)
- [What it includes](#what-it-includes)
- [Structure](#structure)
- [Documentation](#documentation)
- [Technologies](#technologies)
- [Content by section](#content-by-section)
- [Learning resources](#learning-resources)
- [Contact](#contact)

---

## About the project

This repository is two things at once:

1. **A Markdown vault** (compatible with Obsidian) where I keep notes on
   architecture, development, Linux, tools and learning in general.
2. **BASIC**, a terminal application written in Rust that indexes that vault,
   turns it into ordered learning paths for each technology and offers search,
   spaced repetition, Pomodoro, progress tracking and a code laboratory (Code Lab)
   with real exercises in JavaScript, TypeScript, Python, C#, C++, Rust, Java,
   HTML/CSS, SQL and Linux, plus a section to practise typing.

The core principle is simple: **Markdown is the source of truth; SQLite is
only an index and a record of state**. The application never rewrites an
existing note, and the index can be rebuilt by scanning the vault.

The application interface, the lessons and the linked documentation are in Spanish.

---

## Demo

The recordings use two weeks of sample activity, not real data.

### Learn

Ordered paths for each technology. Every lesson links to its explanation and exercises.

<img src="./assets/demo/aprender.gif" alt="Choosing a technology, searching for SQL, browsing its path and opening a lesson" width="900" />

### Code Lab

Filter by language and difficulty, write the solution and run the test cases.

<img src="./assets/demo/codelab.gif" alt="Filtering SQL exercises, writing a query with CASE and passing the test cases" width="900" />

### Roadmap

What to learn for each profession, your command of each technology and the activity of the year.

<img src="./assets/demo/roadmap.gif" alt="Career maps, progress by technology and activity map" width="900" />

### Typing

Typing practice with an on-screen keyboard, pace by segment and weak keys. The session is sped up.

<img src="./assets/demo/teclado.gif" alt="A 25-word typing session and its result" width="900" />

---

## Quick start

```bash
cd tui
cargo build --release
./target/release/basic config init
./target/release/basic index
./target/release/basic tui
```

The full guide to commands, shortcuts, configuration and architecture is in
[`tui/README.md`](tui/README.md). To check the environment without opening the
interface: `basic doctor --strict`.

---

## What it includes

### BASIC TUI (F2–F36)

- Minimalist Ratatui interface with the Gruvbox Dark theme:
  section bar, contextual status bar, global search, action menu and
  help on every screen, adapting from 160 to fewer than 70 columns.
- Incremental, accent-insensitive indexing with FTS5.
- File explorer, fuzzy and content search, Markdown viewer and safe
  note creation.
- Learning paths for English and 17 technologies: numbered modules and lessons,
  linked to the documents that already exist and with the gaps in plain sight.
- Career maps: what to learn to work in frontend, backend, full stack, DevOps and more.
- Progress and mastery by technology, persistent Pomodoro and a heatmap.
- Optional SM-2 style review for notes and concepts.
- English course for Spanish speakers: 85 lessons with vocabulary by topic, readings with questions and writing practice.
- Typing practice with texts in Spanish, English and code, 1 to 3 minute tests, an on-screen keyboard and weak keys.

### Code Lab

- Exercises in JavaScript, TypeScript, Python, C#, C++, Rust, Java, HTML/CSS, SQL and Linux linked to their lesson, from easy to hard.
- Declarative catalogue with an idempotent seed.
- IDE-like screen with a highlighted editor, a collapsible output panel, drafts and synchronous execution with the installed tools
  (Node.js, Python, .NET, g++, rustc, JDK, Bash or Chromium) in a temporary workspace outside the vault.
- Visible and hidden test cases, timeouts and solutions only on request.
- Difficulty, lesson progress, attempts and concepts with SM-2 review.
- Linked notes in the vault with navigation back to their origin.
- Configurable daily goals and Markdown/JSON reports.

The details of each phase are in [`docs/design/`](docs/design/).

---

## Structure

```text
basic/
├── tui/                   # BASIC application (Rust, Ratatui, SQLite)
│   ├── src/               # domain, app, infra, ui and code_lab
│   ├── migrations/        # versioned SQLite schema (v1–v8)
│   ├── tests/             # end-to-end CLI tests
│   └── README.md          # user guide and architecture
├── docs/design/           # audits and decisions for each phase
├── arquitecture/          # architecture patterns and principles
├── development/           # languages and frameworks
│   ├── api/               # designing and consuming APIs
│   ├── javascript/        # modern JavaScript (ES6+)
│   ├── typescript/        # TypeScript: types, generics and async
│   ├── html-css/          # HTML and CSS, with 12 lessons each
│   ├── python/            # Python: fundamentals, collections and modules
│   ├── csharp/            # C#: OOP, LINQ, async and ASP.NET
│   ├── cpp/               # C++20: 41 lessons, from memory to threads
│   ├── java/              # Java: OOP, collections, streams and concurrency
│   ├── rust/              # Rust: ownership, traits and concurrency
│   ├── sql/               # SQL: 38 lessons, from SELECT to indexes and design
│   ├── php/               # PHP exercises and templates
│   └── rocketbot/         # automation with Rocketbot
├── learning/              # emerging and specialised technologies
│   ├── blockchain/        # blockchain fundamentals
│   └── latex/             # typesetting
├── tools/                 # development tools
│   ├── docker/            # containers and Docker Compose
│   ├── git/               # version control
│   └── github/            # workflows and GitHub Actions
├── linux/                 # Linux: 45 lessons, from the terminal to containers
│   ├── terminal/          # paths, files and wildcards
│   ├── texto/             # pipes, grep, sed, awk and find
│   ├── scripts/           # Bash, from the first variable to reliable scripts
│   ├── sistema/           # permissions, services, disks and backups
│   ├── red/               # addresses, ports and SSH
│   ├── proyectos/         # analysing logs and making backups
│   ├── command/           # essential commands
│   ├── security/          # system security
│   └── vim/               # Vim/Neovim editor
├── resources/             # supporting material (notes, courses, PDFs)
├── assets/                # repository images
└── .github/workflows/     # CI: fmt, clippy, tests and release build
```

---

## Documentation

| Document | Content |
|---|---|
| [`tui/README.md`](tui/README.md) | Installation, commands, shortcuts, configuration and architecture |
| [`docs/README.md`](docs/README.md) | Index of the design documentation |
| [`docs/design/F0-audit.md`](docs/design/F0-audit.md) | Initial audit and approved architecture |
| [`docs/design/F12-audit.md`](docs/design/F12-audit.md) | Stabilisation and roadmap |
| [`docs/design/`](docs/design/) | Design of phases F13–F36 |

---

## Technologies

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

## Content by section

### Architecture

A numbered guide to the [11 most widely used architectures](arquitecture/README.md), with
a table to help you choose, SOLID principles and design patterns.

### Development

| Topic | Description |
|---|---|
| **API** | Styles, REST design and authentication |
| **JavaScript** | From fundamentals to OOP, async and exercises (ES6+) |
| **TypeScript** | Types, unions, generics, validation and async |
| **HTML and CSS** | Structure, forms, accessibility, Flexbox, Grid and a portfolio |
| **Python** | Fundamentals, collections, classes, exceptions, testing and asyncio |
| **C#** | Fundamentals, OOP, LINQ, async and an API with ASP.NET |
| **C++** | C++20: memory, classes, standard library, templates, threads and two projects |
| **Java** | Fundamentals, OOP, records, collections, streams and concurrency |
| **Rust** | Ownership, enums, errors, traits, lifetimes and concurrency |
| **SQL** | Queries, `JOIN`, window functions, design, transactions, indexes and two projects |
| **PHP** | Fundamentals, PDO and a practice web template |
| **Rocketbot** | Task and process automation |

### Learning

- **Blockchain**: hashing, consensus, keys and a practical example.
- **LaTeX**: typesetting and technical documentation.

### Tools

- **Docker**: containers, Dockerfile and Compose.
- **Git**: version control, branches and conflicts.
- **GitHub**: pull requests and Actions.

### Linux

- **Terminal and text**: files, pipes, `grep`, `sed`, `awk` and `find`.
- **Scripts**: Bash, from variables to scripts that do not fail silently.
- **System and networking**: permissions, services, disks, backups, SSH and firewalls.
- **Security**: hardening, encryption, containers and good practices.
- **Vim/Neovim**: productivity in the editor.

> Each section has its own index in the `README.md` inside its folder (`development/`, `linux/`, `tools/`, `learning/`, `resources/`, `arquitecture/`, `docs/`).

---

## Learning resources

- [Project Based Learning](https://github.com/practical-tutorials/project-based-learning) — learn by building real projects.
- [Coddy.tech](https://coddy.tech/) — interactive courses.
- [Programming interview guide](https://github.com/DevCaress/guia-entrevistas-de-programacion) — technical preparation (in Spanish).
- [Programming in Java](https://www.politecnicodecolombia.edu.co/diplomados-virtuales-gratis/escuela-de-informacion/programacion-en-java.html) — free online courses (in Spanish).

---

## Contact

[hustavojhon](https://github.com/hustavojhon)

<div align="center">

**[Back to top](#readme-top)**

</div>
