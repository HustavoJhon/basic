//! Adaptador para C++ usando el compilador instalado por el usuario.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use crate::code_lab::domain::ExecutionPhase;
use crate::error::BasicError;

use super::session::{Session, find_in_path};
use super::{Detection, LanguageRunner, RunOutcome, RunRequest, run_cases};

const TOOL: &str = "g++ 13 o clang++ 17, o posterior (paquete «gcc», «g++» o «clang»)";
/// Primera versión de GCC con `std::format`.
const MINIMUM: (u32, u32) = (13, 0);
/// Convierten los errores de memoria, que podrían pasar inadvertidos, en fallos.
const SANITIZERS: [&str; 3] = [
    "-g",
    "-fsanitize=address,undefined",
    "-fno-sanitize-recover=all",
];

/// Runner de C++20. Compila un solo archivo con la biblioteca estándar.
#[derive(Debug, Clone, Default)]
pub struct CppRunner {
    compiler: OnceLock<Option<PathBuf>>,
}

impl CppRunner {
    pub fn new() -> Self {
        Self::default()
    }

    /// Permite inyectar un compilador falso en pruebas.
    pub fn with_compiler(compiler: impl Into<PathBuf>) -> Self {
        Self {
            compiler: OnceLock::from(Some(compiler.into())),
        }
    }

    fn compiler(&self) -> Result<&Path, BasicError> {
        self.compiler
            .get_or_init(|| find_in_path(&["g++", "clang++"]))
            .as_deref()
            .ok_or(BasicError::MissingTool { tool: TOOL })
    }
}

impl LanguageRunner for CppRunner {
    fn language_code(&self) -> &'static str {
        "cpp"
    }

    fn detect(&self, vault: &Path) -> Result<Detection, BasicError> {
        let session = Session::detect(vault)?;
        Ok(session.version(self.compiler()?, MINIMUM, TOOL)?.1)
    }

    fn run(&self, request: &RunRequest) -> Result<RunOutcome, BasicError> {
        let compiler = self.compiler()?;
        let session = Session::run(request)?;
        let (version, detection) = session.version(compiler, MINIMUM, TOOL)?;
        let mut executions = vec![detection.execution];

        session.workspace.write("project/main.cpp", &request.code)?;
        let program = session.workspace.project_dir.join("main");
        let output = program.to_string_lossy();
        let build = |label: &str, extra: &[&str]| {
            // Sin avisos: solo interesan los errores.
            let mut args = vec![
                "-std=c++20",
                "-w",
                "-pthread",
                "-fdiagnostics-color=never",
                "-o",
                &*output,
                "main.cpp",
            ];
            args.extend(extra);
            session.exec(compiler, ExecutionPhase::Build, label, &args, None)
        };
        let mut result = build("build", &SANITIZERS)?;
        // Algunas distribuciones reparten las bibliotecas de análisis aparte.
        if !result.succeeded() && !result.stderr.contains("main.cpp:") {
            result = build("build-simple", &[])?;
        }
        let compiled = result.succeeded();
        executions.push(result);
        if !compiled {
            return Ok(session.not_compiled(request, version, executions));
        }
        run_cases(
            request,
            Some(version),
            executions,
            session.started,
            |label, input| {
                // Con esto, un `abort` de la biblioteca también dice la línea.
                let env = [("ASAN_OPTIONS".into(), "handle_abort=1".into())];
                let run = ExecutionPhase::Run;
                let mut result =
                    session.exec_with_env(&program, run, label, &[], Some(input), &env)?;
                if let Some(message) = explain(&result.stderr) {
                    result.stderr = message;
                }
                Ok(result)
            },
        )
    }
}

