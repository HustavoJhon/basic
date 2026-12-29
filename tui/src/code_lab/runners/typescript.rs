//! Adaptador para TypeScript usando el Node.js instalado por el usuario.
//!
//! Node.js ejecuta el archivo quitando los tipos, sin comprobarlos. Si además
//! está instalado el compilador `tsc`, los tipos se comprueban antes.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use crate::code_lab::domain::ExecutionPhase;
use crate::error::BasicError;

use super::session::{Session, ask};
use super::{Detection, LanguageRunner, RunOutcome, RunRequest, run_cases};

const TOOL: &str = "Node.js 24 o posterior (https://nodejs.org)";
/// Primera versión estable que ejecuta `.ts` sin opciones.
const MINIMUM: (u32, u32) = (24, 0);

/// Escribe la ruta real de Node.js y, si existe, la de `tsc`: el instalado con
/// `npm install -g` o cualquiera del PATH que lleve a un paquete `typescript`.
const LOCATE: &str = r#"
const fs = require("fs"), path = require("path");
const real = (file) => { try { return fs.realpathSync(file); } catch { return ""; } };
const prefix = path.dirname(process.execPath);
const tsc = path.join("typescript", "bin", "tsc");
const candidates = [
  path.join(prefix, "..", "lib", "node_modules", tsc),
  path.join(prefix, "node_modules", tsc),
  ...(process.env.PATH ?? "").split(path.delimiter).map((folder) => path.join(folder, "tsc")),
];
console.log(process.execPath);
console.log(candidates.map(real).find((file) => file.endsWith(tsc)) ?? "");
"#;

/// Analiza el archivo sin ejecutarlo y muestra solo el error.
const CHECK: &str = r#"
process.removeAllListeners("warning");
try {
  require("module").stripTypeScriptTypes(require("fs").readFileSync("main.ts", "utf8"));
} catch (error) {
  console.error("main.ts" + error.stack.split("\n    at ")[0]);
  process.exit(1);
}
"#;

const TSCONFIG: &str = r#"{
  "compilerOptions": {
    "target": "es2024",
    "lib": ["es2024", "dom"],
    "module": "nodenext",
    "moduleDetection": "force",
    "types": [],
    "strict": true,
    "noEmit": true,
    "erasableSyntaxOnly": true,
    "verbatimModuleSyntax": true,
    "skipLibCheck": true
  },
  "files": ["main.ts", "entorno.d.ts"]
}
"#;

/// Lo único de Node.js que usan los ejercicios. Evita instalar `@types/node`.
const ENVIRONMENT: &str = r#"declare module "node:fs" {
  export function readFileSync(file: number | string, encoding: "utf8"): string;
}
"#;

#[derive(Debug, Clone)]
struct Tools {
    node: PathBuf,
    tsc: Option<PathBuf>,
}

/// Runner de TypeScript. No instala nada ni usa paquetes externos.
#[derive(Debug, Clone, Default)]
pub struct TypeScriptRunner {
    tools: OnceLock<Option<Tools>>,
}

impl TypeScriptRunner {
    pub fn new() -> Self {
        Self::default()
    }

    /// Permite inyectar herramientas falsas en pruebas.
    pub fn with_tools(node: impl Into<PathBuf>, tsc: Option<PathBuf>) -> Self {
        Self {
            tools: OnceLock::from(Some(Tools {
                node: node.into(),
                tsc,
            })),
        }
    }

    fn tools(&self) -> Result<&Tools, BasicError> {
        self.tools
            .get_or_init(|| {
                let found = ask("node", &["-e", LOCATE])?;
                let mut lines = found.lines().map(str::trim);
                Some(Tools {
                    node: lines.next()?.into(),
                    tsc: lines.next().filter(|tsc| !tsc.is_empty()).map(Into::into),
                })
            })
            .as_ref()
            .ok_or(BasicError::MissingTool { tool: TOOL })
    }
}

