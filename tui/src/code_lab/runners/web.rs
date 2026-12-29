//! Adaptador para HTML y CSS usando un navegador basado en Chromium.
//!
//! El navegador se abre una vez, sin ventana ni red, con una página que carga
//! la del ejercicio en un `iframe` por caso. La entrada de cada caso es una
//! expresión de JavaScript que se evalúa dentro de ella, así que se comprueba
//! lo que el navegador ha entendido y no cómo está escrito.
//!
//! La expresión dispone de cuatro ayudas:
//!
//! - `$(selector)`: el primer elemento; si no hay, el caso falla y lo dice;
//! - `$$(selector)`: todos los elementos;
//! - `css(selector, propiedad)`: el valor calculado de una propiedad;
//! - `caja(selector)`: posición y tamaño, redondeados.
//!
//! Si empieza por `// ancho: 320`, la página se muestra con ese ancho.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use serde::Deserialize;

use crate::code_lab::domain::{ExecutionPhase, ExecutionResult};
use crate::error::BasicError;

use super::session::{Session, find_in_path};
use super::{Detection, LanguageRunner, RunOutcome, RunRequest, run_cases};

const TOOL: &str = "Chromium, Chrome o Edge";
/// Primera versión con todo lo que usan los ejercicios (`light-dark()`).
const MINIMUM: (u32, u32) = (123, 0);
const BROWSERS: &[&str] = &[
    "chromium",
    "chromium-browser",
    "google-chrome-stable",
    "google-chrome",
    "microsoft-edge",
    "brave",
];
const MACOS: &str = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";
const DEFAULT_WIDTH: u32 = 1000;
const START: &str = "[[basic:";
const END: &str = ":basic]]";

/// Evalúa cada caso y deja los resultados como único texto de la página.
const HARNESS: &str = r##"
addEventListener("load", () => {
  const cases = JSON.parse(decodeURIComponent(document.querySelector("#casos").textContent));
  const results = cases.map((code, index) => {
    const start = performance.now();
    let ok = true;
    let value;
    try {
      const view = frames[index];
      const page = view.document;
      const one = (selector) => {
        const element = page.querySelector(selector);
        if (!element) throw new Error(`No hay ningún elemento «${selector}»`);
        return element;
      };
      const all = (selector) => [...page.querySelectorAll(selector)];
      const css = (selector, name) => view.getComputedStyle(one(selector)).getPropertyValue(name);
      const box = (selector) => {
        const { x, y, width, height } = one(selector).getBoundingClientRect();
        const [left, top, wide, tall] = [x, y, width, height].map(Math.round);
        return { x: left, y: top, ancho: wide, alto: tall };
      };
      const run = new view.Function("$", "$$", "css", "caja", `return (${code}\n)`);
      value = String(run(one, all, css, box));
    } catch (error) {
      ok = false;
      value = String(error?.message ?? error);
    }
    return { ok, value, ms: Math.round(performance.now() - start) };
  });
  document.body.textContent = "[[basic:" + encodeURIComponent(JSON.stringify(results)) + ":basic]]";
});
"##;

#[derive(Debug, Deserialize)]
struct Answer {
    ok: bool,
    value: String,
    ms: u64,
}

/// Runner de HTML y CSS.
#[derive(Debug, Clone, Default)]
pub struct WebRunner {
    browser: OnceLock<Option<PathBuf>>,
}

impl WebRunner {
    pub fn new() -> Self {
        Self::default()
    }

    /// Permite inyectar un navegador falso en pruebas.
    pub fn with_browser(browser: impl Into<PathBuf>) -> Self {
        Self {
            browser: OnceLock::from(Some(browser.into())),
        }
    }

    fn browser(&self) -> Result<&Path, BasicError> {
        self.browser
            .get_or_init(|| {
                find_in_path(BROWSERS)
                    .or_else(|| Some(PathBuf::from(MACOS)).filter(|path| path.is_file()))
            })
            .as_deref()
            .ok_or(BasicError::MissingTool { tool: TOOL })
    }
}

impl LanguageRunner for WebRunner {
    fn language_code(&self) -> &'static str {
        "html-css"
    }

    fn detect(&self, vault: &Path) -> Result<Detection, BasicError> {
        let session = Session::detect(vault)?;
        Ok(session.version(self.browser()?, MINIMUM, TOOL)?.1)
    }

    fn run(&self, request: &RunRequest) -> Result<RunOutcome, BasicError> {
        let browser = self.browser()?;
        let session = Session::run(request)?;
        let (version, detection) = session.version(browser, MINIMUM, TOOL)?;
        let mut executions = vec![detection.execution];

        let inputs: Vec<&str> = request
            .test_spec
            .cases
            .iter()
            .map(|case| case.input.as_str())
            .collect();
        let page = session
            .workspace
            .write("project/comprobar.html", &harness(&request.code, &inputs))?;
        let profile = session.workspace.home.join("navegador");
        let load = session.exec(
            browser,
            ExecutionPhase::Run,
            "browser",
            &[
                "--headless",
                "--disable-gpu",
                "--no-first-run",
                "--disable-extensions",
                "--hide-scrollbars",
                // Los ejercicios no usan la red.
                "--host-resolver-rules=MAP * ~NOTFOUND",
                &format!("--user-data-dir={}", profile.display()),
                "--dump-dom",
                &format!("file://{}", page.display()),
            ],
            None,
        )?;
        let mut answers = answers(&load.stdout).unwrap_or_default().into_iter();
        let fallback = ExecutionResult {
            exit_code: load.exit_code.filter(|code| *code != 0),
            stdout: String::new(),
            stderr: if load.succeeded() {
                "La página no ha terminado de cargar.".to_string()
            } else {
                load.output().to_string()
            },
            ..load.clone()
        };
        // El registro del navegador no dice nada del ejercicio.
        executions.push(ExecutionResult {
            stdout: String::new(),
            stderr: if load.succeeded() {
                String::new()
            } else {
                load.stderr
            },
            ..load
        });
        run_cases(
            request,
            Some(version),
            executions,
            session.started,
            |_, input| {
                Ok(match answers.next() {
                    Some(answer) => ExecutionResult {
                        phase: ExecutionPhase::Test,
                        command: input.to_string(),
                        exit_code: Some(i32::from(!answer.ok)),
                        stdout: if answer.ok {
                            answer.value.clone()
                        } else {
                            String::new()
                        },
                        stderr: if answer.ok {
                            String::new()
                        } else {
                            answer.value
                        },
                        duration_ms: answer.ms,
                    },
                    None => fallback.clone(),
                })
            },
        )
    }
}

