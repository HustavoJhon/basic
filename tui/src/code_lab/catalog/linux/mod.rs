//! Conceptos y ejercicios de Linux.
//!
//! Cada ejercicio es un script de Bash que se ejecuta en una carpeta temporal.
//! La entrada de un caso prepara los archivos, dice cómo se llama al script
//! (línea `$`) y comprueba después el resultado. Ninguno necesita `root`.

mod exercises;
mod lessons;

use crate::code_lab::catalog::{CatalogSeed, LanguageSeed, PathSeed};

const CONCEPTS: &str = "linux-conceptos";
const PRACTICE: &str = "linux-practica";

const PATHS: &[PathSeed] = &[
    PathSeed {
        slug: CONCEPTS,
        title: "Conceptos de Linux",
        description: "Los conceptos de cada lección y un cuestionario breve.",
        level: 1,
    },
    PathSeed {
        slug: PRACTICE,
        title: "Práctica de Linux",
        description: "Ejercicios de cada lección de la ruta de Linux.",
        level: 1,
    },
];

/// Catálogo de Linux.
pub fn linux_catalog() -> CatalogSeed {
    CatalogSeed {
        language: LanguageSeed {
            code: "linux",
            name: "Linux",
            sdk_command: "bash",
        },
        paths: PATHS,
        lessons: lessons::LESSONS,
        exercises: exercises::EXERCISES,
    }
}
