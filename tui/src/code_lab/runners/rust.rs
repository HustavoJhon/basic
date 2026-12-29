//! Adaptador para Rust usando el `rustc` instalado por el usuario.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use crate::code_lab::domain::ExecutionPhase;
use crate::error::BasicError;

use super::session::{Session, ask};
use super::{Detection, LanguageRunner, RunOutcome, RunRequest, run_cases};

const TOOL: &str = "Rust 1.85 o posterior (https://rustup.rs)";
/// Primera versión con la edición 2024.
const MINIMUM: (u32, u32) = (1, 85);

/// Runner de Rust. Compila un solo archivo, sin Cargo ni crates externos.
#[derive(Debug, Clone, Default)]
pub struct RustRunner {
    rustc: OnceLock<Option<PathBuf>>,
}

impl RustRunner {
    pub fn new() -> Self {
        Self::default()
    }

    /// Permite inyectar un compilador falso en pruebas.
    pub fn with_rustc(rustc: impl Into<PathBuf>) -> Self {
        Self {
            rustc: OnceLock::from(Some(rustc.into())),
        }
    }

    fn rustc(&self) -> Result<&Path, BasicError> {
        self.rustc
            .get_or_init(|| {
                let sysroot = ask("rustc", &["--print", "sysroot"])?;
                let name = format!("rustc{}", std::env::consts::EXE_SUFFIX);
                let path = Path::new(sysroot.lines().next()?.trim())
                    .join("bin")
                    .join(name);
                Some(if path.is_file() { path } else { "rustc".into() })
            })
            .as_deref()
            .ok_or(BasicError::MissingTool { tool: TOOL })
    }
}

impl LanguageRunner for RustRunner {
    fn language_code(&self) -> &'static str {
        "rust"
    }

    fn detect(&self, vault: &Path) -> Result<Detection, BasicError> {
        let session = Session::detect(vault)?;
        Ok(session.version(self.rustc()?, MINIMUM, TOOL)?.1)
    }

    fn run(&self, request: &RunRequest) -> Result<RunOutcome, BasicError> {
        let rustc = self.rustc()?;
        let session = Session::run(request)?;
        let (version, detection) = session.version(rustc, MINIMUM, TOOL)?;
        let mut executions = vec![detection.execution];

        session.workspace.write("project/main.rs", &request.code)?;
        let program = session
            .workspace
            .project_dir
            .join(format!("main{}", std::env::consts::EXE_SUFFIX));
        let output = program.to_string_lossy();
        let build = session.exec(
            rustc,
            ExecutionPhase::Build,
            "build",
            // Sin avisos: solo interesan los errores.
            &["--edition=2024", "-Awarnings", "-o", &output, "main.rs"],
            None,
        )?;
        let compiled = build.succeeded();
        executions.push(build);
        if !compiled {
            return Ok(session.not_compiled(request, version, executions));
        }
        run_cases(
            request,
            Some(version),
            executions,
            session.started,
            |label, input| session.exec(&program, ExecutionPhase::Run, label, &[], Some(input)),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing;
    use super::*;

    #[cfg(unix)]
    #[test]
    fn fake_rustc_separates_compile_errors_from_failed_cases() {
        // El «ejecutable» que produce repite su entrada.
        let fake = testing::script(
            "case \"$1\" in\n  --version) echo 'rustc 1.90.0 (abc 2025-09-14)' ;;\n  \
             *) grep -q roto main.rs && exit 1\n     \
             printf '#!/bin/sh\\ncat\\n' > \"$4\"; chmod +x \"$4\" ;;\nesac",
        );
        testing::separates_errors(&RustRunner::with_rustc(&*fake), "1.90.0");

        let old = testing::script("echo 'rustc 1.70.0'");
        testing::is_missing(&RustRunner::with_rustc(&*old));
    }

    #[test]
    #[ignore = "requiere rustc"]
    fn real_rustc_points_to_the_line_of_an_error() {
        testing::points_to_lines(
            &RustRunner::new(),
            &[
                ("fn main() {\n    let x: i32 = \"a\";\n}\n", 2),
                ("fn main() {\n    println!(\"a\")\n    let b = 1;\n}\n", 2),
            ],
        );
    }

    #[test]
    #[ignore = "requiere rustc"]
    fn real_rustc_accepts_every_reference_solution_and_no_starter() {
        testing::check_catalog(&RustRunner::new());
    }
}
