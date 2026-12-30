//! Rutas de aprendizaje: qué estudiar de cada tecnología y en qué orden.
//!
//! El plan de estudios es un dato declarativo ([`catalog`]). No contiene
//! explicaciones: cada lección se enlaza con los documentos del vault que ya
//! la tratan y con los ejercicios de Code Lab que la practican ([`plan`]).
//! Cuando no hay nada que enlazar, la lección se muestra como pendiente de
//! escribir en lugar de inventar su contenido.

pub mod catalog;
pub mod links;
pub mod load;
pub mod plan;

use std::fmt;

use crate::technology::TechnologyId;

pub use plan::{Availability, Lesson, LessonState, Mastery, Module, Reading, Route};

/// Etapa pedagógica de un módulo, de la primera a la última.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Stage {
    Fundamentals,
    Basic,
    Intermediate,
    Advanced,
    Projects,
}

impl Stage {
    pub const ALL: [Self; 5] = [
        Self::Fundamentals,
        Self::Basic,
        Self::Intermediate,
        Self::Advanced,
        Self::Projects,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Fundamentals => "fundamentos",
            Self::Basic => "básico",
            Self::Intermediate => "intermedio",
            Self::Advanced => "avanzado",
            Self::Projects => "proyectos",
        }
    }
}

/// Lección del plan de estudios.
#[derive(Debug)]
pub struct LessonSpec {
    /// Estable y único dentro de la tecnología: identifica la lección en la
    /// base de datos y en el frontmatter. No cambia aunque cambie de sitio.
    pub slug: &'static str,
    pub title: &'static str,
    pub summary: &'static str,
    pub concepts: &'static [&'static str],
    /// Frases que, en el nombre o la carpeta de un documento, indican que
    /// trata esta lección. Con `/` son el final de una ruta exacta.
    pub sources: &'static [&'static str],
    /// Lección cuyo documento la explica en una sección, y su encabezado.
    pub within: Option<(&'static str, &'static str)>,
    /// Lección de Code Lab con cuestionario.
    pub lab: Option<&'static str>,
    /// Ejercicios de Code Lab que la practican.
    pub practice: &'static [&'static str],
    /// Frases que se practican escribiendo: en inglés y en español.
    pub phrases: &'static [(&'static str, &'static str)],
}

impl LessonSpec {
    /// La lección se explica en una sección de otra: `heading` debe aparecer
    /// en un encabezado real de sus documentos.
    const fn within(mut self, lesson: &'static str, heading: &'static str) -> Self {
        self.within = Some((lesson, heading));
        self
    }

    const fn lab(mut self, slug: &'static str) -> Self {
        self.lab = Some(slug);
        self
    }

    const fn practice(mut self, slugs: &'static [&'static str]) -> Self {
        self.practice = slugs;
        self
    }

    const fn phrases(mut self, phrases: &'static [(&'static str, &'static str)]) -> Self {
        self.phrases = phrases;
        self
    }
}

const fn lesson(
    slug: &'static str,
    title: &'static str,
    summary: &'static str,
    concepts: &'static [&'static str],
    sources: &'static [&'static str],
) -> LessonSpec {
    LessonSpec {
        slug,
        title,
        summary,
        concepts,
        sources,
        within: None,
        lab: None,
        practice: &[],
        phrases: &[],
    }
}

/// Módulo: un tema con sus lecciones en orden.
#[derive(Debug)]
pub struct ModuleSpec {
    pub slug: &'static str,
    pub title: &'static str,
    pub stage: Stage,
    pub lessons: &'static [LessonSpec],
}

const fn module(
    slug: &'static str,
    title: &'static str,
    stage: Stage,
    lessons: &'static [LessonSpec],
) -> ModuleSpec {
    ModuleSpec {
        slug,
        title,
        stage,
        lessons,
    }
}

/// Lección concreta de una tecnología. Se escribe `javascript/const`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LessonKey {
    pub technology: TechnologyId,
    module: u8,
    lesson: u8,
}

impl LessonKey {
    /// Todas las lecciones de una tecnología, en orden de estudio.
    pub fn all(technology: TechnologyId) -> impl Iterator<Item = Self> {
        catalog::modules(technology)
            .iter()
            .enumerate()
            .flat_map(move |(module, spec)| {
                (0..spec.lessons.len()).map(move |lesson| Self {
                    technology,
                    module: module as u8,
                    lesson: lesson as u8,
                })
            })
    }

    pub fn find(technology: TechnologyId, slug: &str) -> Option<Self> {
        Self::all(technology).find(|key| key.spec().slug == slug)
    }

    /// Lee `tecnología/lección`; la tecnología admite sus alias.
    pub fn parse(value: &str) -> Option<Self> {
        let (technology, slug) = value.trim().split_once('/')?;
        Self::find(TechnologyId::parse(technology)?, slug.trim())
    }

    pub fn module(self) -> &'static ModuleSpec {
        &catalog::modules(self.technology)[self.module as usize]
    }

    pub fn module_index(self) -> usize {
        self.module as usize
    }

    pub fn spec(self) -> &'static LessonSpec {
        &self.module().lessons[self.lesson as usize]
    }

    /// `02.3`: módulo y lección. No depende de qué documentos existan.
    pub fn number(self) -> String {
        format!("{:02}.{}", self.module + 1, self.lesson + 1)
    }
}

