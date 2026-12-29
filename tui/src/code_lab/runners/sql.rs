//! Adaptador para SQL con el SQLite incluido en BASIC: no hay que instalar
//! nada.
//!
//! Cada caso empieza con una base de datos nueva, en memoria, con las tablas de
//! `sql/tienda.sql`. La entrada del caso es SQL que se ejecuta antes del código
//! del ejercicio y, tras una línea [`MARK`], después:
//!
//! ```sql
//! INSERT INTO clientes …;   -- cambia los datos
//! -- después
//! SELECT … FROM clientes;   -- comprueba el efecto
//! ```
//!
//! La salida son las filas de todas las consultas posteriores a la preparación,
//! con las columnas separadas por ` | `. En las comprobaciones, un error es un
//! resultado más: `rechazado: UNIQUE`.

use std::path::Path;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use rusqlite::config::DbConfig;
use rusqlite::fallible_iterator::FallibleIterator;
use rusqlite::limits::Limit;
use rusqlite::types::ValueRef;
use rusqlite::{Batch, Connection, Error, ErrorCode, Statement, ffi};

use crate::code_lab::domain::{ExecutionPhase, ExecutionResult};
use crate::error::BasicError;

use super::{Detection, LanguageRunner, RunOutcome, RunRequest, failed_outcome, run_cases};

const STORE: &str = include_str!("sql/tienda.sql");
/// Separa, en la entrada de un caso, la preparación de las comprobaciones.
const MARK: &str = "-- después";
/// Nombre que se muestra en los errores.
const FILE: &str = "consulta.sql";
const MAX_ROWS: usize = 500;

/// Runner de SQL.
#[derive(Debug, Clone, Copy, Default)]
pub struct SqlRunner;

impl SqlRunner {
    pub fn new() -> Self {
        Self
    }
}

/// Error al ejecutar un script.
#[derive(Debug)]
struct Failure {
    message: String,
    /// El SQL no se entiende o nombra algo que no existe.
    invalid: bool,
}

impl LanguageRunner for SqlRunner {
    fn language_code(&self) -> &'static str {
        "sql"
    }

    fn detect(&self, _vault: &Path) -> Result<Detection, BasicError> {
        let version = rusqlite::version().to_string();
        Ok(Detection {
            execution: result(ExecutionPhase::Detect, &version, Ok(version.clone()), 0),
            version: Some(version),
        })
    }

    fn run(&self, request: &RunRequest) -> Result<RunOutcome, BasicError> {
        let started = Instant::now();
        let detection = self.detect(&request.vault)?;
        let executions = vec![detection.execution];
        let mut invalid = None;
        let outcome = run_cases(
            request,
            detection.version.clone(),
            executions.clone(),
            started,
            |_, input| {
                let start = Instant::now();
                let output = run_case(&request.code, input, request.timeout())?;
                let elapsed = u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX);
                if let Err(failure) = &output
                    && failure.invalid
                    && invalid.is_none()
                {
                    invalid = Some(failure.message.clone());
                }
                let output = output.map_err(|failure| failure.message);
                Ok(result(ExecutionPhase::Test, input, output, elapsed))
            },
        )?;
        // SQL no se compila aparte: un error de sintaxis se descubre al usarlo.
        Ok(match invalid {
            Some(message) => {
                let mut executions = executions;
                executions.push(result(ExecutionPhase::Build, FILE, Err(message), 0));
                failed_outcome(
                    detection.version,
                    Some(false),
                    &request.test_spec,
                    executions,
                    started.elapsed().as_millis(),
                )
            }
            None => outcome,
        })
    }
}

fn result(
    phase: ExecutionPhase,
    command: &str,
    output: Result<String, String>,
    duration_ms: u64,
) -> ExecutionResult {
    let ok = output.is_ok();
    let (stdout, stderr) = match output {
        Ok(text) => (text, String::new()),
        Err(text) => (String::new(), text),
    };
    ExecutionResult {
        phase,
        command: command.to_string(),
        exit_code: Some(i32::from(!ok)),
        stdout,
        stderr,
        duration_ms,
    }
}

