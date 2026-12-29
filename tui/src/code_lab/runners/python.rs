//! Adaptador para Python usando el intérprete instalado por el usuario.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use crate::code_lab::domain::{ExecutionPhase, ExecutionResult};
use crate::error::BasicError;

use super::process::{self, CommandSpec};
use super::workspace::Workspace;
use super::{
    Detection, LanguageRunner, RunOutcome, RunRequest, failed_outcome, is_plausible_version,
    run_cases,
};

const LANGUAGE: &str = "python";
const DETECT_TIMEOUT_SECS: u64 = 5;
/// Compila sin ejecutar y muestra solo el error, sin la traza del comprobador.
const CHECK: &str = "import sys, traceback
try:
    compile(open('main.py', 'rb').read(), 'main.py', 'exec')
except (SyntaxError, ValueError) as error:
    sys.exit(''.join(traceback.format_exception_only(error)))
";
/// `-I` aísla el intérprete: solo la biblioteca estándar, sin variables
/// `PYTHON*` ni paquetes del usuario.
const ISOLATED: [&str; 3] = ["-I", "-X", "utf8"];

/// Runner de Python. No instala nada ni usa paquetes externos.
#[derive(Debug, Clone, Default)]
pub struct PythonRunner {
    python: OnceLock<PathBuf>,
}

impl PythonRunner {
    pub fn new() -> Self {
        Self::default()
    }

    /// Permite inyectar un intérprete falso en pruebas.
    pub fn with_python(python: impl Into<PathBuf>) -> Self {
        Self {
            python: OnceLock::from(python.into()),
        }
    }

    /// Ejecutable real: el del PATH puede ser el lanzador de un gestor de
    /// versiones, que no funciona con el HOME temporal del ejercicio.
    fn python(&self) -> &Path {
        self.python.get_or_init(|| {
            ["python3", "python"]
                .into_iter()
                .find_map(resolve)
                .unwrap_or_else(|| PathBuf::from("python3"))
        })
    }

    fn execute(
        &self,
        workspace: &Workspace,
        phase: ExecutionPhase,
        label: &str,
        args: &[&str],
        stdin: Option<&str>,
        timeout: Duration,
    ) -> Result<ExecutionResult, BasicError> {
        process::run(&CommandSpec {
            program: self.python(),
            args: args.iter().map(process::arg).collect(),
            cwd: &workspace.project_dir,
            stdin,
            timeout,
            phase,
            label,
            logs: &workspace.logs,
            home: &workspace.home,
            tmp: &workspace.tmp,
            env: &[],
        })
    }

    fn detect_in(&self, workspace: &Workspace, timeout: Duration) -> Result<Detection, BasicError> {
        let execution = self.execute(
            workspace,
            ExecutionPhase::Detect,
            "detect",
            &["--version"],
            None,
            timeout,
        )?;
        let version = execution
            .stdout
            .trim()
            .trim_start_matches("Python ")
            .to_string();
        // Los ejercicios necesitan Python 3.
        let valid =
            execution.succeeded() && version.starts_with("3.") && is_plausible_version(&version);
        Ok(Detection {
            version: valid.then_some(version),
            execution,
        })
    }
}

fn resolve(command: &str) -> Option<PathBuf> {
    let output = Command::new(command)
        .args([
            "-c",
            "import sys; assert sys.version_info[0] == 3; print(sys.executable)",
        ])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()
        .filter(|output| output.status.success())?;
    let path = PathBuf::from(String::from_utf8_lossy(&output.stdout).trim());
    path.is_file().then_some(path)
}

impl LanguageRunner for PythonRunner {
    fn language_code(&self) -> &'static str {
        LANGUAGE
    }

    fn detect(&self, vault: &Path) -> Result<Detection, BasicError> {
        let workspace = Workspace::create(vault)?;
        self.detect_in(&workspace, Duration::from_secs(DETECT_TIMEOUT_SECS))
    }

    fn run(&self, request: &RunRequest) -> Result<RunOutcome, BasicError> {
        let started = Instant::now();
        let workspace = Workspace::create(&request.vault)?;
        let timeout = request.timeout();
        let detection = self.detect_in(&workspace, timeout)?;
        let mut executions = vec![detection.execution];
        if detection.version.is_none() {
            return Ok(failed_outcome(
                None,
                None,
                &request.test_spec,
                executions,
                started.elapsed().as_millis(),
            ));
        }

        workspace.write("project/main.py", &request.code)?;
        let [isolated, option, utf8] = ISOLATED;
        let check = self.execute(
            &workspace,
            ExecutionPhase::Build,
            "check",
            &[isolated, option, utf8, "-c", CHECK],
            None,
            timeout,
        )?;
        let valid = check.succeeded();
        executions.push(check);
        if !valid {
            return Ok(failed_outcome(
                detection.version,
                Some(false),
                &request.test_spec,
                executions,
                started.elapsed().as_millis(),
            ));
        }
        run_cases(
            request,
            detection.version,
            executions,
            started,
            |label, input| {
                self.execute(
                    &workspace,
                    ExecutionPhase::Run,
                    label,
                    &[isolated, option, utf8, "main.py"],
                    Some(input),
                    timeout,
                )
            },
        )
    }
}

