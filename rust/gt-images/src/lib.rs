//! The README image renderer of scripts/images: SVG drawing byte for byte, stats read from
//! source, PNG through a headless browser.

#![forbid(unsafe_code)]

pub use gt_images_core::arch_parts;
pub use gt_images_core::arch_row1;
pub use gt_images_core::archcard;
pub use gt_images_core::architecture;
pub mod bench;
pub use gt_images_core::cli;
pub mod collate;
pub use gt_images_core::coverage;
pub use gt_images_core::ecos;
pub mod fsscan;
pub use gt_images_core::hero;
pub use gt_images_core::intl;
pub use gt_images_core::isodate;
pub use gt_images_core::jsv;
pub use gt_images_core::performance;
pub mod rasterize;
pub mod render;
pub use gt_images_core::shapes;
pub mod spawn;
pub mod stats;
pub use gt_images_core::theme;
pub use gt_images_core::verdict;
