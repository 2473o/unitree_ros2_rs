/**
 * Go2 Intelligent Stand Demo using SportClient
 * Subscribes to high_level_state and automatically adjusts robot posture:
 * - If standing: send StandDown command
 * - If squatting/sitting: send StandUp command  
 * - Other states: send BalanceStand command
 **/

use unitree_ros2_rs::SportClient;
use unitree_ros2_rs::sport_client::state_machine::SportState;
use r2r::{self, QosProfile};
use r2r::unitree_api::msg::Request;
use std::time::Duration;
use std::thread;
use std::sync::atomic::{AtomicBool, Ordering};
use futures::{executor::LocalPool, stream::StreamExt, task::LocalSpawnExt};

static RUNNING: AtomicBool = AtomicBool::new(true);

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Setup Ctrl+C handler
    ctrlc::set_handler(move || {
        println!("\nReceived Ctrl+C, shutting down...");
        RUNNING.store(false, Ordering::SeqCst);
    })?;

    println!("Starting Go2 Intelligent Stand Demo...");
    
    // Create ROS2 context and nodes
    let ctx = r2r::Context::create()?;
    let sport_node = r2r::Node::create(ctx.clone(), "go2_sport_client", "")?;
    let mut state_node = r2r::Node::create(ctx, "go2_state_listener", "")?;
    
    // Create SportClient from the sport node
    let sport_client = SportClient::from_node(sport_node)?;
    println!("✓ SportClient initialized");
    
    // Create subscriber for high level state
    let state_subscriber = state_node.subscribe::<r2r::unitree_go::msg::SportModeState>(
        "/sportmodestate",
        QosProfile::default(),
    )?;
    println!("✓ Subscribed to /sportmodestate");
    
    // Wait a moment for connections to establish
    thread::sleep(Duration::from_millis(1000));
    
    // Setup async task pool
    let mut pool = LocalPool::new();
    let spawner = pool.spawner();
    
    // Clone sport_client for async task
    let sport_client_clone = std::sync::Arc::new(sport_client);
    let sport_client_async = sport_client_clone.clone();
    
    // Handle state messages - execute only once
    spawner
        .spawn_local(async move {
            let mut state_sub = state_subscriber;
            if let Some(msg) = state_sub.next().await {
                handle_sport_state(&msg, &sport_client_async);
                // Set RUNNING to false after processing one message
                RUNNING.store(false, Ordering::SeqCst);
            }
        })
        .expect("Failed to spawn state handler task");
    
    println!("✓ Waiting for one robot state message...");
    
    // Main loop - will exit after processing one message
    while RUNNING.load(Ordering::SeqCst) {
        state_node.spin_once(Duration::from_millis(100));
        pool.run_until_stalled();
        thread::sleep(Duration::from_millis(10));
    }
    
    println!("Go2 Intelligent Stand Demo completed!");
    Ok(())
}

fn handle_sport_state(msg: &r2r::unitree_go::msg::SportModeState, sport_client: &SportClient) {
    // Parse current sport state from error code
    let current_state = SportState::from_error_code(msg.error_code as i32);
    
    match current_state {
        Some(state) => {
            println!("Current robot state: {:?} (error_code: {})", state, msg.error_code);
            
            let mut req = Request::default();
            
            match state {
                // If robot is in standing states, make it squat down
                SportState::BalanceStand | SportState::StandLock => {
                    println!("Robot is standing, sending StandDown command...");
                    sport_client.StandDown(&mut req);
                    send_command(&sport_client, &req, "StandDown");
                }
                
                // If robot is squatting or sitting, make it stand up
                SportState::Squat | SportState::Sit | SportState::Damping => {
                    println!("Robot is down, sending StandUp command...");
                    sport_client.StandUp(&mut req);
                    send_command(&sport_client, &req, "StandUp");
                }
                
                // For other states, use balance stand
                _ => {
                    println!("Robot in other state, sending BalanceStand command...");
                    sport_client.BalanceStand(&mut req);
                    send_command(&sport_client, &req, "BalanceStand");
                }
            }
        }
        None => {
            println!("Unknown sport state with error_code: {}", msg.mode);
        }
    }
}

fn send_command(sport_client: &SportClient, req: &Request, command_name: &str) {
    if let Some(response) = sport_client.Call(req, Duration::from_secs(3)) {
        println!("✓ {} command sent successfully!", command_name);
        println!("Response: {}", response);
    } else {
        println!("⚠ {} command failed or timeout occurred", command_name);
    }
    println!("---");
}