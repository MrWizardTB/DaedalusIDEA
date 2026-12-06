# Debug adapters and the startup/RAM budget (Step 4)

Status: **findings and plan**, 2026-12-06, measured on `v4.3.1` (Linux, X11, Intel i915
GPU, Mesa 25.2.8, 4 cores, 7.5 GB RAM). Not legal advice: the licence notes are an
engineering reading to confirm before shipping.

## 1. Debug adapters

### Licences and how each one ships

| Adapter | Licence (source) | Ships as | Integrity | Runs as |
|---|---|---|---|---|
| `java-debug` 0.53.x (Microsoft) | **EPL-1.0** (`LICENSE.txt`; GitHub's API reports `NOASSERTION`). The brief's "EPL-2.0" is jdtls's licence, not java-debug's. | `com.microsoft.java:com.microsoft.java.debug.plugin` jar on Maven Central (0.53.1, 2.9 MB). The GitHub release has no assets. | Maven Central has **SHA-1 only** (no `.sha256`): Daedalus pins the SHA-256 per version in its source | An OSGi bundle loaded *into* Eclipse JDT LS (`jdtls`, EPL-2.0), which Daedalus already supports as an opt-in, user-installed server; jdtls returns a DAP port |
| `js-debug` 1.140.1 (Microsoft) | **MIT** (GitHub licence API) | `js-debug-dap-v1.140.1.tar.gz` release asset, 1.2 MB | GitHub publishes a SHA-256 digest per asset (`sha256:c72fab31…`) | `node js-debug/src/dapDebugServer.js <port> 127.0.0.1` (needs Node, which Daedalus can already install) |

Compatibility with Daedalus (`MIT OR Apache-2.0`):

- Neither is linked into a Daedalus binary: both run as separate processes and speak
  DAP over a socket. Daedalus's own licence is unaffected; `cargo-deny` is
  unaffected (not Cargo dependencies).
- **Downloaded on the user's click from the upstream source** (as the toolchain
  installer already does), Daedalus does not redistribute either one. That avoids
  EPL-1.0's distribution duties (licence text + offer of source for the EPL
  module) entirely.
- If either is ever *bundled* in an installer: ship `LICENSE.txt` +
  `ThirdPartyNotices.txt` for java-debug with a source pointer (EPL-1.0 §3), and the
  MIT notice for js-debug. Modifying java-debug would require publishing those
  modifications under the EPL; using it unmodified does not.

### Managed on demand (HUB Doctor + the IDE)

Today: HUB Doctor (`DaedalusHUB/src/doctor.rs`) only *probes* tools; the IDE's
`services::toolchains` *installs* toolchains into a vault after an explicit click,
verifying each archive's SHA-256 first. Debug adapters reuse that installer:

1. **Pinned manifest in source** (`services::adapters`): name, version, URL, SHA-256,
   licence id, size, editions that use it (`java-debug`: java, mobile; `js-debug`:
   web, lite, php, data). Updating an adapter = changing a pin in a Daedalus release,
   never a silent download.
2. **Shared vault** `<data>/daedalus/adapters/<name>/<version>/`, shared by all
   editions (Java and Mobile share one java-debug), so it is installed once per machine.
3. **Install paths**: HUB Doctor gets a "Debug adapters" section (status, size,
   licence, Install / Remove) using the same code; and the IDE offers it at the
   moment it is needed: Debug on a Gradle/Maven/npm configuration that today reports
   "needs a JDWP / js-debug adapter" shows **Install Java debugger (2.9 MB, EPL-1.0)**
   instead.
4. **Zero cost when unused**: nothing is read or started at IDE launch. js-debug
   starts only when a debug session starts. For java-debug, the bundle path is added
   to jdtls's `initializationOptions.bundles` when jdtls starts *and* the adapter is
   installed; starting a Java debug session with jdtls running without it restarts
   jdtls once. Both costs are in child processes, outside Daedalus's RSS.
