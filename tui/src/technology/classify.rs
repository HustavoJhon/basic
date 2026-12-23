//! Reglas de clasificación. Son funciones puras: reciben lo que el índice ya
//! sabe de un documento y no leen archivos.
//!
//! La regla de oro es que **mencionar no es documentar**. Un título solo
//! cuenta si la tecnología es su sujeto («Docker Cheat Sheet», «Introducción
//! a JavaScript»), no si aparece de paso («Encriptar contraseñas en PHP»), y
//! el contenido nunca basta por sí solo.

use super::TechnologyId;

/// Por qué un documento pertenece a una tecnología, de más a menos fuerte.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Evidence {
    /// Asociación escrita en la configuración.
    Manual,
    /// Campo `technology` del frontmatter.
    Metadata,
    /// Una carpeta de la ruta.
    Folder,
    /// El título o el nombre del archivo.
    Title,
    Tag,
    /// Título que la menciona y código mayoritariamente en ese lenguaje.
    Content,
}

impl Evidence {
    pub const ALL: [Self; 6] = [
        Self::Manual,
        Self::Metadata,
        Self::Folder,
        Self::Title,
        Self::Tag,
        Self::Content,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Manual => "manual",
            Self::Metadata => "metadata",
            Self::Folder => "folder",
            Self::Title => "title",
            Self::Tag => "tag",
            Self::Content => "content",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|item| item.as_str() == value)
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Manual => "asociado a mano",
            Self::Metadata => "por sus metadatos",
            Self::Folder => "por su carpeta",
            Self::Title => "por su título",
            Self::Tag => "por su etiqueta",
            Self::Content => "por su contenido",
        }
    }
}

/// Qué clase de material es un documento del vault.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ContentKind {
    #[default]
    Document,
    Course,
    Project,
    Exercise,
    Reference,
}

impl ContentKind {
    const ALL: [Self; 5] = [
        Self::Document,
        Self::Course,
        Self::Project,
        Self::Exercise,
        Self::Reference,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Document => "document",
            Self::Course => "course",
            Self::Project => "project",
            Self::Exercise => "exercise",
            Self::Reference => "reference",
        }
    }

    pub fn parse(value: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|item| item.as_str() == value)
            .unwrap_or_default()
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Document => "documentación",
            Self::Course => "apuntes de curso",
            Self::Project => "proyecto",
            Self::Exercise => "enunciado de ejercicio",
            Self::Reference => "referencia",
        }
    }
}

/// Nivel declarado por el propio documento o por su carpeta.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    Fundamentals,
    Beginner,
    Intermediate,
    Advanced,
}

impl Level {
    pub const ALL: [Self; 4] = [
        Self::Fundamentals,
        Self::Beginner,
        Self::Intermediate,
        Self::Advanced,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Fundamentals => "fundamentals",
            Self::Beginner => "beginner",
            Self::Intermediate => "intermediate",
            Self::Advanced => "advanced",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|item| item.as_str() == value)
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Fundamentals => "fundamentos",
            Self::Beginner => "principiante",
            Self::Intermediate => "intermedio",
            Self::Advanced => "avanzado",
        }
    }
}

/// Lo que el índice sabe de un documento.
#[derive(Debug, Clone, Default)]
pub struct Subject<'a> {
    pub path: &'a str,
    pub title: &'a str,
    pub tags: &'a [String],
    /// Campo `technology` del frontmatter, ya separado por comas.
    pub technologies: &'a [String],
    /// Campo `level` del frontmatter.
    pub level: Option<&'a str>,
    /// Campo `type` del frontmatter.
    pub kind: Option<&'a str>,
    pub body: &'a str,
}

/// Resultado de clasificar un documento.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Classification {
    pub technologies: Vec<(TechnologyId, Evidence)>,
    pub kind: ContentKind,
    pub level: Option<Level>,
}

