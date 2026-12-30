//! Historial de mecanografía en SQLite.

use std::collections::{BTreeMap, HashMap, HashSet};

use rusqlite::params;

use super::keyboard::Layout;
use super::{KeyCount, PASS_ACCURACY, RECALL_ACCURACY, Score};
use crate::error::BasicError;
use crate::infra::catalog::{meta, set_meta, unix_now};
use crate::infra::sqlite::Database;

/// Final del identificador de una traducción de memoria. Mide lo que se
/// recuerda, no la velocidad: no cuenta en la media ni en la mejor marca.
pub const RECALL_SUFFIX: &str = "/traducir";

const LAYOUT_KEY: &str = "typing.layout";
const RECENT: usize = 30;
const WEAK_KEYS: usize = 6;
/// Una tecla es débil a partir de estos fallos y de esta proporción.
const WEAK_MISSES: u32 = 2;
const WEAK_RATE: f64 = 0.04;
/// Al superar este total los recuentos se reducen a la mitad, para que
/// cuente más lo reciente y una tecla dominada deje de ser débil.
const KEY_WINDOW: u32 = 200;

/// Tecla en la que se falla a menudo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WeakKey {
    pub key: char,
    pub hits: u32,
    pub misses: u32,
}

impl WeakKey {
    pub fn error_rate(&self) -> f64 {
        f64::from(self.misses) / f64::from((self.hits + self.misses).max(1))
    }
}

/// Resumen de un ejercicio.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct DrillStats {
    pub sessions: i64,
    /// Mejor velocidad entre las sesiones superadas.
    pub best: Option<f64>,
}

/// Lo que muestra la pantalla de mecanografía.
#[derive(Debug, Clone, Default)]
pub struct TypingStats {
    pub sessions: i64,
    pub seconds: i64,
    /// De ellos, los de hoy.
    pub today: i64,
    /// Velocidad y precisión de las últimas sesiones, de antigua a reciente.
    pub recent: Vec<(f64, f64)>,
    pub drills: HashMap<String, DrillStats>,
    pub weak: Vec<WeakKey>,
    /// Aciertos y fallos recientes de cada carácter.
    pub keys: BTreeMap<char, KeyCount>,
}

impl TypingStats {
    pub fn drill(&self, slug: &str) -> DrillStats {
        self.drills.get(slug).copied().unwrap_or_default()
    }

    /// Mejor velocidad y el ejercicio en que se consiguió.
    pub fn best(&self) -> Option<(f64, &str)> {
        self.drills
            .iter()
            .filter(|(slug, _)| !slug.ends_with(RECALL_SUFFIX))
            .filter_map(|(slug, stats)| Some((stats.best?, slug.as_str())))
            .max_by(|a, b| a.0.total_cmp(&b.0))
    }

    /// Media de velocidad y precisión de las sesiones recientes.
    pub fn average(&self) -> Option<(f64, f64)> {
        let count = self.recent.len() as f64;
        (count > 0.0).then(|| {
            let (wpm, accuracy) = self
                .recent
                .iter()
                .fold((0.0, 0.0), |sum, it| (sum.0 + it.0, sum.1 + it.1));
            (wpm / count, accuracy / count)
        })
    }
}

/// Guarda una sesión terminada y sus aciertos por tecla.
pub fn record(
    database: &Database,
    drill: &str,
    score: &Score,
    keys: &BTreeMap<char, KeyCount>,
) -> Result<(), BasicError> {
    let transaction = database.connection().unchecked_transaction()?;
    transaction.execute(
        "INSERT INTO typing_sessions
             (drill, wpm, accuracy, duration_ms, characters, errors, finished_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            drill,
            score.wpm,
            score.accuracy,
            score.duration.as_millis() as i64,
            score.characters,
            score.errors,
            unix_now(),
        ],
    )?;
    for (key, count) in keys.iter().filter(|(key, _)| !key.is_whitespace()) {
        transaction.execute(
            "INSERT INTO typing_keys (key, hits, misses) VALUES (?1, ?2, ?3)
             ON CONFLICT (key) DO UPDATE SET
                 hits = hits + excluded.hits, misses = misses + excluded.misses",
            params![key.to_string(), count.hits, count.misses],
        )?;
    }
    transaction.execute(
        "UPDATE typing_keys SET hits = hits / 2, misses = misses / 2 WHERE hits + misses > ?1",
        [KEY_WINDOW],
    )?;
    transaction.commit()?;
    Ok(())
}