5. **Failure handling**: checksum mismatch → nothing unpacked, error shown with the
   expected and actual hash; no Node / no jdtls → the existing toolchain prompts.

## 2. Startup and idle-RAM profile

### Method

- `scripts/measure-startup` (updated): one throwaway `HOME` shared by the runs, so
  run 0 is a **cold** first launch (empty GPU shader cache) and runs 1..N are
  **warm**, as users start the IDE; reports wall time to window, CPU time all threads
  used by then (steadier on a busy machine), and RSS after 5 s idle. `--cold` gives
  the old fresh-HOME-per-run behaviour.
- The 4.3.0 baseline (≈ 210 ms, ≈ 140 MB) used a fresh HOME per run, so **every run
  was a cold start**.
- The machine was loaded during these runs (an unrelated process at ~60 % CPU, swap
  nearly full; load average 3–4.5): wall times are inflated and noisy; CPU times,
  phase splits and RSS are the reliable numbers.
- `perf` is unavailable (`perf_event_paranoid = 4`); phases come from `strace -ttt`,
  `/proc/<pid>/smaps`, per-thread `schedstat`, and temporary timing marks in a
  throwaway build (never committed).

### Where the time goes (warm, ms after `main`)

| Phase | Default renderer | Vulkan + present GPU's driver only | GL only |
|---|---|---|---|
| exec → `main` (dynamic linking) | ~20–40 (strace) | same | same |
| `run_native` → `App::new`: window + GPU init (eframe/wgpu) | **130–144** | **91–121** | 101–122 |
| `App::new` (config, theme + fonts, state) | < 1 | < 1 | < 1 |
| frame 0 UI build | 9–23 | 9–14 | 9–14 |
| frame 0 paint → frame 1 (first present) | **46–60** | 42–60 | 24–39 |
| frame 1 UI build (second full pass) | 13–18 | 13–42 | 23–39 |

At the moment the window maps, all CPU time is on the main thread; the font threads
start after it.

### What the idle RSS is (warm, default renderer, 137 MB)

