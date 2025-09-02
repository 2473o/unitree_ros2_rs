/**
 * This example demonstrates how to use ROS2 to send low-level motor commands of unitree go2 robot
 * Rust implementation based on the C++ version in go2_stand directory
 * 
 * Features:
 * - Safe low-level motor control with CRC validation
 * - Graceful shutdown with Ctrl+C handling
 * - Thread-safe background ROS2 spinning
 * - Smooth interpolation between stand up and stand down positions
 * - Comprehensive error handling and logging
 **/

use r2r::{self, QosProfile};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use unitree_ros2_rs::utils::motor_crc::{get_crc, POS_STOP_F, VEL_STOP_F};

// Joint indices (for reference, currently not used in this demo)
// const FR_0: usize = 0;  // Front Right Hip
// const FR_1: usize = 1;  // Front Right Thigh  
// const FR_2: usize = 2;  // Front Right Calf
// const FL_0: usize = 3;  // Front Left Hip
// const FL_1: usize = 4;  // Front Left Thigh
// const FL_2: usize = 5;  // Front Left Calf
// const RR_0: usize = 6;  // Rear Right Hip
// const RR_1: usize = 7;  // Rear Right Thigh
// const RR_2: usize = 8;  // Rear Right Calf
// const RL_0: usize = 9;  // Rear Left Hip
// const RL_1: usize = 10; // Rear Left Thigh
// const RL_2: usize = 11; // Rear Left Calf

static RUNNING: AtomicBool = AtomicBool::new(true);

pub struct LowLevelCmdSender {
    cmd_publisher: r2r::Publisher<r2r::unitree_go::msg::LowCmd>,
    low_cmd: r2r::unitree_go::msg::LowCmd,
    stand_up_joint_pos: [f64; 12],
    stand_down_joint_pos: [f64; 12],
    dt: f64,
    running_time: f64,
    phase: f64,
    _spinner: std::thread::JoinHandle<()>,
}

impl LowLevelCmdSender {
    pub fn new(node_name: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let ctx = r2r::Context::create()?;
        let mut node = r2r::Node::create(ctx, node_name, "")?;
        
        // Create publisher for /lowcmd topic
        let cmd_publisher = node.create_publisher::<r2r::unitree_go::msg::LowCmd>(
            "/lowcmd",
            QosProfile::default(),
        )?;
        
        println!("Created ROS2 publisher for /lowcmd topic");
        
        // Start background spinner thread for ROS2 callbacks
        let spinner = std::thread::spawn(move || {
            println!("Starting ROS2 background spinner thread");
            while RUNNING.load(Ordering::SeqCst) {
                node.spin_once(Duration::from_millis(10));
                std::thread::sleep(Duration::from_millis(1));
            }
            println!("ROS2 spinner thread shutting down");
        });
        
        let mut sender = Self {
            cmd_publisher,
            low_cmd: r2r::unitree_go::msg::LowCmd::default(),
            stand_up_joint_pos: [
                0.00571868, 0.608813, -1.21763, -0.00571868, 0.608813, -1.21763,
                0.00571868, 0.608813, -1.21763, -0.00571868, 0.608813, -1.21763
            ],
            stand_down_joint_pos: [
                0.0473455, 1.22187, -2.44375, -0.0473455, 1.22187, -2.44375,
                0.0473455, 1.22187, -2.44375, -0.0473455, 1.22187, -2.44375
            ],
            dt: 0.002,
            running_time: 0.0,
            phase: 0.0,
            _spinner: spinner,
        };
        
        sender.init_cmd();
        Ok(sender)
    }
    
    fn init_cmd(&mut self) {
        // Initialize motor commands with safe default values
        println!("Initializing motor commands with safe defaults");
        
        // Ensure we have the expected number of motor commands
        if self.low_cmd.motor_cmd.len() != 20 {
            eprintln!("Warning: Expected 20 motor commands, got {}", self.low_cmd.motor_cmd.len());
        }
        
        for i in 0..self.low_cmd.motor_cmd.len().min(20) {
            self.low_cmd.motor_cmd[i].mode = 0x01; // Set torque mode, 0x00 is passive mode
            self.low_cmd.motor_cmd[i].q = POS_STOP_F as f32;
            self.low_cmd.motor_cmd[i].kp = 0.0;
            self.low_cmd.motor_cmd[i].dq = VEL_STOP_F as f32;
            self.low_cmd.motor_cmd[i].kd = 0.0;
            self.low_cmd.motor_cmd[i].tau = 0.0;
        }
        
        // Initialize other command fields
        self.low_cmd.head = [0xFE, 0xEF].to_vec();
        self.low_cmd.level_flag = 0xFF; // Low level control
        self.low_cmd.frame_reserve = 0;
        
        println!("Motor command initialization complete");
    }
    
