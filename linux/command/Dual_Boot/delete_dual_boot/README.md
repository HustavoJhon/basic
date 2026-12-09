# Eliminar entrada de Linux del arranque (dual boot UEFI)

Guía rápida para quitar la entrada de arranque de Linux en un equipo con UEFI y Windows. **Haz respaldo antes**: tocar el arranque/particiones puede dejar el sistema sin iniciar.

## 1. Identificar la partición EFI (Windows)

En PowerShell/CMD como administrador:

```bat
diskpart
list disk
sel disk 0
list part
sel part 1
assign letter=Z:
exit
```

Notas:
- Si en `list disk` la columna `Gpt` tiene `*`, el disco usa GPT (UEFI).
- La partición EFI suele ser pequeña (100–300 MB) y tipo "System".
- También puedes ubicarla en `Win + X` → Administración de discos.

## 2. Recrear el cargador de Windows en la EFI

En CMD como administrador:

```bat
bcdboot C:\Windows /s Z: /f UEFI
```

## 3. (Opcional) Eliminar la entrada de firmware de Linux

Listar entradas:

```bat
bcdedit /enum firmware
```

Copia el `identifier` (incluye llaves) de la entrada de Linux y elimínala:

```bat
bcdedit /delete {IDENTIFICADOR}
```

## 4. Quitar la partición de Linux

Desde Administración de discos, elimina las particiones de Linux y reutiliza el espacio (o déjalo sin asignar).

> Verifica que Windows arranque correctamente antes de borrar particiones.
