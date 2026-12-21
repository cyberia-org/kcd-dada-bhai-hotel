# ☕ KCD (Dada Bhai Hotel) — Pure Rust + WebAssembly

All-screen responsive (`320px`–`2560px`) landing page for **KCD (Dada Bhai Hotel)** (`Cafe`), built with pure Rust + WebAssembly (`wasm-bindgen`).

- **Live Site**: https://cyberia-org.github.io/kcd-dada-bhai-hotel/
- **Verified Location**: `H8FM+R4J, B-Zone, Durgapur, West Bengal 713205`
- **Google Maps**: https://maps.app.goo.gl/c7StPG5t5AVcjE7x7
- **COCOMO II.2000 Report**: [docs/COCOMO-2000-REPORT.md](docs/COCOMO-2000-REPORT.md) | [Web Report](https://cyberia-org.github.io/kcd-dada-bhai-hotel/cocomo.html)

## Workspace

- `crates/kcd-core` — Pure Rust listing metadata, cafe/hotel menu guide filtering, visit/order checklist logic, and viewport tier detection (`xs`, `mobile`, `tablet`, `desktop`, `ultrawide`).
- `crates/kcd-wasm` — `wasm-bindgen` exports consumed by `web/app.js`.
- `web/` — Responsive storefront UI with self-hosted multi-resolution Street View storefront JPEGs (`480w`, `960w`, `1280w`).
