//! Catálogo de SQL: fichas de conceptos con cuestionario y ejercicios.
//!
//! La explicación de cada tema está en los documentos del vault. Los casos de
//! los ejercicios se describen en `runners/sql.rs`: todos parten de la misma
//! tienda, y los ocultos cambian sus datos.

mod exercises;
mod lessons;

use crate::code_lab::catalog::{CatalogSeed, LanguageSeed, PathSeed};

const CONCEPTS: &str = "sql-conceptos";
const PRACTICE: &str = "sql-practica";

const PATHS: &[PathSeed] = &[
    PathSeed {
        slug: CONCEPTS,
        title: "Conceptos de SQL",
        description: "Los conceptos de cada lección y un cuestionario breve.",
        level: 1,
    },
    PathSeed {
        slug: PRACTICE,
        title: "Práctica de SQL",
        description: "Ejercicios de cada lección de la ruta de SQL.",
        level: 1,
    },
];

/// Catálogo de SQL.
pub fn sql_catalog() -> CatalogSeed {
    CatalogSeed {
        language: LanguageSeed {
            code: "sql",
            name: "SQL",
            sdk_command: "sqlite",
        },
        paths: PATHS,
        lessons: lessons::LESSONS,
        exercises: exercises::EXERCISES,
    }
}
