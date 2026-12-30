//! Mecanografía: elegir un ejercicio, escribirlo y ver el resultado.

use std::time::{Duration, Instant};

use super::{App, Screen};
use crate::error::BasicError;
use crate::infra::catalog::unix_now;
use crate::route::{LessonKey, LessonState};
use crate::typing::catalog::{self, Random};
use crate::typing::{Drill, Layout, Score, Session, Task, TypingStats, Writing, store};

/// Tras la última letra se ignoran las teclas un momento: quien escribe
/// rápido pulsa alguna de más y saltaría el resultado sin verlo.
const SETTLE: Duration = Duration::from_millis(700);
/// Contrarreloj el final llega por sorpresa, a mitad de una palabra.
const SETTLE_TIMED: Duration = Duration::from_secs(2);

/// Resultado de la sesión que acaba de terminar.
#[derive(Debug, Clone)]
pub struct TypingResult {
    pub score: Score,
    /// Mejor velocidad anterior en el mismo ejercicio.
    pub previous_best: Option<f64>,
    finished: Instant,
    settle: Duration,
}

impl TypingResult {
    pub fn is_record(&self) -> bool {
        self.score.passed()
            && self
                .previous_best
                .is_none_or(|previous| self.score.wpm > previous)
    }

    pub fn settled(&self, now: Instant) -> bool {
        now.saturating_duration_since(self.finished) >= self.settle
    }
}

#[derive(Debug, Default)]
pub struct TypingState {
    pub layout: Layout,
    pub selected: usize,
    pub stats: TypingStats,
    pub session: Option<Session>,
    pub result: Option<TypingResult>,
}

impl App {
    pub(super) fn refresh_typing(&mut self) -> Result<(), BasicError> {
        self.typing.layout = store::layout(&self.database)?;
        self.typing.stats = store::stats(&self.database)?;
        self.move_typing(0);
        Ok(())
    }

    /// ¿Se está escribiendo? Entonces todas las teclas son del ejercicio.
    pub fn typing_active(&self) -> bool {
        self.screen == Screen::Typing
            && self.typing.session.is_some()
            && self.typing.result.is_none()
    }