/// Clasifica un documento. `manual` son las tecnologías que la configuración
/// fija para su ruta; `Some(&[])` significa «ninguna» y desactiva el resto.
pub fn classify(subject: &Subject<'_>, manual: Option<&[TechnologyId]>) -> Classification {
    let (kind, level) = content(subject);
    let technologies = match manual {
        Some(ids) => ids.iter().map(|id| (*id, Evidence::Manual)).collect(),
        None => detect(subject),
    };
    Classification {
        technologies,
        kind,
        level,
    }
}

// ── Tecnologías ─────────────────────────────────────────────────────────

fn detect(subject: &Subject<'_>) -> Vec<(TechnologyId, Evidence)> {
    let declared: Vec<_> = subject
        .technologies
        .iter()
        .filter_map(|name| TechnologyId::parse(name))
        .map(|id| (id, Evidence::Metadata))
        .collect();
    if !declared.is_empty() {
        return dedup(declared);
    }

    let mut found = Vec::new();
    if let Some(id) = from_folders(subject.path) {
        found.push((id, Evidence::Folder));
    }
    let title = tokens(subject.title);
    let stem = tokens(file_stem(subject.path));
    for words in [&title, &stem] {
        if let Some(id) = subject_of(words, false) {
            // En un título, un tema transversal también cede ante la carpeta.
            if !(id.get().topic && !found.is_empty()) {
                found.push((id, Evidence::Title));
            }
        }
    }
    for tag in subject.tags {
        if let Some(id) = TechnologyId::parse(tag) {
            found.push((id, Evidence::Tag));
        }
    }
    if found.is_empty()
        && let Some(id) = from_content(&title, subject.body)
    {
        found.push((id, Evidence::Content));
    }
    dedup(found)
}

fn dedup(mut found: Vec<(TechnologyId, Evidence)>) -> Vec<(TechnologyId, Evidence)> {
    let mut result: Vec<(TechnologyId, Evidence)> = Vec::new();
    for (id, evidence) in found.drain(..) {
        if !result.iter().any(|(seen, _)| *seen == id) {
            result.push((id, evidence));
        }
    }
    result
}

/// La carpeta más interna manda, salvo que sea un tema transversal dentro de
/// una tecnología concreta.
fn from_folders(path: &str) -> Option<TechnologyId> {
    let mut topic = None;
    for folder in folders(path).rev() {
        let Some(id) = subject_of(&tokens(folder), true) else {
            continue;
        };
        if !id.get().topic {
            return Some(id);
        }
        topic = topic.or(Some(id));
    }
    topic
}

/// Palabras que pueden ir delante de la tecnología sin cambiar el tema:
/// «Curso de…», «Introducción a…», «Qué es…».
const LEADS: &[&str] = &[
    "curso",
    "course",
    "introduccion",
    "introduction",
    "intro",
    "guia",
    "guide",
    "fundamentos",
    "fundamentals",
    "manual",
    "apuntes",
    "notas",
    "tutorial",
    "documentacion",
    "conceptos",
    "ejercicios",
    "comandos",
    "basicos",
    "basico",
    "configuracion",
    "configurar",
    "aprender",
    "learn",
    "proyecto",
    "instalar",
    "instalacion",
    "que",
    "es",
    "what",
    "is",
];
const CONNECTORS: &[&str] = &[
    "de", "del", "a", "al", "con", "para", "sobre", "el", "la", "los", "las", "un", "una", "of",
    "to", "for", "with", "the",
];

/// Tecnología de la que trata un texto corto, si es su sujeto.
fn subject_of(words: &[String], folder: bool) -> Option<TechnologyId> {
    let mut start = 0;
    while start < words.len() {
        if let Some(id) = name_at(&words[start..], folder) {
            return Some(id);
        }
        let word = words[start].as_str();
        let numeric = word.chars().all(|character| character.is_ascii_digit());
        // Los conectores solo se saltan si ya hubo algo que conectar.
        let connector = start > 0 && CONNECTORS.contains(&word);
        if !(numeric || connector || LEADS.contains(&word)) {
            return None;
        }
        start += 1;
    }
    None
}

