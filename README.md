

<p align="center">
&#x20; <img src="images/01_app_icon_master.png" width="112" alt="Salys icon">
</p>

<h1 align="center">Salys</h1>

<p align="center"><b>A lightweight web browser for Windows 10 and 11, written in Rust.</b></p>

<p align="center">   <a href="[https://github.com/XanderVaz/Salys/releases/latest](https://github.com/XanderVaz/Salys/releases/latest)">     <img src="[https://img.shields.io/github/v/release/XanderVaz/Salys?color=0e9f9a&label=version](https://img.shields.io/github/v/release/XanderVaz/Salys?color=0e9f9a\&label=version)" alt="Latest version">   </a>   <img src="[https://img.shields.io/badge/Windows-10%20%7C%2011-1685d8](https://img.shields.io/badge/Windows-10%20%7C%2011-1685d8)" alt="Windows 10 and 11">   <img src="[https://img.shields.io/badge/Rust-powered-orange?logo=rust](https://img.shields.io/badge/Rust-powered-orange?logo=rust)" alt="Powered by Rust">   <img src="[https://img.shields.io/badge/Chromium-WebView2-1685d8?logo=microsoftedge](https://img.shields.io/badge/Chromium-WebView2-1685d8?logo=microsoftedge)" alt="WebView2"> </p>

<p align="center">   <a href="[https://github.com/XanderVaz/Salys/releases/latest](https://github.com/XanderVaz/Salys/releases/latest)"><b>Download for Windows</b></a>   &nbsp;·&nbsp;   <a href="[https://github.com/XanderVaz/Salys/issues](https://github.com/XanderVaz/Salys/issues)">Report a problem</a>   &nbsp;·&nbsp;   <a href="[https://github.com/XanderVaz/Salys/releases](https://github.com/XanderVaz/Salys/releases)">All releases</a> </p>

<p align="center">
&#x20; <img src="images/screenshots/home.png" alt="Salys browser showing its home page">
</p>

**Salys is a lightweight desktop web browser for Windows 10 and Windows 11.** Built with Rust and powered by Microsoft's WebView2 (Chromium), it combines a native Windows interface with a modern web browsing experience.

The application is designed to stay compact, responsive, and easy to use, without sacrificing the essential features of a desktop browser.

## Why Salys

Salys uses native Windows technologies for its application interface, while Microsoft WebView2 handles website rendering.

The browser's executable is designed to remain under 5 MB, keeping the application itself compact. Web content runs through WebView2, so actual memory usage depends on the pages, tabs, and extensions you use.

## Built with

- **Rust** — the core application and browser logic.
- **Win32 API** — native Windows window and system integration.
- **GDI+** — custom interface rendering.
- **Microsoft WebView2 (Chromium)** — modern web page rendering.
- **WinHTTP** — network communication and update checks.
- **Chrome Web Store (CRX3)** — compatible browser extension packages.

## Signature features

| Feature               | Description                                                                              |
| --------------------- | ---------------------------------------------------------------------------------------- |
| **Native interface**  | A custom Windows interface designed for a clean and straightforward browsing experience. |
| **Chromium browsing** | Websites are rendered using Microsoft WebView2, based on the Chromium engine.            |
| **Tab browsing**      | Keep multiple websites open and switch between them.                                     |
| **Chrome extensions** | Extend the browser with compatible extensions from the Chrome Web Store.                 |
| **Portable edition**  | Run Salys from an extracted folder without a traditional installation.                   |
| **Google Drive Sync** | Synchronize supported browser information through your own Google Drive account.         |

## Screenshots

<p align="center">
&#x20; <img src="images/screenshots/browser.png" alt="Salys browser interface">
</p>

<table>
&#x20; <tr>
&#x20;   <td><img src="images/screenshots/tabs.png" alt="Salys tabs"></td>
&#x20;   <td><img src="images/screenshots/settings.png" alt="Salys settings"></td>
&#x20; </tr>
&#x20; <tr>
&#x20;   <td><img src="images/screenshots/extensions.png" alt="Salys extensions"></td>
&#x20;   <td><img src="images/screenshots/sync.png" alt="Salys synchronization"></td>
&#x20; </tr>
</table>

## Install

1. Download **Salys-Setup.exe** from the [latest release](https://github.com/XanderVaz/Salys/releases/latest).
2. Open the installer.
3. Follow the installation instructions.
4. Launch Salys from Windows.

### Portable version

Prefer not to install anything?

1. Download **Salys-Portable.zip** from the [latest release](https://github.com/XanderVaz/Salys/releases/latest).
2. Extract the ZIP file into your preferred folder.
3. Run `Salys.exe`.

### Install from PowerShell

You can download the latest installer directly from PowerShell:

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
       git remote add origin https://github.com/TU_USUARIO/Salys.git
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