fn run_case(
    code: &str,
    input: &str,
    timeout: Duration,
) -> Result<Result<String, Failure>, BasicError> {
    let connection = Connection::open_in_memory()?;
    connection.set_db_config(DbConfig::SQLITE_DBCONFIG_DQS_DML, false)?;
    connection.set_db_config(DbConfig::SQLITE_DBCONFIG_DQS_DDL, false)?;
    // Un ejercicio no abre ni crea archivos.
    connection.set_limit(Limit::SQLITE_LIMIT_ATTACHED, 0)?;

    let (before, after) = input.split_once(MARK).unwrap_or((input, ""));
    connection.execute_batch(STORE)?;
    connection.execute_batch(before)?;

    // Una consulta recursiva puede no terminar: se corta desde otro hilo.
    let interrupt = connection.get_interrupt_handle();
    let (done, finished) = mpsc::channel::<()>();
    let watchdog = std::thread::spawn(move || {
        if finished.recv_timeout(timeout) == Err(mpsc::RecvTimeoutError::Timeout) {
            interrupt.interrupt();
        }
    });

    let mut output = String::new();
    let mut outcome = run_script(&connection, code, &mut output, false);
    if outcome.is_ok() {
        // Lo que no se confirma no existe para los demás.
        if !connection.is_autocommit() {
            connection.execute_batch("ROLLBACK")?;
        }
        outcome = run_script(&connection, after, &mut output, true);
    }
    drop(done);
    let _ = watchdog.join();
    Ok(outcome.map(|()| output))
}

/// Ejecuta las sentencias en orden y añade sus filas a `output`. Con
/// `tolerant`, un error se anota como resultado y se sigue.
fn run_script(
    connection: &Connection,
    sql: &str,
    output: &mut String,
    tolerant: bool,
) -> Result<(), Failure> {
    let mut batch = Batch::new(connection, sql);
    loop {
        let step = match batch.next() {
            Ok(None) => return Ok(()),
            Ok(Some(mut statement)) => write_rows(&mut statement, output),
            // La comprobación usa algo que el ejercicio debía haber creado.
            Err(error) if tolerant => {
                let message = match &error {
                    Error::SqlInputError { msg, .. } => msg.clone(),
                    other => other.to_string(),
                };
                return Err(Failure {
                    message: format!("Al comprobar el resultado: {message}"),
                    invalid: false,
                });
            }
            // Sin poder leer la sentencia no se sabe dónde empieza la siguiente.
            Err(error) => return Err(describe(&error, sql)),
        };
        match step {
            Ok(()) => {}
            Err(error)
                if tolerant
                    && error.sqlite_error_code() != Some(ErrorCode::OperationInterrupted) =>
            {
                output.push_str(&format!("rechazado: {}\n", constraint(&error)));
            }
            Err(error) => return Err(describe(&error, sql)),
        }
    }
}

fn write_rows(statement: &mut Statement<'_>, output: &mut String) -> Result<(), Error> {
    // De un plan solo interesa la descripción de cada paso.
    let columns = if statement.is_explain() == 2 {
        3..4
    } else {
        0..statement.column_count()
    };
    let mut rows = statement.raw_query();
    let mut count = 0;
    while let Some(row) = rows.next()? {
        count += 1;
        if count > MAX_ROWS {
            output.push_str(&format!("… más de {MAX_ROWS} filas\n"));
            break;
        }
        let values = columns
            .clone()
            .map(|column| row.get_ref(column).map(text))
            .collect::<Result<Vec<_>, _>>()?;
        output.push_str(&values.join(" | "));
        output.push('\n');
    }
    Ok(())
}

fn text(value: ValueRef<'_>) -> String {
    match value {
        ValueRef::Null => "NULL".to_string(),
        ValueRef::Integer(number) => number.to_string(),
        ValueRef::Real(number) => format!("{number:?}"),
        ValueRef::Text(bytes) => String::from_utf8_lossy(bytes).into_owned(),
        ValueRef::Blob(bytes) => format!("<{} bytes>", bytes.len()),
    }
}

