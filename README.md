# rstiff

A high-precision, type-preserving Rust library for GeoTiff I/O and processing, powered by GDAL.

## Features

- **High Precision**: Loads data into `ndarray::Array3<f64>` for accurate scientific computing.
- **Type-Preserving I/O**: Automatically restores the original data type (e.g., `Byte`, `UInt16`, `Float32`) when writing, ensuring output compatibility.
- **Smart NoData Handling**: 
    - Correctly identifies and handles `NoData` values.
    - Preserves transparency in output files.
    - Handles `NaN` values for floating-point data.
- **Reprojection**: robust coordinate transformation with automatic calculation of new bounds and pixel resolution.
- **Vector Cropping**: Crop rasters using vector files (Shapefile, KML, GeoJSON, etc.) with optional masking to zero-out pixels outside the polygons.
- **Efficient**: Uses optimized GDAL drivers with LZW compression and predictor settings.

## Prerequisites

`rstiff` relies on **GDAL** bindings. You must have GDAL installed on your system.

### macOS (Homebrew)
```bash
brew install gdal
```

### Ubuntu/Debian
```bash
sudo apt-get install libgdal-dev
```

## Installation

Add this to your `Cargo.toml`:

```toml
[dependencies]
rstiff = { git = "https://github.com/csuhqf/rstiff" }
# Or for local development:
# rstiff = { path = "." }
```

## Usage

### 1. Basic Read and Write

```rust
use rstiff::GeoTiff;
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Read a GeoTiff file
    let tif = GeoTiff::read("input.tif")?;

    println!("Dimensions: {:?}", tif.data.dim());
    println!("Projection: {}", tif.projection);

    // ... modify tif.data if needed ...

    // Write back to disk
    // Input data type is preserved (e.g. if input was u8, output is u8)
    tif.write("output.tif")?;

    Ok(())
}
```

### 2. Reprojection

Reproject a raster to a different EPSG code (e.g., to UTM). The library automatically calculates the new dimensions and geotransform.

```rust
fn reproject_example() -> Result<(), Box<dyn std::error::Error>> {
    let tif = GeoTiff::read("wgs84_data.tif")?;

    // Reproject to UTM Zone 50N (EPSG:32650)
    let reprojected = tif.reproject(32650)?;

    reprojected.write("utm_data.tif")?;
    Ok(())
}
```

### 3. Vector Cropping & Masking

Crop a raster using a vector file's extent. Optionally "mask" (set to NoData) the pixels outside the vector polygons.

```rust
fn crop_example() -> Result<(), Box<dyn std::error::Error>> {
    let tif = GeoTiff::read("large_scene.tif")?;
    
    // Crop by vector extent and apply mask (true)
    // Pixels outside the vector geometry will be set to NoData
    let cropped = tif.crop_by_vector("roi.kml", true)?;

    cropped.write("clipped.tif")?;
    Ok(())
}
```

## Examples

To run the provided examples:

```bash
# Basic I/O
cargo run --example basic_io

# Reprojection
cargo run --example reproject

# Vector Cropping
cargo run --example vector_crop
```

## License

MIT