    pub fn typing_drills(&self) -> Vec<&'static Drill> {
        catalog::drills(self.typing.layout)
    }

    pub fn selected_drill(&self) -> Option<&'static Drill> {
        self.typing_drills().get(self.typing.selected).copied()
    }

    /// Lo que conviene practicar ahora: el primer ejercicio sin superar y,
    /// con todos superados, las teclas en las que más se falla.
    pub fn suggested_drill(&self) -> Option<&'static Drill> {
        let stats = &self.typing.stats;
        let drills = self.typing_drills();
        drills
            .iter()
            .find(|drill| !drill.needs_history() && stats.drill(drill.slug).best.is_none())
            .or_else(|| {
                drills
                    .iter()
                    .find(|drill| drill.needs_history() && !stats.weak.is_empty())
            })
            .copied()
    }

    pub fn start_suggested_drill(&mut self) {
        match self.suggested_drill() {
            Some(drill) => {
                self.select_drill(Some(drill.slug));
                self.start_typing();
            }
            None => self.status = "Todos los ejercicios están superados.".into(),
        }
    }

    pub fn move_typing(&mut self, delta: isize) {
        let last = self.typing_drills().len().saturating_sub(1);
        self.typing.selected = self.typing.selected.saturating_add_signed(delta).min(last);
    }

    /// Cambia de teclado y conserva el ejercicio elegido.
    pub fn cycle_typing_layout(&mut self) -> Result<(), BasicError> {
        let selected = self.selected_drill().map(|drill| drill.slug);
        let layout = self.typing.layout.next();
        store::set_layout(&self.database, layout)?;
        self.typing.layout = layout;
        self.select_drill(selected);
        self.status = format!("Teclado: {}.", layout.label());
        Ok(())
    }

    fn select_drill(&mut self, slug: Option<&str>) {
        let position = self
            .typing_drills()
            .iter()
            .position(|drill| Some(drill.slug) == slug);
        match position {
            Some(position) => self.typing.selected = position,
            None => self.move_typing(0),
        }
    }

    /// Empieza el ejercicio elegido con un texto nuevo.
    pub fn start_typing(&mut self) {
        let Some(drill) = self.selected_drill() else {
            return;
        };
        let previous: Option<String> = self
            .typing
            .session
            .as_ref()
            .map(|session| session.text().iter().collect());
        let seed = unix_now() as u64 ^ (self.typing.stats.sessions as u64).rotate_left(32);
        let text = drill.compose(
            self.typing.layout,
            &self.typing.stats.weak,
            previous.as_deref(),
            &mut Random::new(seed),
        );
        self.typing.result = None;
        match text {
            Some(text) => {
                self.typing.session = Some(Session::new(drill, self.typing.layout, &text));
            }
            None => {
                self.typing.session = None;
                self.status = "Todavía no hay teclas débiles: practica otros ejercicios.".into();
            }
        }
    }

    /// Escribe frases de una lección: copiándolas o de memoria.
    pub fn start_writing(&mut self, key: LessonKey, mode: Writing) -> Result<(), BasicError> {
        let phrases = key.spec().phrases.iter().map(|(english, _)| *english);
        self.write_phrases(key, mode, phrases)
    }

    fn write_phrases<'a>(
        &mut self,
        key: LessonKey,
        mode: Writing,
        phrases: impl Iterator<Item = &'a str>,
    ) -> Result<(), BasicError> {
        self.set_screen(Screen::Typing)?;
        let seed = unix_now() as u64 ^ (self.typing.stats.sessions as u64).rotate_left(32);
        let text = catalog::phrases(phrases, &mut Random::new(seed));
        self.typing.result = None;
        self.typing.session = Some(Session::new(
            Task::Phrases(key, mode),
            self.typing.layout,
            &text,
        ));
        Ok(())
    }

    /// Después del resultado: otro texto o, en una lección, traducir lo que
    /// se acaba de copiar y volver a ella.
    pub fn continue_typing(&mut self) -> Result<(), BasicError> {
        let session = self.typing.session.as_ref();
        match session.map(|session| session.task) {
            Some(Task::Phrases(key, Writing::Copy)) => {
                // Las mismas que se acaban de copiar, en otro orden.
                let text: String = session.into_iter().flat_map(Session::text).collect();
                self.write_phrases(key, Writing::Recall, text.lines())
            }
            Some(Task::Phrases(_, Writing::Recall)) => self.leave_typing(),
            _ => {
                self.start_typing();
                Ok(())
            }
        }
    }

    /// Sale del ejercicio: a la lista o a la lección de la que venía.
    pub fn leave_typing(&mut self) -> Result<(), BasicError> {
        let task = self.typing.session.as_ref().map(|session| session.task);
        let Some(Task::Phrases(key, _)) = task else {
            self.close_typing();
            return Ok(());
        };
        self.return_to(Screen::Study(key))?;
        if self
            .lesson(key)
            .is_some_and(|lesson| lesson.state == LessonState::Completed)
        {
            self.status = "Lección completada. c abre la siguiente.".to_string();
        }
        Ok(())
    }

    /// Repite el mismo texto.
    pub fn restart_typing(&mut self) {
        self.typing.result = None;
        if let Some(session) = &mut self.typing.session {
            session.restart();
        }
    }

    /// Ejercicio que sigue al que se acaba de terminar.
    pub fn next_drill(&self) -> Option<&'static Drill> {
        let task = self.typing.session.as_ref()?.task;
        task.drill()?.next(self.typing.layout)
    }

    pub fn start_next_drill(&mut self) {
        if let Some(next) = self.next_drill() {
            self.select_drill(Some(next.slug));
            self.start_typing();
        }
    }

    pub fn typing_press(&mut self, character: char, now: Instant) -> Result<(), BasicError> {
        let Some(session) = &mut self.typing.session else {
            return Ok(());
        };
        session.press(character, now);
        self.finish_typing(now)
    }

    /// Termina la prueba contrarreloj cuyo tiempo se ha agotado.
    pub fn tick_typing(&mut self, now: Instant) -> Result<(), BasicError> {
        if let Some(session) = &mut self.typing.session {
            session.expire(now);
        }
        self.finish_typing(now)
    }

    /// Guarda la sesión si acaba de terminar.
    fn finish_typing(&mut self, now: Instant) -> Result<(), BasicError> {
        let Some(session) = &self.typing.session else {
            return Ok(());
        };
        if !session.finished() || self.typing.result.is_some() {
            return Ok(());
        }
        let score = session.score(now);
        let slug = session.task.slug();
        self.typing.result = Some(TypingResult {
            score,
            previous_best: self.typing.stats.drill(&slug).best,
            finished: now,
            settle: if session.limit().is_some() {
                SETTLE_TIMED
            } else {
                SETTLE
            },
        });
        store::record(&self.database, &slug, &score, session.keys())?;
        self.typing.stats = store::stats(&self.database)?;
        Ok(())
    }

    pub fn typing_delete(&mut self, word: bool, now: Instant) {
        if let Some(session) = &mut self.typing.session {
            if word {
                session.delete_word(now);
            } else {
                session.delete(now);
            }
        }
    }

    /// Vuelve a la lista. Una sesión a medias no se guarda.
    pub fn close_typing(&mut self) {
        self.typing.session = None;
        self.typing.result = None;
    }
}