    fn timer_callback(&mut self) {
        self.running_time += self.dt;
        
        if self.running_time < 3.0 {
            // Stand up in first 3 seconds
            // Total time for standing up or standing down is about 1.2s
            self.phase = (self.running_time / 1.2).tanh();
            
            for i in 0..12 {
                self.low_cmd.motor_cmd[i].q = (self.phase * self.stand_up_joint_pos[i] + 
                    (1.0 - self.phase) * self.stand_down_joint_pos[i]) as f32;
                self.low_cmd.motor_cmd[i].dq = 0.0;
                self.low_cmd.motor_cmd[i].kp = (self.phase * 50.0 + (1.0 - self.phase) * 20.0) as f32;
                self.low_cmd.motor_cmd[i].kd = 3.5;
                self.low_cmd.motor_cmd[i].tau = 0.0;
            }
        } else {
            // Then stand down
            self.phase = ((self.running_time - 3.0) / 1.2).tanh();
            
            for i in 0..12 {
                self.low_cmd.motor_cmd[i].q = (self.phase * self.stand_down_joint_pos[i] + 
                    (1.0 - self.phase) * self.stand_up_joint_pos[i]) as f32;
                self.low_cmd.motor_cmd[i].dq = 0.0;
                self.low_cmd.motor_cmd[i].kp = 50.0;
                self.low_cmd.motor_cmd[i].kd = 3.5;
                self.low_cmd.motor_cmd[i].tau = 0.0;
            }
        }
        
        // Calculate CRC and publish
        if let Err(e) = get_crc(&mut self.low_cmd) {
            eprintln!("Failed to calculate CRC: {}", e);
            return;
        }
        
        match self.cmd_publisher.publish(&self.low_cmd) {
            Ok(_) => {},
            Err(e) => eprintln!("Failed to publish low command: {:?}", e),
        }
    }
    
    pub fn run(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let timer_duration = Duration::from_millis((self.dt * 1000.0) as u64);
        let mut next_time = Instant::now() + timer_duration;
        let mut last_status_time = 0.0;
        
        println!("Starting Go2 stand control...");
        println!("Control frequency: {:.1} Hz", 1.0 / self.dt);
        println!("Phase 1 (0-3s): Standing up");
        println!("Phase 2 (3s+): Standing down");
        println!("Press Ctrl+C to stop");
        
        while RUNNING.load(Ordering::SeqCst) {
            // Check if it's time for the next timer callback
            let now = Instant::now();
            if now >= next_time {
                self.timer_callback();
                next_time = now + timer_duration;
                
                // Print status every second (with better timing)
                if self.running_time - last_status_time >= 1.0 {
                    if self.running_time < 3.0 {
                        println!("Standing up... Time: {:.1}s, Phase: {:.3}", 
                            self.running_time, self.phase);
                    } else {
                        println!("Standing down... Time: {:.1}s, Phase: {:.3}", 
                            self.running_time, self.phase);
                    }
                    last_status_time = self.running_time;
                }
            }
            
            // Small sleep to prevent busy waiting
            std::thread::sleep(Duration::from_micros(100));
        }
        
        println!("Control loop stopped, sending safe stop commands...");
        self.send_stop_commands()?;
        
        Ok(())
    }
    
    /// Send safe stop commands to all motors before shutdown
    fn send_stop_commands(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        println!("Sending safe stop commands to all motors...");
        
        // Set all motors to passive mode with stop positions
        for i in 0..self.low_cmd.motor_cmd.len().min(20) {
            self.low_cmd.motor_cmd[i].mode = 0x00; // Passive mode
            self.low_cmd.motor_cmd[i].q = POS_STOP_F as f32;
            self.low_cmd.motor_cmd[i].dq = VEL_STOP_F as f32;
            self.low_cmd.motor_cmd[i].kp = 0.0;
            self.low_cmd.motor_cmd[i].kd = 0.0;
            self.low_cmd.motor_cmd[i].tau = 0.0;
        }
        
        // Send stop command multiple times for safety
        for i in 0..5 {
            if let Err(e) = get_crc(&mut self.low_cmd) {
                eprintln!("Failed to calculate CRC for stop command {}: {}", i + 1, e);
                continue;
            }
            
            match self.cmd_publisher.publish(&self.low_cmd) {
                Ok(_) => println!("Stop command {} sent successfully", i + 1),
                Err(e) => eprintln!("Failed to send stop command {}: {:?}", i + 1, e),
            }
            
            std::thread::sleep(Duration::from_millis(10));
        }
        
        println!("Safe stop commands completed");
        Ok(())
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Set up Ctrl+C handler
    ctrlc::set_handler(move || {
        println!("\nReceived Ctrl+C, initiating graceful shutdown...");
        RUNNING.store(false, Ordering::SeqCst);
    })?;
    
    println!("=== Go2 Stand Control Demo ===");
    println!("This demo demonstrates safe low-level motor control:");
    println!("• Phase 1 (0-3s): Robot will stand up smoothly");
    println!("• Phase 2 (3s+): Robot will stand down smoothly");
    println!("• Press Ctrl+C anytime for safe shutdown");
    println!("• All commands include CRC validation");
    println!();
    println!("⚠️  SAFETY WARNING: Ensure robot is in a safe position!");
    println!("Press Enter to start the demo...");
    
    let mut input = String::new();
    std::io::stdin().read_line(&mut input)?;
    
    println!("Initializing ROS2 node and motor control...");
    
    match LowLevelCmdSender::new("low_level_cmd_sender") {
        Ok(mut sender) => {
            println!("✓ ROS2 node initialized successfully");
            
            match sender.run() {
                Ok(_) => println!("✓ Go2 stand control demo completed successfully"),
                Err(e) => {
                    eprintln!("✗ Error during control execution: {}", e);
                    eprintln!("Attempting emergency stop...");
                    let _ = sender.send_stop_commands();
                    return Err(e);
                }
            }
        }
        Err(e) => {
            eprintln!("✗ Failed to initialize ROS2 node: {}", e);
            return Err(e);
        }
    }
    
    // Give some time for final messages to be sent
    std::thread::sleep(Duration::from_millis(100));
    println!("Demo finished. Goodbye!");
    Ok(())
}