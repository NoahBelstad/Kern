# Kern

Kern is a simple, early-stage game engine written in Rust.

It is designed to be easy to learn while remaining powerful for developers. Kern aims to keep its foundation clear and approachable, without sacrificing the flexibility needed to build real projects and grow into a capable engine.

This project is under active early development, so expect the basics to evolve.

## Getting Started

Install Rust and Cargo, then clone the repository:

```bash
git clone https://github.com/NoahBelstad/Kern.git
cd Kern
```

Run the editor:

```bash
cargo run --package kern_editor
```

## Development

Kern uses a Cargo workspace.

```bash
cargo check --all-targets
cargo test
```

The workspace is organized around the engine components used by the editor:

- `kern_editor` - the editor application
- `kern_renderer` - rendering support
- `kern_ui` - editor interface
- `kern_window` - window and graphics setup

## License

Licensed under the [MIT License](LICENSE).

This README was partially written with AI assistance, and the information has been verified by a human.
