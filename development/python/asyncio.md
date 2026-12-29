# Concurrencia con asyncio en Python

Un programa que consulta diez servicios pasa casi todo el tiempo esperando. `asyncio`
aprovecha esas esperas para avanzar con otras tareas, en un solo hilo.

```python
import asyncio


async def saludar():
    await asyncio.sleep(0.1)   # simula una espera
    return "Hola"


print(asyncio.run(saludar()))   # Hola
```

- `async def` define una **corrutina**. Llamarla no la ejecuta: hay que esperarla.
- `await` espera su resultado y, mientras tanto, deja avanzar a las demás.
- `asyncio.run` arranca el programa asíncrono. Se llama una sola vez, desde fuera.

## Varias esperas a la vez

Con un `await` detrás de otro, las esperas se suman. `gather` las hace coincidir: el
total se acerca a lo que tarda la más lenta.

```python
import asyncio
import time


async def consultar(nombre, segundos):
    await asyncio.sleep(segundos)
    return nombre


async def main():
    inicio = time.perf_counter()
    await consultar("a", 0.2)
    await consultar("b", 0.2)
    print(f"seguidas: {time.perf_counter() - inicio:.1f} s")   # 0.4 s

    inicio = time.perf_counter()
    resultados = await asyncio.gather(consultar("a", 0.2), consultar("b", 0.2))
    print(f"a la vez: {time.perf_counter() - inicio:.1f} s")   # 0.2 s
    print(resultados)                                          # ['a', 'b']


asyncio.run(main())
```

Los resultados llegan en el orden en que se pidieron, no en el que terminaron.

## TaskGroup

Desde Python 3.11 agrupa tareas y espera a todas al salir del bloque. Si una falla,
cancela las demás, así que ninguna queda suelta.

```python
import asyncio


async def cuadrado(n):
    await asyncio.sleep(0.05)
    return n * n


async def main():
    async with asyncio.TaskGroup() as grupo:
        tareas = [grupo.create_task(cuadrado(n)) for n in range(4)]
    print([tarea.result() for tarea in tareas])   # [0, 1, 4, 9]


asyncio.run(main())
```

Los errores salen agrupados y se capturan con `except*`:

```python
import asyncio


async def fallar():
    raise ValueError("dato no válido")


async def main():
    try:
        async with asyncio.TaskGroup() as grupo:
            grupo.create_task(fallar())
    except* ValueError as grupo_errores:
        print(grupo_errores.exceptions[0])   # dato no válido


asyncio.run(main())
```

## Límite de tiempo

```python
import asyncio


async def main():
    try:
        async with asyncio.timeout(0.1):
            await asyncio.sleep(5)
    except TimeoutError:
        print("Demasiado lento")   # Demasiado lento


asyncio.run(main())
```

## Limitar cuántas van a la vez

Lanzar mil peticiones de golpe puede saturar un servicio. Un semáforo deja pasar solo a
unas cuantas.

```python
import asyncio

activas = 0
maximo = 0


async def descargar(n, semaforo):
    global activas, maximo
    async with semaforo:
        activas += 1
        maximo = max(maximo, activas)
        await asyncio.sleep(0.02)
        activas -= 1


async def main():
    semaforo = asyncio.Semaphore(3)
    await asyncio.gather(*(descargar(n, semaforo) for n in range(10)))
    print("Como mucho a la vez:", maximo)   # 3


asyncio.run(main())
```

## Código que bloquea

Todo comparte un hilo: una función normal que tarda detiene a todas las tareas.
`time.sleep` o `requests.get` tienen ese efecto. Usa una librería asíncrona, como
`httpx`, o lleva la llamada a otro hilo con `to_thread`.

```python
import asyncio
import time


def leer_lento():
    time.sleep(0.1)
    return "listo"


async def main():
    print(await asyncio.to_thread(leer_lento))   # listo


asyncio.run(main())
```

## Cuándo usarlo

| El programa pasa el tiempo… | Usa |
|---|---|
| esperando red o bases de datos, muchas a la vez | `asyncio` |
| esperando con librerías que bloquean | hilos: `ThreadPoolExecutor` |
| calculando | procesos: `ProcessPoolExecutor` |
| con una sola espera cada vez | código normal, más sencillo |

## Errores comunes

- Olvidar `await`: aparece el aviso «coroutine was never awaited» y no se ejecuta.
- Llamar a `asyncio.run` dentro de una corrutina: ahí se usa `await`.
- Crear una tarea con `create_task` sin guardarla: puede desaparecer antes de terminar.

La misma idea en otro lenguaje: [async y await en C#](../csharp/async_await.md).
