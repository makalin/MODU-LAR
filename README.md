# MODU-LAR

**Latent Architecture & Spatial Synthesis Engine**

`MODU-LAR` is a high-performance utility designed to bridge curated aesthetic inspiration with AI-driven architectural visualization. By mapping Pinterest mood boards into latent space, it generates hyper-realistic interior designs specifically optimized for modular living—from minimalist bedrooms to high-efficiency caravan interiors.

---

## 📐 Overview

Unlike generic image generators, `MODU-LAR` treats interior design as a set of constraints. It extracts color palettes, material textures, and lighting data from your Pinterest boards and injects them into specialized architectural diffusion pipelines.

### Supported Modules

* **CORE-K:** Professional kitchen ergonomics and industrial surfaces.
* **CORE-L:** Living room social layouts and ambient lighting.
* **CORE-B:** Rest-optimized bedroom environments.
* **CORE-V (Vagabond):** Extreme small-space architecture for caravans/vans.

---

## 🛠 Tech Stack

* **Core:** Rust (for high-speed metadata processing and orchestration).
* **Scraper:** Playwright-based Pinterest crawler.
* **Synthesis:** Integration with Stable Diffusion XL / ComfyUI API.
* **Interface:** Minimalist TUI (Terminal User Interface).

---

## 🚀 Installation

```bash
# Clone the repository
git clone https://github.com/makalin/MODU-LAR.git

# Build the binary
cd MODU-LAR
cargo build --release

```

## 🕹 Usage

Run the engine by pointing it to a Pinterest board and selecting a module:

```bash
./modu-lar --module vagabond --source "https://pinterest.com/user/minimal-caravan" --render high-res

```

### CLI Flags

* `--module`: Select room type (`kitchen`, `living`, `bedroom`, `vagabond`).
* `--source`: URL of the Pinterest board.
* `--output`: Directory for the generated `.png` and metadata logs.
* `--tui`: Launch the interactive terminal dashboard.

---

## 🎨 Design Philosophy

`MODU-LAR` follows the **Zero-Clutter Principle**:

1. **Extract:** Isolate the "vibe" (colors, materials).
2. **Define:** Apply structural constraints (e.g., caravan dimensions).
3. **Synthesize:** Generate the vision.

---

## 🏗 Roadmap

* [ ] Implement Rust-based Pinterest API wrapper.
* [ ] Add support for "Material Swatches" (extracting specific HEX codes from images).
* [ ] Integration with Local LLMs for "Architectural Reasoning" (explaining why a layout works).
* [ ] Export to 3D Gaussian Splatting (via LENS3D integration).

---

## 🛡 License

MIT. Created by [Mehmet T. AKALIN](https://dv.com.tr/makalin/).
