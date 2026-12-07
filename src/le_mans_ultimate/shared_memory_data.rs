//! Raw memory layout of Le Mans Ultimate's built-in shared memory interface (`LMU_Data`).
//!
//! The layout mirrors `SharedMemoryInterface.hpp` shipped by Studio 397 in the game's
//! `Support\SharedMemoryInterface` folder. The per-vehicle structures are the rFactor 2
//! `InternalsPlugin.hpp` structures (packed to 4 bytes) extended with LMU specific fields.
//!
//! Boolean values are kept as `u8` so that reading an unexpected value from shared memory
//! can never produce an invalid Rust `bool`.
//!
//! Sizes and offsets are verified at compile time against the reference mapping used by
//! <https://github.com/TinyPedal/pyLMUSharedMemory>.

use std::mem::{offset_of, size_of};

pub const MAX_MAPPED_VEHICLES: usize = 104;
pub const MAX_PATH_LENGTH: usize = 260;
/// Number of entries in the `SharedMemoryEvent` enum (`SME_MAX`).
pub const NUM_EVENTS: usize = 16;

#[repr(C, packed(4))]
#[derive(Copy, Clone, Debug, Default)]
pub struct PageVec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

#[repr(C, packed(4))]
#[derive(Copy, Clone, Debug)]
pub struct PageWheelTelemetry {
    pub suspension_deflection: f64,
    pub ride_height: f64,
    pub susp_force: f64,
    pub brake_temp: f64,
    pub brake_pressure: f64,
    pub rotation: f64,
    pub lateral_patch_vel: f64,
    pub longitudinal_patch_vel: f64,
    pub lateral_ground_vel: f64,
    pub longitudinal_ground_vel: f64,
    pub camber: f64,
    pub lateral_force: f64,
    pub longitudinal_force: f64,
    pub tire_load: f64,
    pub grip_fract: f64,
    pub pressure: f64,
    pub temperature: [f64; 3],
    pub wear: f64,
    pub terrain_name: [u8; 16],
    pub surface_type: u8,
    pub flat: u8,
    pub detached: u8,
    pub static_undeflected_radius: u8,
    pub vertical_tire_deflection: f64,
    pub wheel_ylocation: f64,
    pub toe: f64,
    pub tire_carcass_temperature: f64,
    pub tire_inner_layer_temperature: [f64; 3],
    pub optimal_temp: f32,
    pub compound_index: u8,
    pub compound_type: u8,
    pub expansion: [u8; 18],
}

#[repr(C, packed(4))]
#[derive(Copy, Clone, Debug)]
pub struct PageVehicleTelemetry {
    pub id: i32,
    pub delta_time: f64,
    pub elapsed_time: f64,
    pub lap_number: i32,
    pub lap_start_et: f64,
    pub vehicle_name: [u8; 64],
    pub track_name: [u8; 64],

    pub pos: PageVec3,
    pub local_vel: PageVec3,
    pub local_accel: PageVec3,

    pub ori: [PageVec3; 3],
    pub local_rot: PageVec3,
    pub local_rot_accel: PageVec3,

    pub gear: i32,
    pub engine_rpm: f64,
    pub engine_water_temp: f64,
    pub engine_oil_temp: f64,
    pub clutch_rpm: f64,

    pub unfiltered_throttle: f64,
    pub unfiltered_brake: f64,
    pub unfiltered_steering: f64,
    pub unfiltered_clutch: f64,

    pub filtered_throttle: f64,
    pub filtered_brake: f64,
    pub filtered_steering: f64,
    pub filtered_clutch: f64,

    pub steering_shaft_torque: f64,
    pub front3rd_deflection: f64,
    pub rear3rd_deflection: f64,

    pub front_wing_height: f64,
    pub front_ride_height: f64,
    pub rear_ride_height: f64,
    pub drag: f64,
    pub front_downforce: f64,
    pub rear_downforce: f64,

    pub fuel: f64,
    pub engine_max_rpm: f64,
    pub scheduled_stops: u8,
    pub overheating: u8,
    pub detached: u8,
    pub headlights: u8,
    pub dent_severity: [u8; 8],
    pub last_impact_et: f64,
    pub last_impact_magnitude: f64,
    pub last_impact_pos: PageVec3,

    pub engine_torque: f64,
    pub current_sector: i32,
    pub speed_limiter: u8,
    pub max_gears: u8,
    pub front_tire_compound_index: u8,
    pub rear_tire_compound_index: u8,
    pub fuel_capacity: f64,
    pub front_flap_activated: u8,
    pub rear_flap_activated: u8,
    pub rear_flap_legal_status: u8,
    pub ignition_starter: u8,

    pub front_tire_compound_name: [u8; 18],
    pub rear_tire_compound_name: [u8; 18],

    pub speed_limiter_available: u8,
    pub anti_stall_activated: u8,
    pub unused: [u8; 2],

