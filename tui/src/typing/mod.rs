//! Mecanografía: qué se escribe, cómo se mide y qué se recuerda.
//!
//! [`Session`] es una máquina de estados sin reloj propio: recibe cada tecla
//! con su instante, así que se puede probar sin esperar. Los textos están en
//! [`catalog`], los teclados en [`keyboard`] y el historial en [`store`].

pub mod catalog;
pub mod english;
pub mod keyboard;
pub mod store;

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use crate::route::LessonKey;

pub use catalog::{Category, Drill};
pub use keyboard::Layout;
pub use store::{TypingStats, WeakKey};

/// Precisión con la que un ejercicio se da por superado.
pub const PASS_ACCURACY: f64 = 0.95;
/// Una pausa más larga no cuenta como tiempo de escritura.
const MAX_PAUSE: Duration = Duration::from_secs(5);
/// Una «palabra» son cinco caracteres: es la medida habitual de velocidad.
const WORD_CHARS: f64 = 5.0;

/// Precisión para superar la traducción de memoria. Cuenta letras acertadas a
/// la primera, y siempre hay más de una traducción posible.
pub const RECALL_ACCURACY: f64 = 0.80;

/// Cómo se practican las frases de una lección.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Writing {
    /// Se ve la frase y su traducción.
    Copy,
    /// Solo se ve la traducción.
    Recall,
}

/// Qué se está escribiendo.
#[derive(Debug, Clone, Copy)]
pub enum Task {
    Drill(&'static Drill),
    Phrases(LessonKey, Writing),
}

impl From<&'static Drill> for Task {
    fn from(drill: &'static Drill) -> Self {
        Self::Drill(drill)
    }
}

impl Task {
    /// Identifica sus sesiones en la base de datos.
    pub fn slug(self) -> String {
        match self {
            Self::Drill(drill) => drill.slug.to_string(),
            Self::Phrases(key, Writing::Copy) => format!("{key}/copiar"),
            Self::Phrases(key, Writing::Recall) => format!("{key}{}", store::RECALL_SUFFIX),
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Drill(drill) => drill.title,
            Self::Phrases(key, _) => key.spec().title,
        }
    }

    pub fn detail(self) -> &'static str {
        match self {
            Self::Drill(drill) => drill.detail,
            Self::Phrases(_, Writing::Copy) => {
                "Copia cada frase y fíjate en su traducción. Sin prisa: no hay límite de tiempo."
            }
            Self::Phrases(_, Writing::Recall) => {
                "Escribe en inglés lo que lees en español. Si fallas, se descubre la letra."
            }
        }
    }

    pub fn drill(self) -> Option<&'static Drill> {
        match self {
            Self::Drill(drill) => Some(drill),
            Self::Phrases(..) => None,
        }
    }

    pub fn recall(self) -> bool {
        matches!(self, Self::Phrases(_, Writing::Recall))
    }

    fn limit(self) -> Option<Duration> {
        self.drill()?.limit()
    }

    /// Precisión con la que se da por superado.
    pub fn goal(self) -> f64 {
        if self.recall() {
            RECALL_ACCURACY
        } else {
            PASS_ACCURACY
        }
    }
}

/// Resultado de cada posición ya recorrida.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    Hit,
    Miss,
    /// Sangría escrita sola tras un salto de línea.
    Auto,
}

/// Medidas de una sesión.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Score {
    /// Palabras por minuto, contando solo lo que quedó bien escrito.
    pub wpm: f64,
    /// Pulsaciones correctas sobre el total, de 0 a 1. Corregir no la mejora.
    pub accuracy: f64,
    pub duration: Duration,
    pub characters: u32,
    pub errors: u32,
    /// Precisión que hace falta para superarlo.
    pub goal: f64,
}

impl Score {
    pub fn passed(&self) -> bool {
        self.accuracy >= self.goal
    }
}

/// Aciertos y fallos de un carácter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct KeyCount {
    pub hits: u32,
    pub misses: u32,
}

