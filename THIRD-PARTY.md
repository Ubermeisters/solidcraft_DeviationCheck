# Third-party code

- `plugin-src/wit/plugin.wit` is SolidCraft's plugin interface, with one world added at the end. Copyright (c) 2026 SolidCraft contributors, used under the MIT License, whose terms are the same as in [LICENSE](LICENSE).
- The built plugin includes the Rust libraries `serde_json` and `wit-bindgen` and the small libraries they need. The exact versions are in `plugin-src/Cargo.lock`, and each library's license is on [crates.io](https://crates.io).
