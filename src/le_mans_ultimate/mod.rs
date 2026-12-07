//! Support for Le Mans Ultimate.
//!
//! Uses the game's built-in shared memory interface (`LMU_Data`), so no third-party plugin is
//! required. Make sure "Enable Plugins" is turned on in the game's Settings -> Gameplay page.

mod client;
mod data;
mod shared_memory_data;

use crate::{Moment, Pedals, RacingFlags, Simetry};
pub use client::{Client, SHARED_MEMORY_NAME};
pub use data::{
    Events, Generic, Scoring, ScoringInfo, Telemetry, Vec3, VehicleScoring, VehicleTelemetry,
    WheelTelemetry,
};
use std::borrow::Cow;
use std::sync::Arc;
use uom::si::angular_velocity::revolution_per_minute;
use uom::si::f64::{AngularVelocity, Velocity};
use uom::si::velocity::meter_per_second;

#[derive(Clone, Debug)]
pub struct SimState {
    pub generic: Arc<Generic>,
    pub scoring: Arc<Scoring>,
    pub telemetry: Arc<Telemetry>,
}

impl SimState {
    /// Scoring data of the local player's vehicle.
    pub fn player_scoring(&self) -> Option<&VehicleScoring> {
        self.scoring.vehicles.iter().find(|v| v.is_player)
    }

    /// Telemetry data of the local player's vehicle.
    ///
    /// Telemetry and scoring arrays are not guaranteed to share the same order, so the vehicle
    /// is matched by slot ID, falling back to the game's player telemetry index.
    pub fn player_telemetry(&self) -> Option<&VehicleTelemetry> {
        if let Some(scoring) = self.player_scoring() {
            if let Some(telemetry) = self.telemetry.vehicles.iter().find(|v| v.id == scoring.id) {
                return Some(telemetry);
            }
        }
        if self.telemetry.player_has_vehicle {
            return self
                .telemetry
                .vehicles
                .get(self.telemetry.player_vehicle_idx as usize);
        }
        None
    }
}

#[async_trait::async_trait]
impl Simetry for Client {
    fn name(&self) -> &str {
        "LeMansUltimate"
    }

    async fn next_moment(&mut self) -> Option<Box<dyn Moment + Send + Sync + 'static>> {
        Some(Box::new(self.next_sim_state().await?))
    }
}

impl Moment for SimState {
    fn vehicle_gear(&self) -> Option<i8> {
        Some(self.player_telemetry()?.gear as i8)
    }

    fn vehicle_velocity(&self) -> Option<Velocity> {
        let speed_ms = self.player_telemetry()?.local_vel.length();
        Some(Velocity::new::<meter_per_second>(speed_ms))
    }

    fn vehicle_engine_rotation_speed(&self) -> Option<AngularVelocity> {
        Some(AngularVelocity::new::<revolution_per_minute>(
            self.player_telemetry()?.engine_rpm,
        ))
    }

    fn vehicle_max_engine_rotation_speed(&self) -> Option<AngularVelocity> {
        Some(AngularVelocity::new::<revolution_per_minute>(
            self.player_telemetry()?.engine_max_rpm,
        ))
    }

    fn is_pit_limiter_engaged(&self) -> Option<bool> {
        let telemetry = self.player_telemetry()?;
        Some(telemetry.speed_limiter_active || telemetry.speed_limiter != 0)
    }

    fn is_vehicle_in_pit_lane(&self) -> Option<bool> {
        Some(self.player_scoring()?.in_pits)
    }

    fn flags(&self) -> Option<RacingFlags> {
        let player_scoring = self.player_scoring()?;
        Some(RacingFlags {
            green: player_scoring.flag == 0,
            yellow: player_scoring.individual_phase == 10,
            blue: player_scoring.flag == 6,
            white: false,
            red: false,
            black: player_scoring.num_penalties > 0,
            checkered: player_scoring.finish_status == 1,
            meatball: false,
            black_and_white: false,
            start_ready: false,
            start_set: false,
            start_go: false,
        })
    }

