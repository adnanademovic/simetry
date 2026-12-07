use simetry::le_mans_ultimate::Client;
use simetry::Moment;
use std::time::Duration;

#[tokio::main]
async fn main() {
    loop {
        println!("Starting connection to Le Mans Ultimate...");
        let mut client = Client::connect(Duration::from_secs(1)).await;
        println!("Connected!");
        while let Some(sim_state) = client.next_sim_state().await {
            let track = &sim_state.scoring.scoring_info.track_name;
            let Some(player) = sim_state.player_telemetry() else {
                println!("{track}: no player vehicle");
                continue;
            };
            let speed = f64::round(player.local_vel.length() * 3.6);
            let rpm = f64::round(player.engine_rpm);
            let gear = sim_state.vehicle_gear().unwrap_or_default();
            println!(
                "{track} | {}: {speed} km/h @ {rpm} RPM, gear {gear}, ABS active: {}",
                player.vehicle_model, player.abs_active
            );
        }
        println!("Connection finished!");
    }
}
