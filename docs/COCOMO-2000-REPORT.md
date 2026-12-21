# COCOMO II.2000 & COCOMO 81 Engineering Report — KCD (Dada Bhai Hotel) (`cyberia-org/kcd-dada-bhai-hotel`)

- **Repository**: `https://github.com/cyberia-org/kcd-dada-bhai-hotel`
- **Live Site**: `https://cyberia-org.github.io/kcd-dada-bhai-hotel/`
- **Stack**: Pure Rust + WebAssembly (`wasm-bindgen`), Responsive HTML5/CSS3, Self-Hosted Multi-Resolution Street View Storefront Photography
- **Cost Rate**: `$11,250 / Person-Month` (`85 INR = 1 USD`, `152 Hours / PM`)

## Executive Summary

| Executive Metric | Code & Configs Only (`831 SLOC`) | All Tracked Text (`862 SLOC`) |
| :--- | ---: | ---: |
| **Codebase Size** | **831 SLOC** (10 files) | **862 SLOC** (13 files) |
| **COCOMO II.2000 — Nominal** | `2.40 PM` · `4.85 mo` · **$26,983** (`22,93,528 INR`) | `2.50 PM` · `4.91 mo` · **$28,092** (`23,87,790 INR`) |
| **COCOMO II.2000 — Classical Calibrated** | `1.13 PM` · `3.82 mo` · **$12,744** (`10,83,233 INR`) | `1.18 PM` · `3.87 mo` · **$13,268** (`11,27,753 INR`) |
| **COCOMO II.2000 — AI-Tools Calibrated** | `0.51 PM` · `2.96 mo` · **$5,731** (`4,87,145 INR`) | `0.53 PM` · `3.00 mo` · **$5,967** (`5,07,167 INR`) |

## 1. Source Lines of Code (SLOC) Breakdown

| Component / Language | Files | SLOC |
| :--- | ---: | ---: |
| Web Frontend (`web/index.html`, `web/styles.css`, `web/app.js`) | 3 | **533** |
| Rust (`crates/kcd-core`, `crates/kcd-wasm`) | 2 | **220** |
| Manifests & CI/CD (`Cargo.toml`, `crates/*/Cargo.toml`, `.github/workflows/*`) | 5 | **78** |
| Markdown & Metadata (`README.md`, `.gitignore`, `LICENSE`) | 3 | **31** |
| **Code, Configs & Build Subtotal** | **10** | **831** |
| **All Tracked Text Total** | **13** | **862** |

## 2. COCOMO II.2000 & COCOMO 81 Estimates — Code & Configs (`K = 0.831 KSLOC`)

| Model | KSLOC | Effort (PM) | Hours (`@152h`) | Schedule (mo) | Team | Cost (USD) | Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 0.831 | 1.98 | 300.4 | 3.24 | 0.61 | **$22,230** | **18,89,573** |
| Basic COCOMO 81 — Semi-Detached | 0.831 | 2.44 | 370.6 | 3.42 | 0.71 | **$27,430** | **23,31,556** |
| COCOMO II.2000 — Nominal | 0.831 | 2.40 | 364.6 | 4.85 | 0.49 | **$26,983** | **22,93,528** |
| COCOMO II.2000 — Classical Calibrated | 0.831 | 1.13 | 172.2 | 3.82 | 0.30 | **$12,744** | **10,83,233** |
| **COCOMO II.2000 — AI-Tools Calibrated** | **0.831** | **0.51** | **77.4** | **2.96** | **0.17** | **$5,731** | **4,87,145** |

## 3. COCOMO II.2000 & COCOMO 81 Estimates — All Tracked Text (`K = 0.862 KSLOC`)

| Model | KSLOC | Effort (PM) | Hours (`@152h`) | Schedule (mo) | Team | Cost (USD) | Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 0.862 | 2.05 | 312.1 | 3.29 | 0.62 | **$23,102** | **19,63,656** |
| Basic COCOMO 81 — Semi-Detached | 0.862 | 2.54 | 386.1 | 3.46 | 0.73 | **$28,579** | **24,29,186** |
| COCOMO II.2000 — Nominal | 0.862 | 2.50 | 379.5 | 4.91 | 0.51 | **$28,092** | **23,87,790** |
| COCOMO II.2000 — Classical Calibrated | 0.862 | 1.18 | 179.3 | 3.87 | 0.30 | **$13,268** | **11,27,753** |
| **COCOMO II.2000 — AI-Tools Calibrated** | **0.862** | **0.53** | **80.6** | **3.00** | **0.18** | **$5,967** | **5,07,167** |
