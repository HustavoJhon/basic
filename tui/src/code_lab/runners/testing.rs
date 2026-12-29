//! Comprobaciones comunes a los runners.

use std::path::Path;

use tempfile::TempDir;

use super::{LanguageRunner, RunOutcome, RunRequest};
use crate::code_lab::catalog::{ExerciseSeed, all_catalogs};
use crate::code_lab::domain::{TestCase, TestSpec};
use crate::error::BasicError;

pub fn case(name: &str, input: &str, expected: &str) -> TestCase {
    TestCase {
        name: name.into(),
        input: input.into(),
        expected_output: expected.into(),
        visible: true,
    }
}

pub fn request(vault: &TempDir, language: &str, code: &str, cases: Vec<TestCase>) -> RunRequest {
    RunRequest {
        exercise_id: 1,
        language: language.to_string(),
        code: code.to_string(),
        test_spec: TestSpec {
            cases,
            ..TestSpec::default()
        },
        timeout_secs: 30,
        vault: vault.path().to_path_buf(),
    }
}

/// Herramienta falsa: un script de shell ejecutable.
#[cfg(unix)]
pub fn script(body: &str) -> tempfile::TempPath {
    let path = tempfile::NamedTempFile::new().unwrap().into_temp_path();
    script_at(&path, body);
    path
}

#[cfg(unix)]
pub fn script_at(path: &Path, body: &str) {
    use std::os::unix::fs::PermissionsExt;
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, format!("#!/bin/sh\n{body}\n")).unwrap();
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
}

/// Ejecuta dos casos con la entrada «hola»: uno espera «hola» y otro no.
pub fn run(runner: &dyn LanguageRunner, code: &str) -> RunOutcome {
    try_run(runner, code).unwrap()
}

fn try_run(runner: &dyn LanguageRunner, code: &str) -> Result<RunOutcome, BasicError> {
    let vault = TempDir::new().unwrap();
    let cases = vec![
        case("igual", "hola\n", "hola\n"),
        case("distinto", "hola\n", "adiós"),
    ];
    runner.run(&request(&vault, runner.language_code(), code, cases))
}

/// Un runner cuyo programa repite la entrada y que rechaza el código «roto».
pub fn separates_errors(runner: &dyn LanguageRunner, version: &str) {
    let outcome = run(runner, "eco");
    assert_eq!(outcome.sdk_version.as_deref(), Some(version));
    assert_eq!(outcome.compile_ok, Some(true));
    assert_eq!((outcome.tests_passed, outcome.tests_total), (1, 2));
    assert!(!outcome.passed());

    let outcome = run(runner, "roto");
    assert_eq!(outcome.compile_ok, Some(false));
    assert_eq!((outcome.tests_passed, outcome.tests_total), (0, 2));
}

/// Una versión antigua se trata como si la herramienta no estuviera.
pub fn is_missing(runner: &dyn LanguageRunner) {
    let error = try_run(runner, "eco").unwrap_err();
    assert!(matches!(error, BasicError::MissingTool { .. }), "{error}");
}

pub fn points_to_lines(runner: &dyn LanguageRunner, examples: &[(&str, usize)]) {
    for (code, line) in examples {
        let outcome = run(runner, code);
        assert_eq!(outcome.compile_ok, Some(false), "{code}");
        assert_eq!(outcome.compile_error_lines(), vec![*line], "{code}");
    }
}

/// Cada solución del catálogo pasa sus casos y ningún punto de partida lo hace.
pub fn check_catalog(runner: &dyn LanguageRunner) {
    let catalog = all_catalogs()
        .into_iter()
        .find(|catalog| catalog.language.code == runner.language_code())
        .unwrap();
    // Cada ejercicio arranca varios procesos: se reparten en hilos.
    let failures: Vec<String> = std::thread::scope(|scope| {
        let threads: Vec<_> = catalog
            .exercises
            .chunks(6)
            .map(|exercises| {
                scope.spawn(move || {
                    exercises
                        .iter()
                        .filter_map(|exercise| check(runner, exercise).err())
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        threads
            .into_iter()
            .flat_map(|thread| thread.join().unwrap())
            .collect()
    });
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
}

fn check(runner: &dyn LanguageRunner, exercise: &ExerciseSeed) -> Result<(), String> {
    let vault = TempDir::new().unwrap();
    let run = |code: &str| {
        let cases = exercise
            .test_cases
            .iter()
            .map(|item| TestCase {
                visible: item.visible,
                ..case(item.name, item.input, item.expected_output)
            })
            .collect();
        runner
            .run(&request(&vault, runner.language_code(), code, cases))
            .unwrap()
    };
    let slug = exercise.slug;
    let solution = run(exercise.reference_solution);
    if !solution.passed() {
        return Err(format!(
            "{slug}: {:?}\n{:#?}",
            solution.first_error(),
            solution
                .cases
                .iter()
                .filter(|case| !case.passed)
                .collect::<Vec<_>>()
        ));
    }
    let starter = run(exercise.starter_code);
    if starter.compile_ok != Some(true) {
        return Err(format!(
            "{slug}: el punto de partida no compila\n{:?}",
            starter.first_error()
        ));
    }
    if starter.passed() {
        return Err(format!("{slug}: ya viene resuelto"));
    }
    Ok(())
}
