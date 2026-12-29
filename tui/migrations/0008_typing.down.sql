-- Reversión de la migración 0008_typing.
-- Hacer una copia de seguridad antes de aplicarla y ajustar `user_version` a 7.

DROP TABLE IF EXISTS typing_keys;
DROP TABLE IF EXISTS typing_sessions;
