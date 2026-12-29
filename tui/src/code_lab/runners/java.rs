//! Adaptador para Java usando el JDK instalado por el usuario.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use crate::code_lab::domain::ExecutionPhase;
use crate::error::BasicError;

use super::session::{Session, ask};
use super::{Detection, LanguageRunner, RunOutcome, RunRequest, run_cases};

const TOOL: &str = "un JDK 25 o posterior (https://adoptium.net)";
/// Primera versión con `void main()` e `IO` definitivos.
const MINIMUM: (u32, u32) = (25, 0);
/// Mensajes, decimales y codificación iguales en cualquier sistema.
const OPTIONS: [&str; 5] = [
    "-Duser.language=en",
    "-Dstdin.encoding=UTF-8",
    "-Dstdout.encoding=UTF-8",
    "-Dstderr.encoding=UTF-8",
    "-XX:TieredStopAtLevel=1",
];

/// Runner de Java. Compila un solo archivo, sin Maven ni dependencias.
#[derive(Debug, Clone, Default)]
pub struct JavaRunner {
    home: OnceLock<Option<PathBuf>>,
}

impl JavaRunner {
    pub fn new() -> Self {
        Self::default()
    }

    /// Permite inyectar un JDK falso en pruebas.
    pub fn with_home(home: impl Into<PathBuf>) -> Self {
        Self {
            home: OnceLock::from(Some(home.into())),
        }
    }

    /// Ejecutable del JDK: el de `JAVA_HOME` o el del PATH.
    fn tool(&self, name: &str) -> Result<PathBuf, BasicError> {
        let program = |home: &Path, name: &str| {
            home.join("bin")
                .join(format!("{name}{}", std::env::consts::EXE_SUFFIX))
        };
        self.home
            .get_or_init(|| {
                let configured = std::env::var_os("JAVA_HOME").map(PathBuf::from);
                let detected = || {
                    let settings = ask("java", &["-XshowSettings:properties", "-version"])?;
                    settings.lines().find_map(|line| {
                        let value = line.trim().strip_prefix("java.home = ")?;
                        Some(PathBuf::from(value))
                    })
                };
                // Un JRE no trae compilador.
                configured
                    .filter(|home| program(home, "javac").is_file())
                    .or_else(detected)
                    .filter(|home| program(home, "javac").is_file())
            })
            .as_deref()
            .map(|home| program(home, name))
            .ok_or(BasicError::MissingTool { tool: TOOL })
    }
}

impl LanguageRunner for JavaRunner {
    fn language_code(&self) -> &'static str {
        "java"
    }

    fn detect(&self, vault: &Path) -> Result<Detection, BasicError> {
        let session = Session::detect(vault)?;
        Ok(session.version(&self.tool("java")?, MINIMUM, TOOL)?.1)
    }

    fn run(&self, request: &RunRequest) -> Result<RunOutcome, BasicError> {
        let (java, javac) = (self.tool("java")?, self.tool("javac")?);
        let session = Session::run(request)?;
        let (version, detection) = session.version(&java, MINIMUM, TOOL)?;
        let mut executions = vec![detection.execution];

        session
            .workspace
            .write("project/Main.java", &request.code)?;
        let build = session.exec(
            &javac,
            ExecutionPhase::Build,
            "build",
            &[
                "-J-Duser.language=en",
                "-J-Dstderr.encoding=UTF-8",
                "-encoding",
                "UTF-8",
                "-nowarn",
                "Main.java",
            ],
            None,
        )?;
        let compiled = build.succeeded();
        executions.push(build);
        if !compiled {
            return Ok(session.not_compiled(request, version, executions));
        }
        let mut args = OPTIONS.to_vec();
        args.extend(["-cp", ".", "Main"]);
        run_cases(
            request,
            Some(version),
            executions,
            session.started,
            |label, input| session.exec(&java, ExecutionPhase::Run, label, &args, Some(input)),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing;
    use super::*;

    #[cfg(unix)]
    #[test]
    fn fake_jdk_separates_compile_errors_from_failed_cases() {
        let home = tempfile::TempDir::new().unwrap();
        let bin = home.path().join("bin");
        testing::script_at(
            &bin.join("java"),
            "case \"$1\" in\n  --version) echo 'openjdk 25.0.1 2025-10-21' ;;\n  *) cat ;;\nesac",
        );
        testing::script_at(&bin.join("javac"), "! grep -q roto Main.java");
        testing::separates_errors(&JavaRunner::with_home(home.path()), "25.0.1");

        testing::script_at(&bin.join("java"), "echo 'openjdk 21.0.2 2024-01-16'");
        testing::is_missing(&JavaRunner::with_home(home.path()));
    }

    #[test]
    #[ignore = "requiere un JDK 25"]
    fn real_jdk_points_to_the_line_of_an_error() {
        testing::points_to_lines(
            &JavaRunner::new(),
            &[
                ("void main() {\n    int x = \"a\";\n}\n", 2),
                ("void main() {\n\n    IO.println(1)\n}\n", 3),
            ],
        );
    }

    #[test]
    #[ignore = "requiere un JDK 25"]
    fn real_jdk_accepts_every_reference_solution_and_no_starter() {
        testing::check_catalog(&JavaRunner::new());
    }
}
