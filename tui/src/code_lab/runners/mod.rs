//! Adaptadores de ejecución de Code Lab.
//!
//! Un runner recibe código, casos de prueba y un espacio de trabajo; devuelve
//! trazas y resultados sin conocer la UI ni la base de datos. Añadir un
//! lenguaje significa implementar [`LanguageRunner`] y registrarlo en
//! [`runner_for`], sin tocar el editor ni el progreso.

mod cpp;
mod csharp;
mod java;
mod javascript;
mod process;
mod python;
mod rust;
mod session;
mod shell;
mod sql;
#[cfg(test)]
mod testing;
mod typescript;
mod web;
mod workspace;

use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Instant;

use crate::code_lab::domain::{
    AttemptStatus, AttemptSummary, ExecutionPhase, ExecutionResult, TestSpec,
};
use crate::error::BasicError;

pub use cpp::CppRunner;
pub use csharp::CSharpRunner;
pub use java::JavaRunner;
pub use javascript::JavaScriptRunner;
pub use python::PythonRunner;
pub use rust::RustRunner;
pub use shell::{ShellRunner, split_case};
pub use sql::SqlRunner;
pub use typescript::TypeScriptRunner;
pub use web::WebRunner;
pub use workspace::Workspace;

/// Tiempo máximo por defecto para cada fase y caso de prueba.
pub const DEFAULT_TIMEOUT_SECS: u64 = 10;

/// Resultado de detectar el SDK de un lenguaje.
#[derive(Debug, Clone)]
pub struct Detection {
    pub version: Option<String>,
    pub execution: ExecutionResult,
}

impl Detection {
    pub fn available(&self) -> bool {
        self.version.is_some()
    }
}

/// Solicitud de ejecución independiente del lenguaje.
#[derive(Debug, Clone)]
pub struct RunRequest {
    pub exercise_id: i64,
    pub language: String,
    pub code: String,
    pub test_spec: TestSpec,
    pub timeout_secs: u64,
    /// Raíz del vault. Se usa para rechazar espacios de trabajo que caigan
    /// dentro de él.
    pub vault: PathBuf,
}

impl RunRequest {
    pub fn timeout(&self) -> std::time::Duration {
        std::time::Duration::from_secs(self.timeout_secs.max(1))
    }
}

/// Resultado de un caso de prueba.
#[derive(Debug, Clone)]
pub struct CaseResult {
    pub name: String,
    pub passed: bool,
    /// Los casos ocultos se ejecutan, pero la UI no muestra su contenido.
    pub visible: bool,
    pub expected: String,
    pub actual: String,
    pub duration_ms: u64,
}

/// Resultado agregado de una ejecución.
#[derive(Debug, Clone)]
pub struct RunOutcome {
    pub status: AttemptStatus,
    pub sdk_version: Option<String>,
    pub compile_ok: Option<bool>,
    pub tests_passed: i32,
    pub tests_total: i32,
    pub duration_ms: u64,
    pub executions: Vec<ExecutionResult>,
    pub cases: Vec<CaseResult>,
}

impl RunOutcome {
    pub fn passed(&self) -> bool {
        self.status == AttemptStatus::Passed
    }

    /// Mensaje de la primera fase que falla o, si todas terminan bien, lo que
    /// escribió en la salida de errores el primer caso no superado.
    pub fn first_error(&self) -> Option<&str> {
        let failed_case = || {
            let runs = self.executions.len().checked_sub(self.cases.len())?;
            self.executions[runs..]
                .iter()
                .zip(&self.cases)
                .filter(|(_, case)| !case.passed)
                .map(|(execution, _)| execution.stderr.as_str())
                .find(|text| !text.trim().is_empty())
        };
        self.executions
            .iter()
            .find(|execution| !execution.succeeded())
            .and_then(|execution| {
                let output = execution.output();
                if output.trim().is_empty() {
                    None
                } else {
                    Some(output)
                }
            })
            .or_else(failed_case)
    }