fn name_at(words: &[String], folder: bool) -> Option<TechnologyId> {
    TechnologyId::all().find(|id| {
        let technology = id.get();
        let extra = if folder { technology.folders } else { &[] };
        technology
            .names
            .iter()
            .chain(extra)
            .any(|name| starts_with(words, name))
    })
}

fn starts_with(words: &[String], name: &str) -> bool {
    let mut count = 0;
    name.split(' ').all(|part| {
        let equal = words.get(count).is_some_and(|word| word == part);
        count += 1;
        equal
    })
}

/// El contenido solo confirma lo que el título ya insinúa: hace falta que la
/// mencione y que la mayoría del código etiquetado sea suyo.
fn from_content(title: &[String], body: &str) -> Option<TechnologyId> {
    let fences = fence_languages(body);
    if fences.len() < 2 {
        return None;
    }
    TechnologyId::all().find(|id| {
        let technology = id.get();
        let mentioned = (0..title.len()).any(|start| {
            technology
                .names
                .iter()
                .any(|name| starts_with(&title[start..], name))
        });
        let matching = fences
            .iter()
            .filter(|language| technology.fences.contains(&language.as_str()))
            .count();
        mentioned && matching >= 2 && matching * 5 >= fences.len() * 3
    })
}

fn fence_languages(body: &str) -> Vec<String> {
    let mut languages = Vec::new();
    let mut open = false;
    for line in body.lines() {
        let Some(info) = line.trim_start().strip_prefix("```") else {
            continue;
        };
        if !open {
            let language: String = info
                .trim_start_matches('`')
                .trim()
                .chars()
                .take_while(|character| !character.is_whitespace() && *character != ',')
                .collect();
            if !language.is_empty() {
                languages.push(language.to_lowercase());
            }
        }
        open = !open;
    }
    languages
}

/// ¿Es el README de la propia carpeta de la tecnología?
pub fn is_landing(path: &str, id: TechnologyId) -> bool {
    file_stem(path).is_empty() && names_folder(folders(path).next_back(), id)
}

/// ¿La carpeta lleva el nombre de la tecnología?
pub fn names_folder(folder: Option<&str>, id: TechnologyId) -> bool {
    folder.is_some_and(|folder| subject_of(&tokens(folder), true) == Some(id))
}

// ── Tipo de contenido y nivel ───────────────────────────────────────────

const EXERCISES: &[&str] = &[
    "ejercicio",
    "ejercicios",
    "exercise",
    "exercises",
    "taller",
    "talleres",
    "reto",
    "retos",
    "kata",
    "katas",
    "challenge",
    "challenges",
];
const PROJECTS: &[&str] = &[
    "proyecto",
    "proyectos",
    "project",
    "projects",
    "task",
    "tasks",
    "tarea",
    "tareas",
];
/// Palabras de curso y plataformas cuyos apuntes son siempre de un curso.
const COURSES: &[&str] = &[
    "curso",
    "cursos",
    "course",
    "courses",
    "platzi",
    "codigofacilito",
    "youtube",
    "udemy",
    "coursera",
    "edx",
    "freecodecamp",
];
const REFERENCES: &[&str] = &[
    "referencia",
    "referencias",
    "reference",
    "references",
    "cheat",
    "cheatsheet",
    "chuleta",
    "glosario",
    "recursos",
    "resources",
];
const FUNDAMENTALS: &[&str] = &[
    "fundamentos",
    "fundamentals",
    "fundamental",
    "introduccion",
    "introduction",
    "intro",
];
const BEGINNER: &[&str] = &[
    "principiante",
    "principiantes",
    "beginner",
    "beginners",
    "basico",
    "basicos",
    "basica",
    "basicas",
    "basics",
];
const INTERMEDIATE: &[&str] = &["intermedio", "intermedia", "intermediate"];
const ADVANCED: &[&str] = &["avanzado", "avanzada", "avanzados", "avanzadas", "advanced"];

