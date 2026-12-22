# Simple Sketchybar System Stats

![stats_provider](assets/stats_provider.png)

This is a simple event provider for [Sketchybar](https://github.com/FelixKratz/SketchyBar?tab=readme-ov-file) that sends system stats to Sketchybar via the event trigger `system_stats`.

## Installation

### Homebrew

```bash
brew tap joncrangle/tap
brew install sketchybar-system-stats
```

### Prebuilt binaries

You can download a prebuilt binary for Apple Silicon (aarch64) and Intel Macs (x86_64) from the [latest release](https://github.com/joncrangle/sketchybar-system-stats/releases).

### Mise

Install and manage globally with [mise](https://mise.jdx.dev/):

```bash
mise use -g github:joncrangle/sketchybar-system-stats@latest
```

### Build locally

1. [Install the Rust toolchain](https://rustup.rs/).

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

2. Use `cargo` to build the binary:

```bash
git clone https://github.com/joncrangle/sketchybar-system-stats.git
cd sketchybar-system-stats
cargo build --release
```

## CLI usage

Use the `help` command to get usage information:

```console
$ stats_provider --help
A simple system stats event provider for Sketchybar.

Usage: stats_provider [OPTIONS]

Options:
  -a, --all                   Get all stats
  -b, --battery <BATTERY>...  Get battery stats [possible values: percentage, remaining, state, time_to_full]
  -c, --cpu <CPU>...          Get CPU stats [possible values: count, frequency, temperature, usage]
  -d, --disk <DISK>...        Get disk stats [possible values: count, free, total, usage, used]
      --disk-mount <PATH>     Limit disk stats to the volume mounted at PATH (e.g., /). All disks are combined by default
  -g, --gpu <GPU>...          Get GPU stats [possible values: usage]
  -l, --load [<LOAD>...]      Get load averages over 1, 5 and 15 minutes (all if none given) [possible values: one, five, fifteen]
  -m, --memory <MEMORY>...    Get memory stats [possible values: ram_available, ram_total, ram_usage, ram_used, swp_free, swp_total, swp_usage, swp_used]
  -n, --network <NETWORK>...  Network rx/tx in KiB/s. Specify network interfaces (e.g., -n eth0 en0 lo0). At least one is required.
  -s, --system <SYSTEM>...    Get system stats [possible values: arch, distro, host_name, kernel_version, name, os_version, long_os_version]
  -u, --uptime [<UPTIME>...]  Get uptime stats (all units if none given) [possible values: week, day, hour, min, sec]
  -i, --interval <INTERVAL>   Refresh interval in seconds (1-3600) [default: 5]
      --bar <BAR>             Bar name (optional)
      --verbose               Enable verbose output
      --no-units              Output values without units
  -h, --help                  Print help
  -V, --version               Print version
```

Example: trigger event with cpu, disk and ram usage percentages at a refresh interval of 2 seconds:

```bash
stats_provider --cpu usage --disk usage --memory ram_usage --interval 2
```

Example: trigger event with network rx/tx for `en0` at a refresh interval of 3 seconds:

```bash
stats_provider --network en0 --interval 3
```

Example: trigger event with GPU usage and the 1-minute load average:

```bash
stats_provider --gpu usage --load one
# Output: GPU_USAGE="42%" LOAD_AVG_1="4.35"
```

A bare `--load` selects all three load averages. On Macs with more than one GPU, `GPU_USAGE` reports the busiest one, and it is `N/A` when no GPU reports usage.

Only the stats you select are collected on each refresh, so a smaller selection does less work. Disk stats are refreshed about every 30 seconds, or at every interval when it is longer, because reading them is slow.

### Disk Usage

Disk stats combine every mounted local disk, including external drives. Network shares and hidden system volumes are not counted. Use `--disk-mount` to report a single volume instead:

```bash
stats_provider --disk usage free --disk-mount /
```

The path must be the exact mount point shown by `mount`. If no local volume is mounted there, the provider prints a warning at startup and sends no `DISK_*` values until one is. Because of the 30-second refresh, it can take that long for a mounted or ejected disk to be reflected.

### Uptime Usage

The uptime system supports customizable time units. You can specify which units to display:

```bash
# Show all available units (week, day, hour, min, sec)
stats_provider --uptime

# Show specific units only
stats_provider --uptime day min    # Shows "5d 42m"
stats_provider --uptime week hour  # Shows "2w 5h"
```

Available uptime units:

- `week` (w) - weeks
- `day` (d) - days
- `hour` (h) - hours
- `min` (m) - minutes
- `sec` (s) - seconds

Units are automatically sorted from largest to smallest, with intelligent carry-over (e.g., excess hours carry into days).

### Output Format

By default, all numeric values include their units (MHz, °C, %, GB, KiB/s); load averages have no unit. You can output raw numeric values without units using the `--no-units` flag:

```bash
# With units (default)
stats_provider --cpu usage --memory ram_usage
# Output: CPU_USAGE="45%" RAM_USAGE="60%"

# Without units
stats_provider --cpu usage --memory ram_usage --no-units
# Output: CPU_USAGE="45" RAM_USAGE="60"
```

This is useful when you want to process the values programmatically or apply custom formatting in your Sketchybar configuration.

Uptime also respects `--no-units`. Use `--uptime sec --no-units` for a single value in total seconds. With multiple uptime units, the values remain separated by spaces in descending unit order, such as `"1 30"` for one hour and thirty minutes. Zeros after the first value are kept, so one day and five minutes with `--uptime day hour min` is `"1 0 5"`. Leading zeros are dropped, so read the values from the right: `"5"` is five minutes.

### Network Interfaces

Run `ifconfig -l` to list the interfaces you can pass to `--network`. If one does not exist when the provider starts, it prints a warning and keeps running. The interface list is rescanned on every refresh, so an interface that appears later or comes back, such as a VPN tunnel, is picked up automatically. While it is gone, its `NETWORK_RX_*` and `NETWORK_TX_*` values are not sent.

### Verbose Output

Add the `--verbose` flag to see more detailed output:

```console
$ stats_provider --cpu usage --disk usage --memory ram_usage --interval 2 --verbose
SketchyBar Stats Provider is running.
Stats Provider CLI: Cli { all: false, battery: None, cpu: Some(["usage"]), disk: Some(["usage"]), gpu: None, load: None, memory: Some(["ram_usage"]), network: None, system: None, uptime: None, interval: 2, bar: None, verbose: true, no_units: false }
Current message: CPU_USAGE="4%" DISK_USAGE="65%" RAM_USAGE="54%"
Sent to SketchyBar (acknowledged): (Bar: sketchybar): --add event system_stats --trigger system_stats CPU_USAGE="4%" DISK_USAGE="65%" RAM_USAGE="54%"
Current message: CPU_USAGE="6%" DISK_USAGE="65%" RAM_USAGE="54%"
Sent to SketchyBar (acknowledged): (Bar: sketchybar): --add event system_stats --trigger system_stats CPU_USAGE="6%" DISK_USAGE="65%" RAM_USAGE="54%"
Current message: CPU_USAGE="5%" DISK_USAGE="65%" RAM_USAGE="54%"
Sent to SketchyBar (acknowledged): (Bar: sketchybar): --add event system_stats --trigger system_stats CPU_USAGE="5%" DISK_USAGE="65%" RAM_USAGE="54%"
```

A command can be delivered even when its acknowledgment does not arrive within 100 ms. Verbose output reports this as `no acknowledgment received`; the provider does not resend that command. A delivery failure is reported as a warning.

## Usage with Sketchybar

Environment variables that can be provided by the `system_stats` event

| Variable                 | Description                               |
| ------------------------ | ----------------------------------------- |
| `ARCH`                   | System architecture                       |
| `BATTERY_PERCENTAGE`     | Battery charge level %                    |
| `BATTERY_REMAINING`      | Time remaining until empty (min)          |
| `BATTERY_STATE`          | charging, discharging, full, empty, paused, or unknown |
| `BATTERY_TIME_TO_FULL`   | Time until fully charged (min)            |
| `CPU_COUNT`              | Number of CPU cores                       |
| `CPU_FREQUENCY`          | CPU frequency MHz                         |
| `CPU_TEMP`               | CPU temperature °C                        |
| `CPU_USAGE`              | CPU usage %                               |
| `DISK_COUNT`             | Number of disks                           |
| `DISK_FREE`              | Free disk space GB                        |
| `DISK_TOTAL`             | Total disk space GB                       |
| `DISK_USAGE`             | Disk usage %                              |
| `DISK_USED`              | Used disk space GB                        |
| `DISTRO`                 | System distribution                       |
| `GPU_USAGE`              | GPU usage % (busiest GPU)                 |
| `HOST_NAME`              | System host name                          |
| `KERNEL_VERSION`         | System kernel version                     |
| `LOAD_AVG_1`             | Load average over 1 minute                |
| `LOAD_AVG_5`             | Load average over 5 minutes               |
| `LOAD_AVG_15`            | Load average over 15 minutes              |
| `NETWORK_RX_{INTERFACE}` | Received KiB/s from specified interface   |
| `NETWORK_TX_{INTERFACE}` | Transmitted KiB/s from specified interface |
| `OS_VERSION`             | System OS version                         |
| `LONG_OS_VERSION`        | System long OS version                    |
| `RAM_AVAILABLE`          | Available memory GB                       |
| `RAM_TOTAL`              | Total memory GB                           |
| `RAM_USAGE`              | Memory usage %                            |
| `RAM_USED`               | Used memory GB                            |
| `SWP_FREE`               | Free swap GB                              |
| `SWP_TOTAL`              | Total swap GB                             |
| `SWP_USAGE`              | Swap usage %                              |
| `SWP_USED`               | Used swap GB                              |
| `SYSTEM_NAME`            | System name (i.e. Darwin)                 |
| `UPTIME`                 | System uptime (customizable units)        |

`BATTERY_*` variables are not sent on Macs without a battery.

> [!NOTE]
> System stats such as `HOST_NAME`, `SYSTEM_NAME`, and `OS_VERSION` are collected once when the provider starts and included in every update. Items that subscribe later receive them on the next update. The provider also registers `system_stats` before each trigger so it can recover after Sketchybar restarts or reloads.

### `sketchybarrc` file

Run `stats_provider` with desired options by including it in your `sketchybarrc` config:

```bash
killall stats_provider
sketchybar --add event system_stats
# Update with path to stats_provider
stats_provider --cpu usage --disk usage --memory ram_usage &
```

Only one provider runs per bar. A new one waits up to 5 seconds for the previous one to stop, then exits if it is still running, so stop the old one first for changed options to take effect.

Example: use `stats_provider` to add an item `disk_usage`, subscribe to the `system_stats` event and update the `disk_usage` item.

Create the event in your configuration before subscribing items, since the provider starts in the background.

```bash
# Ensure that `stats_provider` is running by invoking it earlier in your `sketchybarrc` file
sketchybar --add item disk_usage right \
           --set disk_usage script="sketchybar --set disk_usage label=\$DISK_USAGE" \
           --subscribe disk_usage system_stats
```

### `SbarLua` module

```lua
sbar.add('event', 'system_stats')
-- Update with path to stats_provider
sbar.exec('killall stats_provider 2>/dev/null; stats_provider --cpu usage --disk usage --memory ram_usage')

-- Subscribe and use the `DISK_USAGE` var
local disk = sbar.add('item', 'disk', {
	position = 'right',
})
disk:subscribe('system_stats', function(env)
	disk:set { label = env.DISK_USAGE }
end)
```

## Why?

I wanted a single simple, lightweight binary to provide stats to Sketchybar.

## Thanks

- [Sketchybar](https://github.com/FelixKratz/SketchyBar) and [SbarLua](https://github.com/FelixKratz/SbarLua)
- [sketchybar-rs](https://github.com/johnallen3d/sketchybar-rs)
