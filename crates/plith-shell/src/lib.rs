//! The notch window: hit testing, input, hover, topmost handling, fullscreen detection, OLE drag and drop and the tray.

mod away;
mod drag_in;
pub mod drag_out;
mod foreground;
mod handles;
pub mod hit;
pub mod hotkeys;
pub mod island_publisher;
pub mod known_games;
pub mod poster;
pub mod process;
mod sampler;
pub mod setup_window;
pub mod sheet_window;
mod suppress;
pub mod timer;
mod topmost;
mod tray;
pub mod window;

pub use away::{AwayHandle, CLICK_THROUGH_LAYERED};
pub use drag_out::{DragOutReport, start as start_drag_out};
pub use foreground::{ForegroundFacts, ForegroundHandle, quns_now};
pub use island_publisher::{IslandPublisher, PublishError};
pub use known_games::KnownGames;
pub use plith_monitor::{
    Listed, MonitorInfo, Resolved, is_remote_session, list as list_monitors, monitor_for,
    primary_monitor,
};
pub use poster::{QuitHandle, ShapePoster, UiWaker};
pub use process::{init_process, init_ui_thread, uninit_ui_thread, user_busy};
pub use timer::{FIRST_APP_TIMER, TimerHandle};
pub use tray::TrayHandle;
pub use window::display::DisplayChooser;
pub use window::{Shell, ShellEvent, guard, run_message_loop};
