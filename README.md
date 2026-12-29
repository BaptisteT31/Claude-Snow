<p align="center">
  <img src="docs/claude-snow.svg" width="182" alt="The orange Claude Code mascot wearing a blue knit hat in front of an icy snowflake">
</p>

<h1 align="center">Claude Snow</h1>

<p align="center">
  Interactive snowfall for your Windows desktop, inspired by Claude Code.<br>
  Stir up a gust with your cursor or carve a tunnel under a snowdrift.
</p>

<p align="center">
  <a href="https://github.com/BaptisteT31/Claude-Snow/releases/latest/download/Claude-Snow.exe"><img src="docs/download.svg" width="270" alt="Download Claude Snow for Windows x64"></a>
</p>

<p align="center">
  <a href="https://github.com/BaptisteT31/Claude-Snow/releases/latest">Release notes</a> ·
  <a href="#quick-start">Quick start</a> ·
  <a href="#performance">Performance</a> ·
  <a href="#build-from-source">Build from source</a>
</p>

![Calm snowfall, a mouse stroke cutting under a snowdrift, the unsupported snow falling, and a storm](docs/demo.gif)

<p align="center">
  <strong>Portable</strong> &nbsp;·&nbsp; 24 language options &nbsp;·&nbsp; Independent pause per monitor
</p>

## Quick start

1. **Launch** [`Claude-Snow.exe`](https://github.com/BaptisteT31/Claude-Snow/releases/latest/download/Claude-Snow.exe) and press **Win + D** to see snow falling behind your desktop icons.
2. **Sweep the mouse** across a drift. A fast sweep stirs up a wider wake that lingers after you stop. Cut through the base and the snow above it falls into the gap.
3. **Click the blue snowflake** near the clock to start a storm, clear the ground, pause or quit. Storms also arrive at random.

<details>
<summary><strong>Language, startup and upgrades</strong></summary>

**Language** defaults to English. Click the tray snowflake, open **Language** and pick a name. The menu switches immediately and remembers your choice. Each language keeps its native name, so you can always find **English** again.

| Language | Menu entry | Language | Menu entry |
| --- | --- | --- | --- |
| English | English | Ukrainian | Українська |
| French | Français | Polish | Polski |
| German | Deutsch | Dutch | Nederlands |
| Spanish | Español | Turkish | Türkçe |
| Italian | Italiano | Arabic | العربية |
| Portuguese (Brazil) | Português (Brasil) | Persian | فارسی |
| Portuguese (Portugal) | Português (Portugal) | Hindi | हिन्दी |
| Simplified Chinese | 简体中文 | Bengali | বাংলা |
| Traditional Chinese | 繁體中文 | Urdu | اردو |
| Japanese | 日本語 | Indonesian | Bahasa Indonesia |
| Korean | 한국어 | Vietnamese | Tiếng Việt |
| Russian | Русский | Thai | ไทย |

**Start with Windows** is optional. Disable it before moving the executable, then enable it again from the new location. When upgrading from Neige 1.0, disable its startup option if enabled and quit the old app before launching Claude Snow.

</details>

## Performance

| Two active monitors | App CPU | Animation rate |
| :--- | ---: | ---: |
| Calm snowfall | 0.14% | 12.0 fps |
| Continuous mouse sweeps | 0.44% | 29.8 fps |
| Snowstorm | 0.55% | 29.9 fps |

Average CPU usage in one two-monitor test. Results vary by hardware. Claude Snow uses Rust and Win32 directly. It stops simulating and drawing on each covered desktop and sleeps between visibility checks when all desktops are hidden.

## Build from source

Use Windows x64 with the Rust MSVC toolchain, Visual Studio C++ Build Tools and the Windows SDK. Run these commands in PowerShell from the project directory.

```powershell
.\build.cmd
.\Claude-Snow.exe
```

The build embeds the multi-resolution snowflake icon and the per-monitor DPI manifest. Run the simulation and language tests with:

```powershell
rustc --edition 2021 --test -O main.rs -o snow-tests.exe
.\snow-tests.exe
```

<details>
<summary>Command-line options</summary>

| Command | Action |
| --- | --- |
| `.\Claude-Snow.exe --storm` | Start a storm in the running instance. |
| `.\Claude-Snow.exe --quit` | Close the running instance. |
| `.\Claude-Snow.exe --always` | Launch with visibility checks disabled for benchmarking. |

</details>

## Inspiration

<img src="docs/claude.svg" width="18" height="18" alt="Claude"> The snowfall on the **Claude Code** welcome screen inspired this independent desktop animation. Claude Snow is unaffiliated with Anthropic. [Claude logo via Simple Icons](https://simpleicons.org/?q=claude).