pub fn stats(database: &Database) -> Result<TypingStats, BasicError> {
    let connection = database.connection();
    let (sessions, milliseconds, today): (i64, i64, i64) = connection.query_row(
        "SELECT count(*), coalesce(sum(duration_ms), 0),
             coalesce(sum(CASE WHEN date(finished_at, 'unixepoch', 'localtime')
                 = date('now', 'localtime') THEN duration_ms END), 0)
         FROM typing_sessions",
        [],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
    )?;
    let mut recent = connection
        .prepare(
            "SELECT wpm, accuracy FROM typing_sessions WHERE drill NOT LIKE '%' || ?2
             ORDER BY id DESC LIMIT ?1",
        )?
        .query_map(params![RECENT as i64, RECALL_SUFFIX], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })?
        .collect::<Result<Vec<(f64, f64)>, _>>()?;
    recent.reverse();
    let drills = connection
        .prepare(
            "SELECT drill, count(*), max(CASE WHEN accuracy >=
                 CASE WHEN drill LIKE '%' || ?3 THEN ?2 ELSE ?1 END THEN wpm END)
             FROM typing_sessions GROUP BY drill",
        )?
        .query_map(
            params![PASS_ACCURACY, RECALL_ACCURACY, RECALL_SUFFIX],
            |row| {
                Ok((
                    row.get(0)?,
                    DrillStats {
                        sessions: row.get(1)?,
                        best: row.get(2)?,
                    },
                ))
            },
        )?
        .collect::<Result<HashMap<String, DrillStats>, _>>()?;
    let keys = connection
        .prepare("SELECT key, hits, misses FROM typing_keys")?
        .query_map([], |row| {
            let key: String = row.get(0)?;
            Ok((
                key.chars().next().unwrap_or(' '),
                KeyCount {
                    hits: row.get(1)?,
                    misses: row.get(2)?,
                },
            ))
        })?
        .collect::<Result<BTreeMap<_, _>, _>>()?;
    let mut weak: Vec<WeakKey> = keys
        .iter()
        .map(|(&key, &KeyCount { hits, misses })| WeakKey { key, hits, misses })
        .filter(|key| key.misses >= WEAK_MISSES && key.error_rate() >= WEAK_RATE)
        .collect();
    weak.sort_by(|a, b| {
        b.error_rate()
            .total_cmp(&a.error_rate())
            .then(a.key.cmp(&b.key))
    });
    weak.truncate(WEAK_KEYS);
    Ok(TypingStats {
        sessions,
        seconds: milliseconds / 1000,
        today: today / 1000,
        recent,
        drills,
        weak,
        keys,
    })
}

/// Prácticas de frases ya superadas, por su identificador.
pub fn passed_phrases(database: &Database) -> Result<HashSet<String>, BasicError> {
    let passed = database
        .connection()
        .prepare(
            "SELECT DISTINCT drill FROM typing_sessions WHERE drill LIKE '%/%'
             AND accuracy >= CASE WHEN drill LIKE '%' || ?3 THEN ?2 ELSE ?1 END",
        )?
        .query_map(
            params![PASS_ACCURACY, RECALL_ACCURACY, RECALL_SUFFIX],
            |row| row.get(0),
        )?
        .collect::<Result<_, _>>()?;
    Ok(passed)
}

pub fn layout(database: &Database) -> Result<Layout, BasicError> {
    Ok(meta(database, LAYOUT_KEY)?
        .and_then(|code| Layout::from_code(&code))
        .unwrap_or_default())
}

