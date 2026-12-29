# F29 — TypeScript, Rust, Java y HTML/CSS en Code Lab

132 ejercicios nuevos, repartidos entre todas las lecciones de sus rutas. Cada
lección tiene al menos uno fácil, que es lo que pide para completarse.

| Lenguaje | Ejercicios | Archivo | Herramienta |
|---|---|---|---|
| TypeScript | 26 | `main.ts` | Node.js 24 y, si está, `tsc` |
| Rust | 27 | `main.rs` | `rustc` 1.85 |
| Java | 31 | `Main.java` | JDK 25 |
| HTML y CSS | 48 | `index.html` | Navegador basado en Chromium 123 |

HTML y CSS son una sola tecnología en la ruta, así que comparten catálogo y runner.

## Runners

Los cuatro usan `runners/session.rs`: espacio de trabajo temporal, límite de
tiempo por fase y versión mínima. Si falta la herramienta o es antigua, la
ejecución termina con un mensaje que dice qué instalar y no cuenta como intento.

El `HOME` de un ejercicio es temporal, y los lanzadores de los gestores de
versiones (rustup, mise, nvm) dependen del real. Por eso cada runner pregunta
primero a la herramienta dónde está su ejecutable y usa ese.

### TypeScript

Node.js ejecuta `.ts` quitando los tipos, sin comprobarlos. Los pasos son:

1. analizar la sintaxis con `stripTypeScriptTypes`, sin ejecutar nada;
2. comprobar los tipos con `tsc` en modo estricto, si está instalado;
3. ejecutar `main.ts` una vez por caso.

Sin `tsc` los ejercicios funcionan, pero un error de tipos no se detecta; el
resultado lo indica junto a la versión. `readFileSync` se declara en el propio
espacio de trabajo, así que no hace falta `@types/node`. No se admite `enum`,
porque no basta con quitarlo.

### Rust y Java

Se compila una vez y se ejecuta un caso cada vez. Solo hay biblioteca estándar.
Java usa los archivos compactos de la versión 25: `void main()` e `IO`.

### HTML y CSS

El navegador se abre una sola vez, sin ventana y sin red, con una página que carga
la del ejercicio en un `iframe` por caso. La entrada del caso es una expresión de
JavaScript y la salida esperada, su valor como texto:

```text
css("h1", "color")                          →  rgb(0, 0, 128)
// ancho: 400                               →  400
caja(".t").ancho
```

Así se comprueba lo que el navegador entiende, no cómo está escrito: valen todas las
soluciones que dan el mismo resultado. Hay cuatro ayudas, `$`, `$$`, `css` y
`caja`, descritas en `runners/web.rs`. `// ancho: N` fija el ancho de la página.

Todos los casos son visibles, porque su nombre explica qué falta.

## Interfaz

- Los mensajes de rustc, javac y Node.js conservan su alineación, para que `^`
  señale el punto del error.
- HTML y CSS tienen resaltado, también en el lector de notas.

## Pruebas

Cada runner tiene una prueba con una herramienta falsa, que se ejecuta siempre, y
otras con la real, marcadas con `#[ignore]`. Estas comprueban que todas las
soluciones pasan y que ningún punto de partida lo hace:

```bash
cargo test --lib runners -- --ignored
```