/// Texto que se está escribiendo.
#[derive(Debug, Clone)]
pub struct Session {
    pub task: Task,
    layout: Layout,
    text: Vec<char>,
    marks: Vec<Mark>,
    /// Tiempo de escritura al dejar cada marca.
    times: Vec<Duration>,
    keystrokes: u32,
    errors: u32,
    keys: BTreeMap<char, KeyCount>,
    active: Duration,
    last: Option<Instant>,
    /// En una prueba contrarreloj, cuánto dura.
    limit: Option<Duration>,
    expired: bool,
    /// De memoria: ya se ha fallado la letra que toca, y se muestra.
    revealed: bool,
}

impl Session {
    pub fn new(task: impl Into<Task>, layout: Layout, text: &str) -> Self {
        let task = task.into();
        Self {
            task,
            layout,
            text: text.chars().collect(),
            marks: Vec::new(),
            times: Vec::new(),
            keystrokes: 0,
            errors: 0,
            keys: BTreeMap::new(),
            active: Duration::ZERO,
            last: None,
            limit: task.limit(),
            expired: false,
            revealed: false,
        }
    }

    /// El mismo texto desde el principio.
    pub fn restart(&mut self) {
        let text = std::mem::take(&mut self.text);
        *self = Self {
            text,
            ..Self::new(self.task, self.layout, "")
        };
    }

    pub fn text(&self) -> &[char] {
        &self.text
    }

    pub fn marks(&self) -> &[Mark] {
        &self.marks
    }

    pub fn keys(&self) -> &BTreeMap<char, KeyCount> {
        &self.keys
    }

    pub fn position(&self) -> usize {
        self.marks.len()
    }

    /// Carácter que toca escribir.
    pub fn expected(&self) -> Option<char> {
        self.text.get(self.position()).copied()
    }

    pub fn started(&self) -> bool {
        self.last.is_some()
    }

    pub fn finished(&self) -> bool {
        self.expired || self.position() >= self.text.len()
    }

    pub fn limit(&self) -> Option<Duration> {
        self.limit
    }

    /// Tiempo que queda en una prueba contrarreloj.
    pub fn remaining(&self, now: Instant) -> Option<Duration> {
        Some(self.limit?.saturating_sub(self.elapsed(now)))
    }

    /// Termina la prueba si se ha agotado su tiempo.
    pub fn expire(&mut self, now: Instant) {
        if self.finished() || self.remaining(now) != Some(Duration::ZERO) {
            return;
        }
        self.advance_clock(now);
        self.expired = true;
    }

    /// Palabras completas y sin errores escritas hasta ahora.
    pub fn words(&self) -> usize {
        let mut words = 0;
        let mut start = 0;
        for end in 0..=self.text.len() {
            if self.text.get(end).is_some_and(|it| !it.is_whitespace()) {
                continue;
            }
            if end > self.position() {
                break;
            }
            let word = &self.marks[start..end];
            words += usize::from(!word.is_empty() && word.iter().all(|mark| *mark == Mark::Hit));
            start = end + 1;
        }
        words
    }

    /// Escribe un carácter. Un error también avanza: se ve en rojo y se
    /// puede borrar.
    pub fn press(&mut self, character: char, now: Instant) {
        self.expire(now);
        if self.finished() {
            return;
        }
        let Some(expected) = self.expected() else {
            return;
        };
        self.advance_clock(now);
        self.mark(expected, character);
        self.times.resize(self.marks.len(), self.active);
    }

    fn mark(&mut self, expected: char, character: char) {
        if self.task.recall() {
            self.press_recalling(expected, character);
            return;
        }
        self.keystrokes += 1;
        let count = self.keys.entry(self.layout.key_for(expected)).or_default();
        if self.layout.accepts(expected, character) {
            count.hits += 1;
            self.marks.push(Mark::Hit);
        } else {
            count.misses += 1;
            self.errors += 1;
            self.marks.push(Mark::Miss);
        }
        if expected == '\n' {
            while self.expected() == Some(' ') {
                self.marks.push(Mark::Auto);
            }
        }
    }