/// Qué restricción se ha incumplido, sin los nombres elegidos en el ejercicio.
fn constraint(error: &Error) -> String {
    let code = error.sqlite_error().map(|error| error.extended_code);
    match code {
        Some(ffi::SQLITE_CONSTRAINT_CHECK) => "CHECK",
        Some(ffi::SQLITE_CONSTRAINT_UNIQUE) => "UNIQUE",
        Some(ffi::SQLITE_CONSTRAINT_PRIMARYKEY | ffi::SQLITE_CONSTRAINT_ROWID) => "PRIMARY KEY",
        Some(ffi::SQLITE_CONSTRAINT_NOTNULL) => "NOT NULL",
        Some(ffi::SQLITE_CONSTRAINT_FOREIGNKEY | ffi::SQLITE_CONSTRAINT_TRIGGER) => {
            // `ON DELETE RESTRICT` se comunica como si fuera un disparador.
            if error.to_string().contains("FOREIGN KEY") {
                "FOREIGN KEY"
            } else {
                return error.to_string();
            }
        }
        Some(ffi::SQLITE_CONSTRAINT_DATATYPE) => "tipo",
        _ => return error.to_string(),
    }
    .to_string()
}

fn describe(error: &Error, script: &str) -> Failure {
    let (message, position) = match error {
        // `sql` es el resto del script desde la sentencia que falla.
        Error::SqlInputError {
            msg, sql, offset, ..
        } => {
            let rest = script.len().saturating_sub(sql.len());
            (msg, usize::try_from(*offset).ok().map(|at| rest + at))
        }
        // `no such table: nada`: sin posición, se busca el nombre.
        Error::SqliteFailure(
            ffi::Error {
                extended_code: 1, ..
            },
            Some(msg),
        ) => {
            let name = msg.rsplit(": ").next().unwrap_or(msg);
            (msg, script.find(name))
        }
        _ => {
            let interrupted = error.sqlite_error_code() == Some(ErrorCode::OperationInterrupted);
            return Failure {
                message: if interrupted {
                    "La consulta tarda demasiado. ¿Le falta una condición de parada?".to_string()
                } else {
                    error.to_string()
                },
                invalid: false,
            };
        }
    };
    let message = match position {
        Some(position) => {
            let position = (0..=position.min(script.len()))
                .rev()
                .find(|&at| script.is_char_boundary(at))
                .unwrap_or(0);
            let before = &script[..position];
            let start = before.rfind('\n').map_or(0, |at| at + 1);
            let line = script[start..].lines().next().unwrap_or("");
            let number = before.matches('\n').count() + 1;
            let column = " ".repeat(script[start..position].chars().count());
            format!("{FILE}:{number}: {message}\n  {line}\n  {column}^")
        }
        None => message.clone(),
    };
    Failure {
        message,
        invalid: true,
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing;
    use super::*;

    const LIMIT: Duration = Duration::from_secs(5);

    fn rows(code: &str, input: &str) -> String {
        run_case(code, input, LIMIT).unwrap().unwrap()
    }

    fn failure(code: &str) -> Failure {
        run_case(code, "", LIMIT).unwrap().unwrap_err()
    }

    #[test]
    fn rows_are_text_and_each_case_starts_again() {
        assert_eq!(
            rows("SELECT NULL, 2, 2.5, 3.0, 'ñ; -- no'; SELECT 1;", ""),
            "NULL | 2 | 2.5 | 3.0 | ñ; -- no\n1\n"
        );
        for _ in 0..2 {
            assert_eq!(
                rows(
                    "DELETE FROM lineas; SELECT count(*) FROM clientes",
                    "INSERT INTO clientes VALUES (99, 'Zoe', 'Lima', NULL, '2026-01-01');
                     -- después\nSELECT count(*) FROM lineas;"
                ),
                "9\n0\n"
            );
        }
    }

    #[test]
    fn checks_report_the_constraint_and_continue() {
        let checks = "-- después
            INSERT INTO clientes VALUES (1, 'A', 'B', NULL, '');
            INSERT INTO clientes VALUES (50, 'A', 'B', 'ana@ejemplo.com', '');
            INSERT INTO clientes VALUES (50, NULL, 'B', NULL, '');
            UPDATE productos SET precio = 0;
            DELETE FROM clientes WHERE id = 1;
            SELECT count(*) FROM clientes;";
        assert_eq!(
            rows("", checks),
            "rechazado: PRIMARY KEY\nrechazado: UNIQUE\nrechazado: NOT NULL\n\
             rechazado: CHECK\nrechazado: FOREIGN KEY\n8\n"
        );
    }

    #[test]
    fn an_open_transaction_is_lost() {
        let count = "-- después\nSELECT count(*) FROM lineas;";
        assert_eq!(rows("BEGIN; DELETE FROM lineas;", count), "19\n");
        assert_eq!(rows("BEGIN; DELETE FROM lineas; COMMIT;", count), "0\n");

        let missing = run_case("SELECT 1;", "-- después\nSELECT * FROM libros;", LIMIT);
        let missing = missing.unwrap().unwrap_err();
        assert_eq!(
            missing.message,
            "Al comprobar el resultado: no such table: libros"
        );
        assert!(!missing.invalid);
    }

    #[test]
    fn errors_point_to_their_line() {
        let error = failure("SELECT 1;\n-- ñ\nSELECT nombre,\n  'ñ', edad FROM clientes;");
        assert!(error.invalid);
        assert_eq!(
            error.message,
            "consulta.sql:4: no such column: edad\n    'ñ', edad FROM clientes;\n         ^"
        );
        assert!(
            failure("SELECT 1;\n\nSELECT * FROM nada;")
                .message
                .starts_with("consulta.sql:3: no such table")
        );
        assert!(failure("SELECT nombre FORM clientes;").invalid);
        // Las comillas dobles son para nombres, no para textos.
        assert!(failure("SELECT * FROM clientes WHERE ciudad = \"Lima\";").invalid);
        assert!(!failure("DELETE FROM clientes;").invalid);
    }

    #[test]
    fn endless_and_file_operations_are_stopped() {
        let endless = "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n)
            SELECT max(i) FROM n;";
        let error = run_case(endless, "", Duration::from_millis(50))
            .unwrap()
            .unwrap_err();
        assert!(error.message.contains("demasiado"), "{}", error.message);
        assert!(
            run_case("ATTACH 'otra.db' AS otra;", "", LIMIT)
                .unwrap()
                .is_err()
        );
        assert!(
            rows(
                "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n) SELECT i FROM n;",
                ""
            )
            .ends_with("filas\n")
        );
    }

    #[test]
    fn a_syntax_error_marks_its_line() {
        let vault = tempfile::TempDir::new().unwrap();
        let run = |code: &str| {
            let case = testing::case("uno", "", "1");
            SqlRunner
                .run(&testing::request(&vault, "sql", code, vec![case]))
                .unwrap()
        };
        let outcome = run("SELECT 1;
SELEC 2;");
        assert_eq!(outcome.compile_ok, Some(false));
        assert_eq!(outcome.compile_error_lines(), [2]);
        assert!(run("SELECT 1").passed());
        assert!(!run("SELECT 2").passed());
    }

    #[test]
    fn every_reference_solution_passes_and_no_starter_does() {
        testing::check_catalog(&SqlRunner);
    }

    /// El archivo que se descarga con los apuntes es el de los ejercicios.
    #[test]
    fn the_store_of_the_notes_is_the_same() {
        let notes = Path::new(env!("CARGO_MANIFEST_DIR")).join("../development/sql/tienda.sql");
        if let Ok(notes) = std::fs::read_to_string(notes) {
            assert_eq!(notes, STORE);
        }
    }
}
