# victory-altracing

Experimental **GTA VI (Xbox Series X profile)** compatibility fork focused on **real in-engine hardware ray-traced GI and reflections (`VICTORY_BVH_BUILDER=1`, no ambient stand-ins)** on 12 GB NVIDIA RTX GPUs.

Built on top of [trustno1-coder/VIctory-NVIDIA](https://github.com/trustno1-coder/VIctory-NVIDIA) (`foxhound` base) and [Marvisak/VIctory](https://github.com/Marvisak/VIctory).

> **Legal / Policy:** This repository contains **no** game files, executables, keys, assets, or links to leaked material. You must supply your own copy of the Xbox Series title (`v1.0.2.1`). Not affiliated with Rockstar Games, Take-Two Interactive, Microsoft, or NVIDIA. See [docs/asset-policy.md](docs/asset-policy.md).

---

## Visual Progress (Before & After on RTX 4070 SUPER 12 GB)

![Overall Baseline vs Native 1440p + Title RT](https://raw.githubusercontent.com/whoalin1/victory-altracing/media/altracing-compare-1-overall.png)

![Targeted Rendering Fixes: SafeSingleWave, Sync, Dynamic Slots & BVH Faults](https://raw.githubusercontent.com/whoalin1/victory-altracing/media/altracing-compare-2-fixes.png)

![Native 1440p vs DLSS Performance & Honest Open Caveats](https://raw.githubusercontent.com/whoalin1/victory-altracing/media/altracing-compare-3-modes-and-caveats.png)

---

## Status & Measured Benchmarks

Measured on one Windows 11 Pro PC: **AMD Ryzen 5 7600 (6C/12T), 32 GB RAM (~31.1 GiB usable), NVIDIA GeForce RTX 4070 SUPER 12 GB (driver 610.88)**, Xbox Series X profile (`--console series-x`), **Jason's House opening save** (200+ s world runs, off-screen diagnostic captures, native 2560x1440 render).

| Mode / Configuration | Render -> Output | Median Frame Time | FPS | Crashes / TDR / Device Lost |
|---|---|---|---|---|
| **Native Series X + Title RT** (`LATE_WAIT=2`, `BATCH=1`, `TEXTURE_GUARD=1`) | 2560x1440 -> 2560x1440 | `162–184 ms` | **`5.5–6.2 fps`** | `0` across 4 consecutive 200s runs (`ph-p1-lw2..c`, `ph-p2-guard`) |
| **DLSS Performance + Title RT** (no Frame Generation) | 1280x720 -> 2560x1440 | `115 ms` | **`8.7 fps`** | `0` (`ph-d1-perf`, 240s run) |
| **Native Series X + Title RT (Strict Sync)** (`LATE_WAIT=0`, `BATCH=1`) | 2560x1440 -> 2560x1440 | `320–338 ms` | `3.0–3.1 fps` | `0` (`ph-s7-b1`, `ph-s7-b7`) |

| Milestone | Status | Notes |
|---|---|---|
| Loads & boots | **Yes** | Intro & save loading reach gameplay cleanly |
| Menus & input | **Yes** | Controller / keyboard & F1 settings menu work |
| In-world (Series X) | **Yes** | Exterior + interior render with real RT bounce lighting (`VICTORY_BVH_BUILDER=1`, `VICTORY_AMBIENT=0`) |
| Playable | **Yes (low FPS)** | Walkable/interactive in Jason's House at `5.5–6.2 fps` native / `8.7 fps` DLSS Performance |
| Story verification | **Opening area** | Validated mainly on Jason's House; full-story progression unverified |

---

## Key Changes Beyond Upstream

### Rendering & Ray Tracing Correctness
* **`WidenMode::SafeSingleWave` Wave32 Lowering ([`8648fa1`](https://github.com/whoalin1/victory-altracing/commit/8648fa1))** — Replaces `AcyclicSingleWave` with natural-loop uniformity analysis for 64-lane compute shaders (`CS_GenerateShaderBinOffsets` overlapping shader bins dropped `269 -> 0`; `CS_IrradianceCache_IntegrateIrradianceSH` and all `93/93` GI kernels lower to exact Wave32 instead of approximate local waves). Cured the cold blue outdoor auto-white-balance cast with zero LUT hacks.
* **Wide Indirect Dispatches `> 65,535` Groups on NVIDIA ([`d7ae670`](https://github.com/whoalin1/victory-altracing/commit/d7ae670))** — Enables `2^20` x-group bounds on NVIDIA (`0x10de`) alongside AMD (`VICTORY_INDIRECT_WIDE`), fixing truncated 1440p `CS_FinalGather` tile dispatches (`67,440` groups) that left the bottom fifth of rooms unlit/smudged.
* **Capped 1M Heap Dynamic Slots ([`9c76a09`](https://github.com/whoalin1/victory-altracing/commit/9c76a09))** — Raises capped default dynamic descriptor slots from `2^18` to `458,752` (`7 << 16`, honoring `VICTORY_DYNAMIC_SLOTS`), eliminating `13–22%` refused descriptor tables and dropped draws that caused washed-out white/blue openings.
* **First-Ask BVH Fault Paging & Sub-4 GiB Stray Filter ([`61a4b88`](https://github.com/whoalin1/victory-altracing/commit/61a4b88), [`ea18b51`](https://github.com/whoalin1/victory-altracing/commit/ea18b51), [`aa404c6`](https://github.com/whoalin1/victory-altracing/commit/aa404c6))** — Filters `< 4 GiB` stray walker faults before tracking, raises `VICTORY_BVH_FAULTS_ALL` to `16,384`, and maps real faulted pages on first ask (`VICTORY_BVH_FAULTS_CONFIRM`), stabilizing dark-bedroom starts.
* **12 GB VRAM Reservation Safety ([`34eab3f`](https://github.com/whoalin1/victory-altracing/commit/34eab3f))** — Defaults `VICTORY_LOW_EARLY_MB=0` so early `3.2 GiB` arena reservations do not shift BVH/upload addresses on 12 GB cards, restoring bright interiors.
* **12 GB VRAM Texture & Pipeline Ordering ([`ebe91bb`](https://github.com/whoalin1/victory-altracing/commit/ebe91bb), [`6339dd8`](https://github.com/whoalin1/victory-altracing/commit/6339dd8))** — Ports `sley` `a4b912b` level-on-demand memory accounting (`~8.2–10.8 GB` vs `12.6 GB` OOM), uncaps texture staging catch-up so house drywall/wood upload properly, and queues `CS_RaytracingResolve` behind screen passes on `<= 50%` workers.
* **Opt-In Loose Compute Guard ([`78b08ed`](https://github.com/whoalin1/victory-altracing/commit/78b08ed))** — Gates device method `0x218` behind `VICTORY_LOOSE_COMPUTE=1` so the title falls back to `0x1f0` full-container pipelines (`765/766` translate) instead of a flat-grey frame.

### Speed & Upstream PR Integration
* **`FxHash`, AVX2 128B Texture Digest, L1 `DynamicBits`, `256 KiB` Tile Floor ([`ae9abbe`](https://github.com/whoalin1/victory-altracing/commit/ae9abbe))** + CPU/GPU pacing (`VICTORY_INDIRECT_BATCH=1`, `VICTORY_LATE_WAIT=2`, `VICTORY_TEXTURE_GUARD=1`), plus `VICTORY_WINDOW_OFFSCREEN=1` ([`5a4de32`](https://github.com/whoalin1/victory-altracing/commit/5a4de32)).
* Integrates & tests fixes/ports including Wave64 partial-group masking (`9f9eff4` / `#403`), SDWA `WORD_0` sign extension (`bd3205a` / `#745`), NVIDIA float `FMax`/`FMin` (`7656f3a` / `#635`), `#614` lock-free no-op refreshes, `#630` parallel mapped copies, `#686` stale readback re-registration, `#693` alias pinning, `#646` null CBV clear, `#656` sampler mips, `#709`, `#696`, `#703`, `#716`, and `#718`.

---

## Known Issues & Honest Blockers

1. **Low Frame Rate with Full RT (`~5.5–6.2 fps` Native / `~8.7 fps` DLSS Performance):** Software ray-walk emulation (`CS_ScreenProbes_TraceRays` ~34 ms/frame) + synchronous residency/copy-back keeps 1440p heavy on a 12 GB card.
2. **DLSS Frame Generation OOMs on 12 GB VRAM / 32 GB RAM Alongside RT:** Enabling 2x Frame Generation triggers `out of VRAM` in Streamline (`0 frames shown`) and starves cutscene textures (`Jason's shorts` turning black). Use native 1440p or DLSS Performance without FG (`-NoFrameGenReady`) on 12 GB GPUs.
3. **Remaining Indoor GI & Specular Streaks:** Living-room hardwood floors still show hard black-and-white reflection streaks at some angles, drywall/ceilings occasionally retain coarse noise patches, and rare runs hit intermittent sky-leak cutscene glare when indoor `Primary` probe `roomId` checks miss (`roomId = 0x0`).
4. **Cold Static-Sampler Cache Starts:** Pipelines using static samplers are not persisted in `host-pipelines.bin`; if the NVIDIA driver cache misses, the first ~2–4 minutes compile ~1,000+ pipelines live and stall draws.
5. **DLSS Artifact:** Enabling DLSS produces static dark blocks along the opening dock seawall (not seen at native 1440p; likely non-finite inputs retained in DLSS temporal history).

---

## Building & Running (From Source)

Prerequisites: Windows 10/11 (x64), AVX2 CPU, 32+ GB RAM, NVIDIA RTX GPU, [Rust](https://rustup.rs) (pinned in `rust-toolchain.toml`), Visual Studio C++ Build Tools, and your own Xbox Series dump (`game_scarlett_master.exe`).

```powershell
git clone https://github.com/whoalin1/victory-altracing
cd victory-altracing
cargo build --release --locked -p victory

# Series X native 1440p with RT GI (matches verified Ph-P2 config)
.\scripts\play-altracing.ps1 -Exe 'D:\Games\MyDump\game_scarlett_master.exe'
```

*(Optional DLSS Performance without Frame Generation: run `.\Get-NVIDIA-DLSS.cmd` once for Streamline DLLs and pass `-Dlss performance`.)*

---

## Credits & License

* **[trustno1-coder/VIctory-NVIDIA](https://github.com/trustno1-coder/VIctory-NVIDIA)** (upstream fork & `foxhound` integration)
* **[Marvisak/VIctory](https://github.com/Marvisak/VIctory)** (core loader, Xbox HLE, D3D12 backend, and RDNA2 -> DXIL recompiler)
* Community contributors & sibling forks whose fixes made this work possible: **fxceless**, **avatarmanz**, **sley (`Spaghetih/victory-sley-fork`)**, **DexNom**, **Belobug**, **ScarlettPort**, and upstream PR authors (`#58`, `#88`, `#328`, `#388`, `#403`, `#550`, `#614`, `#630`, `#631`, `#635`, `#638`, `#646`, `#656`, `#666`, `#686`, `#693`, `#696`, `#697`, `#700`, `#703`, `#709`, `#716`, `#718`, `#745`).

Licensed under **GPL-3.0-or-later** ([LICENSE](LICENSE); see [docs/asset-policy.md](docs/asset-policy.md)).
