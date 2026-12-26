use std::time::Duration;

pub fn duration_fmt(duration: &Duration) -> String {
  duration_seconds_fmt(duration.as_secs_f64())
}

pub fn duration_seconds_fmt(duration: f64) -> String {
  format!(
    "{:02}:{:02}",
    (duration / 60.0).floor(),
    (duration % 60.0).floor()
  )
}
