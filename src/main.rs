mod sport_client;
mod obsavoid_client;
mod vui_client;

use sport_client::motor_crc::get_crc;
use sport_client::client::SportClient;
use obsavoid_client::client::ObsAvoidClient;
use vui_client::client::VuiClient;

fn main() {
    println!("go2 demo in Rust");
}