/// Resume en una frase el informe de los analizadores, con las líneas del
/// código implicadas.
fn explain(report: &str) -> Option<String> {
    const PROBLEMS: [(&str, &str); 14] = [
        (
            "Assertion '__n < this->size()'",
            "accedes a una posición que no existe",
        ),
        ("Assertion '__pos <", "accedes a una posición que no existe"),
        ("Assertion '!this->empty()'", "el contenedor está vacío"),
        (
            "Assertion 'this->_M_is_engaged()'",
            "el `std::optional` está vacío",
        ),
        ("terminate called", "una excepción que nadie captura"),
        ("heap-use-after-free", "usas memoria que ya se ha liberado"),
        ("double-free", "liberas dos veces la misma memoria"),
        (
            "alloc-dealloc-mismatch",
            "`new[]` se libera con `delete[]`, y `new`, con `delete`",
        ),
        (
            "buffer-overflow",
            "accedes fuera de los límites de un array o contenedor",
        ),
        (
            "stack-use-after",
            "usas una variable local que ya no existe",
        ),
        ("stack-overflow", "la recursión no termina"),
        ("detected memory leaks", "queda memoria sin liberar"),
        ("null pointer", "usas un puntero nulo"),
        ("runtime error: ", ""),
    ];
    let (needle, text) = PROBLEMS
        .into_iter()
        .find(|(needle, _)| report.contains(needle))?;
    let text = if text.is_empty() {
        let (_, rest) = report.split_once(needle)?;
        rest.lines().next()?.to_string()
    } else if let Some((_, what)) = report.split_once("  what():  ") {
        format!("{text}: {}", what.lines().next()?)
    } else {
        text.to_string()
    };
    let mut lines: Vec<u32> = report
        .split("main.cpp:")
        .skip(1)
        .filter_map(|rest| {
            rest.split(|character: char| !character.is_ascii_digit())
                .next()?
                .parse()
                .ok()
        })
        .collect();
    let mut seen = std::collections::HashSet::new();
    lines.retain(|line| seen.insert(*line));
    let place = match lines.as_slice() {
        [] => String::new(),
        [line] => format!("\n(línea {line})"),
        [first, rest @ ..] => format!(
            "\n(línea {first}; también intervienen {})",
            rest.iter()
                .take(4)
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(", ")
        ),
    };
    Some(format!("error de memoria o de ejecución: {text}{place}"))
}

#[cfg(test)]
mod tests {
    use super::super::testing;
    use super::*;

    #[cfg(unix)]
    #[test]
    fn fake_compiler_separates_compile_errors_from_failed_cases() {
        // El «ejecutable» que produce repite su entrada.
        let fake = testing::script(
            "case \"$1\" in\n  --version) echo 'g++ (Ubuntu 13.2.0-23ubuntu4) 13.2.0' ;;\n  \
             *) grep -q roto main.cpp && echo 'main.cpp:1: error' >&2 && exit 1\n     \
             printf '#!/bin/sh\\ncat\\n' > \"$6\"; chmod +x \"$6\" ;;\nesac",
        );
        testing::separates_errors(&CppRunner::with_compiler(&*fake), "13.2.0-23ubuntu4");

        let old = testing::script("echo 'g++ (GCC) 9.4.0'");
        testing::is_missing(&CppRunner::with_compiler(&*old));
    }

    #[cfg(unix)]
    #[test]
    fn a_compiler_without_sanitizers_still_works() {
        let fake = testing::script(
            "case \"$1\" in\n  --version) echo 'g++ (GCC) 14.1.0' ;;\n  \
             *) case \"$*\" in *sanitize*) echo 'cannot find -lasan' >&2; exit 1 ;; esac\n     \
             printf '#!/bin/sh\\ncat\\n' > \"$6\"; chmod +x \"$6\" ;;\nesac",
        );
        let outcome = testing::run(&CppRunner::with_compiler(&*fake), "eco");
        assert_eq!(outcome.compile_ok, Some(true));
        assert_eq!(outcome.tests_passed, 1);
    }

    #[test]
    fn sanitizer_reports_are_explained() {
        let report = "==1==ERROR: LeakSanitizer: detected memory leaks\n    \
                      #1 0x55 in crear() main.cpp:4\n    #2 0x55 in main main.cpp:9:3\n";
        assert_eq!(
            explain(report).unwrap(),
            "error de memoria o de ejecución: queda memoria sin liberar\n\
             (línea 4; también intervienen 9)"
        );
        let report = "main.cpp:3:9: runtime error: division by zero\n";
        assert_eq!(
            explain(report).unwrap(),
            "error de memoria o de ejecución: division by zero\n(línea 3)"
        );
        let report = "stl_vector.h:1253: Assertion '__n < this->size()' failed.\n\
                      ==1==ERROR: AddressSanitizer: ABRT\n    #5 0x55 in main main.cpp:6\n";
        assert_eq!(
            explain(report).unwrap(),
            "error de memoria o de ejecución: accedes a una posición que no existe\n(línea 6)"
        );
        let report = "terminate called after throwing an instance of 'std::out_of_range'\n  \
                      what():  edad\n    #7 0x55 in main main.cpp:5\n";
        assert_eq!(
            explain(report).unwrap(),
            "error de memoria o de ejecución: una excepción que nadie captura: edad\n(línea 5)"
        );
        assert_eq!(explain("un mensaje del propio programa"), None);
    }

    #[test]
    #[ignore = "requiere g++ 13 o clang++ 17"]
    fn real_compiler_points_to_the_line_of_an_error() {
        testing::points_to_lines(
            &CppRunner::new(),
            &[
                ("int main() {\n    int x = \"a\";\n}\n", 2),
                ("int main() {\n    int a = 1;\n    return b;\n}\n", 3),
            ],
        );
    }

    #[test]
    #[ignore = "requiere g++ 13 o clang++ 17"]
    fn real_compiler_accepts_every_reference_solution_and_no_starter() {
        testing::check_catalog(&CppRunner::new());
    }
}
