//! Lidar client module for controlling Unitree lidar
//!
//! This module provides functionality to control the lidar start/stop state
//! through DDS communication.

pub mod client;

pub use client::LidarClient;