fn content(subject: &Subject<'_>) -> (ContentKind, Option<Level>) {
    // La primera carpeta es la categoría del vault («resources»): ordena la
    // bóveda, no describe el documento.
    let folders: Vec<Vec<String>> = folders(subject.path).skip(1).map(tokens).collect();
    let title = tokens(subject.title);
    let stem = tokens(file_stem(subject.path));
    let has =
        |words: &[String], list: &[&str]| words.iter().any(|word| list.contains(&word.as_str()));
    let in_folders = |list: &[&str]| folders.iter().any(|folder| has(folder, list));
    let first = |list: &[&str]| {
        [&title, &stem].into_iter().any(|words| {
            words
                .iter()
                .find(|word| !word.chars().all(|character| character.is_ascii_digit()))
                .is_some_and(|word| list.contains(&word.as_str()))
        })
    };

    let kind = subject.kind.and_then(parse_kind).unwrap_or_else(|| {
        if in_folders(EXERCISES) || first(EXERCISES) {
            ContentKind::Exercise
        } else if in_folders(PROJECTS) || first(PROJECTS) {
            ContentKind::Project
        } else if in_folders(COURSES) || first(COURSES) {
            ContentKind::Course
        } else if in_folders(REFERENCES)
            || has(&title, REFERENCES)
            || has(&stem, REFERENCES)
            || first(&["comandos", "commands"])
        {
            ContentKind::Reference
        } else {
            ContentKind::Document
        }
    });

    let level = subject.level.and_then(parse_level).or_else(|| {
        // De lo más cercano al documento a lo más lejano.
        level_in(&title)
            .or_else(|| level_in(&stem))
            .or_else(|| starts_with(&title, "que es").then_some(Level::Fundamentals))
            .or_else(|| folders.iter().rev().find_map(|folder| level_in(folder)))
    });
    (kind, level)
}

fn level_in(words: &[String]) -> Option<Level> {
    [
        (ADVANCED, Level::Advanced),
        (INTERMEDIATE, Level::Intermediate),
        (BEGINNER, Level::Beginner),
        (FUNDAMENTALS, Level::Fundamentals),
    ]
    .into_iter()
    .find(|(list, _)| words.iter().any(|word| list.contains(&word.as_str())))
    .map(|(_, level)| level)
}

fn parse_level(value: &str) -> Option<Level> {
    level_in(&tokens(value))
}

fn parse_kind(value: &str) -> Option<ContentKind> {
    let words = tokens(value);
    let is = |list: &[&str]| words.iter().any(|word| list.contains(&word.as_str()));
    if is(EXERCISES) {
        Some(ContentKind::Exercise)
    } else if is(PROJECTS) {
        Some(ContentKind::Project)
    } else if is(COURSES) {
        Some(ContentKind::Course)
    } else if is(REFERENCES) {
        Some(ContentKind::Reference)
    } else if is(&["documento", "document", "documentacion", "nota", "note"]) {
        Some(ContentKind::Document)
    } else {
        None
    }
}

// ── Texto ───────────────────────────────────────────────────────────────

/// Palabras en minúsculas y sin tildes. Conserva `+` y `#` al final para
/// distinguir C, C++ y C#.
pub fn tokens(value: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut current = String::new();
    for character in value.chars().flat_map(char::to_lowercase) {
        let character = match character {
            'á' | 'à' | 'ä' => 'a',
            'é' | 'è' | 'ë' => 'e',
            'í' | 'ì' | 'ï' => 'i',
            'ó' | 'ò' | 'ö' => 'o',
            'ú' | 'ù' | 'ü' => 'u',
            other => other,
        };
        let suffix = matches!(character, '+' | '#') && !current.is_empty();
        if character.is_alphanumeric() || suffix {
            current.push(character);
        } else if !current.is_empty() {
            words.push(std::mem::take(&mut current));
        }
    }
    if !current.is_empty() {
        words.push(current);
    }
    words
}