    /// Líneas del código (desde 1) con errores de compilación, en orden.
    ///
    /// Reconoce el formato de cada herramienta; véase [`error_line`].
    pub fn compile_error_lines(&self) -> Vec<usize> {
        let mut lines: Vec<usize> = if self.compile_ok == Some(false) {
            let mut previous = "";
            self.first_error()
                .unwrap_or("")
                .lines()
                .filter_map(|text| error_line(std::mem::replace(&mut previous, text), text))
                .collect()
        } else {
            Vec::new()
        };
        lines.sort_unstable();
        lines.dedup();
        lines
    }
}

/// Línea del código que señala un mensaje de error, si la indica.
fn error_line(previous: &str, text: &str) -> Option<usize> {
    // Node.js: `ruta/main.js:4`.
    for file in ["main.js:", "main.ts:"] {
        if let Some((_, line)) = text.rsplit_once(file) {
            return line.trim().parse().ok();
        }
    }
    // Python: `File "main.py", line 3`.
    if let Some((_, line)) = text.split_once("File \"main.py\", line ") {
        return line.trim().parse().ok();
    }
    // Rust: `--> main.rs:3:5` justo después de `error[E0308]: …`. Las notas
    // también llevan flecha, pero no señalan el fallo.
    if let Some(position) = text.trim_start().strip_prefix("--> main.rs:") {
        let error = previous.starts_with("error");
        return position.split(':').next().filter(|_| error)?.parse().ok();
    }
    // SQL: `consulta.sql:2: near "SELEC": syntax error`.
    if let Some(rest) = text.strip_prefix("consulta.sql:") {
        return rest.split_once(':')?.0.parse().ok();
    }
    // C++: `main.cpp:3:9: error: …`.
    if let Some(rest) = text.strip_prefix("main.cpp:") {
        let mut parts = rest.splitn(3, ':');
        let line = parts.next()?;
        return parts
            .nth(1)?
            .starts_with(" error")
            .then(|| line.parse().ok())
            .flatten();
    }
    // Bash: `script.sh: line 3: syntax error near …`. La segunda línea, con
    // el código, repite el número.
    if let Some(rest) = text.strip_prefix("script.sh: line ") {
        return rest.split_once(':')?.0.parse().ok();
    }
    // Java: `Main.java:3: error: …`.
    if let Some(rest) = text.strip_prefix("Main.java:") {
        let (line, message) = rest.split_once(':')?;
        return message
            .starts_with(" error")
            .then(|| line.parse().ok())
            .flatten();
    }
    // .NET y TypeScript: `Program.cs(7,2): error CS1002: …`.
    let (location, _) = text.split_once("): error ")?;
    let (_, position) = location.rsplit_once('(')?;
    position.split(',').next()?.trim().parse().ok()
}

impl From<&RunOutcome> for AttemptSummary {
    fn from(outcome: &RunOutcome) -> Self {
        Self {
            status: outcome.status,
            duration_ms: outcome.duration_ms,
            tests_passed: outcome.tests_passed,
            tests_total: outcome.tests_total,
            compile_ok: outcome.compile_ok,
            executions: outcome.executions.clone(),
        }
    }
}

/// Contrato común de todos los runners.
pub trait LanguageRunner: Send + Sync {
    fn language_code(&self) -> &'static str;
    fn detect(&self, vault: &Path) -> Result<Detection, BasicError>;
    fn run(&self, request: &RunRequest) -> Result<RunOutcome, BasicError>;
}