    fn vehicle_model_id(&self) -> Option<Cow<'_, str>> {
        let model = &self.player_telemetry()?.vehicle_model;
        if model.is_empty() {
            None
        } else {
            Some(model.as_str().into())
        }
    }

    fn vehicle_unique_id(&self) -> Option<Cow<'_, str>> {
        let player_scoring = self.player_scoring()?;
        if !player_scoring.veh_filename.is_empty() {
            return Some(player_scoring.veh_filename.as_str().into());
        }
        let name = player_scoring
            .vehicle_name
            .split_once('#')
            .map_or(player_scoring.vehicle_name.as_str(), |(name, _)| name)
            .trim();
        Some(name.into())
    }

    fn is_ignition_on(&self) -> Option<bool> {
        Some(self.player_telemetry()?.ignition_starter > 0)
    }

    fn is_starter_on(&self) -> Option<bool> {
        Some(self.player_telemetry()?.ignition_starter > 1)
    }

    fn pedals(&self) -> Option<Pedals> {
        let telemetry = self.player_telemetry()?;
        Some(Pedals {
            throttle: telemetry.filtered_throttle,
            brake: telemetry.filtered_brake,
            clutch: telemetry.filtered_clutch,
        })
    }

    fn pedals_raw(&self) -> Option<Pedals> {
        let telemetry = self.player_telemetry()?;
        Some(Pedals {
            throttle: telemetry.unfiltered_throttle,
            brake: telemetry.unfiltered_brake,
            clutch: telemetry.unfiltered_clutch,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::data::convert;
    use super::shared_memory_data::PageObjectOut;
    use super::*;

    fn zeroed_page() -> Box<PageObjectOut> {
        // SAFETY: `PageObjectOut` only contains integers, floats and byte arrays.
        unsafe { Box::<PageObjectOut>::new_zeroed().assume_init() }
    }

    fn write_str(dst: &mut [u8], value: &str) {
        dst[..value.len()].copy_from_slice(value.as_bytes());
    }

    fn sim_state(page: &PageObjectOut) -> SimState {
        let (generic, scoring, telemetry) = convert(page);
        SimState {
            generic: Arc::new(generic),
            scoring: Arc::new(scoring),
            telemetry: Arc::new(telemetry),
        }
    }

    /// Two cars, with the player in the second scoring slot but the first telemetry slot.
    fn sample_page() -> Box<PageObjectOut> {
        let mut page = zeroed_page();
        page.generic.game_version = 1300;
        page.scoring.scoring_info.num_vehicles = 2;
        page.scoring.scoring_info.lap_dist = 13626.0;
        write_str(&mut page.scoring.scoring_info.track_name, "Circuit de la Sarthe");

        page.scoring.vehicles[0].id = 7;
        page.scoring.vehicles[1].id = 3;
        page.scoring.vehicles[1].is_player = 1;
        page.scoring.vehicles[1].in_pits = 1;
        page.scoring.vehicles[1].lap_dist = 1000.0;
        write_str(&mut page.scoring.vehicles[1].veh_filename, "499P_50");

        page.telemetry.active_vehicles = 2;
        page.telemetry.player_has_vehicle = 1;
        page.telemetry.player_vehicle_idx = 0;
        page.telemetry.vehicles[0].id = 3;
        page.telemetry.vehicles[0].gear = 4;
        page.telemetry.vehicles[0].engine_rpm = 7500.0;
        page.telemetry.vehicles[0].engine_max_rpm = 9000.0;
        page.telemetry.vehicles[0].local_vel.z = -30.0;
        page.telemetry.vehicles[0].local_vel.x = 40.0;
        page.telemetry.vehicles[0].filtered_throttle = 0.8;
        page.telemetry.vehicles[0].unfiltered_throttle = 1.0;
        page.telemetry.vehicles[0].abs_active = 1;
        page.telemetry.vehicles[0].ignition_starter = 1;
        page.telemetry.vehicles[0].wheels[2].temperature = [350.0, 355.0, 360.0];
        page.telemetry.vehicles[0].wheels[2].optimal_temp = 85.0;
        write_str(&mut page.telemetry.vehicles[0].vehicle_model, "Ferrari 499P");
        page.telemetry.vehicles[1].id = 7;
        page.telemetry.vehicles[1].gear = 2;
        page
    }

    #[test]
    fn converts_only_active_vehicles() {
        let state = sim_state(&sample_page());
        assert_eq!(state.generic.game_version, 1300);
        assert_eq!(state.scoring.vehicles.len(), 2);
        assert_eq!(state.telemetry.vehicles.len(), 2);
        assert_eq!(state.scoring.scoring_info.track_name, "Circuit de la Sarthe");
    }

    #[test]
    fn matches_player_telemetry_by_slot_id() {
        let state = sim_state(&sample_page());
        let telemetry = state.player_telemetry().unwrap();
        assert_eq!(telemetry.id, 3);
        assert!(telemetry.abs_active);
        assert_eq!(telemetry.wheels[2].temperature, [350.0, 355.0, 360.0]);
        assert_eq!(telemetry.wheels[2].optimal_temp, 85.0);
    }

    #[test]
    fn falls_back_to_player_vehicle_index() {
        let mut page = sample_page();
        page.scoring.vehicles[1].is_player = 0;
        page.telemetry.player_vehicle_idx = 1;
        let state = sim_state(&page);
        assert_eq!(state.player_telemetry().unwrap().id, 7);

        page.telemetry.player_has_vehicle = 0;
        let state = sim_state(&page);
        assert!(state.player_telemetry().is_none());
        assert!(state.vehicle_gear().is_none());
    }

    #[test]
    fn implements_moment() {
        let state = sim_state(&sample_page());
        assert_eq!(state.vehicle_gear(), Some(4));
        let speed = state.vehicle_velocity().unwrap().get::<meter_per_second>();
        assert!((speed - 50.0).abs() < 1e-9);
        assert_eq!(
            state
                .vehicle_engine_rotation_speed()
                .unwrap()
                .get::<revolution_per_minute>(),
            7500.0
        );
        assert_eq!(state.is_vehicle_in_pit_lane(), Some(true));
        assert_eq!(state.is_pit_limiter_engaged(), Some(false));
        assert_eq!(state.pedals().unwrap().throttle, 0.8);
        assert_eq!(state.pedals_raw().unwrap().throttle, 1.0);
        assert_eq!(state.is_ignition_on(), Some(true));
        assert_eq!(state.is_starter_on(), Some(false));
        assert_eq!(state.vehicle_model_id().as_deref(), Some("Ferrari 499P"));
        assert_eq!(state.vehicle_unique_id().as_deref(), Some("499P_50"));
    }

    #[test]
    fn clamps_invalid_vehicle_counts() {
        let mut page = sample_page();
        page.scoring.scoring_info.num_vehicles = 10_000;
        page.telemetry.active_vehicles = 255;
        let state = sim_state(&page);
        assert_eq!(state.scoring.vehicles.len(), 104);
        assert_eq!(state.telemetry.vehicles.len(), 104);
    }
}