    /// De memoria no se avanza hasta acertar, para que una palabra equivocada
    /// no descoloque el resto. Cada letra cuenta una vez, como mucho, y da
    /// igual si es mayúscula.
    fn press_recalling(&mut self, expected: char, typed: char) {
        let same = |letter: char| self.layout.accepts(letter, typed);
        let right = same(expected)
            || expected.to_lowercase().any(same)
            || expected.to_uppercase().any(same);
        if !self.revealed {
            self.keystrokes += 1;
            self.errors += u32::from(!right);
        }
        if right {
            self.marks
                .push(if self.revealed { Mark::Miss } else { Mark::Hit });
        }
        self.revealed = !right;
    }

    /// ¿Se muestra ya la letra que toca, porque se ha fallado?
    pub fn revealed(&self) -> bool {
        self.revealed
    }

    /// Líneas completas sin ningún fallo, y cuántas hay.
    pub fn clean_lines(&self) -> (usize, usize) {
        let mut start = 0;
        let (mut clean, mut total) = (0, 0);
        for line in self.text.split_inclusive(|character| *character == '\n') {
            let end = start + line.len();
            total += 1;
            let marks = self.marks.get(start..end);
            clean += usize::from(marks.is_some_and(|it| !it.contains(&Mark::Miss)));
            start = end;
        }
        (clean, total)
    }

    /// Borra el último carácter escrito y la sangría automática posterior.
    pub fn delete(&mut self, now: Instant) {
        self.expire(now);
        // De memoria lo escrito siempre es correcto: no hay nada que borrar.
        if self.finished() || self.marks.is_empty() || self.task.recall() {
            return;
        }
        self.advance_clock(now);
        while self.marks.last() == Some(&Mark::Auto) {
            self.marks.pop();
        }
        self.marks.pop();
        self.times.truncate(self.marks.len());
    }

    /// Borra hasta el inicio de la palabra.
    pub fn delete_word(&mut self, now: Instant) {
        let blank = |session: &Self| {
            session
                .position()
                .checked_sub(1)
                .is_some_and(|index| session.text[index].is_whitespace())
        };
        self.delete(now);
        while !self.task.recall() && self.position() > 0 && !self.finished() && !blank(self) {
            self.delete(now);
        }
    }

    /// Velocidad en cada uno de los `parts` tramos iguales de la sesión, para
    /// ver dónde se acelera o se afloja.
    pub fn pace(&self, parts: usize) -> Vec<f64> {
        let total = self.active.as_secs_f64();
        if parts == 0 || total <= 0.0 {
            return Vec::new();
        }
        let mut hits = vec![0u32; parts];
        for (mark, time) in self.marks.iter().zip(&self.times) {
            if *mark == Mark::Hit {
                let part = (time.as_secs_f64() / total * parts as f64) as usize;
                hits[part.min(parts - 1)] += 1;
            }
        }
        let minutes = total / parts as f64 / 60.0;
        hits.into_iter()
            .map(|hits| f64::from(hits) / WORD_CHARS / minutes)
            .collect()
    }

    fn advance_clock(&mut self, now: Instant) {
        self.active = self.elapsed(now);
        self.last = Some(now);
    }

    /// Tiempo escribiendo, sin las pausas largas. Contrarreloj cuentan todas.
    pub fn elapsed(&self, now: Instant) -> Duration {
        match self.last {
            Some(last) if !self.finished() => {
                let pause = now.saturating_duration_since(last);
                match self.limit {
                    Some(limit) => (self.active + pause).min(limit),
                    None => self.active + pause.min(MAX_PAUSE),
                }
            }
            _ => self.active,
        }
    }

