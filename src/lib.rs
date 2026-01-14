pub mod error;
pub mod geotiff;

// Re-exports for easier access
pub use error::TiffError;
pub use geotiff::GeoTiff;
pub use geotiff::RasterInfo;
