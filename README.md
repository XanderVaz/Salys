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

Tus usuarios **no configuran nada**: solo pulsan "Iniciar sesión". Para ello tú, como autor de Salys,
registras la app en Google **una sola vez** y esas credenciales van dentro del programa publicado.

1. En https://console.cloud.google.com/ crea un proyecto y activa la **Google Drive API**.
2. En "Google Auth Platform" completa la marca (nombre, correo, página y política de privacidad),
   elige audiencia **Externa** y añade el permiso `drive.appdata` (no es un permiso sensible).
3. Crea un **cliente OAuth** de tipo **App de escritorio** y descarga el JSON.
4. Pulsa **Publicar app** (en modo "Prueba" solo entran los correos de prueba y la sesión caduca a los 7 días).
   Para que Google muestre tu nombre y logo, completa la verificación de marca.
5. En GitHub: Settings > Secrets and variables > Actions > New repository secret.
   Nombre `GOOGLE_JSON`, valor: todo el contenido del JSON. Publica una etiqueta nueva.

Si compilas en tu equipo, guarda el archivo como `google.json` en la raíz antes de `build.ps1`.
Sin credenciales, Salys solo ofrece entrar a los sitios de Google (Gmail, YouTube, Drive).

Google no permite que otros navegadores usen la sincronización de Chrome. Salys sincroniza marcadores,
historial y ajustes en el Drive de cada usuario; las contraseñas no se sincronizan.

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
El `google.json` no viaja al repositorio: GitHub lo toma del secreto `GOOGLE_JSON`.

## Licencia

MIT (ver `LICENSE`). Basado en un proyecto de madriztra; su aviso de copyright debe conservarse.
