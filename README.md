<p align="center">
  <img src="docs/claude-snow.svg" width="172" alt="The orange Claude Code mascot leaning on a gold-edged snowflake">
</p>

<h1 align="center">Claude Snow</h1>

<p align="center">
  A light snowfall for your Windows desktop. Sweep through a drift and watch the roof collapse.
</p>

<p align="center">
  <a href="https://github.com/BaptisteT31/Claude-Snow/releases/latest/download/Claude-Snow.exe"><strong>Download Claude Snow for Windows x64</strong></a>
  · <a href="#performance">Performance</a> · <a href="#build-from-source">Build from source</a>
</p>

![Calm snowfall, a mouse stroke cutting under a snowdrift, the unsupported snow falling, and a storm](docs/demo.gif)

The preview uses the Rust simulation with a scripted cursor. It starts with a gentle snowfall, cuts through the base of a drift at **3.4 s**, then jumps to a full storm at **5.7 s**.

## Try it on your desktop

1. Save **Claude-Snow.exe** in a folder you want to keep. Launch the portable app and press **Win + D** to see the snow behind your icons.
2. Glide through falling flakes, then sweep quickly in the opposite direction. The air keeps moving briefly after you stop. Cut across the bottom of a snowdrift to see the unsupported layers fall.
3. Click the gold-edged snowflake in the notification area to start a storm, clear the ground, pause or quit. Storms also start at random while you work.

**Language** defaults to English. Choose **Language → Français** to switch immediately. Use **Langue → English** to switch back. Windows saves your choice for the next launch.

**Start with Windows** is optional. Disable it before moving the executable, then enable it again from the new location. When upgrading from Neige 1.0, disable its startup option if enabled and quit the old app before launching Claude Snow.

## Performance

**0.14% CPU in calm snow** and **0.55% CPU in a storm** in a two-monitor test. The portable Windows app uses Rust and Win32 directly, with no browser runtime. When a monitor is covered, its snowfall and drawing stop independently. With both desktops covered, the simulation sleeps between visibility checks.

| Two active monitors | App CPU | Windows compositor GPU¹ | Animation rate |
| :--- | ---: | ---: | ---: |
| Calm snowfall | 0.14% | 5.50% | 12.0 fps |
| Continuous mouse sweeps | 0.44% | 9.26% | 29.8 fps |
| Snowstorm | 0.55% | 8.77% | 29.9 fps |

¹ Windows exposed no GPU engine counter for the app. The GPU column measures the busiest engine used by Desktop Window Manager (DWM) across **all** windows. DWM averaged **3.56%** with the animation off. Other windows can change that figure, so the GPU cost of Claude Snow alone is unknown.

<details>
<summary>How the measurements were taken</summary>

The rendering benchmark used two active displays (1920 × 1200 and 1920 × 1080), with visibility checks bypassed for repeatability. CPU is the process share of total system capacity. Each row averages 7–8 Windows samples, roughly one second apart. Mouse motion was replayed on one display. Frame rates count animation updates. Results vary with hardware, display scaling and background activity.

A separate test covered each monitor in turn and then both. Once a screen was detected as covered, its simulation and draw counts dropped to zero. The app samples 45 desktop points per monitor about twice a second. A thin exposed strip between samples may go undetected.

</details>

## Build from source

Use Windows x64 with the Rust MSVC toolchain, Visual Studio C++ Build Tools and the Windows SDK. Run these commands in PowerShell from the project directory.

```powershell
.\build.cmd
.\Claude-Snow.exe
```

The build embeds the multi-resolution snowflake icon and the per-monitor DPI manifest. Run the simulation tests independently with:

```powershell
rustc --edition 2021 --test -O sim.rs -o snow-tests.exe
.\snow-tests.exe
```

| Command | Action |
| --- | --- |
| `.\Claude-Snow.exe --storm` | Start a storm in the running instance. |
| `.\Claude-Snow.exe --quit` | Close the running instance. |
| `.\Claude-Snow.exe --always` | Launch with visibility checks disabled for benchmarking. |

## Inspiration

<img src="docs/claude.svg" width="18" height="18" alt="Claude"> The snowfall on the **Claude Code** welcome screen inspired this independent desktop animation. Claude Snow is unaffiliated with Anthropic. [Claude logo via Simple Icons](https://simpleicons.org/?q=claude).
