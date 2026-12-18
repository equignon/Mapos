[![CI](https://github.com/equignon/Mapos/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/equignon/Mapos/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/equignon/Mapos)](https://github.com/equignon/Mapos/releases/latest)

# Mapos

Mapos is a small application to display data processed with Thermo Scientific Maps Software. 
Its main goal is to allow rotating/flipping a map with lamella sites to identify sites while collecting data on a Krios.

## Usage

Run the application by either double-clicking on it or from your terminal. You can then load
a Maps project (you must select the folder that contains the file 'MapsProject.xml').

After stitching the map, you can use the combo box to select the displayed grid. You can then 
rotate/flip the grid to match your Krios map.

If your lamellae were positioned on a map with a 180° scan rotation, you might want to use
the "Flip lamellae" button to make them match the map.

Currently, you need to have one layer per grid.

It is available for Linux, Windows and macOS but only Linux and Windows can be tested so macOS support will be limited.

## Installation
### a. Precompiled binaries

Precompiled binaries for Linux, Windows and macOS are available in the [Releases tab](https://github.com/equignon/Mapos/releases)

### b. Build Mapos
Requirements:
* Rust >= 1.85
* Vulkan/Metal/DX12 support for [wgpu](https://docs.rs/wgpu/latest/wgpu/)
* Linux: libdbus and a desktop portal backend (GTK/XDG) for [rfd](https://docs.rs/rfd/latest/rfd/)

*Note: except for Rust you should already have everything installed and available on your computer*

Install Rust ([Rust getting started](https://rust-lang.org/learn/get-started/)) if needed

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Clone this repository:
```bash
git clone https://github.com/equignon/Mapos.git
```

Enter the directory:

```bash
cd Mapos
```

Build the program:

```bash
cargo build --release
```

The compiled binary will be in target/release

## License

This project is licensed under the [MIT License](LICENSE) - See the license file for details.