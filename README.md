# GeoTiff Library

A simple Rust library for reading, processing, and writing GeoTiff files, powered by GDAL.

## Features

- **Read**: Load GeoTiff files into `ndarray::Array3<f64>`.
- **Process**: Perform calculations in high-precision `f64`.
- **Write**: Save data back to GeoTiff, automatically restoring the **original data type** (e.g., `Byte`, `UInt16`) while handling `NoData` transparency correctly.
- **Reproject**: Coordinate transformation support.
- **Crop**: Crop by pixels or vector capabilities logic.

## Installation

Add this to your `Cargo.toml`:

```toml
[dependencies]
geotiff = { path = "." } # For local usage
```

## Usage

```rust
use geotiff::GeoTiff;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Read
    let tif = GeoTiff::read("input.tif")?;

    // 2. Reproject to UTM (EPSG:32604)
    let reprojected = tif.reproject(32604)?;

    // 3. Write
    // If input was Byte type, output will also be Byte type.
    // Invalid areas (NoData) will be transparent.
    reprojected.write("output.tif")?;
    
    Ok(())
}
```

## Running Examples

```bash
# Example 1: Reprojection
cargo run --example reproject

# Example 2: Vector Cropping (KML/SHP)
# Make sure you have ./data/Hawaiin.tif and ./data/hilo.kml
cargo run --example vector_crop

# Example 3: Simple Cropping (Row/Col)
cargo run --example simple_crop

# Example 4: Basic Read/Write
cargo run --example basic_io
```
