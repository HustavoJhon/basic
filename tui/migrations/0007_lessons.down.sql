-- Reversión de la migración 0007_lessons.
-- Hacer una copia de seguridad antes de aplicarla y ajustar `user_version` a 6.

DROP TABLE IF EXISTS lesson_sections;
DROP TABLE IF EXISTS lesson_documents;
