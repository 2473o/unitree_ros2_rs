//! Library usage demonstration
//!
//! This example shows how to use the unitree_sdk2_rs library
//! and its public API.

use unitree_ros2_rs::{
    init, version,
    SportClient, ObsAvoidClient, VuiClient, LidarClient,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Unitree SDK2 Rust Library Demo");
    println!("Library version: {}", version());
    
    // Initialize the library
    init();
    
    println!("\nAvailable clients:");
    println!("- SportClient: for robot motion control");
    println!("- ObsAvoidClient: for obstacle avoidance");
    println!("- VuiClient: for voice user interface");
    println!("- LidarClient: for lidar start/stop control");
    
    // Example of creating clients (commented out as they require ROS2 environment)
    /*
    let (sport_client, _node1) = SportClient::new("demo_sport", "")?;
    let (obs_client, _node2) = ObsAvoidClient::new("demo_obs", "")?;
    let (vui_client, _node3) = VuiClient::new("demo_vui", "")?;
    let (lidar_client, _node4) = LidarClient::new("demo_lidar", "")?;
    
    println!("\nAll clients created successfully!");
    */
    
    println!("\nLibrary demo completed.");
    Ok(())
}