//! Adaptador para JavaScript usando el Node.js instalado por el usuario.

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

const LANGUAGE: &str = "javascript";
const DETECT_TIMEOUT_SECS: u64 = 5;

/// Runner de JavaScript. No instala nada ni usa paquetes externos.
#[derive(Debug, Clone, Default)]
pub struct JavaScriptRunner {
    node: OnceLock<PathBuf>,
}

impl JavaScriptRunner {
    pub fn new() -> Self {
        Self::default()
    }

    /// Permite inyectar un Node.js falso en pruebas.
    pub fn with_node(node: impl Into<PathBuf>) -> Self {
        Self {
            node: OnceLock::from(node.into()),
        }
    }

    /// Ejecutable real. Los gestores de versiones ponen en el PATH un
    /// lanzador que depende del HOME del usuario, y el ejercicio se ejecuta
    /// con un HOME temporal.
    fn node(&self) -> &Path {
        self.node.get_or_init(|| {
            Command::new("node")
                .args(["-p", "process.execPath"])
                .stdin(Stdio::null())
                .stderr(Stdio::null())
                .output()
                .ok()
                .filter(|output| output.status.success())
                .map(|output| PathBuf::from(String::from_utf8_lossy(&output.stdout).trim()))
                .filter(|path| path.is_file())
                .unwrap_or_else(|| PathBuf::from("node"))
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
            program: self.node(),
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
        let version = execution.stdout.trim().trim_start_matches('v').to_string();
        Ok(Detection {
            version: (execution.succeeded() && is_plausible_version(&version)).then_some(version),
            execution,
        })
    }
}

impl LanguageRunner for JavaScriptRunner {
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

        workspace.write("project/main.js", &request.code)?;
        // Comprueba la sintaxis sin ejecutar: separa «no compila» de «falla».
        let check = self.execute(
            &workspace,
            ExecutionPhase::Build,
            "check",
            &["--check", "main.js"],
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
                    &["main.js"],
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
    use crate::code_lab::catalog::{ExerciseSeed, javascript_catalog};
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

    #[cfg(unix)]
    #[test]
    fn fake_node_separates_syntax_errors_from_failed_cases() {
        use std::os::unix::fs::PermissionsExt;

        let tools = TempDir::new().unwrap();
        let vault = TempDir::new().unwrap();
        let node = tools.path().join("node");
        std::fs::write(
            &node,
            "#!/bin/sh\ncase \"$1\" in\n  --version) echo v26.1.0 ;;\n  \
             --check) ! grep -q roto main.js ;;\n  main.js) cat ;;\nesac\n",
        )
        .unwrap();
        std::fs::set_permissions(&node, std::fs::Permissions::from_mode(0o755)).unwrap();
        let runner = JavaScriptRunner::with_node(&node);
        let case = |expected: &str| TestCase {
            name: "eco".into(),
            input: "hola\n".into(),
            expected_output: expected.into(),
            visible: true,
        };

        let outcome = runner
            .run(&request(&vault, "eco", vec![case("hola\n"), case("adiós")]))
            .unwrap();
        assert_eq!(outcome.sdk_version.as_deref(), Some("26.1.0"));
        assert_eq!((outcome.tests_passed, outcome.tests_total), (1, 2));
        assert_eq!(outcome.compile_ok, Some(true));
        assert!(!outcome.passed());

        let outcome = runner
            .run(&request(&vault, "roto", vec![case("hola\n")]))
            .unwrap();
        assert_eq!(outcome.compile_ok, Some(false));
        assert_eq!(outcome.tests_passed, 0);
    }

    #[test]
    #[ignore = "requiere Node.js instalado"]
    fn real_node_accepts_every_reference_solution_and_no_starter() {
        let runner = JavaScriptRunner::new();
        // Cada ejercicio arranca varios procesos: se reparten en hilos.
        std::thread::scope(|scope| {
            for exercises in javascript_catalog().exercises.chunks(6) {
                let runner = &runner;
                scope.spawn(move || {
                    for exercise in exercises {
                        check(runner, exercise);
                    }
                });
            }
        });
    }

    fn check(runner: &JavaScriptRunner, exercise: &ExerciseSeed) {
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
