# Kern

**Kern** is a simple yet powerfull, early-stage game engine written in Rust.

Designed to be easy to learn without sacrificing capability, Kern aims to provide a clear, approachable foundation that remains flexible enough to support real projects as the engine grows.

> **Status:** Kern is in active early development. APIs, architecture, and core workflows are subject to change as the foundation evolves.

## Getting Started

### Prerequisites

Ensure you have [Rust and Cargo](https://rustup.rs/) installed on your system.

### Running the Editor

1. Clone the repository:

   ```bash
   git clone https://github.com/NoahBelstad/Kern.git
   cd Kern
   ```

2. Run the editor:

   ```bash
   cargo run --package kern_editor
   ```

## Workspace Structure

Kern is organized as a Cargo workspace split into focused crates:

| Crate | Description |
| :--- | :--- |
| `kern_editor` | The main editor application. |
| `kern_renderer` | Rendering support and graphics pipeline. |
| `kern_ui` | User interface components for the editor. |
| `kern_window` | Window management and graphics context setup. |

## Development

To verify that all workspace targets compile and pass unit tests:

```bash
cargo check --all-targets
cargo test
```

## Contributing

Contributions are welcome! Because Kern is still in early development, please read our [Contributing Guide](CONTRIBUTING.md) before opening a pull request or proposing new features.

## License

This project is licensed under the [MIT License](LICENSE).

---

*Note: This README was prepared with AI assistance and has been reviewed and verified by a project maintainer.*