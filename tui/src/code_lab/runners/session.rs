//! Ejecución de herramientas dentro de un espacio de trabajo temporal.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use crate::code_lab::domain::{ExecutionPhase, ExecutionResult};
use crate::error::BasicError;

use super::process::{self, CommandSpec};
use super::workspace::Workspace;
use super::{Detection, RunOutcome, RunRequest, failed_outcome, is_plausible_version};

const DETECT_TIMEOUT: Duration = Duration::from_secs(10);

/// Espacio de trabajo con su límite de tiempo por fase.
pub(super) struct Session {
    pub workspace: Workspace,
    pub started: Instant,
    timeout: Duration,
}

impl Session {
    pub fn detect(vault: &Path) -> Result<Self, BasicError> {
        Self::create(vault, DETECT_TIMEOUT)
    }

    pub fn run(request: &RunRequest) -> Result<Self, BasicError> {
        Self::create(&request.vault, request.timeout())
    }

    fn create(vault: &Path, timeout: Duration) -> Result<Self, BasicError> {
        Ok(Self {
            started: Instant::now(),
            workspace: Workspace::create(vault)?,
            timeout,
        })
    }

    pub fn exec(
        &self,
        program: &Path,
        phase: ExecutionPhase,
        label: &str,
        args: &[&str],
        stdin: Option<&str>,
    ) -> Result<ExecutionResult, BasicError> {
        self.exec_with_env(program, phase, label, args, stdin, &[])
    }

    /// Como [`Session::exec`], con variables de entorno propias.
    pub fn exec_with_env(
        &self,
        program: &Path,
        phase: ExecutionPhase,
        label: &str,
        args: &[&str],
        stdin: Option<&str>,
        env: &[(OsString, OsString)],
    ) -> Result<ExecutionResult, BasicError> {
        process::run(&CommandSpec {
            program,
            args: args.iter().map(process::arg).collect(),
            cwd: &self.workspace.project_dir,
            stdin,
            timeout: self.timeout,
            phase,
            label,
            logs: &self.workspace.logs,
            home: &self.workspace.home,
            tmp: &self.workspace.tmp,
            env,
        })
    }

    /// Lee la versión con `--version`. `minimum` es la primera que sirve.
    pub fn version(
        &self,
        program: &Path,
        minimum: (u32, u32),
        tool: &'static str,
    ) -> Result<(String, Detection), BasicError> {
        let execution = self.exec(
            program,
            ExecutionPhase::Detect,
            "detect",
            &["--version"],
            None,
        )?;
        // `rustc 1.91.0 (…)`, `v26.1.0`, `openjdk 25 2025-09-16`.
        let version = execution
            .stdout
            .split_whitespace()
            .map(|word| word.trim_start_matches('v'))
            // `(Ubuntu 13.2.0-23ubuntu4)`, `5.3.20(1)-release`.
            .filter_map(|word| word.split(['(', ')', ',']).find(|part| !part.is_empty()))
            .find(|word| word.starts_with(|first: char| first.is_ascii_digit()))
            .filter(|word| is_plausible_version(word) && at_least(word, minimum))
            .filter(|_| execution.succeeded())
            .ok_or(BasicError::MissingTool { tool })?
            .to_string();
        let detection = Detection {
            version: Some(version.clone()),
            execution,
        };
        Ok((version, detection))
    }

    /// Resultado de un código que no llega a ejecutarse.
    pub fn not_compiled(
        &self,
        request: &RunRequest,
        version: String,
        executions: Vec<ExecutionResult>,
    ) -> RunOutcome {
        failed_outcome(
            Some(version),
            Some(false),
            &request.test_spec,
            executions,
            self.started.elapsed().as_millis(),
        )
    }
}

fn at_least(version: &str, minimum: (u32, u32)) -> bool {
    let mut parts = version
        .split(|character: char| !character.is_ascii_digit())
        .map(|part| part.parse().unwrap_or(0));
    (parts.next().unwrap_or(0), parts.next().unwrap_or(0)) >= minimum
}

/// Salida de un comando del usuario, con su entorno real. Sirve para
/// localizar el ejecutable verdadero: el del PATH puede ser el lanzador de un
/// gestor de versiones, que no funciona con el HOME temporal del ejercicio.
pub(super) fn ask(program: impl AsRef<Path>, args: &[&str]) -> Option<String> {
    let output = Command::new(program.as_ref())
        .args(args)
        .stdin(Stdio::null())
        .output()
        .ok()
        .filter(|output| output.status.success())?;
    Some(format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    ))
}

/// Primer ejecutable del PATH con uno de esos nombres.
pub(super) fn find_in_path(names: &[&str]) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    let folders: Vec<PathBuf> = std::env::split_paths(&path).collect();
    names
        .iter()
        .flat_map(|name| folders.iter().map(move |folder| folder.join(name)))
        .find(|candidate| candidate.is_file())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_are_compared_by_number() {
        assert!(at_least("25.0.1", (25, 0)));
        assert!(at_least("1.101.0", (1, 85)));
        assert!(!at_least("1.9.0", (1, 85)));
        assert!(!at_least("21-ea", (25, 0)));
    }
}
