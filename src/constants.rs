use std::time::Duration;

pub const HEARTBEAT_INTERVAL: Duration = Duration::from_secs(15);
pub const HEARTBEAT_TIMEOUT: Duration = Duration::from_secs(10);
pub const RATE_LIMIT_WINDOW: Duration = Duration::from_secs(1);
pub const RATE_LIMIT_MAX_REQUESTS: u32 = 5;
