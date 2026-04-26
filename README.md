# Tempest

Tempest is a Rust CLI that turns anxiety tracking into severe-weather meteorology. It helps a user read their own conditions with weather-balloon check-ins, forecast storm risk, name fronts, and review longer-term climate patterns.

This is not medical software and does not diagnose or treat anxiety. It is a reflective planning aid and metaphor-driven journaling tool.

## Features

- Data models for daily check-ins, storm episodes, forecasts, risk levels, fronts, pressure, dew point, and wind shear.
- Pure Rust calculations for:
  - barometric pressure index (overall stress load)
  - wind shear (conflicting demands)
  - dew point (symptom condensation threshold)
  - instability index
  - storm category
  - forecast risk
  - front type
  - seasonal climate summary
- Friendly CLI commands: `sample`, `forecast`, `log`, `climate`, and `explain`.
- Built-in deterministic sample data for demos under 30 seconds.
- JSON and simple CSV-ish file input for check-ins.
- Unit and integration tests.

## Install / Run

```bash
export PATH="$HOME/.cargo/bin:$PATH"
cargo run -- --help
cargo run -- sample
cargo run -- forecast --sample
cargo run -- climate --sample
cargo run -- explain supercell
```

Build a release binary:

```bash
cargo build --release
./target/release/tempest forecast --sample
```

Install locally:

```bash
cargo install --path .
tempest forecast --sample
```

## CLI Usage

### Print sample check-ins

```bash
tempest sample
```

CSV format:

```bash
tempest sample --csv
```

### Forecast from sample data

```bash
tempest forecast --sample
```

### Forecast from a file

JSON files should contain an array of check-ins with these fields:

```json
[
  {
    "day": "Sun",
    "sleep_hours": 6.0,
    "caffeine_mg": 120,
    "workload": 6,
    "social_demand": 4,
    "conflict": 2,
    "physical_symptoms": 3,
    "upcoming_event_intensity": 5,
    "days_until_event": 2,
    "notes": "file sounding"
  }
]
```

Run:

```bash
tempest forecast --file checkins.json
```

CSV-ish files use this header:

```csv
day,sleep_hours,caffeine_mg,workload,social_demand,conflict,physical_symptoms,upcoming_event_intensity,days_until_event,notes
Sun,6,120,6,4,2,3,5,2,file sounding
```

Run:

```bash
tempest forecast --file checkins.csv
```

### Log a single sounding

```bash
tempest log \
  --day Today \
  --sleep 5.5 \
  --caffeine 180 \
  --workload 8 \
  --social 6 \
  --conflict 3 \
  --symptoms 5 \
  --event 7 \
  --days-until-event 1 \
  --notes "presentation front approaching"
```

### Climate report

```bash
tempest climate --sample
```

For file-based check-ins, episodes are not loaded yet; the climate report summarizes soundings and reports zero episode count:

```bash
tempest climate --file checkins.csv
```

### Explain the metaphor

```bash
tempest explain pressure
tempest explain dew
tempest explain fronts
tempest explain supercell
tempest explain eye
```

## Meteorology Mapping

| Weather concept | Tempest meaning |
| --- | --- |
| Barometric pressure | Overall stress load from sleep debt, workload, conflict, caffeine, and symptoms |
| Warm front | Gradual anticipatory buildup before an event |
| Cold front | Sudden trigger or same-day high-intensity event |
| Occluded front | Gradual buildup plus sudden conflict |
| Wind shear | Competing demands that create emotional turbulence |
| Dew point | Threshold where anxiety condenses into physical symptoms |
| Supercell | Severe, organized anxiety episode with a lifecycle |
| Eye of the storm | Calm center trained through observation, orientation, and slow exhale |

## Test

```bash
export PATH="$HOME/.cargo/bin:$PATH"
cargo test
cargo build --release
cargo run -- sample
cargo run -- forecast --sample
```

## Project Structure

- `src/lib.rs` — deterministic domain models and forecast/climate calculations.
- `src/main.rs` — thin `clap` CLI wrapper.
- `tests/cli.rs` — integration tests for the binary.