/// Página que carga `code` una vez por caso y los evalúa al terminar.
fn harness(code: &str, inputs: &[&str]) -> String {
    let source = code
        .replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;");
    let frames: String = inputs
        .iter()
        .map(|input| {
            format!(
                "<iframe style=\"border:0;width:{}px;height:800px\" srcdoc=\"{source}\"></iframe>\n",
                width(input)
            )
        })
        .collect();
    let cases = percent_encode(&serde_json::to_string(inputs).unwrap_or_default());
    format!(
        "<!doctype html>\n<meta charset=\"utf-8\">\n<script>{HARNESS}</script>\n\
         <body>\n{frames}<script type=\"text/plain\" id=\"casos\">{cases}</script>\n</body>\n"
    )
}

fn width(input: &str) -> u32 {
    input
        .lines()
        .next()
        .and_then(|line| line.trim().strip_prefix("// ancho:"))
        .and_then(|width| width.trim().parse().ok())
        .unwrap_or(DEFAULT_WIDTH)
}

fn answers(page: &str) -> Option<Vec<Answer>> {
    let (_, rest) = page.rsplit_once(START)?;
    let (encoded, _) = rest.split_once(END)?;
    serde_json::from_str(&percent_decode(encoded)?).ok()
}

fn percent_encode(text: &str) -> String {
    use std::fmt::Write;
    text.bytes().fold(String::new(), |mut encoded, byte| {
        if byte.is_ascii_alphanumeric() {
            encoded.push(char::from(byte));
        } else {
            let _ = write!(encoded, "%{byte:02X}");
        }
        encoded
    })
}

fn percent_decode(text: &str) -> Option<String> {
    let mut bytes = Vec::with_capacity(text.len());
    let mut rest = text.bytes();
    while let Some(byte) = rest.next() {
        if byte == b'%' {
            let high = char::from(rest.next()?).to_digit(16)?;
            let low = char::from(rest.next()?).to_digit(16)?;
            bytes.push(u8::try_from(high * 16 + low).ok()?);
        } else {
            bytes.push(byte);
        }
    }
    String::from_utf8(bytes).ok()
}

#[cfg(test)]
mod tests {
    use super::super::testing;
    use super::*;

    #[test]
    fn harness_keeps_the_page_apart_from_the_checks() {
        let page = harness(
            "<p title=\"a&b\">ñ</p></iframe>",
            &["// ancho: 320\n1", "2"],
        );
        assert!(page.contains("width:320px") && page.contains("width:1000px"));
        assert!(page.contains("&lt;p title=&quot;a&amp;b&quot;>ñ&lt;/p>&lt;/iframe>"));
        let text = "¿«ñ» & 100 %?\n";
        assert_eq!(percent_decode(&percent_encode(text)).as_deref(), Some(text));
        assert_eq!(percent_decode("%F"), None);
    }

    #[cfg(unix)]
    #[test]
    fn answers_of_the_browser_become_cases() {
        let json = r#"[{"ok":true,"value":"hola","ms":1},{"ok":false,"value":"No hay","ms":0}]"#;
        let browser = testing::script(&format!(
            "case \"$1\" in\n  --version) echo 'Chromium 140.0.1.2 Arch' ;;\n  \
             *) echo 'ruido' >&2; echo '<body>{START}{}{END}</body>' ;;\nesac",
            percent_encode(json)
        ));
        let outcome = testing::run(&WebRunner::with_browser(&*browser), "<p>");
        assert_eq!(outcome.sdk_version.as_deref(), Some("140.0.1.2"));
        assert_eq!((outcome.tests_passed, outcome.tests_total), (1, 2));
        assert_eq!(outcome.first_error(), Some("No hay"));

        // Sin respuestas, todos los casos fallan y se explica.
        let mute = testing::script("echo 'Chromium 140.0.1.2'");
        let outcome = testing::run(&WebRunner::with_browser(&*mute), "<p>");
        assert_eq!(outcome.tests_passed, 0);
        assert!(outcome.first_error().unwrap().contains("cargar"));

        let old = testing::script("echo 'Chromium 90.0.1.2'");
        testing::is_missing(&WebRunner::with_browser(&*old));
    }

    #[test]
    #[ignore = "requiere un navegador basado en Chromium"]
    fn real_browser_accepts_every_reference_solution_and_no_starter() {
        testing::check_catalog(&WebRunner::new());
    }
}
