//! Conceptos y ejercicios de C++20.
//!
//! Cada ejercicio es un programa completo que lee de la entrada estándar. Se
//! compila con analizadores, así que un error de memoria también es un fallo.

mod exercises;
mod lessons;

use crate::code_lab::catalog::{CatalogSeed, LanguageSeed, PathSeed};

const CONCEPTS: &str = "cpp-conceptos";
const PRACTICE: &str = "cpp-practica";

const PATHS: &[PathSeed] = &[
    PathSeed {
        slug: CONCEPTS,
        title: "Conceptos de C++",
        description: "Los conceptos de cada lección y un cuestionario breve.",
        level: 1,
    },
    PathSeed {
        slug: PRACTICE,
        title: "Práctica de C++",
        description: "Ejercicios de cada lección de la ruta de C++.",
        level: 1,
    },
];

/// Catálogo de C++.
pub fn cpp_catalog() -> CatalogSeed {
    CatalogSeed {
        language: LanguageSeed {
            code: "cpp",
            name: "C++",
            sdk_command: "g++",
        },
        paths: PATHS,
        lessons: lessons::LESSONS,
        exercises: exercises::EXERCISES,
    }
}
