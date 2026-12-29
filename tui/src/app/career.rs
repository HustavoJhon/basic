//! Mapas de carrera: cuál se está viendo y a dónde lleva cada paso.

use super::App;
use crate::career::Map;
use crate::career::catalog::CAREERS;
use crate::error::BasicError;
use crate::infra::catalog as store;

/// Mapa que se está viendo y paso elegido.
#[derive(Debug, Default)]
pub struct CareerState {
    career: usize,
    /// Sin elegir, el paso por el que seguir.
    step: Option<usize>,
}

/// Clave de `meta` con el mapa elegido.
const META: &str = "career";

impl App {
    pub fn career_map(&self) -> Map {
        Map::build(&CAREERS[self.career.career], &self.routes)
    }

    pub fn career_index(&self) -> usize {
        self.career.career
    }

    /// Paso seleccionado de un mapa.
    pub fn career_step(&self, map: &Map) -> usize {
        self.career
            .step
            .or_else(|| map.current())
            .unwrap_or(0)
            .min(map.steps.len() - 1)
    }

    pub(super) fn load_career(&mut self) -> Result<(), BasicError> {
        let slug = store::meta(&self.database, META)?;
        self.career.career = CAREERS
            .iter()
            .position(|career| Some(career.slug) == slug.as_deref())
            .unwrap_or(0);
        Ok(())
    }

    /// Cambia de profesión y la recuerda para la próxima vez.
    pub fn move_career(&mut self, delta: isize) -> Result<(), BasicError> {
        let len = CAREERS.len() as isize;
        let index = (self.career.career as isize + delta).rem_euclid(len) as usize;
        self.career = CareerState {
            career: index,
            step: None,
        };
        store::set_meta(&self.database, META, CAREERS[index].slug)
    }

    pub fn move_career_step(&mut self, delta: isize) {
        let map = self.career_map();
        let len = map.steps.len() as isize;
        let index = (self.career_step(&map) as isize + delta).rem_euclid(len);
        self.career.step = Some(index as usize);
    }

    pub fn select_career_edge(&mut self, last: bool) {
        let len = self.career_map().steps.len();
        self.career.step = Some(if last { len - 1 } else { 0 });
    }

    /// Abre la ruta del paso elegido en la lección que toca o, con
    /// `lesson`, la propia lección.
    pub fn open_career_step(&mut self, lesson: bool) -> Result<(), BasicError> {
        let map = self.career_map();
        let step = &map.steps[self.career_step(&map)];
        let Some(id) = step.spec.technology() else {
            self.status = format!("BASIC todavía no tiene lecciones de «{}».", step.spec.title);
            return Ok(());
        };
        let key = step.next.or_else(|| {
            let route = self.route(id)?;
            let module = step.spec.modules(route).next()?;
            Some(module.lessons.first()?.key)
        });
        match (lesson, step.next, key) {
            (true, Some(key), _) => self.enter_lesson(key),
            (true, None, _) => {
                self.status = format!("No queda nada pendiente de «{}».", step.spec.title);
                Ok(())
            }
            (false, _, key) => {
                if let Some(key) = key {
                    self.select_lesson(key);
                }
                self.open_technology(id)
            }
        }
    }
}
