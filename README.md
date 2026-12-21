# RustHair — Mirilla FPS ultraligera en Rust

Overlay de mirillas para juegos FPS escrito en **Rust puro + Win32 API**, con **0 dependencias externas**.

## Por qué es ultraligera y segura
- **0 crates externos**: enlaza directamente contra `user32.dll`, `gdi32.dll`, `kernel32.dll` y `shell32.dll`.
- **0% CPU en reposo**: solo redibuja la ventana cuando cambias la mirilla o la resolución.
- **Consumo mínimo de RAM y GPU**: la ventana solo ocupa el tamaño de la mirilla (no toda la pantalla 1080p/4K) y usa `UpdateLayeredWindow` con un buffer BGRA premultiplicado de 32 bits.
- **Compatible con anti-cheats**: no inyecta DLLs ni lee/escribe la memoria de ningún juego. Funciona como un overlay transparente (`click-through`, `always-on-top`, `no-activate`, oculto de `Alt+Tab`).

> **Nota sobre compatibilidad**: funciona en **Ventana sin bordes (Borderless Windowed)** y **Ventana** con prácticamente todos los juegos FPS (CS2, Valorant, Apex Legends, Fortnite, CoD, Overwatch 2, Rainbow Six, Rust, etc.). En *Pantalla completa exclusiva* antigua ningún overlay externo sin inyección puede dibujarse por encima.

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

## Archivo `crosshair.cfg`
Se crea automáticamente junto al ejecutable `.exe`. Puedes poner cualquier color hexadecimal (`#00FF66`, `#FF2D2D`, etc.), ajustar `opacity` (30–255), `size`, `thickness`, `gap`, `dot_radius`, `outline`, `outline_thickness` y `offset_x`/`offset_y`.

## Cómo compilar

1. Instala Rust (si aún no lo tienes):
   ```powershell
   winget install Rustlang.Rustup
   ```
   *(También necesitarás las MSVC Build Tools de Visual Studio o el toolchain `x86_64-pc-windows-gnu`.)*

2. Compila en modo release (optimizado para tamaño y velocidad):
   ```powershell
   cd c:\Users\risas\Desktop\antigravity\rusthair
   cargo build --release
   ```

3. El ejecutable estará en:
   ```text
   target\release\rusthair.exe
   ```
