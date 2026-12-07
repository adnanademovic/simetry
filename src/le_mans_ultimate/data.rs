use crate::le_mans_ultimate::shared_memory_data::{
    PageGeneric, PageObjectOut, PageScoring, PageScoringInfo, PageTelemetry, PageVec3,
    PageVehicleScoring, PageVehicleTelemetry, PageWheelTelemetry, MAX_MAPPED_VEHICLES, NUM_EVENTS,
};
use crate::windows_util::cp1252_to_string;

fn to_string(data: &[u8]) -> String {
    cp1252_to_string(data).unwrap_or_default()
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Vec3 {
    pub fn length(&self) -> f64 {
        (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
    }
}

/// Events reported by the game, indexed by `SharedMemoryEvent`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Events {
    pub enter: u32,
    pub exit: u32,
    pub startup: u32,
    pub shutdown: u32,
    pub load: u32,
    pub unload: u32,
    pub start_session: u32,
    pub end_session: u32,
    pub enter_realtime: u32,
    pub exit_realtime: u32,
    pub update_scoring: u32,
    pub update_telemetry: u32,
    pub init_application: u32,
    pub uninit_application: u32,
    pub set_environment: u32,
    pub ffb: u32,
}

#[derive(Clone, Debug)]
pub struct Generic {
    pub events: Events,
    /// Game version, e.g. `1300` for 1.3.
    pub game_version: i32,
    /// Current force feedback torque.
    pub ffb_torque: f32,
    /// Game window width in pixels.
    pub width: u32,
    /// Game window height in pixels.
    pub height: u32,
    pub refresh_rate: u32,
    pub windowed: bool,
    /// Location of the user in the game menus.
    pub options_location: u8,
    pub options_page: String,
}

#[derive(Clone, Debug)]
pub struct Telemetry {
    /// Number of vehicles with valid telemetry.
    pub active_vehicles: u8,
    /// Index of the player vehicle in [`Telemetry::vehicles`], valid if `player_has_vehicle`.
    pub player_vehicle_idx: u8,
    /// Whether the player currently has a vehicle on track.
    pub player_has_vehicle: bool,
    pub vehicles: Vec<VehicleTelemetry>,
}

#[derive(Clone, Debug)]
pub struct VehicleTelemetry {
    // Time
    /// slot ID (note that it can be re-used in multiplayer after someone leaves)
    pub id: i32,
    /// time since last update (seconds)
    pub delta_time: f64,
    /// game session time
    pub elapsed_time: f64,
    /// current lap number
    pub lap_number: i32,
    /// time this lap was started
    pub lap_start_et: f64,
    /// current vehicle name
    pub vehicle_name: String,
    /// current track name
    pub track_name: String,

    // Position and derivatives
    /// world position in meters
    pub pos: Vec3,
    /// velocity (meters/sec) in local vehicle coordinates
    pub local_vel: Vec3,
    /// acceleration (meters/sec^2) in local vehicle coordinates
    pub local_accel: Vec3,

    // Orientation and derivatives
    /// rows of orientation matrix; also converts local vehicle vectors into world X, Y, or Z
    /// using dot product of rows 0, 1, or 2 respectively
    pub ori: [Vec3; 3],
    /// rotation (radians/sec) in local vehicle coordinates
    pub local_rot: Vec3,
    /// rotational acceleration (radians/sec^2) in local vehicle coordinates
    pub local_rot_accel: Vec3,

    // Vehicle status
    /// -1=reverse, 0=neutral, 1+=forward gears
    pub gear: i32,
    /// engine RPM
    pub engine_rpm: f64,
    /// Celsius
    pub engine_water_temp: f64,
    /// Celsius
    pub engine_oil_temp: f64,
    /// clutch RPM
    pub clutch_rpm: f64,

    // Driver input
    /// ranges  0.0-1.0
    pub unfiltered_throttle: f64,
    /// ranges  0.0-1.0
    pub unfiltered_brake: f64,
    /// ranges -1.0-1.0 (left to right)
    pub unfiltered_steering: f64,
    /// ranges  0.0-1.0
    pub unfiltered_clutch: f64,

    // Filtered input
    /// ranges  0.0-1.0
    pub filtered_throttle: f64,
    /// ranges  0.0-1.0
    pub filtered_brake: f64,
    /// ranges -1.0-1.0 (left to right)
    pub filtered_steering: f64,
    /// ranges  0.0-1.0
    pub filtered_clutch: f64,

    // Misc
    /// torque around steering shaft
    pub steering_shaft_torque: f64,
    /// deflection at front 3rd spring
    pub front3rd_deflection: f64,
    /// deflection at rear 3rd spring
    pub rear3rd_deflection: f64,

    // Aerodynamics
    /// front wing height
    pub front_wing_height: f64,
    /// front ride height
    pub front_ride_height: f64,
    /// rear ride height
    pub rear_ride_height: f64,
    /// drag
    pub drag: f64,
    /// front downforce
    pub front_downforce: f64,
    /// rear downforce
    pub rear_downforce: f64,

    // State/damage info
    /// amount of fuel (liters)
    pub fuel: f64,
    /// rev limit
    pub engine_max_rpm: f64,
    /// number of scheduled pitstops
    pub scheduled_stops: u8,
    /// whether overheating icon is shown
    pub overheating: bool,
    /// whether any parts (besides wheels) have been detached
    pub detached: bool,
    /// whether headlights are on
    pub headlights: bool,
    /// dent severity at 8 locations around the car (0=none, 1=some, 2=more)
    pub dent_severity: [u8; 8],
    /// time of last impact
    pub last_impact_et: f64,
    /// magnitude of last impact
    pub last_impact_magnitude: f64,
    /// location of last impact
    pub last_impact_pos: Vec3,

    // Expanded
    /// current engine torque (including additive torque)
    pub engine_torque: f64,
    /// the current sector (zero-based) with the pitlane stored in the sign bit
    pub current_sector: i32,
    /// whether speed limiter is on
    pub speed_limiter: u8,
    /// maximum forward gears
    pub max_gears: u8,
    /// index within brand
    pub front_tire_compound_index: u8,
    /// index within brand
    pub rear_tire_compound_index: u8,
    /// capacity in liters
    pub fuel_capacity: f64,
    /// whether front flap is activated
    pub front_flap_activated: u8,
    /// whether rear flap is activated
    pub rear_flap_activated: u8,
    pub rear_flap_legal_status: u8,
    /// 0=off 1=ignition 2=ignition+starter
    pub ignition_starter: u8,

    /// name of front tire compound
    pub front_tire_compound_name: String,
    /// name of rear tire compound
    pub rear_tire_compound_name: String,

    /// whether speed limiter is available
    pub speed_limiter_available: u8,
    /// whether (hard) anti-stall is activated
    pub anti_stall_activated: u8,

    /// the *visual* steering wheel range
    pub visual_steering_wheel_range: f32,
    /// fraction of brakes on rear
    pub rear_brake_bias: f64,
    /// current turbo boost pressure if available
    pub turbo_boost_pressure: f64,
    /// offset from static CG to graphical center
    pub physics_to_graphics_offset: [f32; 3],
    /// the *physical* steering wheel range (degrees)
    pub physical_steering_wheel_range: f32,

    // LMU additions
    /// delta to best lap (seconds)
    pub delta_best: f64,
    /// battery charge as fraction [0.0-1.0]
    pub battery_charge_fraction: f64,
    /// current torque of boost motor (can be negative when in regenerating mode)
    pub electric_boost_motor_torque: f64,
    /// current rpm of boost motor
    pub electric_boost_motor_rpm: f64,
    /// current temperature of boost motor
    pub electric_boost_motor_temperature: f64,
    /// current water temperature of boost motor cooler if present (0 otherwise)
    pub electric_boost_water_temperature: f64,
    /// 0=unavailable 1=inactive, 2=propulsion, 3=regeneration
    pub electric_boost_motor_state: u8,
    /// whether the current lap has been invalidated
    pub lap_invalidated: bool,
    /// whether ABS is currently intervening
    pub abs_active: bool,
    /// whether traction control is currently intervening
    pub tc_active: bool,
    /// whether the speed limiter is currently active
    pub speed_limiter_active: bool,
    /// 0=off, 1=auto, 2=slow, 3=fast
    pub wiper_state: u8,
    /// TC level
    pub tc: u8,
    /// max TC steps
    pub tc_max: u8,
    /// TC slip level
    pub tc_slip: u8,
    /// max TC slip steps
    pub tc_slip_max: u8,
    /// TC cut level
    pub tc_cut: u8,
    /// max TC cut steps
    pub tc_cut_max: u8,
    /// ABS level
    pub abs: u8,
    /// max ABS steps
    pub abs_max: u8,
    /// motor map level
    pub motor_map: u8,
    /// max motor map steps
    pub motor_map_max: u8,
    /// brake migration level
    pub migration: u8,
    /// max brake migration steps
    pub migration_max: u8,
    /// front anti sway bar level
    pub front_anti_sway: u8,
    /// max front anti sway bar steps
    pub front_anti_sway_max: u8,
    /// rear anti sway bar level
    pub rear_anti_sway: u8,
    /// max rear anti sway bar steps
    pub rear_anti_sway_max: u8,
    /// lift and coast progress step (from 0 to 255)
    pub lift_and_coast_progress: u8,
    /// normalized track limits points (TrackLimitPoints * TrackLimitStepsPerPoint)
    pub track_limits_steps: u8,
    /// motor regen (kW)
    pub regen: f32,
    /// battery state of charge (percent)
    pub state_of_charge: f32,
    /// virtual energy (fraction)
    pub virtual_energy: f32,
    /// time gap to car ahead
    pub time_gap_car_ahead: f32,
    /// time gap to car behind
    pub time_gap_car_behind: f32,
    /// time gap to place ahead
    pub time_gap_place_ahead: f32,
    /// time gap to place behind
    pub time_gap_place_behind: f32,
    /// brand & model name
    pub vehicle_model: String,
    /// vehicle class identifier
    pub vehicle_class: u8,
    /// championship identifier
    pub vehicle_championship: u8,

    /// wheel info (front left, front right, rear left, rear right)
    pub wheels: [WheelTelemetry; 4],
}

#[derive(Clone, Debug)]
pub struct WheelTelemetry {
    /// meters
    pub suspension_deflection: f64,
    /// meters
    pub ride_height: f64,
    /// pushrod load in Newtons
    pub susp_force: f64,
    /// Kelvin in LMU (subtract 273.15 to get Celsius)
    pub brake_temp: f64,
    /// currently 0.0-1.0, depending on driver input and brake balance
    pub brake_pressure: f64,

    /// radians/sec
    pub rotation: f64,
    /// lateral velocity at contact patch
    pub lateral_patch_vel: f64,
    /// longitudinal velocity at contact patch
    pub longitudinal_patch_vel: f64,
    /// lateral velocity at contact patch
    pub lateral_ground_vel: f64,
    /// longitudinal velocity at contact patch
    pub longitudinal_ground_vel: f64,
    /// radians (positive is left for left-side wheels, right for right-side wheels)
    pub camber: f64,
    /// Newtons
    pub lateral_force: f64,
    /// Newtons
    pub longitudinal_force: f64,
    /// Newtons
    pub tire_load: f64,

    /// an approximation of what fraction of the contact patch is sliding
    pub grip_fract: f64,
    /// kPa (tire pressure)
    pub pressure: f64,
    /// Kelvin (subtract 273.15 to get Celsius), left/center/right (not to be confused with inside/center/outside!)
    pub temperature: [f64; 3],
    /// wear (0.0-1.0, fraction of maximum) ... this is not necessarily proportional with grip loss
    pub wear: f64,
    /// the material prefixes from the TDF file
    pub terrain_name: String,
    /// Enum for surface type
    pub surface_type: u8,
    /// whether tire is flat
    pub flat: bool,
    /// whether wheel is detached
    pub detached: bool,
    /// tire radius in centimeters
    pub static_undeflected_radius: u8,

    /// how much is tire deflected from its (speed-sensitive) radius
    pub vertical_tire_deflection: f64,
    /// wheel's y location relative to vehicle y location
    pub wheel_ylocation: f64,
    /// current toe angle w.r.t. the vehicle
    pub toe: f64,

    /// rough average of temperature samples from carcass (Kelvin)
    pub tire_carcass_temperature: f64,
    /// rough average of temperature samples from innermost layer of rubber (before carcass) (Kelvin)
    pub tire_inner_layer_temperature: [f64; 3],

    // LMU additions
    /// optimal tire temperature (Celsius)
    pub optimal_temp: f32,
    /// compound index from available compound list for specific car & track
    pub compound_index: u8,
    /// 0 = soft, 1 = medium, 2 = hard, 3 = wet
    pub compound_type: u8,
}

#[derive(Clone, Debug)]
pub struct Scoring {
    pub scoring_info: ScoringInfo,
    pub vehicles: Vec<VehicleScoring>,
}

#[derive(Clone, Debug)]
pub struct ScoringInfo {
    /// current track name
    pub track_name: String,
    /// current session (0=testday 1-4=practice 5-8=qual 9=warmup 10-13=race)
    pub session: i32,
    /// current time
    pub current_et: f64,
    /// ending time
    pub end_et: f64,
    /// maximum laps
    pub max_laps: i32,
    /// distance around track
    pub lap_dist: f64,
    /// current number of vehicles
    pub num_vehicles: i32,

    /// Game phases
    pub game_phase: u8,
    /// Yellow flag states (applies to full-course only)
    pub yellow_flag_state: i8,
    /// whether there are any local yellows at the moment in each sector
    pub sector_flag: [i8; 3],
    /// start light frame (number depends on track)
    pub start_light: u8,
    /// number of red lights in start sequence
    pub num_red_lights: u8,
    /// in realtime as opposed to at the monitor
    pub in_realtime: bool,
    /// player name (including possible multiplayer override)
    pub player_name: String,
    /// may be encoded to be a legal filename
    pub plr_file_name: String,

    // weather
    /// cloud darkness? 0.0-1.0
    pub dark_cloud: f64,
    /// raining severity 0.0-1.0
    pub raining: f64,
    /// temperature (Celsius)
    pub ambient_temp: f64,
    /// temperature (Celsius)
    pub track_temp: f64,
    /// wind speed
    pub wind: Vec3,
    /// minimum wetness on main path 0.0-1.0
    pub min_path_wetness: f64,
    /// maximum wetness on main path 0.0-1.0
    pub max_path_wetness: f64,

    // multiplayer
    /// 1 = server, 2 = client, 3 = server and client
    pub game_mode: u8,
    /// is the server password protected
    pub is_password_protected: bool,
    /// the port of the server (if on a server)
    pub server_port: u16,
    /// the public IP address of the server (if on a server)
    pub server_public_ip: u32,
    /// maximum number of vehicles that can be in the session
    pub max_players: i32,
    /// name of the server
    pub server_name: String,
    /// start time (seconds since midnight) of the event
    pub start_et: f32,

    /// average wetness on main path 0.0-1.0
    pub avg_path_wetness: f64,

    // LMU additions
    /// session time remaining (seconds)
    pub session_time_remaining: f32,
    /// time of day (0 to 86400)
    pub time_of_day: f32,
    /// whether the session uses a fixed setup
    pub is_fixed_setup: bool,
    /// track grip (rubber) level
    pub track_grip_level: u8,
    /// sky type
    pub cloud_coverage: u8,
    pub track_limits_steps_per_penalty: u8,
    pub track_limits_steps_per_point: u8,
}

#[derive(Clone, Debug)]
pub struct VehicleScoring {
    /// slot ID (note that it can be re-used in multiplayer after someone leaves)
    pub id: i32,
    /// driver name
    pub driver_name: String,
    /// vehicle name
    pub vehicle_name: String,
    /// laps completed
    pub total_laps: i16,
    /// sector (LMU: 0 = sector 3, 1 = sector 1, 2 = sector 2)
    pub sector: i8,
    /// Finish status
    pub finish_status: i8,
    /// current distance around track
    pub lap_dist: f64,
    /// lateral position with respect to *very approximate* "center" path
    pub path_lateral: f64,
    /// track edge (w.r.t. "center" path) on same side of track as vehicle
    pub track_edge: f64,

    /// best sector 1
    pub best_sector1: f64,
    /// best sector 2 (plus sector 1)
    pub best_sector2: f64,
    /// best lap time
    pub best_lap_time: f64,
    /// last sector 1
    pub last_sector1: f64,
    /// last sector 2 (plus sector 1)
    pub last_sector2: f64,
    /// last lap time
    pub last_lap_time: f64,
    /// current sector 1 if valid
    pub cur_sector1: f64,
    /// current sector 2 (plus sector 1) if valid
    pub cur_sector2: f64,
    /// number of pitstops made
    pub num_pitstops: i16,
    /// number of outstanding penalties
    pub num_penalties: i16,
    /// is this the player's vehicle
    pub is_player: bool,

    /// Who is in control
    pub control: i8,
    /// between pit entrance and pit exit (not always accurate for remote vehicles)
    pub in_pits: bool,
    /// 1-based position
    pub place: u8,
    /// vehicle class
    pub vehicle_class: String,

    // Dash Indicators
    /// time behind vehicle in next higher place
    pub time_behind_next: f64,
    /// laps behind vehicle in next higher place
    pub laps_behind_next: i32,
    /// time behind leader
    pub time_behind_leader: f64,
    /// laps behind leader
    pub laps_behind_leader: i32,
    /// time this lap was started
    pub lap_start_et: f64,

    // Position and derivatives
    /// world position in meters
    pub pos: Vec3,
    /// velocity (meters/sec) in local vehicle coordinates
    pub local_vel: Vec3,
    /// acceleration (meters/sec^2) in local vehicle coordinates
    pub local_accel: Vec3,

    // Orientation and derivatives
    /// rows of orientation matrix
    pub ori: [Vec3; 3],
    /// rotation (radians/sec) in local vehicle coordinates
    pub local_rot: Vec3,
    /// rotational acceleration (radians/sec^2) in local vehicle coordinates
    pub local_rot_accel: Vec3,

    /// status of headlights
    pub headlights: u8,
    pub pit_state: u8,
    /// whether this vehicle is being scored by server
    pub server_scored: u8,
    /// game phases plus 9=after formation, 10=under yellow, 11=under blue (not used)
    pub individual_phase: u8,

    /// 1-based, can be -1 when invalid
    pub qualification: i32,

    /// estimated time into lap
    pub time_into_lap: f64,
    /// estimated laptime used for 'time behind' and 'time into lap'
    pub estimated_lap_time: f64,

    /// pit group (same as team name unless pit is shared)
    pub pit_group: String,
    /// primary flag being shown to vehicle
    pub flag: u8,
    /// whether this car has taken a full-course caution flag at the start/finish line
    pub under_yellow: bool,
    pub count_lap_flag: u8,
    /// appears to be within the correct garage stall
    pub in_garage_stall: bool,

    /// Coded upgrades
    pub upgrade_pack: [u8; 16],

    /// location of pit in terms of lap distance
    pub pit_lap_dist: f32,

    /// sector 1 time from best lap (not necessarily the best sector 1 time)
    pub best_lap_sector1: f32,
    /// sector 2 time from best lap (not necessarily the best sector 2 time)
    pub best_lap_sector2: f32,

    // LMU additions
    /// SteamID of the current driver (if any)
    pub steam_id: u64,
    /// filename of veh file used to identify this vehicle
    pub veh_filename: String,
    /// FE attack mode state
    pub attack_mode: i16,
    /// percentage of fuel or battery left in vehicle (0x00 = 0%; 0xFF = 100%)
    pub fuel_fraction: u8,
    /// DRS (rear flap) state
    pub drs_state: bool,
}

impl From<PageVec3> for Vec3 {
    fn from(value: PageVec3) -> Self {
        Self {
            x: value.x,
            y: value.y,
            z: value.z,
        }
    }
}

impl From<&PageGeneric> for Generic {
    fn from(value: &PageGeneric) -> Self {
        let e: [u32; NUM_EVENTS] = value.events;
        let app_info = value.app_info;
        Self {
            events: Events {
                enter: e[0],
                exit: e[1],
                startup: e[2],
                shutdown: e[3],
                load: e[4],
                unload: e[5],
                start_session: e[6],
                end_session: e[7],
                enter_realtime: e[8],
                exit_realtime: e[9],
                update_scoring: e[10],
                update_telemetry: e[11],
                init_application: e[12],
                uninit_application: e[13],
                set_environment: e[14],
                ffb: e[15],
            },
            game_version: value.game_version,
            ffb_torque: value.ffb_torque,
            width: app_info.width,
            height: app_info.height,
            refresh_rate: app_info.refresh_rate,
            windowed: app_info.windowed != 0,
            options_location: app_info.options_location,
            options_page: to_string(&app_info.options_page),
        }
    }
}

impl From<&PageTelemetry> for Telemetry {
    fn from(value: &PageTelemetry) -> Self {
        let count = (value.active_vehicles as usize).min(MAX_MAPPED_VEHICLES);
        Self {
            active_vehicles: value.active_vehicles,
            player_vehicle_idx: value.player_vehicle_idx,
            player_has_vehicle: value.player_has_vehicle != 0,
            vehicles: value.vehicles[..count].iter().map(Into::into).collect(),
        }
    }
}

impl From<&PageVehicleTelemetry> for VehicleTelemetry {
    fn from(value: &PageVehicleTelemetry) -> Self {
        Self {
            id: value.id,
            delta_time: value.delta_time,
            elapsed_time: value.elapsed_time,
            lap_number: value.lap_number,
            lap_start_et: value.lap_start_et,
            vehicle_name: to_string(&value.vehicle_name),
            track_name: to_string(&value.track_name),
            pos: value.pos.into(),
            local_vel: value.local_vel.into(),
            local_accel: value.local_accel.into(),
            ori: { value.ori }.map(Into::into),
            local_rot: value.local_rot.into(),
            local_rot_accel: value.local_rot_accel.into(),
            gear: value.gear,
            engine_rpm: value.engine_rpm,
            engine_water_temp: value.engine_water_temp,
            engine_oil_temp: value.engine_oil_temp,
            clutch_rpm: value.clutch_rpm,
            unfiltered_throttle: value.unfiltered_throttle,
            unfiltered_brake: value.unfiltered_brake,
            unfiltered_steering: value.unfiltered_steering,
            unfiltered_clutch: value.unfiltered_clutch,
            filtered_throttle: value.filtered_throttle,
            filtered_brake: value.filtered_brake,
            filtered_steering: value.filtered_steering,
            filtered_clutch: value.filtered_clutch,
            steering_shaft_torque: value.steering_shaft_torque,
            front3rd_deflection: value.front3rd_deflection,
            rear3rd_deflection: value.rear3rd_deflection,
            front_wing_height: value.front_wing_height,
            front_ride_height: value.front_ride_height,
            rear_ride_height: value.rear_ride_height,
            drag: value.drag,
            front_downforce: value.front_downforce,
            rear_downforce: value.rear_downforce,
            fuel: value.fuel,
            engine_max_rpm: value.engine_max_rpm,
            scheduled_stops: value.scheduled_stops,
            overheating: value.overheating != 0,
            detached: value.detached != 0,
            headlights: value.headlights != 0,
            dent_severity: value.dent_severity,
            last_impact_et: value.last_impact_et,
            last_impact_magnitude: value.last_impact_magnitude,
            last_impact_pos: value.last_impact_pos.into(),
            engine_torque: value.engine_torque,
            current_sector: value.current_sector,
            speed_limiter: value.speed_limiter,
            max_gears: value.max_gears,
            front_tire_compound_index: value.front_tire_compound_index,
            rear_tire_compound_index: value.rear_tire_compound_index,
            fuel_capacity: value.fuel_capacity,
            front_flap_activated: value.front_flap_activated,
            rear_flap_activated: value.rear_flap_activated,
            rear_flap_legal_status: value.rear_flap_legal_status,
            ignition_starter: value.ignition_starter,
            front_tire_compound_name: to_string(&value.front_tire_compound_name),
            rear_tire_compound_name: to_string(&value.rear_tire_compound_name),
            speed_limiter_available: value.speed_limiter_available,
            anti_stall_activated: value.anti_stall_activated,
            visual_steering_wheel_range: value.visual_steering_wheel_range,
            rear_brake_bias: value.rear_brake_bias,
            turbo_boost_pressure: value.turbo_boost_pressure,
            physics_to_graphics_offset: value.physics_to_graphics_offset,
            physical_steering_wheel_range: value.physical_steering_wheel_range,
            delta_best: value.delta_best,
            battery_charge_fraction: value.battery_charge_fraction,
            electric_boost_motor_torque: value.electric_boost_motor_torque,
            electric_boost_motor_rpm: value.electric_boost_motor_rpm,
            electric_boost_motor_temperature: value.electric_boost_motor_temperature,
            electric_boost_water_temperature: value.electric_boost_water_temperature,
            electric_boost_motor_state: value.electric_boost_motor_state,
            lap_invalidated: value.lap_invalidated != 0,
            abs_active: value.abs_active != 0,
            tc_active: value.tc_active != 0,
            speed_limiter_active: value.speed_limiter_active != 0,
            wiper_state: value.wiper_state,
            tc: value.tc,
            tc_max: value.tc_max,
            tc_slip: value.tc_slip,
            tc_slip_max: value.tc_slip_max,
            tc_cut: value.tc_cut,
            tc_cut_max: value.tc_cut_max,
            abs: value.abs,
            abs_max: value.abs_max,
            motor_map: value.motor_map,
            motor_map_max: value.motor_map_max,
            migration: value.migration,
            migration_max: value.migration_max,
            front_anti_sway: value.front_anti_sway,
            front_anti_sway_max: value.front_anti_sway_max,
            rear_anti_sway: value.rear_anti_sway,
            rear_anti_sway_max: value.rear_anti_sway_max,
            lift_and_coast_progress: value.lift_and_coast_progress,
            track_limits_steps: value.track_limits_steps,
            regen: value.regen,
            state_of_charge: value.state_of_charge,
            virtual_energy: value.virtual_energy,
            time_gap_car_ahead: value.time_gap_car_ahead,
            time_gap_car_behind: value.time_gap_car_behind,
            time_gap_place_ahead: value.time_gap_place_ahead,
            time_gap_place_behind: value.time_gap_place_behind,
            vehicle_model: to_string(&value.vehicle_model),
            vehicle_class: value.vehicle_class,
            vehicle_championship: value.vehicle_championship,
            wheels: { value.wheels }.map(|w| (&w).into()),
        }
    }
}

impl From<&PageWheelTelemetry> for WheelTelemetry {
    fn from(value: &PageWheelTelemetry) -> Self {
        Self {
            suspension_deflection: value.suspension_deflection,
            ride_height: value.ride_height,
            susp_force: value.susp_force,
            brake_temp: value.brake_temp,
            brake_pressure: value.brake_pressure,
            rotation: value.rotation,
            lateral_patch_vel: value.lateral_patch_vel,
            longitudinal_patch_vel: value.longitudinal_patch_vel,
            lateral_ground_vel: value.lateral_ground_vel,
            longitudinal_ground_vel: value.longitudinal_ground_vel,
            camber: value.camber,
            lateral_force: value.lateral_force,
            longitudinal_force: value.longitudinal_force,
            tire_load: value.tire_load,
            grip_fract: value.grip_fract,
            pressure: value.pressure,
            temperature: value.temperature,
            wear: value.wear,
            terrain_name: to_string(&value.terrain_name),
            surface_type: value.surface_type,
            flat: value.flat != 0,
            detached: value.detached != 0,
            static_undeflected_radius: value.static_undeflected_radius,
            vertical_tire_deflection: value.vertical_tire_deflection,
            wheel_ylocation: value.wheel_ylocation,
            toe: value.toe,
            tire_carcass_temperature: value.tire_carcass_temperature,
            tire_inner_layer_temperature: value.tire_inner_layer_temperature,
            optimal_temp: value.optimal_temp,
            compound_index: value.compound_index,
            compound_type: value.compound_type,
        }
    }
}

impl From<&PageScoring> for Scoring {
    fn from(value: &PageScoring) -> Self {
        let scoring_info: ScoringInfo = (&value.scoring_info).into();
        let count = value
            .scoring_info
            .num_vehicles
            .clamp(0, MAX_MAPPED_VEHICLES as i32) as usize;
        Self {
            scoring_info,
            vehicles: value.vehicles[..count].iter().map(Into::into).collect(),
        }
    }
}

impl From<&PageScoringInfo> for ScoringInfo {
    fn from(value: &PageScoringInfo) -> Self {
        Self {
            track_name: to_string(&value.track_name),
            session: value.session,
            current_et: value.current_et,
            end_et: value.end_et,
            max_laps: value.max_laps,
            lap_dist: value.lap_dist,
            num_vehicles: value.num_vehicles,
            game_phase: value.game_phase,
            yellow_flag_state: value.yellow_flag_state,
            sector_flag: value.sector_flag,
            start_light: value.start_light,
            num_red_lights: value.num_red_lights,
            in_realtime: value.in_realtime != 0,
            player_name: to_string(&value.player_name),
            plr_file_name: to_string(&value.plr_file_name),
            dark_cloud: value.dark_cloud,
            raining: value.raining,
            ambient_temp: value.ambient_temp,
            track_temp: value.track_temp,
            wind: value.wind.into(),
            min_path_wetness: value.min_path_wetness,
            max_path_wetness: value.max_path_wetness,
            game_mode: value.game_mode,
            is_password_protected: value.is_password_protected != 0,
            server_port: value.server_port,
            server_public_ip: value.server_public_ip,
            max_players: value.max_players,
            server_name: to_string(&value.server_name),
            start_et: value.start_et,
            avg_path_wetness: value.avg_path_wetness,
            session_time_remaining: value.session_time_remaining,
            time_of_day: value.time_of_day,
            is_fixed_setup: value.is_fixed_setup != 0,
            track_grip_level: value.track_grip_level,
            cloud_coverage: value.cloud_coverage,
            track_limits_steps_per_penalty: value.track_limits_steps_per_penalty,
            track_limits_steps_per_point: value.track_limits_steps_per_point,
        }
    }
}

impl From<&PageVehicleScoring> for VehicleScoring {
    fn from(value: &PageVehicleScoring) -> Self {
        Self {
            id: value.id,
            driver_name: to_string(&value.driver_name),
            vehicle_name: to_string(&value.vehicle_name),
            total_laps: value.total_laps,
            sector: value.sector,
            finish_status: value.finish_status,
            lap_dist: value.lap_dist,
            path_lateral: value.path_lateral,
            track_edge: value.track_edge,
            best_sector1: value.best_sector1,
            best_sector2: value.best_sector2,
            best_lap_time: value.best_lap_time,
            last_sector1: value.last_sector1,
            last_sector2: value.last_sector2,
            last_lap_time: value.last_lap_time,
            cur_sector1: value.cur_sector1,
            cur_sector2: value.cur_sector2,
            num_pitstops: value.num_pitstops,
            num_penalties: value.num_penalties,
            is_player: value.is_player != 0,
            control: value.control,
            in_pits: value.in_pits != 0,
            place: value.place,
            vehicle_class: to_string(&value.vehicle_class),
            time_behind_next: value.time_behind_next,
            laps_behind_next: value.laps_behind_next,
            time_behind_leader: value.time_behind_leader,
            laps_behind_leader: value.laps_behind_leader,
            lap_start_et: value.lap_start_et,
            pos: value.pos.into(),
            local_vel: value.local_vel.into(),
            local_accel: value.local_accel.into(),
            ori: { value.ori }.map(Into::into),
            local_rot: value.local_rot.into(),
            local_rot_accel: value.local_rot_accel.into(),
            headlights: value.headlights,
            pit_state: value.pit_state,
            server_scored: value.server_scored,
            individual_phase: value.individual_phase,
            qualification: value.qualification,
            time_into_lap: value.time_into_lap,
            estimated_lap_time: value.estimated_lap_time,
            pit_group: to_string(&value.pit_group),
            flag: value.flag,
            under_yellow: value.under_yellow != 0,
            count_lap_flag: value.count_lap_flag,
            in_garage_stall: value.in_garage_stall != 0,
            upgrade_pack: value.upgrade_pack,
            pit_lap_dist: value.pit_lap_dist,
            best_lap_sector1: value.best_lap_sector1,
            best_lap_sector2: value.best_lap_sector2,
            steam_id: value.steam_id,
            veh_filename: to_string(&value.veh_filename),
            attack_mode: value.attack_mode,
            fuel_fraction: value.fuel_fraction,
            drs_state: value.drs_state != 0,
        }
    }
}

/// Converts a raw snapshot into owned data.
pub(crate) fn convert(page: &PageObjectOut) -> (Generic, Scoring, Telemetry) {
    (
        (&page.generic).into(),
        (&page.scoring).into(),
        (&page.telemetry).into(),
    )
}