/// Ejecuta todos los casos y reúne el resultado. `execute` recibe el nombre
/// de la fase y la entrada del caso.
fn run_cases(
    request: &RunRequest,
    sdk_version: Option<String>,
    mut executions: Vec<ExecutionResult>,
    started: Instant,
    mut execute: impl FnMut(&str, &str) -> Result<ExecutionResult, BasicError>,
) -> Result<RunOutcome, BasicError> {
    let mut cases = Vec::new();
    for (index, case) in request.test_spec.cases.iter().enumerate() {
        let execution = execute(&format!("case-{index:02}"), &case.input)?;
        let actual = normalize_output(&execution.stdout);
        let expected = normalize_output(&case.expected_output);
        cases.push(CaseResult {
            name: case.name.clone(),
            passed: execution.succeeded() && actual == expected,
            visible: case.visible,
            expected,
            actual,
            duration_ms: execution.duration_ms,
        });
        executions.push(execution);
    }
    if cases.is_empty() {
        executions.push(skipped(
            ExecutionPhase::Test,
            "la especificación no define casos de prueba",
        ));
    }
    let passed = cases.iter().filter(|case| case.passed).count();
    Ok(RunOutcome {
        status: if !cases.is_empty() && passed == cases.len() {
            AttemptStatus::Passed
        } else {
            AttemptStatus::Failed
        },
        sdk_version,
        compile_ok: Some(true),
        tests_passed: passed as i32,
        tests_total: cases.len() as i32,
        duration_ms: elapsed_ms(started.elapsed().as_millis()),
        executions,
        cases,
    })
}

fn is_plausible_version(version: &str) -> bool {
    !version.is_empty()
        && version.chars().all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '.' | '-' | '+')
        })
}

fn skipped(phase: ExecutionPhase, reason: &str) -> ExecutionResult {
    ExecutionResult {
        phase,
        command: String::new(),
        exit_code: None,
        stdout: String::new(),
        stderr: format!("Fase omitida: {reason}"),
        duration_ms: 0,
    }
}

fn failed_outcome(
    sdk_version: Option<String>,
    compile_ok: Option<bool>,
    spec: &TestSpec,
    executions: Vec<ExecutionResult>,
    elapsed: u128,
) -> RunOutcome {
    RunOutcome {
        status: AttemptStatus::Failed,
        sdk_version,
        compile_ok,
        tests_passed: 0,
        tests_total: spec.cases.len() as i32,
        duration_ms: elapsed_ms(elapsed),
        executions,
        cases: Vec::new(),
    }
}

fn elapsed_ms(elapsed: u128) -> u64 {
    u64::try_from(elapsed).unwrap_or(u64::MAX)
}

static CSHARP: OnceLock<CSharpRunner> = OnceLock::new();
static JAVASCRIPT: OnceLock<JavaScriptRunner> = OnceLock::new();
static PYTHON: OnceLock<PythonRunner> = OnceLock::new();
static TYPESCRIPT: OnceLock<TypeScriptRunner> = OnceLock::new();
static RUST: OnceLock<RustRunner> = OnceLock::new();
static JAVA: OnceLock<JavaRunner> = OnceLock::new();
static WEB: OnceLock<WebRunner> = OnceLock::new();
static SQL: SqlRunner = SqlRunner;
static CPP: OnceLock<CppRunner> = OnceLock::new();
static SHELL: OnceLock<ShellRunner> = OnceLock::new();

/// Runner por defecto para el lenguaje indicado.
pub fn runner_for(language: &str) -> Option<&'static dyn LanguageRunner> {
    match language {
        "csharp" => Some(CSHARP.get_or_init(CSharpRunner::new)),
        "javascript" => Some(JAVASCRIPT.get_or_init(JavaScriptRunner::new)),
        "python" => Some(PYTHON.get_or_init(PythonRunner::new)),
        "typescript" => Some(TYPESCRIPT.get_or_init(TypeScriptRunner::new)),
        "rust" => Some(RUST.get_or_init(RustRunner::new)),
        "java" => Some(JAVA.get_or_init(JavaRunner::new)),
        "html-css" => Some(WEB.get_or_init(WebRunner::new)),
        "sql" => Some(&SQL),
        "cpp" => Some(CPP.get_or_init(CppRunner::new)),
        "linux" => Some(SHELL.get_or_init(ShellRunner::new)),
        _ => None,
    }
}