| Component | Resident |
|---|---|
| `libLLVM.so.20.1` (pulled in by Mesa's software/gallium drivers) | 41.8 MB |
| `daedalus` binary | 26.2 MB |
| heap | 21.3 MB |
| other libraries/files | 13.1 MB |
| `libgallium` (Mesa GL) | 7.6 MB |
| Vulkan drivers for absent GPUs (nouveau, asahi, radeon, hasvk, lvp) | ~12.5 MB |
| Intel Vulkan driver | 4.6 MB |

Cause: eframe 0.37's default features enable only `wgpu`, and egui-wgpu's default
backends are `PRIMARY | GL` (`egui-wgpu/src/setup.rs:245`). wgpu therefore creates a
Vulkan instance — the loader opens **every** installed ICD — *and* a GL instance.

### Measured experiments (warm, 3 runs each)

| Variant | Idle RSS | CPU to window |
|---|---|---|
| default (`PRIMARY \| GL`, all ICDs) | 133–139 MB | 175–200 ms |
| `WGPU_BACKEND=vulkan` | 124–127 MB | — |
| Vulkan, software `lvp` driver disabled only | 119–123 MB | — |
| Vulkan + `VK_LOADER_DRIVERS_SELECT=intel_icd.json` | **63–65 MB** | 125–163 ms |
| same, but GL backend kept | 118–121 MB | — |
| `WGPU_BACKEND=gl` | 111 MB | 144–170 ms |
| Vulkan + driver select + fontconfig neutralised | 62–63 MB | no change |
| cold shader cache (first launch) vs warm | +8–10 MB | +100–150 ms wall |

### Ruled out (measured, not worth doing)

- **Icons**: 11 SVGs rasterised in the first frames, 0.9–1.1 ms in total.
- **Theme + bundled fonts + config + `AppState`**: under 1 ms together.
- **System font scan** (`system_fonts`: fontconfig, 302 file opens, on a background
  thread): ~1–2 MB, no change in CPU-to-window.
- **Vsync** on the first present: same 42–60 ms with `MESA_VK_WSI_PRESENT_MODE=immediate`.

## 3. Top 3 optimizations for 5.0-alpha

### 1. Load only the GPU driver that is present (measured: −70 MB, −20–40 ms)

**Done in 5.0.0-alpha.1** (`daedalus-app/src/gpu.rs`). Same binary, same machine,
`scripts/measure-startup`, 4 warm runs: idle RSS **64–67 MB** (was 131–132 MB with
`DAEDALUS_GPU=all`, the 4.3.1 behaviour), window in **99–119 ms** (was 131–143 ms;
CPU 76–87 ms vs 98–106 ms), cold first launch 272 ms vs 412 ms. The restart costs
less than it saves. A forced failure (`VK_DRIVER_FILES` pointing nowhere) falls
back to the default renderer and opens the window. Programs the IDE starts get the
user's environment (`lsp::RENDERER_ENV` removed; test `renderer_env.rs`).
Opt out: `DAEDALUS_GPU=all`.

The plan as written:

- Linux: wgpu backends `VULKAN` only (via `NativeOptions::wgpu_options`), with GL as
  the fallback when no Vulkan adapter is found.
- Before the instance exists, select the Vulkan driver of the GPU in use:
  `/sys/class/drm/card*/device/driver` → `i915`/`xe` → `intel_icd*`, `amdgpu`/`radeon`
  → `radeon_icd*`, `nouveau` → `nouveau_icd*`, `virtio_gpu` → `virtio_icd*`; none
  matched → no filter. Set via `VK_LOADER_DRIVERS_SELECT`. Because the workspace
  forbids `unsafe` and `std::env::set_var` is `unsafe` in Rust 2024, the app
  re-executes itself once with the variable set (`CommandExt::exec`, safe Rust,
  guarded by a marker variable so it happens once); a user-set
  `VK_LOADER_DRIVERS_SELECT`/`VK_ICD_FILENAMES` is respected.
- If adapter creation fails with the filter, retry without it, then GL.
- macOS (Metal) and Windows (DX12/Vulkan) need their own measurement before any change.
- Expected: idle RSS 136 → ~63 MB (the 120 MB target is met by this alone);
  GPU init 130–144 → 91–121 ms.

### 2. Cut the first-paint stall (measured cost: 42–60 ms + a 13–42 ms second UI pass)

Between building frame 0 and starting frame 1, eframe tessellates, creates
GPU resources, uploads textures and shows the (maximised) window; then the whole UI is
built a second time. Not vsync, not icons, not fonts (all measured).

- Add `puffin` (or `tracing` spans) behind a `startup-trace` feature to split this
  block; eframe/egui-wgpu already have puffin scopes.
- Prime suspects: the window is created at 1440×900 then maximised, so the surface
  is configured twice and the UI laid out at two sizes; and egui-wgpu creates its
  pipeline and the font atlas texture during the first paint. Fixes: create the
  window at the monitor's work-area size; prewarm renderer resources in `App::new`;
  skip the second full pass when the size did not change.
- Expected: −30–50 ms to the first complete frame (to verify with the spans).

### 3. Make the first launch after install or a driver update fast (+100–150 ms today)

The cold path is every user's first impression and recurs after each Mesa update.
Persist a wgpu `PipelineCache` (Vulkan `VkPipelineCache`) in the Daedalus cache folder
and pass it to egui-wgpu's pipelines, so a warm cache is not tied to the driver's own
shader cache; measure with `scripts/measure-startup` run 0 vs runs 1..N.
Expected: cold start within ~30 ms of warm.

### Projection

With 1 and 2, warm time to the first complete frame drops by roughly 50–90 ms from
today's ~180–250 ms (loaded machine). The < 150 ms target looks reachable on an idle
machine but is **not yet demonstrated**; RAM is comfortably under 120 MB after item 1.
The 5.0-alpha gate stays "no regression vs these numbers", measured in CI with
`scripts/measure-startup` on a fixed runner, plus a Windows/macOS baseline.