pub fn set_layout(database: &Database, layout: Layout) -> Result<(), BasicError> {
    set_meta(database, LAYOUT_KEY, layout.code())
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    fn score(wpm: f64, accuracy: f64) -> Score {
        Score {
            wpm,
            accuracy,
            duration: Duration::from_millis(30_500),
            characters: 100,
            errors: 4,
            goal: PASS_ACCURACY,
        }
    }

    fn keys(entries: &[(char, u32, u32)]) -> BTreeMap<char, KeyCount> {
        entries
            .iter()
            .map(|&(key, hits, misses)| (key, KeyCount { hits, misses }))
            .collect()
    }

    #[test]
    fn best_speed_ignores_careless_sessions() {
        let database = Database::open_in_memory().unwrap();
        assert!(stats(&database).unwrap().average().is_none());
        for (drill, wpm, accuracy) in [
            ("frases", 30.0, 0.97),
            ("frases", 80.0, 0.60),
            ("terminal", 20.0, 0.50),
        ] {
            record(&database, drill, &score(wpm, accuracy), &BTreeMap::new()).unwrap();
        }
        let stats = stats(&database).unwrap();
        assert_eq!((stats.sessions, stats.seconds, stats.today), (3, 91, 91));
        assert_eq!(stats.best(), Some((30.0, "frases")));
        assert_eq!(stats.drill("frases").sessions, 2);
        assert_eq!(stats.drill("terminal").best, None);
        assert_eq!(stats.recent.first(), Some(&(30.0, 0.97)));
        assert_eq!(stats.recent.last(), Some(&(20.0, 0.50)));
    }

    #[test]
    fn recalling_has_its_own_goal_and_does_not_count_as_speed() {
        let database = Database::open_in_memory().unwrap();
        for (drill, accuracy) in [
            ("ingles/to-be/copiar", 0.90),
            ("ingles/can/copiar", 0.96),
            ("ingles/can/traducir", 0.85),
            ("ingles/to-be/traducir", 0.70),
            ("frases", 1.0),
        ] {
            record(&database, drill, &score(40.0, accuracy), &BTreeMap::new()).unwrap();
        }
        let passed = passed_phrases(&database).unwrap();
        assert_eq!(passed.len(), 2);
        assert!(passed.contains("ingles/can/copiar") && passed.contains("ingles/can/traducir"));
        let stats = stats(&database).unwrap();
        assert_eq!((stats.sessions, stats.recent.len()), (5, 3));
        assert!(stats.drill("ingles/can/traducir").best.is_some());
        assert!(!stats.best().unwrap().1.ends_with(RECALL_SUFFIX));
    }

    #[test]
    fn weak_keys_are_sorted_and_stop_being_weak_with_practice() {
        let database = Database::open_in_memory().unwrap();
        let first = keys(&[('a', 95, 1), ('ñ', 5, 5), ('{', 8, 2), (' ', 1, 9)]);
        record(&database, "frases", &score(30.0, 0.9), &first).unwrap();
        let weak: Vec<char> = stats(&database)
            .unwrap()
            .weak
            .iter()
            .map(|weak| weak.key)
            .collect();
        assert_eq!(weak, ['ñ', '{']);

        for _ in 0..4 {
            record(
                &database,
                "frases",
                &score(30.0, 1.0),
                &keys(&[('ñ', 100, 0)]),
            )
            .unwrap();
        }
        let weak = stats(&database).unwrap().weak;
        assert!(weak.iter().all(|weak| weak.key != 'ñ'));
    }

    #[test]
    fn the_layout_is_remembered() {
        let database = Database::open_in_memory().unwrap();
        assert_eq!(layout(&database).unwrap(), Layout::Us);
        set_layout(&database, Layout::Spain).unwrap();
        set_layout(&database, Layout::LatinAmerica).unwrap();
        assert_eq!(layout(&database).unwrap(), Layout::LatinAmerica);
    }
}
