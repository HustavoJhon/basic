-- Tienda de ejemplo de los apuntes de SQL y de los ejercicios de Code Lab.
-- Crear el archivo:  sqlite3 tienda.db < tienda.sql

CREATE TABLE clientes (
    id     INTEGER PRIMARY KEY,
    nombre TEXT NOT NULL,
    ciudad TEXT NOT NULL,
    correo TEXT UNIQUE,
    alta   TEXT NOT NULL
);

CREATE TABLE categorias (
    id     INTEGER PRIMARY KEY,
    nombre TEXT NOT NULL UNIQUE
);

CREATE TABLE productos (
    id           INTEGER PRIMARY KEY,
    nombre       TEXT NOT NULL,
    categoria_id INTEGER REFERENCES categorias (id),
    precio       INTEGER NOT NULL CHECK (precio > 0),
    stock        INTEGER NOT NULL DEFAULT 0 CHECK (stock >= 0)
);

CREATE TABLE pedidos (
    id         INTEGER PRIMARY KEY,
    cliente_id INTEGER NOT NULL REFERENCES clientes (id),
    fecha      TEXT NOT NULL,
    estado     TEXT NOT NULL CHECK (estado IN ('pendiente', 'enviado', 'entregado', 'cancelado'))
);

-- Una fila por producto de cada pedido, con el precio de ese momento.
CREATE TABLE lineas (
    pedido_id   INTEGER NOT NULL REFERENCES pedidos (id) ON DELETE CASCADE,
    producto_id INTEGER NOT NULL REFERENCES productos (id),
    cantidad    INTEGER NOT NULL CHECK (cantidad > 0),
    precio      INTEGER NOT NULL CHECK (precio > 0),
    PRIMARY KEY (pedido_id, producto_id)
);

CREATE TABLE empleados (
    id      INTEGER PRIMARY KEY,
    nombre  TEXT NOT NULL,
    puesto  TEXT NOT NULL,
    sueldo  INTEGER NOT NULL,
    jefe_id INTEGER REFERENCES empleados (id)
);

INSERT INTO clientes (id, nombre, ciudad, correo, alta) VALUES
    (1, 'Ana',    'Lima',   'ana@ejemplo.com',    '2025-01-15'),
    (2, 'Bruno',  'Quito',  'bruno@ejemplo.com',  '2025-02-03'),
    (3, 'Carla',  'Lima',   NULL,                 '2025-02-20'),
    (4, 'Diego',  'Bogotá', 'diego@ejemplo.com',  '2025-03-11'),
    (5, 'Elena',  'Quito',  'elena@ejemplo.com',  '2025-05-28'),
    (6, 'Fabio',  'Lima',   NULL,                 '2025-07-09'),
    (7, 'Gabi',   'Cusco',  'gabi@ejemplo.com',   '2025-09-30'),
    (8, 'Hugo',   'Bogotá', 'hugo@ejemplo.com',   '2026-01-02');

INSERT INTO categorias (id, nombre) VALUES
    (1, 'Informática'),
    (2, 'Oficina'),
    (3, 'Hogar'),
    (4, 'Jardín');

INSERT INTO productos (id, nombre, categoria_id, precio, stock) VALUES
    (1,  'Portátil',  1,    900, 5),
    (2,  'Ratón',     1,    20,  40),
    (3,  'Teclado',   1,    45,  25),
    (4,  'Monitor',   1,    180, 0),
    (5,  'Cuaderno',  2,    4,   200),
    (6,  'Bolígrafo', 2,    2,   500),
    (7,  'Silla',     2,    120, 8),
    (8,  'Lámpara',   3,    35,  15),
    (9,  'Cafetera',  3,    60,  0),
    (10, 'Tarjeta regalo', NULL, 50, 100);

INSERT INTO pedidos (id, cliente_id, fecha, estado) VALUES
    (1,  1, '2026-01-05', 'entregado'),
    (2,  2, '2026-01-12', 'entregado'),
    (3,  1, '2026-01-28', 'entregado'),
    (4,  3, '2026-02-02', 'cancelado'),
    (5,  4, '2026-02-14', 'entregado'),
    (6,  5, '2026-02-14', 'entregado'),
    (7,  1, '2026-03-03', 'enviado'),
    (8,  2, '2026-03-10', 'entregado'),
    (9,  4, '2026-03-21', 'enviado'),
    (10, 6, '2026-04-01', 'pendiente'),
    (11, 1, '2026-04-06', 'pendiente'),
    (12, 5, '2026-04-06', 'pendiente');

INSERT INTO lineas (pedido_id, producto_id, cantidad, precio) VALUES
    (1,  1, 1,  850),
    (1,  2, 1,  20),
    (2,  5, 10, 4),
    (2,  6, 20, 2),
    (3,  3, 1,  45),
    (4,  4, 2,  180),
    (5,  7, 2,  110),
    (5,  8, 1,  35),
    (6,  2, 2,  20),
    (7,  4, 1,  180),
    (8,  9, 1,  60),
    (8,  5, 5,  4),
    (9,  1, 1,  900),
    (9,  3, 1,  45),
    (9,  2, 1,  20),
    (10, 8, 2,  35),
    (11, 6, 10, 2),
    (12, 7, 1,  120),
    (12, 5, 3,  4);

INSERT INTO empleados (id, nombre, puesto, sueldo, jefe_id) VALUES
    (1, 'Rosa',   'dirección', 5000, NULL),
    (2, 'Tomás',  'ventas',    3200, 1),
    (3, 'Lucía',  'sistemas',  3800, 1),
    (4, 'Iván',   'ventas',    2100, 2),
    (5, 'Nora',   'ventas',    2100, 2),
    (6, 'Óscar',  'sistemas',  2700, 3),
    (7, 'Paula',  'sistemas',  2900, 3),
    (8, 'Saúl',   'sistemas',  1900, 6);