    pub fn score(&self, now: Instant) -> Score {
        let duration = self.elapsed(now);
        let correct = self.marks.iter().filter(|mark| **mark == Mark::Hit).count() as u32;
        let minutes = duration.as_secs_f64() / 60.0;
        Score {
            wpm: if minutes > 0.0 {
                f64::from(correct) / WORD_CHARS / minutes
            } else {
                0.0
            },
            accuracy: if self.keystrokes == 0 {
                1.0
            } else {
                f64::from(self.keystrokes - self.errors) / f64::from(self.keystrokes)
            },
            duration,
            characters: correct,
            errors: self.errors,
            goal: self.task.goal(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session(text: &str) -> Session {
        Session::new(&catalog::DRILLS[0], Layout::Spain, text)
    }

    /// Escribe `typed` a un carácter por segundo.
    fn type_all(session: &mut Session, typed: &str, start: Instant) -> Instant {
        let mut now = start;
        for character in typed.chars() {
            now += Duration::from_secs(1);
            session.press(character, now);
        }
        now
    }

    #[test]
    fn speed_counts_five_characters_per_word() {
        let mut session = session("hola mundo.");
        let end = type_all(&mut session, "hola mundo.", Instant::now());
        assert!(session.finished());
        let score = session.score(end + Duration::from_secs(60));
        // El reloj empieza con la primera tecla y se para con la última.
        assert_eq!(score.duration, Duration::from_secs(10));
        assert!((score.wpm - 11.0 / 5.0 * 6.0).abs() < 1e-9);
        assert_eq!(score.accuracy, 1.0);
        assert!(score.passed());
    }

    #[test]
    fn a_corrected_error_still_lowers_accuracy() {
        let mut session = session("si");
        let now = type_all(&mut session, "x", Instant::now());
        assert_eq!(session.marks(), [Mark::Miss]);
        session.delete(now);
        assert_eq!(session.position(), 0);
        let now = type_all(&mut session, "si", now);
        let score = session.score(now);
        assert_eq!((score.characters, score.errors), (2, 1));
        assert!((score.accuracy - 2.0 / 3.0).abs() < 1e-9);
        assert!(!score.passed());
        // El fallo se apunta a la tecla que tocaba, no a la pulsada.
        assert_eq!(session.keys()[&'s'], KeyCount { hits: 1, misses: 1 });
        assert!(!session.keys().contains_key(&'x'));
    }

    #[test]
    fn indentation_is_written_and_deleted_with_its_line_break() {
        let mut session = session("a:\n    b");
        let now = type_all(&mut session, "a:\n", Instant::now());
        assert_eq!(session.expected(), Some('b'));
        assert_eq!(session.score(now).characters, 3);
        session.delete(now);
        assert_eq!(session.expected(), Some('\n'));
        type_all(&mut session, "\nb", now);
        assert!(session.finished());
    }

    #[test]
    fn deleting_a_word_stops_at_its_start() {
        let mut session = session("uno dos tres");
        let now = type_all(&mut session, "uno dos", Instant::now());
        session.delete_word(now);
        assert_eq!(session.position(), 4);
        session.delete_word(now);
        assert_eq!(session.position(), 0);
        session.delete_word(now);
        assert_eq!(session.position(), 0);
    }

    #[test]
    fn long_pauses_do_not_count() {
        let mut session = session("abc");
        let start = Instant::now();
        session.press('a', start);
        let later = start + Duration::from_secs(600);
        assert_eq!(session.elapsed(later), MAX_PAUSE);
        session.press('b', later);
        session.press('c', later + Duration::from_secs(1));
        assert_eq!(session.elapsed(later), MAX_PAUSE + Duration::from_secs(1));
    }

    fn one_minute(text: &str) -> Session {
        let drill = catalog::DRILLS
            .iter()
            .find(|drill| drill.slug == "en-1-min-palabras")
            .unwrap();
        Session::new(drill, Layout::Us, text)
    }

    #[test]
    fn a_timed_test_ends_with_its_minute_even_without_typing() {
        let mut session = one_minute(&"word ".repeat(100));
        let start = Instant::now();
        session.expire(start + Duration::from_secs(600));
        assert!(!session.started() && !session.finished());

        session.press('w', start);
        let middle = start + Duration::from_secs(45);
        session.expire(middle);
        assert_eq!(session.remaining(middle), Some(Duration::from_secs(15)));
        // Las teclas y los borrados que llegan tarde no cuentan.
        let late = start + Duration::from_secs(61);
        session.press('o', late);
        session.delete(late);
        assert!(session.finished());
        assert_eq!(session.position(), 1);
        let score = session.score(late + Duration::from_secs(9));
        assert_eq!(score.duration, Duration::from_secs(60));
        assert!((score.wpm - 0.2).abs() < 1e-9);

        session.restart();
        assert!(!session.finished());
        assert_eq!(session.limit(), Some(Duration::from_secs(60)));
    }

    #[test]
    fn recalling_waits_for_the_right_letter_and_counts_it_once() {
        let key = LessonKey::parse("ingles/to-be").unwrap();
        let task = Task::Phrases(key, Writing::Recall);
        let mut session = Session::new(task, Layout::Us, "I am\nWe go");
        let now = Instant::now();
        // La mayúscula no importa; «x» y «z» fallan la misma letra.
        for character in "i xz".chars() {
            session.press(character, now);
        }
        assert_eq!((session.position(), session.revealed()), (2, true));
        session.delete(now);
        session.delete_word(now);
        assert_eq!(session.position(), 2);
        for character in "am\nwe go".chars() {
            session.press(character, now);
        }
        assert!(session.finished() && !session.revealed());
        assert_eq!(session.clean_lines(), (1, 2));
        let score = session.score(now);
        assert_eq!((score.errors, score.characters), (1, 9));
        assert!((score.accuracy - 0.9).abs() < 1e-9 && score.passed());
    }

    #[test]
    fn only_complete_and_correct_words_are_counted() {
        let mut session = one_minute("one two three four");
        let now = Instant::now();
        for character in "one twx thr".chars() {
            session.press(character, now);
        }
        assert_eq!(session.words(), 1);
        for character in "ee four".chars() {
            session.press(character, now);
        }
        assert!(session.finished());
        assert_eq!(session.words(), 3);
    }

    #[test]
    fn a_keyboard_without_accents_accepts_the_plain_letter() {
        let mut session = Session::new(&catalog::DRILLS[0], Layout::Us, "¿Año?");
        let now = type_all(&mut session, "?Ano?", Instant::now());
        assert!(session.finished());
        assert_eq!(session.score(now).errors, 0);
        assert_eq!(session.keys()[&'n'].hits, 1);
        assert_eq!(session.keys()[&'?'].hits, 2);
    }

    #[test]
    fn the_pace_shows_where_the_session_slows_down() {
        let mut session = session("aaaaaaaaaaaaaaa");
        let start = Instant::now();
        assert!(session.pace(2).is_empty());
        // Diez letras en el primer segundo y cinco en el siguiente; una de
        // ellas se borra y se repite.
        for index in 0..=10 {
            session.press('a', start + Duration::from_millis(100 * index));
        }
        session.delete(start + Duration::from_millis(1000));
        for index in 1..=5 {
            session.press('a', start + Duration::from_millis(1000 + 200 * index));
        }
        assert!(session.finished());
        assert_eq!(session.pace(2), [120.0, 60.0]);
        let mean = session.pace(4).iter().sum::<f64>() / 4.0;
        assert!((mean - session.score(start).wpm).abs() < 0.001);
        session.restart();
        assert!(session.pace(2).is_empty());
    }

    #[test]
    fn restarting_keeps_only_the_text() {
        let mut session = session("ab");
        type_all(&mut session, "xb", Instant::now());
        assert!(session.finished());
        session.press('z', Instant::now());
        assert_eq!(session.position(), 2);
        session.restart();
        assert_eq!(session.text(), ['a', 'b']);
        assert!(!session.started() && session.keys().is_empty());
        assert_eq!(session.score(Instant::now()).errors, 0);
    }
}
