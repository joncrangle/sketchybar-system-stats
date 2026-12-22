use super::{PERCENT, SECONDS_PER_MINUTE, unit};
use starship_battery::{Manager, State};
use std::fmt::Write;

fn battery_state_name(state: State) -> &'static str {
    match state {
        State::Charging => "charging",
        State::Discharging => "discharging",
        State::Full => "full",
        State::Empty => "empty",
        State::Paused => "paused",
        _ => "unknown",
    }
}

/// Returns whether a battery entry describes an installed battery.
///
/// Desktop Macs still list a battery in IOKit, but its full capacity is zero.
fn is_installed(energy_full: f32) -> bool {
    energy_full > 0.0
}

pub fn get_battery_stats(flags: &[&str], no_units: bool, buf: &mut String) {
    let manager = match Manager::new() {
        Ok(m) => m,
        Err(_) => return,
    };

    let Ok(batteries) = manager.batteries() else {
        return;
    };

    let Some(battery) = batteries
        .filter_map(Result::ok)
        .find(|battery| is_installed(battery.energy_full().value))
    else {
        return;
    };

    for &flag in flags {
        match flag {
            "percentage" => {
                let percentage = (battery.state_of_charge().value * PERCENT).round() as u32;
                let unit = unit(no_units, "%");
                let _ = write!(buf, "BATTERY_PERCENTAGE=\"{percentage}{unit}\" ");
            }
            "state" => {
                let state_str = battery_state_name(battery.state());
                let _ = write!(buf, "BATTERY_STATE=\"{state_str}\" ");
            }
            "remaining" => {
                if let Some(time) = battery.time_to_empty() {
                    let mins = time.value as u64 / SECONDS_PER_MINUTE;
                    let unit = unit(no_units, "min");
                    let _ = write!(buf, "BATTERY_REMAINING=\"{mins}{unit}\" ");
                }
            }
            "time_to_full" => {
                if let Some(time) = battery.time_to_full() {
                    let mins = time.value as u64 / SECONDS_PER_MINUTE;
                    let unit = unit(no_units, "min");
                    let _ = write!(buf, "BATTERY_TIME_TO_FULL=\"{mins}{unit}\" ");
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_battery_state_name_maps_paused_state() {
        assert_eq!(battery_state_name(State::Paused), "paused");
    }

    #[test]
    fn test_is_installed_rejects_zero_capacity_placeholder() {
        assert!(!is_installed(0.0));
        assert!(is_installed(180_000.0));
    }

    #[test]
    fn test_get_battery_stats_with_units() {
        let mut buf = String::new();
        get_battery_stats(&["percentage", "state"], false, &mut buf);

        if !buf.is_empty() {
            assert!(buf.contains("BATTERY_PERCENTAGE="));
            assert!(buf.contains("BATTERY_STATE="));
            let value_start = buf
                .find("BATTERY_PERCENTAGE=\"")
                .expect("percentage key present")
                + "BATTERY_PERCENTAGE=\"".len();
            assert!(
                buf[value_start..]
                    .chars()
                    .next()
                    .is_some_and(|c| c.is_ascii_digit()),
                "percentage value must be numeric"
            );
        }
    }

    #[test]
    fn test_get_battery_stats_without_units() {
        let mut buf = String::new();
        get_battery_stats(&["percentage"], true, &mut buf);

        if buf.contains("BATTERY_PERCENTAGE=") {
            assert!(!buf.contains("%"));
        }
    }

    #[test]
    fn test_get_battery_stats_empty_flags() {
        let mut buf = String::new();
        get_battery_stats(&[], false, &mut buf);

        assert_eq!(buf, "");
    }
}
