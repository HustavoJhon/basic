-- Rutas de aprendizaje: solo lo que no se puede deducir.
-- El progreso de una lección sale de learning_state y de Code Lab.

-- Lección elegida a mano para un documento. `lesson` nulo significa que el
-- usuario lo quiere fuera de la ruta de esa tecnología.
CREATE TABLE lesson_documents (
    document_id INTEGER NOT NULL REFERENCES documents (id) ON DELETE CASCADE,
    technology  TEXT NOT NULL,
    lesson      TEXT,
    created_at  INTEGER NOT NULL,
    PRIMARY KEY (document_id, technology)
);

-- Lecciones que son una sección de un documento compartido: el estado del
-- documento no distingue cuál de ellas se ha comprendido.
CREATE TABLE lesson_sections (
    technology    TEXT NOT NULL,
    lesson        TEXT NOT NULL,
    understood_at INTEGER NOT NULL,
    PRIMARY KEY (technology, lesson)
);
