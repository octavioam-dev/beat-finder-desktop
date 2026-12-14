#[macro_export]
macro_rules! path_bytes {
    ($path:literal) => {include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"),$path))};
}

#[macro_export]
macro_rules! asset {
    ($path:literal) => {include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/assets", $path))};
}