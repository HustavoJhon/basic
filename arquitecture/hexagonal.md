# 3. Arquitectura Hexagonal

## ¿Qué es la Arquitectura Hexagonal?
La **Arquitectura Hexagonal** (también llamada *Ports and Adapters*) es un patrón que busca desacoplar la lógica de negocio de los detalles de implementación. La idea central es que el dominio no dependa de frameworks, bases de datos ni transporte; esos detalles se conectan mediante puertos (interfaces) y adaptadores (implementaciones).

> Nota: suele compararse con Clean Architecture u Onion Architecture porque comparten el mismo objetivo (dependencias hacia el dominio), pero no son exactamente el mismo patrón.

## Principios clave
- **Independencia de la tecnología**: la lógica de negocio no depende de frameworks, bases de datos u otros detalles externos.
- **Facilidad de pruebas**: la lógica de negocio se puede probar sin infraestructura real.
- **Separación de responsabilidades**: cada capa tiene un rol claro y límites explícitos.
- **Dependencias hacia adentro**: la infraestructura depende del dominio/aplicación, nunca al revés.

## Capas de la Arquitectura Hexagonal

### 1. Dominio
- **Descripción**: El núcleo de la aplicación que contiene las reglas de negocio, entidades y lógica central.
- **Características**:
  - Sin dependencias de otras capas.
  - Contiene entidades y objetos de valor.

### 2. Aplicación
- **Descripción**: Define las reglas y casos de uso específicos de la aplicación, gestionando la interacción entre el dominio y la infraestructura.
- **Características**:
  - Contiene servicios de aplicación que coordinan las operaciones.
  - Define interfaces que deben ser implementadas por la infraestructura.

### 3. Infraestructura
- **Descripción**: Proporciona implementaciones concretas para las interfaces definidas en las capas de dominio y aplicación.
- **Características**:
  - Incluye componentes como repositorios y servicios externos.
  - Maneja las interacciones con tecnologías externas.

### 4. API
- **Descripción**: Capa que expone los endpoints para que los clientes (aplicaciones web, móviles, etc.) interactúen con la aplicación.
- **Características**:
  - Conecta las interfaces externas con el núcleo de la aplicación.
  - Utiliza métodos HTTP para gestionar solicitudes (GET, POST, PUT, DELETE).

## Cuándo conviene

- Cuando el dominio tiene reglas de negocio que vale la pena proteger de cambios de framework o base de datos.
- Cuando necesitas pruebas unitarias del núcleo sin levantar infraestructura.
- Cuando la aplicación tendrá más de un adaptador de entrada/salida (HTTP, CLI, colas, etc.).

## Cuándo puede ser excesiva

- En scripts pequeños o CRUDs muy simples donde la indirección agrega más costo que beneficio.
- En prototipos desechables donde la velocidad inicial importa más que la evolución.

## Ejemplo de Estructura de Directorios en .NET
```plaintext
src/
├── MyApp.Domain/
│   ├── Entities/
│   │   └── User.cs
│   ├── ValueObjects/
│   │   └── Email.cs
│   └── Interfaces/
│       └── IUserRepository.cs
├── MyApp.Application/
│   ├── Services/
│   │   └── UserService.cs
│   ├── UseCases/
│   │   └── RegisterUser.cs
│   └── DTOs/
│       └── UserDto.cs
├── MyApp.Infrastructure/
│   ├── Repositories/
│   │   └── UserRepository.cs
│   └── ExternalServices/
│       └── EmailService.cs
└── MyApp.API/
    ├── Controllers/
    │   └── UserController.cs
    └── Middlewares/
        └── ErrorHandlingMiddleware.cs
```

## Cómo funciona, paso a paso

```text
   ENTRADA                NÚCLEO                  SALIDA
HTTP ─┐            ┌───────────────────┐        ┌─ PostgreSQL
CLI  ─┼─▶ puerto ─▶│ Casos de uso      │─ puerto ┼─ Correo
Test ─┘            │ Dominio           │        └─ Memoria (tests)
                   └───────────────────┘
```

- **Puerto de entrada:** lo que la aplicación sabe hacer, como «registrar usuario».
- **Puerto de salida:** lo que la aplicación necesita, como «guardar usuario».
- **Adaptador:** la pieza concreta que se conecta a un puerto.

## Ejemplo mínimo

```js
// Caso de uso: solo conoce el puerto `usuarios`, no la base de datos.
function crearRegistro(usuarios) {
  return (email) => {
    if (!email.includes("@")) throw new Error("Email no válido");
    if (usuarios.existe(email)) throw new Error("Ya registrado");
    usuarios.guardar({ email });
  };
}

// Adaptador en memoria; en producción sería otro con SQL.
const datos = new Map();
const enMemoria = {
  existe: (email) => datos.has(email),
  guardar: (usuario) => datos.set(usuario.email, usuario),
};

const registrar = crearRegistro(enMemoria);
registrar("ada@example.com");
console.log(datos.size); // 1
```

El caso de uso se prueba sin base de datos, y cambiar de motor solo exige
escribir otro adaptador.

## Error común

Dejar que las anotaciones del ORM o los objetos HTTP entren en el dominio. Si el
dominio importa el framework, la dependencia ya va en el sentido equivocado.

## Sigue con

- [Clean y Onion](clean.md), que comparten el mismo objetivo.
- [Principios SOLID](solid.md), sobre todo la inversión de dependencias.
