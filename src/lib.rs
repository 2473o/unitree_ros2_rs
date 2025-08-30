//! Unitree SDK2 Rust Library
//!
//! This library provides Rust bindings for Unitree robot SDK2,
//! including sport control, obstacle avoidance, and VUI clients.

pub mod sport_client;
pub mod obsavoid_client;
pub mod vui_client;

// Re-export commonly used types and functions
pub use sport_client::{
    motor_crc::get_crc,
    client::SportClient,
    state_machine::SportState,
};
pub use obsavoid_client::client::ObsAvoidClient;
pub use vui_client::client::VuiClient;

/// Initialize the Unitree SDK2 library
/// 
/// This function can be used to perform any necessary initialization
/// when the library is first loaded.
pub fn init() {
    println!("Unitree SDK2 Rust library initialized");
}

/// Get library version information
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_version() {
        assert!(!version().is_empty());
    }

    #[test]
    fn test_init() {
        init(); // Should not panic
    }
}