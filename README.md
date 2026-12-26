

\<p align="center">
&#x20; \<img src="images/icon.png" width="112" alt="Salys icon">
\</p>

\<h1 align="center">Salys\</h1>

\<p align="center">\<b>A lightweight web browser for Windows 10 and 11, written in Rust.\</b>\</p>

\<p align="center">   \<a href="[https://github.com/XanderVaz/Salys/releases/latest](https://github.com/XanderVaz/Salys/releases/latest)">     \<img src="[https://img.shields.io/github/v/release/XanderVaz/Salys?color=0e9f9a&label=version](https://img.shields.io/github/v/release/XanderVaz/Salys?color=0e9f9a\&label=version)" alt="Latest version">   \</a>   \<img src="[https://img.shields.io/badge/Windows-10%20%7C%2011-1685d8](https://img.shields.io/badge/Windows-10%20%7C%2011-1685d8)" alt="Windows 10 and 11">   \<img src="[https://img.shields.io/badge/Rust-powered-orange?logo=rust](https://img.shields.io/badge/Rust-powered-orange?logo=rust)" alt="Powered by Rust">   \<img src="[https://img.shields.io/badge/Chromium-WebView2-1685d8?logo=microsoftedge](https://img.shields.io/badge/Chromium-WebView2-1685d8?logo=microsoftedge)" alt="WebView2"> \</p>

\<p align="center">   \<a href="[https://github.com/XanderVaz/Salys/releases/latest](https://github.com/XanderVaz/Salys/releases/latest)">\<b>Download for Windows\</b>\</a>   \&nbsp;·\&nbsp;   \<a href="[https://github.com/XanderVaz/Salys/issues](https://github.com/XanderVaz/Salys/issues)">Report a problem\</a>   \&nbsp;·\&nbsp;   \<a href="[https://github.com/XanderVaz/Salys/releases](https://github.com/XanderVaz/Salys/releases)">All releases\</a> \</p>

\<p align="center">
&#x20; \<img src="images/screenshots/home.png" alt="Salys browser showing its home page">
\</p>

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

\<p align="center">
&#x20; \<img src="images/screenshots/browser.png" alt="Salys browser interface">
\</p>

\<table>
&#x20; \<tr>
&#x20;   \<td>\<img src="images/screenshots/tabs.png" alt="Salys tabs">\</td>
&#x20;   \<td>\<img src="images/screenshots/settings.png" alt="Salys settings">\</td>
&#x20; \</tr>
&#x20; \<tr>
&#x20;   \<td>\<img src="images/screenshots/extensions.png" alt="Salys extensions">\</td>
&#x20;   \<td>\<img src="images/screenshots/sync.png" alt="Salys synchronization">\</td>
&#x20; \</tr>
\</table>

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
$f = "$env:TEMP\Salys-Setup.exe"

Invoke-WebRequest `
  https://github.com/XanderVaz/Salys/releases/latest/download/Salys-Setup.exe `
  -OutFile $f

Start-Process $f -Wait
```

### Remove

To uninstall Salys, open **Settings → Apps → Installed apps** in Windows and select Salys.

For the portable edition, close the browser and remove its extracted folder.

**Requirements:** Windows 10 or Windows 11 (64-bit) and the [Microsoft WebView2 Runtime](https://developer.microsoft.com/en-us/microsoft-edge/webview2/). WebView2 is already included in many Windows installations.

## Privacy & synchronization

Salys supports optional synchronization through your own Google Drive account.

Your browser synchronization settings determine which supported information is synchronized. You can use Salys without enabling this feature.

Web pages are rendered by Microsoft WebView2, which follows Microsoft's own privacy and security practices.

## FAQ

**Is Salys free?**

Check the latest release and its accompanying notes for the current distribution terms.

**Is Salys a Chromium browser?**

Salys uses Microsoft WebView2, which is based on Chromium, to render web pages. Its desktop interface is built separately using Rust and native Windows technologies.

**Does Salys support Chrome extensions?**

Yes. Salys supports compatible extensions distributed through the Chrome Web Store and CRX3 packages.

**Does Salys have a portable version?**

Yes. Download `Salys-Portable.zip`, extract it, and run `Salys.exe`.

**Does Salys require WebView2?**

Yes. Microsoft WebView2 provides the browser engine. If it is missing, install the [WebView2 Runtime](https://developer.microsoft.com/en-us/microsoft-edge/webview2/).

**How much memory does it use?**

The native application is designed to have a small memory footprint. Total usage changes depending on the websites, tabs, and extensions running through WebView2.

## Updates

New versions of Salys are distributed through GitHub Releases.

Updates may include:

- New browser features.
- Interface improvements.
- Performance optimizations.
- Bug fixes.
- Compatibility improvements.

Visit the [latest release](https://github.com/XanderVaz/Salys/releases/latest) to get the newest version.

## Feedback

Found a problem or have an idea?

[Open an issue](https://github.com/XanderVaz/Salys/issues) and include your Salys version, Windows version, and a description of the problem.

---

\<p align="center">
&#x20; \<b>Salys\</b>\<br>
&#x20; Browse your way.
&#x20; \<br>\<br>
&#x20; \<a href="[https://github.com/XanderVaz/Salys/releases/latest](https://github.com/XanderVaz/Salys/releases/latest)">Download Salys\</a>
&#x20; \&nbsp;·\&nbsp;
&#x20; \<a href="[https://github.com/XanderVaz/Salys/issues](https://github.com/XanderVaz/Salys/issues)">Feedback\</a>
&#x20; \<br>\<br>
&#x20; \<sub>Made with Rust for Windows.\</sub>
\</p>

