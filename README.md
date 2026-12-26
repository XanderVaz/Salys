

\<div align="center">

# Salys

### A fresh, lightweight browsing experience for Windows.

A modern desktop browser built for simplicity, speed, and a clean user experience.

[**Download Salys**](https://github.com/XanderVaz/Salys/releases/latest) · [Report an Issue](https://github.com/XanderVaz/Salys/issues)




\


\</div>

---

## Meet Salys

**Salys** is a lightweight desktop web browser designed to provide a clean, practical, and responsive browsing experience on Windows.

Built with Rust and powered by Microsoft WebView2, Salys combines a native Windows interface with the Chromium-based web rendering engine.

The goal is simple: deliver an approachable browser that focuses on the essentials without unnecessary complexity.

## The Salys Difference

- **Lightweight application:** A compact executable designed to minimize its footprint.
- **Native Windows interface:** A custom interface designed for desktop use.
- **Chromium-powered browsing:** Modern website compatibility through WebView2.
- **Extension support:** Compatibility with supported Chrome Web Store extensions.
- **Portable edition:** Use Salys without a traditional installation.
- **Easy updates:** Get new versions through GitHub Releases.

## Screenshots

\<div align="center">

### Discover the Salys experience

| Home | Browser |
| :--: | :-----: |
|      |         |

| Tabs | Settings |
| :--: | :------: |
|      |          |

| Extensions | Sync |
| :--------: | :--: |
|            |      |

\</div>

## Features

### Browsing experience

- Chromium-based web rendering through Microsoft WebView2.
- Modern website compatibility.
- Custom browser interface.
- Tab-based browsing.
- Simple and intuitive navigation.

### Extensions

- Support for compatible Chrome Web Store extensions.
- Expand your browsing experience with supported extensions.

### Personalization and synchronization

- Personal browser settings.
- Google Drive synchronization support.
- Keep supported browser information synchronized across your Salys experience.

### Lightweight design

- Compact application executable.
- Native Windows technologies.
- Designed with performance and simplicity in mind.

## Technology

Salys uses a combination of native Windows technologies and modern web rendering.

| Technology         | Purpose                                 |
| ------------------ | --------------------------------------- |
| Rust               | Core application                        |
| Win32 API          | Native Windows integration              |
| GDI+               | Interface rendering                     |
| Microsoft WebView2 | Chromium-based web engine               |
| WinHTTP            | Network communication and update checks |
| CRX3               | Chrome extension package support        |

## Download & Installation

\<badge color="success">Recommended\</badge> **Download the latest stable release.**

All official downloads are available through GitHub Releases.

\<box border radius="lg" padding={3} gap={3}>   \<title size="lg">Get Salys\</title>   Choose the edition that works best for you.

&#x20; \<row align="center" gap={3}>     \<icon name="monitor-down" size="2xl" color="success" />     \<box flex="1" gap={1}>       \*\*Windows Installer\*\*

```
  <text color="secondary" size="xs">Recommended · Standard installation</text>
</box>
<badge color="success">Setup</badge>
```

&#x20; \</row>   1. Open the [latest release]\([https://github.com/XanderVaz/Salys/releases/latest](https://github.com/XanderVaz/Salys/releases/latest)).   2. Download \`Salys-Setup.exe\`.   3. Run the installer.   4. Follow the installation instructions.

&#x20; \<divider color="subtle" />   \<row align="center" gap={3}>     \<icon name="package" size="2xl" />     \<box flex="1" gap={1}>       \*\*Portable Edition\*\*

```
  <text color="secondary" size="xs">No traditional installation required</text>
</box>
<badge>Portable</badge>
```

&#x20; \</row>   1. Open the [latest release]\([https://github.com/XanderVaz/Salys/releases/latest](https://github.com/XanderVaz/Salys/releases/latest)).   2. Download \`Salys-Portable.zip\`.   3. Extract the ZIP file.   4. Run \`Salys.exe\`. \</box>

### Quick Install with PowerShell

You can download and launch the latest installer directly from PowerShell.

Open PowerShell and execute:

```powershell
$repo = "XanderVaz/Salys"
$api = "https://api.github.com/repos/$repo/releases/latest"

Write-Host "Checking the latest Salys release..." -ForegroundColor Cyan

$release = Invoke-RestMethod -Uri $api

$installer = $release.assets |
    Where-Object { $_.name -eq "Salys-Setup.exe" } |
    Select-Object -First 1

if (-not $installer) {
    throw "Salys-Setup.exe was not found in the latest release."
}

$tempPath = Join-Path $env:TEMP "Salys-Setup.exe"

Write-Host "Downloading Salys $($release.tag_name)..." -ForegroundColor Cyan

Invoke-WebRequest -Uri $installer.browser_download_url -OutFile $tempPath

Write-Host "Download completed!" -ForegroundColor Green
Write-Host "Launching Salys installer..." -ForegroundColor Cyan

Start-Process -FilePath $tempPath -Wait
```

The installer may request Windows administrator permission depending on the installation options.

## System Requirements

| Requirement      | Details                                   |
| ---------------- | ----------------------------------------- |
| Operating System | Windows 10 / Windows 11                   |
| Architecture     | 64-bit                                    |
| Web Engine       | Microsoft Edge WebView2 Runtime           |
| Internet         | Required for browsing and online features |

**WebView2 Runtime**

Salys requires the Microsoft Edge WebView2 Runtime. It may already be installed on your system.

If it is missing, download it from Microsoft's official website:

[Download Microsoft Edge WebView2 Runtime](https://developer.microsoft.com/en-us/microsoft-edge/webview2/)

## Performance

Salys is designed to keep its application footprint small.

- Compact executable size.
- Lightweight native application layer.
- Efficient Windows integration.

Memory consumption may vary depending on open tabs, websites, extensions, and WebView2 processes.

## Releases & Updates

New versions of Salys are published through GitHub Releases.

Each release may include:

- New features.
- Performance improvements.
- Bug fixes.
- Interface enhancements.
- Compatibility updates.

### Available Downloads

| File                 | Description       |
| -------------------- | ----------------- |
| `Salys-Setup.exe`    | Windows installer |
| `Salys-Portable.zip` | Portable version  |

\<div align="center">

[**View All Releases**](https://github.com/XanderVaz/Salys/releases)

\</div>

## Roadmap

Salys continues to evolve. Planned improvements may include:

- [ ] Additional interface customization.
- [ ] More browser productivity features.
- [ ] Improved extension compatibility.
- [ ] Further performance optimizations.
- [ ] Additional synchronization improvements.

## Issues & Feedback

Found a bug or have an idea to improve Salys?

Your feedback helps make Salys better.

[**Open an Issue on GitHub**](https://github.com/XanderVaz/Salys/issues)

Please include:

- Salys version.
- Windows version.
- A description of the issue.
- Steps to reproduce it, if possible.
- Screenshots when relevant.

## License & Notices

Please review the repository's `LICENSE` file for the applicable license terms and third-party notices.

Salys uses third-party technologies, including Rust and Microsoft WebView2, which remain subject to their respective licenses and terms.

---

\<div align="center">

### Salys

**Browse freely. Keep it simple.**

[Download Latest Version](https://github.com/XanderVaz/Salys/releases/latest) · [GitHub Issues](https://github.com/XanderVaz/Salys/issues)

Made with care for Windows.

\</div>