fn folders(path: &str) -> impl DoubleEndedIterator<Item = &str> {
    let folder = path.rsplit_once('/').map_or("", |(folder, _)| folder);
    folder.split('/').filter(|part| !part.is_empty())
}

/// Nombre del archivo sin extensión; vacío en los README, que no aportan.
fn file_stem(path: &str) -> &str {
    let name = path.rsplit('/').next().unwrap_or(path);
    let stem = name.rsplit_once('.').map_or(name, |(stem, _)| stem);
    if stem.eq_ignore_ascii_case("readme") || stem.eq_ignore_ascii_case("index") {
        ""
    } else {
        stem
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(path: &str, title: &str) -> Classification {
        classify(
            &Subject {
                path,
                title,
                ..Subject::default()
            },
            None,
        )
    }

    fn slugs(path: &str, title: &str) -> Vec<&'static str> {
        run(path, title)
            .technologies
            .iter()
            .map(|(id, _)| id.slug())
            .collect()
    }

    #[test]
    fn folders_of_the_real_vault_are_recognized() {
        for (path, title, expected) in [
            (
                "development/javascript/5 Asincronia/readme.md",
                "Asincronía",
                "javascript",
            ),
            ("development/php/web_y_datos.md", "PHP: formularios", "php"),
            (
                "development/api/autenticacion.md",
                "Autenticación en APIs",
                "api",
            ),
            ("arquitecture/solid.md", "Principios SOLID", "arquitectura"),
            ("linux/vim/README.md", "Vim", "linux"),
            ("learning/latex/README.md", "LaTeX", "latex"),
            (
                "learning/blockchain/como_funciona.md",
                "Cómo funciona una blockchain",
                "blockchain",
            ),
            ("resources/codigofacilito/c++/README.md", "C++", "cpp"),
            (
                "resources/platzi/docker/README.md",
                "Docker (Platzi)",
                "docker",
            ),
            ("resources/platzi/git github/README.md", "Platzi", "git"),
            (
                "resources/youtube/soydalto/git/config.md",
                "Configuración de Git",
                "git",
            ),
            (
                "tools/github/style.md",
                "Estilo para READMEs en GitHub",
                "git",
            ),
        ] {
            assert_eq!(slugs(path, title), [expected], "{path}");
        }
    }

    #[test]
    fn mentions_are_not_documentation() {
        for (path, title) in [
            ("README.md", "README"),
            ("development/README.md", "Development"),
            (
                "development/rocketbot/buenas_practicas.md",
                "RPA: conceptos y buenas prácticas",
            ),
            ("docs/design/F15-csharp-runner.md", "F15 — Runner de C#"),
            ("notas/diario.md", "Hoy migré de Java a JavaScript"),
            ("notas/cocina.md", "La API de la cocina"),
        ] {
            assert!(slugs(path, title).is_empty(), "{path}");
        }
        // Un cuerpo lleno de código tampoco basta sin apoyo del título.
        let body = "```js\na\n```\n```js\nb\n```\n```js\nc\n```\n";
        let result = classify(
            &Subject {
                path: "notas/reunion.md",
                title: "Reunión del lunes",
                body,
                ..Subject::default()
            },
            None,
        );
        assert!(result.technologies.is_empty());
        let result = classify(
            &Subject {
                path: "notas/closures.md",
                title: "Entender closures en JavaScript",
                body,
                ..Subject::default()
            },
            None,
        );
        assert_eq!(result.technologies[0].1, Evidence::Content);
    }

    #[test]
    fn a_concrete_technology_wins_over_a_topic_inside_it() {
        assert_eq!(slugs("development/php/api/login.md", "Login"), ["php"]);
        assert_eq!(slugs("development/php/api.md", "API de usuarios"), ["php"]);
        assert_eq!(slugs("linux/docker/redes.md", "Redes"), ["docker"]);
        assert_eq!(
            slugs("linux/control.md", "Git desde la terminal"),
            ["linux", "git"]
        );
    }

    #[test]
    fn titles_count_when_the_technology_is_the_subject() {
        for (title, expected) in [
            ("Rust", "rust"),
            ("Introducción a Python", "python"),
            ("¿Qué es Docker?", "docker"),
            ("1. Curso de TypeScript", "typescript"),
            ("C# desde cero", "csharp"),
            ("Comandos para GNU/Linux", "linux"),
        ] {
            assert_eq!(slugs("notas/x.md", title), [expected], "{title}");
        }
        assert_eq!(slugs("notas/rust-ownership.md", "Ownership"), ["rust"]);
    }

    #[test]
    fn tags_metadata_and_manual_rules_take_part() {
        let tags = vec!["sql".to_string(), "pendiente".to_string()];
        let mut subject = Subject {
            path: "notas/joins.md",
            title: "Joins",
            tags: &tags,
            ..Subject::default()
        };
        let ids = classify(&subject, None).technologies;
        assert_eq!(ids[0].0.slug(), "sql");
        assert_eq!(ids[0].1, Evidence::Tag);

        let declared = vec!["Rust".to_string(), "C++".to_string()];
        subject.technologies = &declared;
        let ids = classify(&subject, None).technologies;
        assert_eq!(ids.len(), 2);
        assert!(
            ids.iter()
                .all(|(_, evidence)| *evidence == Evidence::Metadata)
        );

        let java = TechnologyId::parse("java").unwrap();
        let ids = classify(&subject, Some(&[java])).technologies;
        assert_eq!(ids, [(java, Evidence::Manual)]);
        assert!(classify(&subject, Some(&[])).technologies.is_empty());
    }

    #[test]
    fn kind_and_level_come_from_real_evidence_only() {
        let javascript = "development/javascript";
        for (path, title, kind, level) in [
            (
                format!("{javascript}/1 Fundamentals/README.md"),
                "1 Fundamentals",
                ContentKind::Document,
                Some(Level::Fundamentals),
            ),
            (
                format!("{javascript}/4 POO/readme.md"),
                "Programación orientada a objetos",
                ContentKind::Document,
                None,
            ),
            (
                format!("{javascript}/Ejercicios de Logica/Curso Platzi/readme.md"),
                "Taller",
                ContentKind::Exercise,
                None,
            ),
            (
                format!("{javascript}/0 Introduccion/1 Recursos/readme.md"),
                "Recursos",
                ContentKind::Reference,
                Some(Level::Fundamentals),
            ),
            (
                "development/php/task/template/README.md".into(),
                "Zay Shop",
                ContentKind::Project,
                None,
            ),
            (
                "development/rocketbot/buenas_practicas.md".into(),
                "Conceptos y buenas prácticas",
                ContentKind::Document,
                None,
            ),
            (
                "tools/docker/cheat.md".into(),
                "Docker Cheat Sheet",
                ContentKind::Reference,
                None,
            ),
            (
                "resources/platzi/docker/README.md".into(),
                "Docker",
                ContentKind::Course,
                None,
            ),
            (
                "resources/note/flask.md".into(),
                "Flask en Azure",
                ContentKind::Document,
                None,
            ),
            (
                "linux/security/hardening.md".into(),
                "Hardening básico",
                ContentKind::Document,
                Some(Level::Beginner),
            ),
        ] {
            let result = run(&path, title);
            assert_eq!((result.kind, result.level), (kind, level), "{path}");
        }
        let result = classify(
            &Subject {
                path: "notas/x.md",
                title: "X",
                level: Some("Avanzado"),
                kind: Some("curso"),
                ..Subject::default()
            },
            None,
        );
        assert_eq!(result.level, Some(Level::Advanced));
        assert_eq!(result.kind, ContentKind::Course);
    }
}
