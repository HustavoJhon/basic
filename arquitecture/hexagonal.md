# Arquitectura Hexagonal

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
