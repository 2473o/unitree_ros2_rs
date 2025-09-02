/**
 * This example demonstrates how to use ROS2 to control unitree go2 robot:
 * 1. First use low-level motor commands to perform stand_down motion
 * 2. Then use SportClient to enter Damp mode for passive control
 * 
 * Features:
 * - Safe low-level motor control with CRC validation
 * - Smooth stand_down motion using joint interpolation
 * - SportClient integration for high-level commands
 * - Graceful shutdown with Ctrl+C handling
 * - Thread-safe background ROS2 spinning
 * - Comprehensive error handling and logging
 **/

use r2r::{self, QosProfile};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use unitree_ros2_rs::utils::motor_crc::{get_crc, POS_STOP_F, VEL_STOP_F};
use unitree_ros2_rs::sport_client::client::SportClient;
use r2r::unitree_api::msg::Request;

static RUNNING: AtomicBool = AtomicBool::new(true);

pub struct Go2StandDownDampController {
    cmd_publisher: r2r::Publisher<r2r::unitree_go::msg::LowCmd>,
    sport_client: SportClient,
    low_cmd: r2r::unitree_go::msg::LowCmd,
    stand_up_joint_pos: [f64; 12],
    stand_down_joint_pos: [f64; 12],
    dt: f64,
    running_time: f64,
    phase: f64,
    _spinner: std::thread::JoinHandle<()>,
}

