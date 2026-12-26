# Salys

Navegador ligero para Windows 10 y 11, escrito en Rust, con interfaz estilo Chrome.
La interfaz es Rust nativo; las páginas web las dibuja Microsoft WebView2 (Chromium).

## Requisitos

1. Windows 10 u 11 de 64 bits.
2. Visual Studio Build Tools con la carga "Desarrollo para el escritorio con C++" (incluye el SDK de Windows):
   https://visualstudio.microsoft.com/visual-cpp-build-tools/
3. Rust (toolchain MSVC): https://rustup.rs/
4. WebView2 Runtime (Windows 11 ya lo trae): https://developer.microsoft.com/microsoft-edge/webview2/

## Ejecutar en desarrollo

Abre PowerShell dentro de la carpeta del proyecto:

```powershell
cargo run -p salys
```

## Compilar para producción

```powershell
powershell -ExecutionPolicy Bypass -File .\build.ps1 -Test
```

Genera en `dist\`:

- `Salys.exe`: el navegador
- `Salys-Setup.exe`: el instalador
- `Salys-Portable.zip`: versión portátil

Sin `-Test` no se ejecutan las pruebas. Solo el ejecutable: `cargo build --release -p salys`
(queda en `target\release\salys.exe`).

## Inicio de sesión con Google

Google no permite que navegadores de terceros usen la sincronización de Chrome (la cerró en 2021).
Salys sincroniza marcadores, historial y ajustes entre tus equipos con Salys, usando tu Google Drive.
Las contraseñas y los datos que ya tienes en Chrome no se sincronizan (puedes importarlos).

Para activarlo necesitas tus propias credenciales:

1. Entra en https://console.cloud.google.com/ y crea un proyecto.
2. Activa la **Google Drive API**.
3. Configura la pantalla de consentimiento (tipo "Externo") y agrega tu correo como usuario de prueba.
4. En Credenciales crea un **ID de cliente de OAuth** de tipo **App de escritorio** y descarga el JSON.
5. Guárdalo como `google.json` junto a `Salys.exe` (o en la raíz del proyecto antes de compilar).

Varias cuentas: icono de cuenta > "Añadir otra cuenta". Cada una tiene su propio perfil (cookies,
marcadores, historial y sincronización). Si la app está en modo "Prueba", agrega cada correo como
usuario de prueba.

En modo "Prueba" Google caduca la sesión de sincronización cada 7 días; para evitarlo, publica la app
desde la pantalla de consentimiento. No subas `google.json` a repositorios públicos.

## Opcional

- Icono: `python assets/make-icon.py` (requiere `pip install pillow`).
- Firma digital: sin firmar el `.exe`, Windows SmartScreen puede mostrar una advertencia.

## Actualizaciones

Necesitas un repositorio **público** en GitHub (sin `google.json`).

1. Sube el proyecto:

       git init
       git add .
       git commit -m "Salys"
       git branch -M main
       git remote add origin origin https://github.com/XanderVaz/Salys.git
       git push -u origin main

2. Para publicar una versión, crea una etiqueta con un número mayor que el anterior:

       git tag v1.0.0
       git push origin v1.0.0

   GitHub compila y publica el Release. Instala Salys desde el `Salys-Setup.exe` de ese Release.
3. Las siguientes etiquetas (`v1.0.1`, ...) aparecen como aviso dentro de Salys, o en
   Ajustes > Información > Buscar actualizaciones.

Si compilas en tu equipo: `.\build.ps1 -Repo TU_USUARIO/Salys`.
El `google.json` no viaja al repositorio: ponlo junto a `Salys.exe` en cada equipo.

## Licencia

MIT (ver `LICENSE`). Basado en un proyecto de madriztra; su aviso de copyright debe conservarse.
