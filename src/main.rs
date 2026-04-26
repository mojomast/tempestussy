use clap::{Parser, Subcommand};
use std::fs;
use std::path::PathBuf;
use tempest::*;

#[derive(Parser)]
#[command(name = "tempest")]
#[command(
    version,
    about = "Severe-weather meteorology for anxiety forecasting and storm logs"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Print built-in demo check-ins as JSON.
    Sample {
        /// Print CSV instead of JSON.
        #[arg(long)]
        csv: bool,
    },
    /// Produce a deterministic anxiety-weather forecast.
    Forecast {
        /// Use built-in sample data.
        #[arg(long)]
        sample: bool,
        /// Read check-ins from a JSON or CSV-ish file.
        #[arg(long)]
        file: Option<PathBuf>,
    },
    /// Log one daily weather-balloon sounding and forecast it immediately.
    Log {
        #[arg(long)]
        day: String,
        #[arg(long, default_value_t = 7.0)]
        sleep: f32,
        #[arg(long, default_value_t = 100)]
        caffeine: u32,
        #[arg(long, default_value_t = 5)]
        workload: u8,
        #[arg(long, default_value_t = 3)]
        social: u8,
        #[arg(long, default_value_t = 1)]
        conflict: u8,
        #[arg(long, default_value_t = 2)]
        symptoms: u8,
        #[arg(long, default_value_t = 0)]
        event: u8,
        #[arg(long)]
        days_until_event: Option<u8>,
        #[arg(long, default_value = "manual sounding")]
        notes: String,
    },
    /// Show a seasonal climate report from sample or file data.
    Climate {
        /// Use built-in sample data.
        #[arg(long)]
        sample: bool,
        /// Read check-ins from a JSON or CSV-ish file.
        #[arg(long)]
        file: Option<PathBuf>,
    },
    /// Explain a Tempest meteorology metaphor.
    Explain {
        /// Try: pressure, dew, fronts, supercell, eye.
        #[arg(default_value = "overview")]
        topic: String,
    },
}

fn main() {
    let cli = Cli::parse();
    if let Err(err) = run(cli) {
        eprintln!("tempest: {err}");
        std::process::exit(1);
    }
}

fn run(cli: Cli) -> Result<(), String> {
    match cli.command {
        Commands::Sample { csv } => {
            if csv {
                print_sample_csv();
            } else {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&sample_checkins()).map_err(|e| e.to_string())?
                );
            }
        }
        Commands::Forecast { sample, file } => {
            let checkins = load_checkins(sample, file)?;
            println!("Tempest 3-day anxiety-weather forecast");
            println!("======================================");
            for c in checkins.iter().take(3) {
                print_forecast(c);
            }
        }
        Commands::Log {
            day,
            sleep,
            caffeine,
            workload,
            social,
            conflict,
            symptoms,
            event,
            days_until_event,
            notes,
        } => {
            let c = CheckIn {
                day,
                sleep_hours: sleep,
                caffeine_mg: caffeine,
                workload,
                social_demand: social,
                conflict,
                physical_symptoms: symptoms,
                upcoming_event_intensity: event,
                days_until_event,
                notes,
            };
            println!("Logged weather-balloon sounding for {}", c.day);
            print_forecast(&c);
        }
        Commands::Climate { sample, file } => {
            let checkins = load_checkins(sample, file)?;
            let episodes = if sample {
                sample_episodes()
            } else {
                Vec::new()
            };
            let s = seasonal_climate_summary(&checkins, &episodes);
            println!("Seasonal climate report");
            println!("=======================");
            println!("Soundings: {}", s.check_in_count);
            println!("Storm episodes: {}", s.storm_count);
            println!("Average storm intensity: {:.1}/10", s.average_intensity);
            println!(
                "Average storm duration: {:.0} minutes",
                s.average_duration_minutes
            );
            println!("Storm-day rate: {:.0}%", s.storm_day_rate * 100.0);
            println!("Dominant front: {}", s.dominant_front);
            println!("Hidden trigger candidate: {}", s.hidden_trigger);
            println!("Climate label: {}", s.climate_label);
        }
        Commands::Explain { topic } => println!("{}", lifecycle_explanation(&topic)),
    }
    Ok(())
}

fn load_checkins(sample: bool, file: Option<PathBuf>) -> Result<Vec<CheckIn>, String> {
    if sample || file.is_none() {
        return Ok(sample_checkins());
    }
    let path = file.unwrap();
    let input =
        fs::read_to_string(&path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    if path
        .extension()
        .and_then(|s| s.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("json"))
        || input.trim_start().starts_with('[')
    {
        parse_checkins_json(&input).map_err(|e| format!("invalid JSON check-ins: {e}"))
    } else {
        parse_checkins_csv(&input)
    }
}

fn print_sample_csv() {
    println!("day,sleep_hours,caffeine_mg,workload,social_demand,conflict,physical_symptoms,upcoming_event_intensity,days_until_event,notes");
    for c in sample_checkins() {
        let days = c
            .days_until_event
            .map(|d| d.to_string())
            .unwrap_or_default();
        println!(
            "{},{:.1},{},{},{},{},{},{},{},{}",
            c.day,
            c.sleep_hours,
            c.caffeine_mg,
            c.workload,
            c.social_demand,
            c.conflict,
            c.physical_symptoms,
            c.upcoming_event_intensity,
            days,
            c.notes
        );
    }
}

fn print_forecast(c: &CheckIn) {
    let f = forecast_risk(c);
    println!("\n{} — {}", c.day, c.notes);
    println!(
        "  Risk: {} ({}% storm probability)",
        f.risk_level, f.storm_probability
    );
    println!("  Category: {} | Front: {}", f.storm_category, f.front_type);
    println!(
        "  Pressure: {:.0} | Dew point: {:.0} | Wind shear: {:.0} | Instability: {:.0}",
        f.pressure_index, f.dew_point, f.wind_shear, f.instability_index
    );
    for item in f.guidance {
        println!("  - {item}");
    }
}
