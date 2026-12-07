use crate::le_mans_ultimate::data::convert;
use crate::le_mans_ultimate::shared_memory_data::{PageObjectOut, MAX_MAPPED_VEHICLES};
use crate::le_mans_ultimate::SimState;
use crate::windows_util::SharedMemory;
use std::ptr::addr_of;
use std::sync::Arc;
use std::time::Duration;

/// Name of the shared memory file created by Le Mans Ultimate.
pub const SHARED_MEMORY_NAME: &str = "LMU_Data";

/// Delay between checks for new data.
const POLL_DELAY: Duration = Duration::from_millis(1);

/// Number of attempts to read a consistent snapshot before accepting whatever was read.
const MAX_CONSISTENCY_RETRIES: usize = 5;

/// Values that change whenever the game publishes new data.
#[derive(Copy, Clone, Debug, PartialEq)]
struct UpdateMarker {
    update_scoring_event: u32,
    update_telemetry_event: u32,
    scoring_current_et: u64,
    player_elapsed_time: u64,
}

/// Client for Le Mans Ultimate's built-in shared memory interface.
///
/// No plugin is required, but "Enable Plugins" must be turned on in the game's
/// Settings -> Gameplay page.
pub struct Client {
    shared_memory: SharedMemory,
    last_marker: Option<UpdateMarker>,
}

impl Client {
    /// Connect to the game, retrying every `retry_delay` until it is running.
    pub async fn connect(retry_delay: Duration) -> Self {
        let name = format!("{SHARED_MEMORY_NAME}\0");
        let shared_memory = SharedMemory::connect(name.as_bytes(), retry_delay).await;
        Self {
            shared_memory,
            last_marker: None,
        }
    }

    /// Wait for the game to publish new data and return a snapshot of it.
    ///
    /// The game keeps the shared memory alive while it is running. While the game is paused or
    /// in menus no new data is published, so this call waits until the session resumes.
    pub async fn next_sim_state(&mut self) -> Option<SimState> {
        loop {
            let marker = self.read_marker();
            if self.last_marker != Some(marker) {
                let page = self.read_snapshot();
                self.last_marker = Some(marker);
                let (generic, scoring, telemetry) = convert(&page);
                return Some(SimState {
                    generic: Arc::new(generic),
                    scoring: Arc::new(scoring),
                    telemetry: Arc::new(telemetry),
                });
            }
            tokio::time::sleep(POLL_DELAY).await;
        }
    }

    fn page_ptr(&self) -> *const PageObjectOut {
        unsafe { self.shared_memory.get() as *const PageObjectOut }
    }

    /// Cheaply read the values that indicate fresh data, without copying the whole buffer.
    fn read_marker(&self) -> UpdateMarker {
        let ptr = self.page_ptr();
        // SAFETY: the mapping is at least `size_of::<PageObjectOut>()` bytes long while the game
        // is running, and every read is unaligned and bounds-checked against the array length.
        unsafe {
            let events = addr_of!((*ptr).generic.events).read_unaligned();
            let scoring_current_et =
                addr_of!((*ptr).scoring.scoring_info.current_et).read_unaligned();
            let player_has_vehicle = addr_of!((*ptr).telemetry.player_has_vehicle).read_unaligned();
            let player_idx =
                addr_of!((*ptr).telemetry.player_vehicle_idx).read_unaligned() as usize;
            let player_elapsed_time = if player_has_vehicle != 0 && player_idx < MAX_MAPPED_VEHICLES
            {
                addr_of!((*ptr).telemetry.vehicles[player_idx].elapsed_time).read_unaligned()
            } else {
                0.0
            };
            UpdateMarker {
                update_scoring_event: events[10],
                update_telemetry_event: events[11],
                scoring_current_et: scoring_current_et.to_bits(),
                player_elapsed_time: player_elapsed_time.to_bits(),
            }
        }
    }

    /// Copy the whole buffer, retrying a few times if the game was in the middle of writing.
    fn read_snapshot(&self) -> Box<PageObjectOut> {
        let mut page = self.copy_page();
        for _ in 0..MAX_CONSISTENCY_RETRIES {
            if page.scoring.scoring_info.num_vehicles == page.telemetry.active_vehicles as i32 {
                break;
            }
            page = self.copy_page();
        }
        page
    }

    fn copy_page(&self) -> Box<PageObjectOut> {
        let mut page = Box::<PageObjectOut>::new_uninit();
        // SAFETY: `PageObjectOut` is plain old data (integers, floats and byte arrays), so any
        // bit pattern is valid, and the mapping holds at least `size_of::<PageObjectOut>()` bytes.
        unsafe {
            std::ptr::copy_nonoverlapping(
                self.page_ptr() as *const u8,
                page.as_mut_ptr() as *mut u8,
                std::mem::size_of::<PageObjectOut>(),
            );
            page.assume_init()
        }
    }
}