    pub visual_steering_wheel_range: f32,
    pub rear_brake_bias: f64,
    pub turbo_boost_pressure: f64,
    pub physics_to_graphics_offset: [f32; 3],
    pub physical_steering_wheel_range: f32,

    // LMU additions
    pub delta_best: f64,
    pub battery_charge_fraction: f64,
    pub electric_boost_motor_torque: f64,
    pub electric_boost_motor_rpm: f64,
    pub electric_boost_motor_temperature: f64,
    pub electric_boost_water_temperature: f64,
    pub electric_boost_motor_state: u8,
    pub lap_invalidated: u8,
    pub abs_active: u8,
    pub tc_active: u8,
    pub speed_limiter_active: u8,
    pub wiper_state: u8,
    pub tc: u8,
    pub tc_max: u8,
    pub tc_slip: u8,
    pub tc_slip_max: u8,
    pub tc_cut: u8,
    pub tc_cut_max: u8,
    pub abs: u8,
    pub abs_max: u8,
    pub motor_map: u8,
    pub motor_map_max: u8,
    pub migration: u8,
    pub migration_max: u8,
    pub front_anti_sway: u8,
    pub front_anti_sway_max: u8,
    pub rear_anti_sway: u8,
    pub rear_anti_sway_max: u8,
    pub lift_and_coast_progress: u8,
    pub track_limits_steps: u8,
    pub regen: f32,
    pub state_of_charge: f32,
    pub virtual_energy: f32,
    pub time_gap_car_ahead: f32,
    pub time_gap_car_behind: f32,
    pub time_gap_place_ahead: f32,
    pub time_gap_place_behind: f32,
    pub vehicle_model: [u8; 30],
    pub vehicle_class: u8,
    pub vehicle_championship: u8,
    pub expansion: [u8; 20],

    pub wheels: [PageWheelTelemetry; 4],
}

#[repr(C, packed(4))]
#[derive(Copy, Clone, Debug)]
pub struct PageVehicleScoring {
    pub id: i32,
    pub driver_name: [u8; 32],
    pub vehicle_name: [u8; 64],
    pub total_laps: i16,
    pub sector: i8,
    pub finish_status: i8,
    pub lap_dist: f64,
    pub path_lateral: f64,
    pub track_edge: f64,

    pub best_sector1: f64,
    pub best_sector2: f64,
    pub best_lap_time: f64,
    pub last_sector1: f64,
    pub last_sector2: f64,
    pub last_lap_time: f64,
    pub cur_sector1: f64,
    pub cur_sector2: f64,
    pub num_pitstops: i16,
    pub num_penalties: i16,
    pub is_player: u8,

    pub control: i8,
    pub in_pits: u8,
    pub place: u8,
    pub vehicle_class: [u8; 32],

    pub time_behind_next: f64,
    pub laps_behind_next: i32,
    pub time_behind_leader: f64,
    pub laps_behind_leader: i32,
    pub lap_start_et: f64,

    pub pos: PageVec3,
    pub local_vel: PageVec3,
    pub local_accel: PageVec3,

    pub ori: [PageVec3; 3],
    pub local_rot: PageVec3,
    pub local_rot_accel: PageVec3,

    pub headlights: u8,
    pub pit_state: u8,
    pub server_scored: u8,
    pub individual_phase: u8,

    pub qualification: i32,

    pub time_into_lap: f64,
    pub estimated_lap_time: f64,

    pub pit_group: [u8; 24],
    pub flag: u8,
    pub under_yellow: u8,
    pub count_lap_flag: u8,
    pub in_garage_stall: u8,

    pub upgrade_pack: [u8; 16],
    pub pit_lap_dist: f32,
    pub best_lap_sector1: f32,
    pub best_lap_sector2: f32,

    // LMU additions
    pub steam_id: u64,
    pub veh_filename: [u8; 32],
    pub attack_mode: i16,
    pub fuel_fraction: u8,
    pub drs_state: u8,
    pub expansion: [u8; 4],
}

#[repr(C, packed(4))]
#[derive(Copy, Clone, Debug)]
pub struct PageScoringInfo {
    pub track_name: [u8; 64],
    pub session: i32,
    pub current_et: f64,
    pub end_et: f64,
    pub max_laps: i32,
    pub lap_dist: f64,
    /// Pointer in the game's address space, meaningless for readers.
    pub results_stream_pointer: [u8; 8],

    pub num_vehicles: i32,

    pub game_phase: u8,
    pub yellow_flag_state: i8,
    pub sector_flag: [i8; 3],
    pub start_light: u8,
    pub num_red_lights: u8,
    pub in_realtime: u8,
    pub player_name: [u8; 32],
    pub plr_file_name: [u8; 64],

    pub dark_cloud: f64,
    pub raining: f64,
    pub ambient_temp: f64,
    pub track_temp: f64,
    pub wind: PageVec3,
    pub min_path_wetness: f64,
    pub max_path_wetness: f64,

