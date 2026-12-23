-- Reversión de la migración 0006_technologies.
-- Hacer una copia de seguridad antes de aplicarla y ajustar `user_version` a 5.

DROP TABLE IF EXISTS technology_favorites;
DROP TABLE IF EXISTS document_profiles;
DROP TABLE IF EXISTS document_technologies;
DROP TABLE IF EXISTS document_metadata;
DELETE FROM meta WHERE key = 'technologies.rules';