impl Go2StandDownDampController {
    pub fn new(node_name: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let ctx = r2r::Context::create()?;
        let mut node = r2r::Node::create(ctx, node_name, "")?;
        
        // Create publisher for /lowcmd topic
        let cmd_publisher = node.create_publisher::<r2r::unitree_go::msg::LowCmd>(
            "/lowcmd",
            QosProfile::default(),
        )?;
        
        println!("✓ Created ROS2 publisher for /lowcmd topic");
        
        // Create SportClient using a separate node
        let sport_ctx = r2r::Context::create()?;
        let sport_node = r2r::Node::create(sport_ctx, &format!("{}_sport", node_name), "")?;
        let sport_client = SportClient::from_node(sport_node)?;
        
        println!("✓ Created SportClient for high-level commands");
        
        // Start background spinner thread for ROS2 callbacks
        let spinner = std::thread::spawn(move || {
            println!("✓ Starting ROS2 background spinner thread");
            while RUNNING.load(Ordering::SeqCst) {
                node.spin_once(Duration::from_millis(10));
                std::thread::sleep(Duration::from_millis(1));
            }
            println!("ROS2 spinner thread shutting down");
        });
        
        let mut controller = Self {
            cmd_publisher,
            sport_client,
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
        
        controller.init_cmd();
        Ok(controller)
    }
    
    fn init_cmd(&mut self) {
        println!("Initializing motor commands with safe defaults");
        
        // Ensure we have the expected number of motor commands
        if self.low_cmd.motor_cmd.len() != 20 {
            eprintln!("Warning: Expected 20 motor commands, got {}", self.low_cmd.motor_cmd.len());
        }
        
        for i in 0..self.low_cmd.motor_cmd.len().min(20) {
            self.low_cmd.motor_cmd[i].mode = 0x01; // Set torque mode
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
        
        println!("✓ Motor command initialization complete");
    }
    
    fn perform_stand_down(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        println!("\n=== Phase 1: Low-Level Stand Down Motion ===");
        println!("Performing smooth stand down motion using joint interpolation...");
        
        let timer_duration = Duration::from_millis((self.dt * 1000.0) as u64);
        let mut next_time = Instant::now() + timer_duration;
        let stand_down_duration = 3.0; // 3 seconds for stand down motion
        
        self.running_time = 0.0;
        
        while RUNNING.load(Ordering::SeqCst) && self.running_time < stand_down_duration {
            let now = Instant::now();
            if now >= next_time {
                self.running_time += self.dt;
                
                // Calculate interpolation phase (0 to 1)
                self.phase = (self.running_time / stand_down_duration).min(1.0);
                
                // Smooth interpolation from stand_up to stand_down positions
                for i in 0..12 {
                    self.low_cmd.motor_cmd[i].q = (self.phase * self.stand_down_joint_pos[i] + 
                        (1.0 - self.phase) * self.stand_up_joint_pos[i]) as f32;
                    self.low_cmd.motor_cmd[i].dq = 0.0;
                    self.low_cmd.motor_cmd[i].kp = 50.0;
                    self.low_cmd.motor_cmd[i].kd = 3.5;
                    self.low_cmd.motor_cmd[i].tau = 0.0;
                }
                
                // Calculate CRC and publish
                if let Err(e) = get_crc(&mut self.low_cmd) {
                    eprintln!("Failed to calculate CRC: {}", e);
                    return Err(e.into());
                }
                
                match self.cmd_publisher.publish(&self.low_cmd) {
                    Ok(_) => {},
                    Err(e) => {
                        eprintln!("Failed to publish low command: {:?}", e);
                        return Err(format!("Publish error: {:?}", e).into());
                    }
                }
                
                next_time = now + timer_duration;
                
                // Print progress every 0.5 seconds
                if (self.running_time * 2.0) as i32 != ((self.running_time - self.dt) * 2.0) as i32 {
                    println!("Stand down progress: {:.1}s / {:.1}s (Phase: {:.3})", 
                        self.running_time, stand_down_duration, self.phase);
                }
            }
            
            std::thread::sleep(Duration::from_micros(100));
        }
        
        if !RUNNING.load(Ordering::SeqCst) {
            return Err("Operation interrupted by user".into());
        }
        
        println!("✓ Stand down motion completed successfully");
        Ok(())
    }
    
    fn enter_damp_mode(&self) -> Result<(), Box<dyn std::error::Error>> {
        println!("\n=== Phase 2: Entering Damp Mode ===");
        println!("Switching to SportClient for high-level control...");
        
        let mut req = Request::default();
        
        // First ensure robot is in a stable state
        println!("Step 1: Recovery Stand...");
        self.sport_client.RecoveryStand(&mut req);
        std::thread::sleep(Duration::from_secs(1));
        
        println!("Step 2: Balance Stand...");
        self.sport_client.BalanceStand(&mut req);
        std::thread::sleep(Duration::from_secs(1));
        
        // Enter Damp mode
        println!("Step 3: Activating Damp Mode...");
        self.sport_client.Damp(&mut req);
        
        println!("✓ Robot is now in Damp Mode!");
        println!("  - Motors are in passive/compliant state");
        println!("  - You can manually move the robot joints");
        println!("  - Robot will not actively maintain posture");
        
        Ok(())
    }
    
    fn monitor_damp_mode(&self) -> Result<(), Box<dyn std::error::Error>> {
        println!("\n=== Phase 3: Monitoring Damp Mode ===");
        println!("Monitoring damp mode status (Press Ctrl+C to exit)...");
        
        let mut req = Request::default();
        let mut status_counter = 0;
        let start_time = Instant::now();
        
        while RUNNING.load(Ordering::SeqCst) {
            let elapsed = start_time.elapsed().as_secs_f64();
            
            // Refresh Damp command every 5 seconds to ensure state persistence
            if status_counter % 500 == 0 {
                self.sport_client.Damp(&mut req);
                println!("[{:.1}s] Damp mode refreshed - Robot remains in passive state", elapsed);
            }
            
            status_counter += 1;
            std::thread::sleep(Duration::from_millis(10));
        }
        
        Ok(())
    }
    
    fn graceful_shutdown(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        println!("\n=== Graceful Shutdown ===");
        println!("Exiting damp mode and restoring robot control...");
        
        let mut req = Request::default();
        
        // Restore robot to balance stand
        self.sport_client.RecoveryStand(&mut req);
        std::thread::sleep(Duration::from_millis(500));
        
        self.sport_client.BalanceStand(&mut req);
        std::thread::sleep(Duration::from_millis(500));
        
        // Send safe stop commands via low-level control
        self.send_stop_commands()?;
        
        println!("✓ Robot control restored and safe stop commands sent");
        Ok(())
    }
    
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
        
        println!("✓ Safe stop commands completed");
        Ok(())
    }
    
    pub fn run(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        println!("Starting Go2 Stand Down + Damp Mode Demo...");
        
        // Phase 1: Low-level stand down motion
        self.perform_stand_down()?;
        
        // Phase 2: Enter damp mode using SportClient
        self.enter_damp_mode()?;
        
        // Phase 3: Monitor damp mode
        self.monitor_damp_mode()?;
        
        // Graceful shutdown
        self.graceful_shutdown()?;
        
        Ok(())
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Set up Ctrl+C handler
    ctrlc::set_handler(move || {
        println!("\nReceived Ctrl+C, initiating graceful shutdown...");
        RUNNING.store(false, Ordering::SeqCst);
    })?;
    
    println!("=== Go2 Stand Down + Damp Mode Demo ===");
    println!("This demo demonstrates combined low-level and high-level control:");
    println!("• Phase 1: Low-level stand down motion (3 seconds)");
    println!("• Phase 2: SportClient enters Damp mode");
    println!("• Phase 3: Monitor damp mode (manual control enabled)");
    println!("• Press Ctrl+C anytime for safe shutdown");
    println!();
    println!("⚠️  SAFETY WARNING: Ensure robot is in a safe position!");
    println!("Press Enter to start the demo...");
    
    let mut input = String::new();
    std::io::stdin().read_line(&mut input)?;
    
    println!("Initializing ROS2 nodes and controllers...");
    
    match Go2StandDownDampController::new("go2_stand_down_damp") {
        Ok(mut controller) => {
            println!("✓ Controller initialized successfully");
            
            match controller.run() {
                Ok(_) => println!("✓ Go2 Stand Down + Damp Mode demo completed successfully"),
                Err(e) => {
                    eprintln!("✗ Error during demo execution: {}", e);
                    eprintln!("Attempting emergency shutdown...");
                    let _ = controller.graceful_shutdown();
                    return Err(e);
                }
            }
        }
        Err(e) => {
            eprintln!("✗ Failed to initialize controller: {}", e);
            return Err(e);
        }
    }
    
    // Give some time for final messages to be sent
    std::thread::sleep(Duration::from_millis(100));
    println!("Demo finished. Goodbye!");
    Ok(())
}