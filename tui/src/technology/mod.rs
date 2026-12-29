//! Tecnologías: registro único y asociación con los documentos del vault.
//!
//! - `mod`: qué tecnologías existen y con qué nombres se reconocen.
//! - `classify`: reglas puras que deciden a qué tecnología pertenece un
//!   documento, qué tipo de contenido es y qué nivel declara.
//! - `library`: guarda el resultado en SQLite y lo consulta.
//!
//! No hay un segundo catálogo: aquí solo se describe cada tecnología. Los
//! documentos salen siempre del índice que ya construye `infra::index`.

pub mod classify;
pub mod library;

use std::fmt;

/// Identifica una tecnología del registro.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TechnologyId(u8);

/// Descripción de una tecnología y de cómo reconocerla.
#[derive(Debug)]
pub struct Technology {
    /// Identificador estable: se usa en SQLite, configuración y frontmatter.
    pub slug: &'static str,
    pub name: &'static str,
    /// Marca corta para listas y pantallas estrechas.
    pub mark: &'static str,
    pub description: &'static str,
    /// Nombres propios, ya normalizados. Valen en etiquetas, carpetas y al
    /// principio de un título o de un nombre de archivo.
    pub names: &'static [&'static str],
    /// Nombres demasiado genéricos para un título: solo valen como carpeta
    /// o etiqueta.
    pub folders: &'static [&'static str],
    /// Lenguajes de los bloques de código que apoyan la asociación.
    pub fences: &'static [&'static str],
    /// Un tema transversal cede ante la tecnología concreta que lo contiene:
    /// `php/api/` es documentación de PHP.
    pub topic: bool,
    /// Carpeta sugerida para la primera nota.
    pub home: &'static str,
}

/// Registro único, en el orden en que se presenta la biblioteca.
pub const TECHNOLOGIES: &[Technology] = &[
    Technology {
        slug: "ingles",
        name: "Inglés",
        mark: "EN",
        description: "El idioma, de cero a nivel intermedio alto: gramática, frases y escritura.",
        names: &["ingles", "english"],
        folders: &[],
        fences: &[],
        topic: false,
        home: "learning/ingles",
    },
    Technology {
        slug: "javascript",
        name: "JavaScript",
        mark: "JS",
        description: "El lenguaje de la web: corre en el navegador y, con Node.js, en el servidor.",
        names: &[
            "javascript",
            "js",
            "ecmascript",
            "nodejs",
            "node",
            "react",
            "vue",
            "angular",
        ],
        folders: &[],
        fences: &["js", "javascript", "jsx", "mjs"],
        topic: false,
        home: "development/javascript",
    },
    Technology {
        slug: "typescript",
        name: "TypeScript",
        mark: "TS",
        description: "JavaScript con tipos estáticos que se comprueban antes de ejecutar.",
        names: &["typescript", "ts"],
        folders: &[],
        fences: &["ts", "typescript", "tsx"],
        topic: false,
        home: "development/typescript",
    },
    Technology {
        slug: "csharp",
        name: "C#",
        mark: "C#",
        description: "Lenguaje orientado a objetos de .NET para servicios, escritorio y juegos.",
        names: &["c#", "csharp", "c sharp", "dotnet", "aspnet"],
        folders: &[],
        fences: &["cs", "csharp", "c#"],
        topic: false,
        home: "development/csharp",
    },
    Technology {
        slug: "cpp",
        name: "C++",
        mark: "C++",
        description: "Control directo de la memoria para sistemas, motores y alto rendimiento.",
        names: &["c++", "cpp"],
        folders: &[],
        fences: &["cpp", "c++", "cxx"],
        topic: false,
        home: "development/cpp",
    },
    Technology {
        slug: "rust",
        name: "Rust",
        mark: "RS",
        description: "Seguridad de memoria sin recolector de basura, verificada al compilar.",
        names: &["rust", "rustlang"],
        folders: &[],
        fences: &["rust", "rs"],
        topic: false,
        home: "development/rust",
    },
    Technology {
        slug: "python",
        name: "Python",
        mark: "PY",
        description: "Sintaxis clara para automatizar, analizar datos y construir servicios.",
        names: &[
            "python", "python3", "django", "flask", "fastapi", "pandas", "numpy",
        ],
        folders: &[],
        fences: &["python", "py", "python3"],
        topic: false,
        home: "development/python",
    },
    Technology {
        slug: "php",
        name: "PHP",
        mark: "PHP",
        description: "Lenguaje de servidor pensado para generar páginas y servicios web.",
        names: &["php", "laravel", "symfony"],
        folders: &[],
        fences: &["php"],
        topic: false,
        home: "development/php",
    },
    Technology {
        slug: "java",
        name: "Java",
        mark: "JV",
        description: "Lenguaje de la máquina virtual JVM, habitual en empresas y Android.",
        names: &["java", "jvm", "springboot"],
        folders: &[],
        fences: &["java"],
        topic: false,
        home: "development/java",
    },
    Technology {
        slug: "html-css",
        name: "HTML/CSS",
        mark: "</>",
        description: "La estructura y el estilo de cualquier página web.",
        names: &[
            "html",
            "html5",
            "css",
            "css3",
            "sass",
            "tailwind",
            "tailwindcss",
        ],
        folders: &[],
        fences: &["html", "css", "scss"],
        topic: false,
        home: "development/html-css",
    },
    Technology {
        slug: "sql",
        name: "SQL",
        mark: "SQL",
        description: "Consultas y diseño de bases de datos relacionales.",
        names: &[
            "sql",
            "mysql",
            "mariadb",
            "postgresql",
            "postgres",
            "sqlite",
            "sqlserver",
        ],
        folders: &["bases de datos", "databases"],
        fences: &["sql", "mysql", "postgresql"],
        topic: false,
        home: "development/sql",
    },
    Technology {
        slug: "linux",
        name: "Linux",
        mark: "LNX",
        description: "Sistema operativo libre: terminal, permisos, procesos y servicios.",
        names: &["linux", "gnu", "ubuntu", "debian", "bash"],
        folders: &[],
        fences: &[],
        topic: false,
        home: "linux",
    },
    Technology {
        slug: "docker",
        name: "Docker",
        mark: "DKR",
        description: "Empaqueta aplicaciones en contenedores que corren igual en todas partes.",
        names: &["docker", "dockerfile"],
        folders: &[],
        fences: &["dockerfile"],
        topic: false,
        home: "tools/docker",
    },
    Technology {
        slug: "git",
        name: "Git/GitHub",
        mark: "GIT",
        description: "Historial de cambios, ramas y colaboración sobre el mismo código.",
        names: &["git", "github", "gitflow"],
        folders: &[],
        fences: &[],
        topic: false,
        home: "tools/git",
    },
    Technology {
        slug: "api",
        name: "API/Backend",
        mark: "API",
        description: "Contratos entre sistemas: REST, autenticación y diseño de servicios.",
        names: &["api", "apis", "restful", "graphql", "grpc"],
        folders: &["backend", "rest"],
        fences: &[],
        topic: true,
        home: "development/api",
    },
    Technology {
        slug: "arquitectura",
        name: "Arquitectura",
        mark: "ARQ",
        description: "Arquitectura de software: capas, patrones y decisiones que duran.",
        names: &[
            "arquitectura de software",
            "software architecture",
            "clean architecture",
        ],
        folders: &["arquitectura", "arquitecture", "architecture"],
        fences: &[],
        topic: true,
        home: "arquitecture",
    },
    Technology {
        slug: "blockchain",
        name: "Blockchain",
        mark: "BLK",
        description: "Registros distribuidos, consenso y contratos inteligentes.",
        names: &["blockchain", "bitcoin", "ethereum", "solidity", "web3"],
        folders: &[],
        fences: &["solidity"],
        topic: false,
        home: "learning/blockchain",
    },
    Technology {
        slug: "latex",
        name: "LaTeX",
        mark: "TeX",
        description: "Documentos técnicos y científicos con composición tipográfica precisa.",
        names: &["latex", "overleaf"],
        folders: &["tex"],
        fences: &["latex", "tex"],
        topic: false,
        home: "learning/latex",
    },
];