/// Compara salidas ignorando espacios finales y líneas vacías al final.
pub fn normalize_output(text: &str) -> String {
    let lines: Vec<&str> = text.lines().map(str::trim_end).collect();
    lines.join("\n").trim_end_matches('\n').to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compile_errors_point_to_their_lines_once() {
        use crate::code_lab::domain::ExecutionPhase;

        let mut outcome = RunOutcome {
            status: AttemptStatus::Failed,
            sdk_version: None,
            compile_ok: Some(false),
            tests_passed: 0,
            tests_total: 1,
            duration_ms: 1,
            executions: vec![ExecutionResult {
                phase: ExecutionPhase::Build,
                command: "dotnet build".into(),
                exit_code: Some(1),
                stdout: "/x/Program.cs(7,2): error CS1002: falta ;\n\
                         /x/Program.cs(3,1): warning CS0168: sin usar\n\
                         /x/Program.cs(2,9): error CS0103: Foo(1,2): error raro\n\
                         /x/Program.cs(7,2): error CS1002: falta ;\n"
                    .into(),
                stderr: String::new(),
                duration_ms: 1,
            }],
            cases: Vec::new(),
        };
        assert_eq!(outcome.compile_error_lines(), vec![2, 7]);
        outcome.executions[0].stdout.clear();
        outcome.executions[0].stderr =
            "/x/project/main.js:4\nlet = ;\n    ^\nSyntaxError: Unexpected token".into();
        assert_eq!(outcome.compile_error_lines(), vec![4]);
        outcome.executions[0].stderr =
            "  File \"main.py\", line 3\n    b = = 2\n        ^\nSyntaxError: invalid syntax"
                .into();
        assert_eq!(outcome.compile_error_lines(), vec![3]);
        for (message, lines) in [
            ("main.ts:2\nlet b: = 2;\n       ^", vec![2]),
            ("main.ts(5,7): error TS2322: Type 'string' is not…", vec![5]),
            (
                "error[E0308]: mismatched types\n --> main.rs:2:18\n  |\n\
                 note: function defined here\n --> main.rs:9:4",
                vec![2],
            ),
            (
                "Main.java:3: error: ';' expected\nMain.java:8: warning: aviso",
                vec![3],
            ),
        ] {
            outcome.executions[0].stderr = message.into();
            assert_eq!(outcome.compile_error_lines(), lines, "{message}");
        }
        // Un fallo en los casos no es un error de compilación.
        outcome.compile_ok = Some(true);
        assert!(outcome.compile_error_lines().is_empty());
    }

    #[test]
    fn normalizes_only_trailing_whitespace() {
        assert_eq!(normalize_output("  3  \n"), "  3");
        assert_eq!(normalize_output("uno\ndos\n\n"), "uno\ndos");
        assert_eq!(normalize_output(""), "");
    }

    #[test]
    fn every_catalog_language_has_its_runner() {
        for catalog in crate::code_lab::catalog::all_catalogs() {
            let code = catalog.language.code;
            // El inglés no se ejecuta: solo tiene conceptos.
            if catalog.exercises.is_empty() {
                assert!(runner_for(code).is_none(), "{code}");
                continue;
            }
            assert_eq!(runner_for(code).expect(code).language_code(), code);
        }
        assert!(runner_for("cobol").is_none());
    }

    #[test]
    fn outcome_converts_to_a_persistable_attempt_summary() {
        let outcome = RunOutcome {
            status: AttemptStatus::Passed,
            sdk_version: Some("10.0.400".to_string()),
            compile_ok: Some(true),
            tests_passed: 2,
            tests_total: 2,
            duration_ms: 1500,
            executions: Vec::new(),
            cases: Vec::new(),
        };
        let summary = AttemptSummary::from(&outcome);
        assert_eq!(summary.status, AttemptStatus::Passed);
        assert_eq!(summary.duration_seconds(), 1);
        assert_eq!(summary.score(), 1.0);
    }

    #[test]
    fn request_timeout_has_a_safe_minimum() {
        let request = RunRequest {
            exercise_id: 1,
            language: "csharp".to_string(),
            code: String::new(),
            test_spec: TestSpec::default(),
            timeout_secs: 0,
            vault: PathBuf::from("/tmp/vault"),
        };
        assert_eq!(request.timeout().as_secs(), 1);
    }
}
