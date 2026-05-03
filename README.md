# MODU-LAR

**Latent Architecture & Spatial Synthesis Engine**

`MODU-LAR` is a Rust CLI for turning inspiration-board URLs into deterministic modular interior concepts. It extracts a synthetic palette and design brief from the source, applies room-specific spatial constraints, and writes rendered previews plus prompt, report, and metadata artifacts.

## Overview

Unlike a generic image command, `MODU-LAR` treats each room type as a constrained architectural system:

- `CORE-K`: Kitchen ergonomics and durable work surfaces
- `CORE-L`: Living-room social geometry and ambient lighting
- `CORE-B`: Rest-focused bedroom composition
- `CORE-V`: Compact caravan and van interior planning

The current implementation is intentionally self-contained:

- Rust core with no external crate dependencies
- Deterministic source hashing for repeatable outputs
- Real PNG generation
- Interactive TUI prompts
- Analysis, prompt-export, module-catalog, and batch tools
- Metadata, report, and prompt artifact export

## Project Layout

```text
MODU-LAR/
|-- Cargo.toml
|-- README.md
|-- LICENSE
|-- .gitignore
|-- src/
|   `-- main.rs
`-- examples/
    |-- example-boards.md
    |-- sample-run.ps1
    `-- sample-run.sh
```

## Installation

```bash
git clone https://github.com/makalin/MODU-LAR.git
cd MODU-LAR
cargo build --release
```

The compiled binary will be available at:

```bash
target/release/modu-lar
```

## Usage

Basic render:

```bash
cargo run -- --command render --module vagabond --source "https://pinterest.com/user/minimal-caravan" --render high-res --density compact --mood warm --output output
```

Interactive mode:

```bash
cargo run -- --tui
```

### CLI Flags

- `--command`: `render`, `analyze`, `prompt`, `batch`, or `modules`
- `--module`: `kitchen`, `living`, `bedroom`, or `vagabond`
- `--source`: Inspiration board URL
- `--output`: Output directory for generated files. Defaults to `./output`
- `--render`: `draft`, `standard`, or `high-res`
- `--density`: `compact`, `balanced`, or `airy`
- `--mood`: `calm`, `warm`, `editorial`, or `futuristic`
- `--seed`: Explicit deterministic seed override
- `--all-modules`: In batch mode, render all room modules
- `--tui`: Launch interactive prompts before rendering
- `--help`: Print usage

## Output Artifacts

The `render` command writes four files:

- `*.png`: Generated interior concept preview
- `*.json`: Metadata with palette, seed, module, and artifact paths
- `*.prompt.txt`: Prompt summary suitable for a future diffusion backend
- `*.report.txt`: Human-readable design report

## Extra Tools

Analyze a board without rendering:

```bash
cargo run -- --command analyze --module bedroom --source "https://pinterest.com/user/oak-and-linen-bedroom" --density airy --mood calm
```

Export only the prompt:

```bash
cargo run -- --command prompt --module living --source "https://pinterest.com/user/editorial-living-room" --mood editorial --output output
```

Batch every module from one source:

```bash
cargo run -- --command batch --source "https://pinterest.com/user/minimal-caravan" --all-modules --render draft --output output
```

Inspect built-in modules:

```bash
cargo run -- --command modules
```

## Design Philosophy

`MODU-LAR` follows the **Zero-Clutter Principle**:

1. Extract the vibe from the source URL into a stable palette.
2. Apply structural constraints based on the target module.
3. Synthesize a coherent architectural preview and its metadata.

## Roadmap

- Add a real Pinterest ingestion layer
- Export richer material swatches and texture tags
- Forward prompts to ComfyUI or SDXL backends
- Add optional architectural reasoning reports

## License

MIT. Created by [Mehmet T. AKALIN](https://dv.com.tr/makalin/).
