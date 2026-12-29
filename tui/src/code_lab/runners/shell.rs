//! Ejercicios de Linux: un script de Bash en una carpeta temporal.
//!
//! La entrada de cada caso son comandos con esta forma:
//!
//! ```text
//! printf 'uno\ndos\n' > lista.txt      preparan los archivos
//! $ script.sh lista.txt                cómo se llama al script del usuario
//! cat resultado.txt                    comprueban lo que ha dejado hecho
//! ```
//!
//! Sin la línea `$`, los comandos solo preparan y el script se llama sin
//! argumentos. La salida es la del script seguida de la de las comprobaciones.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use crate::code_lab::domain::ExecutionPhase;
use crate::error::BasicError;

use super::session::{Session, find_in_path};
use super::{Detection, LanguageRunner, RunOutcome, RunRequest, run_cases};

const TOOL: &str = "Bash 4.4 o posterior, en Linux o WSL";
const MINIMUM: (u32, u32) = (4, 4);
const CALL: &str = "$ ";
/// Al terminar se detiene lo que siga en segundo plano: comparte el grupo de
/// procesos del caso. Entorno igual en todos los equipos. `sudo` pediría la contraseña en la
/// terminal que ocupa BASIC, y aquí no hace falta.
const PRELUDE: &str = r#"export LC_ALL=C.UTF-8 LANG=C.UTF-8 TZ=UTC
umask 022
script.sh() { bash --noprofile --norc "$BASIC_SCRIPT" "$@"; }
sudo() { echo "sudo no está disponible en los ejercicios" >&2; return 1; }
export -f script.sh sudo
trap 'trap "" TERM; kill 0' EXIT
"#;

/// Runner de Bash.
#[derive(Debug, Clone, Default)]
pub struct ShellRunner {
    bash: OnceLock<Option<PathBuf>>,
}

impl ShellRunner {
    pub fn new() -> Self {
        Self::default()
    }

    /// Permite inyectar un intérprete falso en pruebas.
    pub fn with_bash(bash: impl Into<PathBuf>) -> Self {
        Self {
            bash: OnceLock::from(Some(bash.into())),
        }
    }

    fn bash(&self) -> Result<&Path, BasicError> {
        self.bash
            .get_or_init(|| find_in_path(&["bash"]))
            .as_deref()
            .ok_or(BasicError::MissingTool { tool: TOOL })
    }
}

/// Partes de la entrada de un caso: preparación, llamada y comprobaciones.
pub fn split_case(input: &str) -> (&str, Option<&str>, &str) {
    let mut start = 0;
    for line in input.split_inclusive('\n') {
        let end = start + line.len();
        if let Some(call) = line.strip_prefix(CALL) {
            return (&input[..start], Some(call.trim_end()), &input[end..]);
        }
        start = end;
    }
    (input, None, "")
}

impl LanguageRunner for ShellRunner {
    fn language_code(&self) -> &'static str {
        "linux"
    }

    fn detect(&self, vault: &Path) -> Result<Detection, BasicError> {
        let session = Session::detect(vault)?;
        Ok(session.version(self.bash()?, MINIMUM, TOOL)?.1)
    }

    fn run(&self, request: &RunRequest) -> Result<RunOutcome, BasicError> {
        let bash = self.bash()?;
        let session = Session::run(request)?;
        let (version, detection) = session.version(bash, MINIMUM, TOOL)?;
        let mut executions = vec![detection.execution];

        session
            .workspace
            .write("project/script.sh", &request.code)?;
        let syntax = session.exec(
            bash,
            ExecutionPhase::Build,
            "syntax",
            &["-c", "LC_ALL=C.UTF-8 exec bash -n script.sh"],
            None,
        )?;
        let valid = syntax.succeeded();
        executions.push(syntax);
        if !valid {
            return Ok(session.not_compiled(request, version, executions));
        }
        run_cases(
            request,
            Some(version),
            executions,
            session.started,
            |label, input| {
                let (before, call, after) = split_case(input);
                let call = call.unwrap_or("script.sh");
                // Cada caso en su carpeta, para que no vea los demás archivos.
                session.workspace.write(
                    &format!("project/{label}.sh"),
                    &format!(
                        "export BASIC_SCRIPT=\"$PWD/script.sh\"\n{PRELUDE}\
                         mkdir -p ../casos/{label} && cd ../casos/{label} || exit\n\
                         {before}\n{call}\n{after}\nexit 0\n"
                    ),
                )?;
                session.exec(
                    bash,
                    ExecutionPhase::Run,
                    label,
                    &["--noprofile", "--norc", &format!("{label}.sh")],
                    None,
                )
            },
        )
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing;
    use super::*;

    #[test]
    fn a_case_has_three_parts() {
        assert_eq!(split_case("touch a\n"), ("touch a\n", None, ""));
        assert_eq!(
            split_case("touch a\n$ script.sh a\nls\n"),
            ("touch a\n", Some("script.sh a"), "ls\n")
        );
        assert_eq!(split_case("$ script.sh"), ("", Some("script.sh"), ""));
    }

    #[test]
    #[ignore = "requiere Bash 4.4"]
    fn real_bash_prepares_calls_and_checks() {
        let vault = tempfile::TempDir::new().unwrap();
        let run = |code: &str| {
            let cases = vec![testing::case(
                "uno",
                "echo hola > a.txt\n$ script.sh a.txt\nls\ncat b.txt\n",
                "listo\na.txt\nb.txt\nhola",
            )];
            ShellRunner::new()
                .run(&testing::request(&vault, "linux", code, cases))
                .unwrap()
        };
        assert!(run("cp \"$1\" b.txt\necho listo\n").passed());

        let missing = run("copiar a b\n");
        assert_eq!(missing.compile_ok, Some(true));
        assert!(missing.first_error().unwrap().contains("copiar"));

        // Lo que queda en segundo plano no sobrevive al caso.
        let mark = vault.path().join("sigue");
        run(&format!("(sleep 1; touch '{}') &\n", mark.display()));
        std::thread::sleep(std::time::Duration::from_millis(1300));
        assert!(!mark.exists());

        let broken = run("if true; then\n  echo a\ndone\n");
        assert_eq!(broken.compile_ok, Some(false));
        assert_eq!(broken.compile_error_lines(), [3]);
    }

    #[test]
    #[ignore = "requiere Bash 4.4"]
    fn real_bash_accepts_every_reference_solution_and_no_starter() {
        testing::check_catalog(&ShellRunner::new());
    }
}
