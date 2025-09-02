use unitree_ros2_rs::LidarClient;
use std::{thread, time::Duration};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Continuous Lidar Control Demo");
    println!("Publishing commands every 3 seconds...");
    println!("Press Ctrl+C to stop");
    
    // Create lidar client
    let (lidar_client, _node) = LidarClient::new("lidar_continuous_demo", "")?;
    println!("✓ Lidar client created successfully\n");
    
    let mut counter = 0;
    loop {
        counter += 1;
        
        if counter % 2 == 1 {
            println!("[{}] Sending ON command...", counter);
            lidar_client.turn_on()?;
        } else {
            println!("[{}] Sending OFF command...", counter);
            lidar_client.turn_off()?;
        }
        
        println!("Command sent successfully. Waiting 3 seconds...\n");
        thread::sleep(Duration::from_secs(3));
    }
}