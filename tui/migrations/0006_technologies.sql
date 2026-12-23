-- Asociación explícita entre tecnologías y documentos.
-- Se deriva del índice y de la configuración: se puede borrar y reconstruir.

-- Campos del frontmatter que ayudan a clasificar (technology, level, type).
CREATE TABLE document_metadata (
    document_id INTEGER NOT NULL REFERENCES documents (id) ON DELETE CASCADE,
    key         TEXT NOT NULL,
    value       TEXT NOT NULL,
    PRIMARY KEY (document_id, key)
);

CREATE TABLE document_technologies (
    document_id INTEGER NOT NULL REFERENCES documents (id) ON DELETE CASCADE,
    technology  TEXT NOT NULL,
    evidence    TEXT NOT NULL,
    PRIMARY KEY (document_id, technology)
);

CREATE INDEX idx_document_technologies_technology
    ON document_technologies (technology);

-- Tipo de contenido y nivel de cada documento, tenga o no tecnología.
CREATE TABLE document_profiles (
    document_id INTEGER PRIMARY KEY REFERENCES documents (id) ON DELETE CASCADE,
    kind        TEXT NOT NULL,
    level       TEXT
);

-- Tecnologías favoritas: esto sí es estado del usuario.
CREATE TABLE technology_favorites (
    technology TEXT PRIMARY KEY,
    created_at INTEGER NOT NULL
);