/// Carpeta en la que ya viven los documentos de una tecnología: la menos
/// profunda que lleva su nombre. Sin documentos, la sugerida.
pub fn home_of<'a>(id: TechnologyId, paths: impl Iterator<Item = &'a str>) -> String {
    let home = id.get().home;
    let mut best: Option<String> = None;
    for path in paths {
        if path.starts_with(&format!("{home}/")) {
            return home.to_string();
        }
        let parts: Vec<&str> = path.split('/').collect();
        for depth in 1..parts.len() {
            if classify::names_folder(Some(parts[depth - 1]), id) {
                let folder = parts[..depth].join("/");
                if best.as_ref().is_none_or(|best| folder.len() < best.len()) {
                    best = Some(folder);
                }
                break;
            }
        }
    }
    best.unwrap_or_else(|| home.to_string())
}

impl TechnologyId {
    /// Todas las tecnologías, en el orden del registro.
    pub fn all() -> impl Iterator<Item = Self> {
        (0..TECHNOLOGIES.len()).map(|index| Self(index as u8))
    }

    /// Busca por slug, nombre visible o cualquiera de sus nombres propios.
    pub fn parse(value: &str) -> Option<Self> {
        let value = classify::tokens(value).join(" ");
        if value.is_empty() {
            return None;
        }
        Self::all().find(|id| {
            let technology = id.get();
            classify::tokens(technology.slug).join(" ") == value
                || classify::tokens(technology.name).join(" ") == value
                || technology.names.contains(&value.as_str())
                || technology.folders.contains(&value.as_str())
        })
    }

    pub fn get(self) -> &'static Technology {
        &TECHNOLOGIES[self.0 as usize]
    }

    pub fn index(self) -> usize {
        self.0 as usize
    }

    pub fn slug(self) -> &'static str {
        self.get().slug
    }

    pub fn name(self) -> &'static str {
        self.get().name
    }
}

impl fmt::Display for TechnologyId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.name())
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn names_are_normalized_and_belong_to_a_single_technology() {
        let mut seen = HashSet::new();
        for technology in TECHNOLOGIES {
            assert!(
                seen.insert(technology.slug.to_string())
                    || technology.names.contains(&technology.slug)
            );
            for name in technology.names.iter().chain(technology.folders) {
                assert_eq!(classify::tokens(name).join(" "), *name);
                assert!(
                    seen.insert(name.to_string()) || *name == technology.slug,
                    "{name}"
                );
            }
        }
    }

    #[test]
    fn parses_slugs_names_and_aliases() {
        for id in TechnologyId::all() {
            assert_eq!(TechnologyId::parse(id.slug()), Some(id));
            assert_eq!(TechnologyId::parse(id.name()), Some(id));
        }
        assert_eq!(TechnologyId::parse("GitHub").unwrap().slug(), "git");
        assert_eq!(TechnologyId::parse("Node.js"), None);
        assert_eq!(TechnologyId::parse("cobol"), None);
        assert_eq!(TechnologyId::parse(""), None);
    }
}