    pub game_mode: u8,
    pub is_password_protected: u8,
    pub server_port: u16,
    pub server_public_ip: u32,
    pub max_players: i32,
    pub server_name: [u8; 32],
    pub start_et: f32,

    pub avg_path_wetness: f64,

    // LMU additions
    pub session_time_remaining: f32,
    pub time_of_day: f32,
    pub is_fixed_setup: u8,
    pub track_grip_level: u8,
    pub cloud_coverage: u8,
    pub track_limits_steps_per_penalty: u8,
    pub track_limits_steps_per_point: u8,
    pub expansion: [u8; 187],
    /// Pointer in the game's address space, meaningless for readers.
    pub vehicle_pointer: [u8; 8],
}

#[repr(C, packed(4))]
#[derive(Copy, Clone, Debug)]
pub struct PageApplicationState {
    pub app_window: u64,
    pub width: u32,
    pub height: u32,
    pub refresh_rate: u32,
    pub windowed: u32,
    pub options_location: u8,
    pub options_page: [u8; 31],
    pub expansion: [u8; 204],
}

#[repr(C, packed(4))]
#[derive(Copy, Clone, Debug)]
pub struct PageGeneric {
    /// Indexed by `SharedMemoryEvent` (`SME_ENTER` .. `SME_FFB`).
    pub events: [u32; NUM_EVENTS],
    pub game_version: i32,
    pub ffb_torque: f32,
    pub app_info: PageApplicationState,
}

#[repr(C, packed(4))]
#[derive(Copy, Clone, Debug)]
pub struct PagePaths {
    pub user_data: [u8; MAX_PATH_LENGTH],
    pub custom_variables: [u8; MAX_PATH_LENGTH],
    pub steward_results: [u8; MAX_PATH_LENGTH],
    pub player_profile: [u8; MAX_PATH_LENGTH],
    pub plugins_folder: [u8; MAX_PATH_LENGTH],
}

#[repr(C, packed(4))]
#[derive(Copy, Clone, Debug)]
pub struct PageScoring {
    pub scoring_info: PageScoringInfo,
    /// `size_t` stream size, including the alignment padding that precedes it.
    pub scoring_stream_size: [u8; 12],
    pub vehicles: [PageVehicleScoring; MAX_MAPPED_VEHICLES],
    pub scoring_stream: [u8; 65536],
}

#[repr(C, packed(4))]
#[derive(Copy, Clone, Debug)]
pub struct PageTelemetry {
    pub active_vehicles: u8,
    pub player_vehicle_idx: u8,
    pub player_has_vehicle: u8,
    pub vehicles: [PageVehicleTelemetry; MAX_MAPPED_VEHICLES],
}

/// Whole content of the `LMU_Data` shared memory file.
#[repr(C, packed(4))]
#[derive(Copy, Clone, Debug)]
pub struct PageObjectOut {
    pub generic: PageGeneric,
    pub paths: PagePaths,
    pub scoring: PageScoring,
    pub telemetry: PageTelemetry,
}

// Layout verification against the reference mapping.
const _: () = {
    assert!(size_of::<PageVec3>() == 24);
    assert!(size_of::<PageWheelTelemetry>() == 260);
    assert!(offset_of!(PageWheelTelemetry, optimal_temp) == 236);
    assert!(offset_of!(PageWheelTelemetry, expansion) == 242);
    assert!(size_of::<PageVehicleTelemetry>() == 1888);
    assert!(offset_of!(PageVehicleTelemetry, delta_best) == 696);
    assert!(offset_of!(PageVehicleTelemetry, abs_active) == 746);
    assert!(offset_of!(PageVehicleTelemetry, vehicle_model) == 796);
    assert!(offset_of!(PageVehicleTelemetry, expansion) == 828);
    assert!(offset_of!(PageVehicleTelemetry, wheels) == 848);
    assert!(size_of::<PageVehicleScoring>() == 584);
    assert!(offset_of!(PageVehicleScoring, steam_id) == 536);
    assert!(offset_of!(PageVehicleScoring, expansion) == 580);
    assert!(size_of::<PageScoringInfo>() == 548);
    assert!(offset_of!(PageScoringInfo, num_vehicles) == 104);
    assert!(offset_of!(PageScoringInfo, vehicle_pointer) == 540);
    assert!(size_of::<PageApplicationState>() == 260);
    assert!(size_of::<PageGeneric>() == 332);
    assert!(size_of::<PagePaths>() == 1300);
    assert!(size_of::<PageScoring>() == 126832);
    assert!(offset_of!(PageScoring, vehicles) == 560);
    assert!(offset_of!(PageScoring, scoring_stream) == 61296);
    assert!(size_of::<PageTelemetry>() == 196356);
    assert!(offset_of!(PageTelemetry, vehicles) == 4);
    assert!(size_of::<PageObjectOut>() == 324820);
    assert!(offset_of!(PageObjectOut, paths) == 332);
    assert!(offset_of!(PageObjectOut, scoring) == 1632);
    assert!(offset_of!(PageObjectOut, telemetry) == 128464);
};
