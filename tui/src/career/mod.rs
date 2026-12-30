//! Mapas de carrera: qué aprender, y en qué orden, para trabajar de algo.
//!
//! Un mapa no tiene contenido propio. Cada paso señala módulos de las rutas
//! que ya existen ([`crate::route`]) y su avance se deduce de ellas. Lo que
//! la profesión pide y BASIC no enseña también aparece, marcado como tal:
//! un mapa que lo callara haría creer que se ha terminado.

pub mod catalog;

use crate::route::{Lesson, LessonKey, LessonState, Module, Route};
use crate::technology::TechnologyId;

/// Cuánto hace falta un paso.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Need {
    Core,
    /// Basta con una de las opciones seguidas de la misma etapa.
    Choice,
    /// Suma, pero no cuenta para terminar el mapa.
    Optional,
}

/// Paso de un mapa.
#[derive(Debug)]
pub struct StepSpec {
    pub title: &'static str,
    /// Para qué sirve en esta profesión.
    pub why: &'static str,
    pub need: Need,
    /// Tecnología y módulos que lo enseñan; sin módulos, la ruta entera.
    /// `None` si BASIC todavía no lo enseña.
    pub course: Option<(&'static str, &'static [&'static str])>,
}

impl StepSpec {
    pub fn technology(&self) -> Option<TechnologyId> {
        TechnologyId::parse(self.course?.0)
    }

    /// Módulos de la ruta que forman el paso.
    pub fn modules<'a>(&self, route: &'a Route) -> impl Iterator<Item = &'a Module> {
        let wanted = self.course.map_or(&[][..], |(_, modules)| modules);
        route
            .modules
            .iter()
            .filter(move |module| wanted.is_empty() || wanted.contains(&module.spec.slug))
    }
}

/// Etapa de un mapa, en orden.
#[derive(Debug)]
pub struct StageSpec {
    pub title: &'static str,
    pub steps: &'static [StepSpec],
}

/// Mapa de una profesión.
#[derive(Debug)]
pub struct Career {
    /// Estable: identifica el mapa elegido en la base de datos.
    pub slug: &'static str,
    pub name: &'static str,
    pub summary: &'static str,
    /// Qué se sabe hacer al llegar al final.
    pub goal: &'static str,
    pub stages: &'static [StageSpec],
}

/// Paso con el avance de quien estudia.
#[derive(Debug, Clone)]
pub struct Step {
    pub spec: &'static StepSpec,
    pub stage: usize,
    /// Lecciones completadas y disponibles.
    pub lessons: (usize, usize),
    /// Hay alguna lección abierta o completada.
    pub started: bool,
    /// Lección por la que seguir.
    pub next: Option<LessonKey>,
    /// Cuenta para terminar: lo imprescindible y, entre varias opciones, la
    /// más avanzada.
    pub counts: bool,
}

impl Step {
    pub fn done(&self) -> bool {
        self.lessons.1 > 0 && self.lessons.0 == self.lessons.1
    }

    pub fn ratio(&self) -> f64 {
        self.lessons.0 as f64 / self.lessons.1.max(1) as f64
    }
}

/// Mapa listo para mostrarse.
#[derive(Debug)]
pub struct Map {
    pub career: &'static Career,
    pub steps: Vec<Step>,
}

impl Map {
    pub fn build(career: &'static Career, routes: &[Route]) -> Self {
        let mut steps: Vec<Step> = Vec::new();
        for (stage, spec) in career.stages.iter().enumerate() {
            let first = steps.len();
            steps.extend(spec.steps.iter().map(|spec| step(spec, stage, routes)));
            choose(&mut steps[first..]);
        }
        Self { career, steps }
    }

    /// Lecciones completadas y totales de lo que cuenta.
    pub fn lessons(&self) -> (usize, usize) {
        self.counted().fold((0, 0), |sum, step| {
            (sum.0 + step.lessons.0, sum.1 + step.lessons.1)
        })
    }

    /// Pasos terminados y totales de una etapa, sin lo que BASIC no enseña.
    pub fn stage(&self, stage: usize) -> (usize, usize) {
        self.counted()
            .filter(|step| step.stage == stage)
            .fold((0, 0), |(done, all), step| {
                (done + usize::from(step.done()), all + 1)
            })
    }

    /// Parte de las lecciones de una etapa que ya está hecha, de 0 a 1.
    pub fn stage_ratio(&self, stage: usize) -> f64 {
        let (done, total) = self
            .counted()
            .filter(|step| step.stage == stage)
            .fold((0, 0), |sum, step| {
                (sum.0 + step.lessons.0, sum.1 + step.lessons.1)
            });
        done as f64 / total.max(1) as f64
    }

    /// Paso por el que seguir: el primero que cuenta y no está terminado.
    pub fn current(&self) -> Option<usize> {
        self.steps
            .iter()
            .position(|step| step.counts && step.next.is_some())
    }

    fn counted(&self) -> impl Iterator<Item = &Step> {
        self.steps.iter().filter(|step| step.counts)
    }
}