#[cfg(test)]
mod tests {
    use tempfile::TempDir;

    use super::*;
    use crate::code_lab::catalog::{ExerciseSeed, python_catalog};
    use crate::code_lab::domain::{TestCase, TestSpec};

    fn request(vault: &TempDir, code: &str, cases: Vec<TestCase>) -> RunRequest {
        RunRequest {
            exercise_id: 1,
            language: LANGUAGE.to_string(),
            code: code.to_string(),
            test_spec: TestSpec {
                cases,
                ..TestSpec::default()
            },
            timeout_secs: 10,
            vault: vault.path().to_path_buf(),
        }
    }

    fn case(input: &str, expected: &str) -> TestCase {
        TestCase {
            name: "eco".into(),
            input: input.into(),
            expected_output: expected.into(),
            visible: true,
        }
    }

    #[cfg(unix)]
    #[test]
    fn fake_python_separates_syntax_errors_from_failed_cases() {
        use std::os::unix::fs::PermissionsExt;

        let tools = TempDir::new().unwrap();
        let vault = TempDir::new().unwrap();
        let python = tools.path().join("python3");
        let install = |version: &str| {
            std::fs::write(
                &python,
                format!(
                    "#!/bin/sh\ncase \"$1 $4\" in\n  --version*) echo Python {version} ;;\n  \
                     *-c) ! grep -q roto main.py ;;\n  *main.py) cat ;;\nesac\n"
                ),
            )
            .unwrap();
            std::fs::set_permissions(&python, std::fs::Permissions::from_mode(0o755)).unwrap();
        };
        install("3.14.1");
        let runner = PythonRunner::with_python(&python);
        let cases = vec![case("hola\n", "hola\n"), case("hola\n", "adiós")];

        let outcome = runner.run(&request(&vault, "eco", cases.clone())).unwrap();
        assert_eq!(outcome.sdk_version.as_deref(), Some("3.14.1"));
        assert_eq!((outcome.tests_passed, outcome.tests_total), (1, 2));
        assert_eq!(outcome.compile_ok, Some(true));
        assert!(!outcome.passed());

        let outcome = runner.run(&request(&vault, "roto", cases.clone())).unwrap();
        assert_eq!(outcome.compile_ok, Some(false));
        assert_eq!(outcome.tests_passed, 0);

        // Python 2 no sirve: se informa como no disponible.
        install("2.7.18");
        let outcome = runner.run(&request(&vault, "eco", cases)).unwrap();
        assert_eq!(outcome.sdk_version, None);
        assert_eq!(outcome.compile_ok, None);
    }

    #[test]
    #[ignore = "requiere Python 3.11 o posterior"]
    fn real_python_points_to_the_line_of_a_syntax_error() {
        let vault = TempDir::new().unwrap();
        for (code, line) in [
            ("x = 1\nprint(x\n", 2),
            ("if True:\nprint(1)\n", 2),
            ("a = 1\n\nb = = 2\n", 3),
        ] {
            let outcome = PythonRunner::new()
                .run(&request(&vault, code, vec![case("", "")]))
                .unwrap();
            assert_eq!(outcome.compile_ok, Some(false));
            assert_eq!(outcome.compile_error_lines(), vec![line], "{code}");
        }
    }

    #[test]
    #[ignore = "requiere Python 3.11 o posterior"]
    fn real_python_accepts_every_reference_solution_and_no_starter() {
        let runner = PythonRunner::new();
        // Cada ejercicio arranca varios procesos: se reparten en hilos.
        std::thread::scope(|scope| {
            for exercises in python_catalog().exercises.chunks(6) {
                let runner = &runner;
                scope.spawn(move || {
                    for exercise in exercises {
                        check(runner, exercise);
                    }
                });
            }
        });
    }

    fn check(runner: &PythonRunner, exercise: &ExerciseSeed) {
        let vault = TempDir::new().unwrap();
        let cases: Vec<TestCase> = exercise
            .test_cases
            .iter()
            .map(|case| TestCase {
                name: case.name.into(),
                input: case.input.into(),
                expected_output: case.expected_output.into(),
                visible: case.visible,
            })
            .collect();
        let outcome = runner
            .run(&request(&vault, exercise.reference_solution, cases.clone()))
            .unwrap();
        assert!(
            outcome.passed(),
            "{}: {:?} {:?}",
            exercise.slug,
            outcome.first_error(),
            outcome.cases
        );
        let starter = runner
            .run(&request(&vault, exercise.starter_code, cases))
            .unwrap();
        assert_eq!(starter.compile_ok, Some(true), "{}", exercise.slug);
        assert!(!starter.passed(), "{} ya viene resuelto", exercise.slug);
    }
}
