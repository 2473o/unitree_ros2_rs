//! Lidar control demonstration
//!
//! This example shows how to control the Unitree lidar using DDS communication.
//! The lidar can be turned on/off by sending commands to the "rt/utlidar/switch" topic.

use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::sleep;
use std::time::Duration;
use unitree_ros2_rs::lidar_client::client::{LidarClient, LidarCommand};

static RUNNING: AtomicBool = AtomicBool::new(true);

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Unitree Lidar Control Demo");
    println!("This demo will control the lidar on/off state using DDS communication.");
    println!("Press Ctrl+C to exit.\n");

    // Set up Ctrl+C handler
    ctrlc::set_handler(move || {
        println!("\nReceived Ctrl+C, shutting down...");
        RUNNING.store(false, Ordering::SeqCst);
    })?;

    // Create lidar client
    let (lidar_client, _node) = LidarClient::new("lidar_control_demo", "")?;
    println!("Lidar client created successfully.");

    println!("\nStarting lidar control sequence...");
    
    let mut cycle_count = 0;
    while RUNNING.load(Ordering::SeqCst) {
        cycle_count += 1;
        println!("\n--- Cycle {} ---", cycle_count);
        
        // Turn on lidar
        println!("Turning ON lidar...");
        lidar_client.turn_on()?;
        sleep(Duration::from_secs(5));
        
        if !RUNNING.load(Ordering::SeqCst) {
            break;
        }
        
        // Turn off lidar
        println!("Turning OFF lidar...");
        lidar_client.turn_off()?;
        sleep(Duration::from_secs(3));
        
        if !RUNNING.load(Ordering::SeqCst) {
            break;
        }
        
        // Demonstrate direct command sending
        println!("Sending direct ON command...");
        lidar_client.send_command(LidarCommand::On)?;
        sleep(Duration::from_secs(2));
        
        if !RUNNING.load(Ordering::SeqCst) {
            break;
        }
        
        println!("Sending direct OFF command...");
        lidar_client.send_command(LidarCommand::Off)?;
        sleep(Duration::from_secs(2));
        
        // Limit to 3 cycles for demo purposes
        if cycle_count >= 3 {
            println!("\nDemo completed after {} cycles.", cycle_count);
            break;
        }
    }

    println!("\nLidar control demo finished.");
    Ok(())
}