fn step(spec: &'static StepSpec, stage: usize, routes: &[Route]) -> Step {
    let route = spec
        .technology()
        .and_then(|id| routes.iter().find(|route| route.id == id));
    let lessons: Vec<&Lesson> = route
        .into_iter()
        .flat_map(|route| spec.modules(route))
        .flat_map(|module| &module.lessons)
        .filter(|lesson| lesson.is_available())
        .collect();
    let done = |lesson: &&&Lesson| lesson.state == LessonState::Completed;
    let half = |lesson: &&&Lesson| {
        matches!(
            lesson.state,
            LessonState::InProgress | LessonState::Practice
        )
    };
    Step {
        spec,
        stage,
        lessons: (lessons.iter().filter(done).count(), lessons.len()),
        started: lessons
            .iter()
            .any(|lesson| lesson.state != LessonState::Pending),
        next: lessons
            .iter()
            .find(half)
            .or_else(|| lessons.iter().find(|lesson| !done(lesson)))
            .map(|lesson| lesson.key),
        counts: spec.need == Need::Core && !lessons.is_empty(),
    }
}

/// De cada grupo de opciones cuenta la más avanzada; sin empezar ninguna, la
/// primera, que es la recomendada.
fn choose(steps: &mut [Step]) {
    for group in steps.chunk_by_mut(|a, b| a.spec.need == b.spec.need) {
        if group[0].spec.need != Need::Choice {
            continue;
        }
        let mut best: Option<usize> = None;
        for (index, step) in group.iter().enumerate() {
            let rank = |step: &Step| (step.ratio(), step.started);
            if step.lessons.1 > 0 && best.is_none_or(|best| rank(step) > rank(&group[best])) {
                best = Some(index);
            }
        }
        if let Some(best) = best {
            group[best].counts = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::catalog::CAREERS;
    use super::*;
    use crate::route::catalog::modules;

    #[test]
    fn maps_point_to_real_modules_in_study_order() {
        let mut slugs = HashSet::new();
        for career in CAREERS {
            assert!(slugs.insert(career.slug), "{} repetido", career.slug);
            assert!(career.stages.len() >= 3, "{}", career.slug);
            let mut seen: HashSet<(TechnologyId, usize)> = HashSet::new();
            let mut last = std::collections::HashMap::new();
            for step in career.stages.iter().flat_map(|stage| stage.steps) {
                let name = format!("{}: {}", career.slug, step.title);
                assert!(step.title.chars().count() <= 32, "{name}");
                assert!(!step.why.is_empty(), "{name}");
                let Some((technology, wanted)) = step.course else {
                    continue;
                };
                let id = TechnologyId::all()
                    .find(|id| id.slug() == technology)
                    .unwrap_or_else(|| panic!("{name}: {technology}"));
                let all = modules(id);
                let indexes: Vec<usize> = if wanted.is_empty() {
                    (0..all.len()).collect()
                } else {
                    wanted
                        .iter()
                        .map(|slug| {
                            all.iter()
                                .position(|module| module.slug == *slug)
                                .unwrap_or_else(|| panic!("{name}: no existe {slug}"))
                        })
                        .collect()
                };
                assert!(indexes.is_sorted(), "{name}: módulos desordenados");
                for index in indexes {
                    assert!(seen.insert((id, index)), "{name}: módulo repetido");
                    let previous = last.insert(id, index);
                    assert!(
                        previous < Some(index),
                        "{name}: va después de otro más avanzado"
                    );
                }
            }
        }
    }

    #[test]
    fn options_stay_together_and_offer_a_choice() {
        for career in CAREERS {
            for stage in career.stages {
                let groups = stage
                    .steps
                    .chunk_by(|a, b| a.need == b.need)
                    .filter(|group| group[0].need == Need::Choice);
                for group in groups {
                    assert!(group.len() >= 2, "{}: {}", career.slug, stage.title);
                    assert!(group.iter().all(|step| step.course.is_some()));
                }
            }
        }
    }

    fn fake(need: Need, lessons: (usize, usize)) -> Step {
        let spec = Box::leak(Box::new(StepSpec {
            title: "Paso",
            why: "Porque sí.",
            need,
            course: Some(("python", &[])),
        }));
        Step {
            spec,
            stage: 0,
            lessons,
            started: lessons.0 > 0,
            next: None,
            counts: need == Need::Core,
        }
    }

    #[test]
    fn only_the_most_advanced_option_counts() {
        let counted = |lessons: &[(usize, usize)]| {
            let mut steps = vec![fake(Need::Core, (1, 2))];
            steps.extend(lessons.iter().map(|it| fake(Need::Choice, *it)));
            steps.push(fake(Need::Optional, (3, 3)));
            choose(&mut steps);
            let map = Map {
                career: &CAREERS[0],
                steps,
            };
            map.lessons()
        };
        assert_eq!(counted(&[(0, 10), (0, 4)]), (1, 12), "la recomendada");
        assert_eq!(counted(&[(1, 10), (2, 4)]), (3, 6), "la más avanzada");
        assert_eq!(counted(&[(0, 0), (0, 4)]), (1, 6), "una con contenido");
    }
}