impl LanguageRunner for TypeScriptRunner {
    fn language_code(&self) -> &'static str {
        "typescript"
    }

    fn detect(&self, vault: &Path) -> Result<Detection, BasicError> {
        let session = Session::detect(vault)?;
        Ok(session.version(&self.tools()?.node, MINIMUM, TOOL)?.1)
    }

    fn run(&self, request: &RunRequest) -> Result<RunOutcome, BasicError> {
        let Tools { node, tsc } = self.tools()?;
        let session = Session::run(request)?;
        let (version, detection) = session.version(node, MINIMUM, TOOL)?;
        let mut executions = vec![detection.execution];
        // Se ve junto al resultado: sin `tsc`, un error de tipos no se detecta.
        let version = match tsc {
            Some(_) => format!("{version} con tsc"),
            None => format!("{version}, tipos sin comprobar (falta tsc)"),
        };

        let workspace = &session.workspace;
        workspace.write("project/main.ts", &request.code)?;
        workspace.write("project/package.json", "{ \"type\": \"module\" }\n")?;
        workspace.write("project/tsconfig.json", TSCONFIG)?;
        workspace.write("project/entorno.d.ts", ENVIRONMENT)?;

        let syntax = session.exec(node, ExecutionPhase::Build, "check", &["-e", CHECK], None)?;
        let mut valid = syntax.succeeded();
        executions.push(syntax);
        if let Some(tsc) = tsc.as_ref().filter(|_| valid) {
            let types = session.exec(
                node,
                ExecutionPhase::Build,
                "types",
                &[&tsc.to_string_lossy(), "-p", ".", "--pretty", "false"],
                None,
            )?;
            valid = types.succeeded();
            executions.push(types);
        }
        if !valid {
            return Ok(session.not_compiled(request, version, executions));
        }
        run_cases(
            request,
            Some(version),
            executions,
            session.started,
            |label, input| {
                session.exec(node, ExecutionPhase::Run, label, &["main.ts"], Some(input))
            },
        )
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing;
    use super::*;

    #[cfg(unix)]
    #[test]
    fn fake_node_separates_syntax_and_type_errors_from_failed_cases() {
        let node = testing::script(
            "case \"$1\" in\n  --version) echo v26.1.0 ;;\n  -e) ! grep -q roto main.ts ;;\n  \
             main.ts) cat ;;\n  *) ! grep -q tipos main.ts ;;\nesac",
        );
        testing::separates_errors(
            &TypeScriptRunner::with_tools(&*node, None),
            "26.1.0, tipos sin comprobar (falta tsc)",
        );
        let checked = TypeScriptRunner::with_tools(&*node, Some("tsc".into()));
        testing::separates_errors(&checked, "26.1.0 con tsc");
        assert_eq!(testing::run(&checked, "tipos").compile_ok, Some(false));

        let old = testing::script("echo v20.10.0");
        testing::is_missing(&TypeScriptRunner::with_tools(&*old, None));
    }

    #[test]
    #[ignore = "requiere Node.js 24"]
    fn real_node_points_to_the_line_of_a_syntax_error() {
        testing::points_to_lines(
            &TypeScriptRunner::new(),
            &[
                ("const a: number = 1;\nlet b: = 2;\n", 2),
                ("const a = 1;\n\nenum Color { Rojo }\n", 3),
            ],
        );
    }

    #[test]
    #[ignore = "requiere Node.js 24 y tsc"]
    fn real_tsc_points_to_the_line_of_a_type_error() {
        testing::points_to_lines(
            &TypeScriptRunner::new(),
            &[("const a = 1;\nconst b: string = a;\nconsole.log(b);\n", 2)],
        );
    }

    #[test]
    #[ignore = "requiere Node.js 24"]
    fn real_node_accepts_every_reference_solution_and_no_starter() {
        testing::check_catalog(&TypeScriptRunner::new());
    }
}