impl fmt::Display for LessonKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}/{}", self.technology.slug(), self.spec().slug)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn every_technology_has_an_ordered_route() {
        for id in TechnologyId::all() {
            let modules = catalog::modules(id);
            assert!(modules.len() >= 3, "{id} sin ruta");
            assert!(
                modules.is_sorted_by_key(|module| module.stage),
                "{id}: una etapa aparece después de otra más avanzada"
            );
            assert!(modules.iter().all(|module| !module.lessons.is_empty()));
            let slugs: HashSet<_> = modules.iter().map(|module| module.slug).collect();
            assert_eq!(slugs.len(), modules.len(), "{id}: módulos repetidos");
        }
    }

    #[test]
    fn lesson_ids_are_unique_and_round_trip() {
        for id in TechnologyId::all() {
            let mut seen = HashSet::new();
            for key in LessonKey::all(id) {
                assert!(seen.insert(key.to_string()), "{key} repetida");
                assert_eq!(LessonKey::parse(&key.to_string()), Some(key));
                assert!(!key.spec().concepts.is_empty(), "{key} sin conceptos");
            }
        }
        assert_eq!(
            LessonKey::parse("js/const"),
            LessonKey::parse("javascript/const")
        );
        assert_eq!(LessonKey::parse("javascript/no-existe"), None);
        assert_eq!(LessonKey::parse("const"), None);
    }

    #[test]
    fn a_section_reference_points_to_an_earlier_or_sibling_lesson() {
        for id in TechnologyId::all() {
            for key in LessonKey::all(id) {
                let Some((host, _)) = key.spec().within else {
                    continue;
                };
                let host = LessonKey::find(id, host).unwrap_or_else(|| panic!("{key} → {host}"));
                assert_ne!(host, key);
                assert!(host.spec().within.is_none(), "{key} encadena secciones");
            }
        }
    }

    #[test]
    fn every_exercise_and_quiz_belongs_to_exactly_one_lesson() {
        use crate::code_lab::catalog::all_catalogs;
        for id in TechnologyId::all() {
            let catalog = all_catalogs()
                .into_iter()
                .find(|catalog| catalog.language.code == id.slug());
            let mut practice: Vec<&str> = LessonKey::all(id)
                .flat_map(|key| key.spec().practice)
                .copied()
                .collect();
            let mut quizzes: Vec<&str> = LessonKey::all(id)
                .filter_map(|key| key.spec().lab)
                .collect();
            let (mut exercises, mut lessons) = catalog
                .map(|catalog| {
                    let slugs = catalog.exercises.iter().map(|exercise| exercise.slug);
                    let lessons = catalog.lessons.iter().map(|lesson| lesson.slug);
                    (slugs.collect::<Vec<_>>(), lessons.collect::<Vec<_>>())
                })
                .unwrap_or_default();
            for list in [&mut practice, &mut quizzes, &mut exercises, &mut lessons] {
                list.sort_unstable();
            }
            assert_eq!(practice, exercises, "{id}: ejercicios");
            assert_eq!(quizzes, lessons, "{id}: lecciones de Code Lab");
        }
    }

    #[test]
    fn every_english_lesson_has_phrases_that_fit_on_a_line() {
        for id in TechnologyId::all() {
            for key in LessonKey::all(id) {
                let phrases = key.spec().phrases;
                assert_eq!(!phrases.is_empty(), id.slug() == "ingles", "{key}");
                let english: HashSet<_> = phrases.iter().map(|(english, _)| english).collect();
                assert_eq!(english.len(), phrases.len(), "{key}: frases repetidas");
                for (english, spanish) in phrases {
                    assert!(english.is_ascii() && english.len() <= 60, "{english}");
                    assert!(!spanish.trim().is_empty() && spanish.chars().count() <= 64);
                }
            }
        }
    }

    #[test]
    fn every_english_lesson_has_its_document_with_the_same_phrases() {
        let vault = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let english = TechnologyId::parse("ingles").unwrap();
        for key in LessonKey::all(english) {
            let path = format!("learning/{}", key.spec().sources[0]);
            assert_eq!(plan::assign(english, &path, ""), Some(key), "{path}");
            // El paquete se puede probar sin el vault alrededor.
            let Ok(text) = std::fs::read_to_string(vault.join(&path)) else {
                assert!(!vault.join("learning/ingles").exists(), "falta {path}");
                continue;
            };
            for (english, spanish) in key.spec().phrases {
                let row = format!("| {english} | {spanish} |");
                assert!(text.contains(&row), "{path}: {row}");
            }
        }
    }

    #[test]
    fn every_document_named_by_a_lesson_exists_and_opens_it() {
        let vault = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let mut checked = 0;
        for id in TechnologyId::all() {
            for key in LessonKey::all(id) {
                for source in key.spec().sources {
                    // Las rutas del vault empiezan por una de sus carpetas.
                    let whole = ["arquitecture/", "development/", "learning/", "tools/"]
                        .iter()
                        .any(|folder| source.starts_with(folder));
                    if !whole || !source.ends_with(".md") {
                        continue;
                    }
                    assert_eq!(plan::assign(id, source, ""), Some(key), "{source}");
                    // El paquete se puede probar sin el vault alrededor.
                    if vault.join("arquitecture").exists() {
                        assert!(vault.join(source).exists(), "falta {source}");
                    }
                    checked += 1;
                }
            }
        }
        assert!(checked >= 83, "{checked}");
    }

    #[test]
    fn numbers_follow_the_position_in_the_route() {
        let key = LessonKey::parse("javascript/const").unwrap();
        assert_eq!(key.module().slug, "variables");
        assert_eq!(key.number(), "02.3");
        let first = LessonKey::all(key.technology).next().unwrap();
        assert_eq!(first.number(), "01.1");
    }
}
