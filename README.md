# RustHair — Mirilla FPS ultraligera en Rust

<p align="center">
  <img src="assets/rusthair-logo.svg" alt="RustHair: mirilla FPS cian y naranja, desarrollada con Rust y Win32" width="720">
</p>

Overlay de mirillas para juegos FPS escrito en **Rust puro + Win32 API**, con **0 dependencias externas**.

## Descarga directa

Descarga [`RustHair.exe`](https://github.com/Jokeeer1312/rusthair/releases/latest/download/RustHair.exe) desde la última versión y ejecútalo en Windows. No requiere instalador.

## Ligera y sin integración con juegos
- **0 crates externos**: enlaza directamente contra `user32.dll`, `gdi32.dll`, `kernel32.dll` y `shell32.dll`.
- No usa un bucle de renderizado continuo: redibuja al cambiar la configuración o la resolución.
- Renderiza solo una superficie del tamaño de la mirilla con `UpdateLayeredWindow` y un buffer BGRA de 32 bits.
- No inyecta DLLs ni lee/escribe la memoria de los juegos. Es un overlay transparente (`click-through`, `always-on-top`, `no-activate`, oculto de `Alt+Tab`).

> **Compatibilidad**: está pensado para **Ventana sin bordes (Borderless Windowed)** y **Ventana**. La visibilidad puede variar según el juego y sus políticas; esto no garantiza compatibilidad ni aprobación por parte de ningún anti-cheat. En *Pantalla completa exclusiva* algunos juegos pueden ocultar los overlays externos.

## Atajos globales (funcionan dentro del juego)
| Atajo | Acción |
| --- | --- |
| `F8` | Mostrar / ocultar mirilla |
| `F9` | Cambiar estilo de mirilla |
| `F10` | Cambiar color |
| `Ctrl + Alt + Flechas` | Ajustar posición (offset X/Y píxel a píxel) |
| `Ctrl + Alt + 0` | Centrar mirilla (`0, 0`) |
| `Ctrl + Alt + RePág / AvPág` | Aumentar / reducir tamaño |
| `Ctrl + Alt + Q` | Salir |

## Bandeja del sistema (System Tray)
- **Clic izquierdo**: mostrar u ocultar la mirilla.
- **Clic derecho**: menú contextual para elegir estilo, color, tamaño, grosor, hueco central (`gap`), contorno negro, centrar, editar `crosshair.cfg`, recargar configuración o salir.

## Estilos incluidos
- Cruz (`cross`)
- Punto (`dot`)
- Cruz + Punto (`cross_dot`)
- Círculo (`circle`)
- Círculo + Punto (`circle_dot`)
- Forma T (`t_shape`)
- Equis (`x_cross`)
- Cruz compacta (`compact_cross`)

## Archivo `crosshair.cfg`
Se crea automáticamente junto al ejecutable `.exe`. Puedes poner cualquier color hexadecimal (`#00FF66`, `#FF2D2D`, etc.), ajustar `opacity` (30–255), `size`, `thickness`, `gap`, `dot_radius`, `outline`, `outline_thickness` y `offset_x`/`offset_y`.

## Cómo compilar

1. Instala Rust (si aún no lo tienes):
   ```powershell
   winget install Rustlang.Rustup
   ```
   *(También necesitarás las MSVC Build Tools de Visual Studio o el toolchain `x86_64-pc-windows-gnu`.)*

2. Clona el repositorio y compila en modo release:
   ```powershell
   git clone https://github.com/Jokeeer1312/rusthair.git
   cd rusthair
   cargo build --release
   ```

3. El ejecutable estará en:
   ```text
   target\release\rusthair.exe
   ```
