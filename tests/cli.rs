use assert_cmd::Command;
use predicates::str::contains;
use std::fs;

#[test]
fn help_mentions_commands() {
    let mut cmd = Command::cargo_bin("tempest").unwrap();
    cmd.arg("--help")
        .assert()
        .success()
        .stdout(contains("forecast"))
        .stdout(contains("climate"))
        .stdout(contains("explain"));
}

#[test]
fn sample_outputs_json() {
    let mut cmd = Command::cargo_bin("tempest").unwrap();
    cmd.arg("sample")
        .assert()
        .success()
        .stdout(contains("sleep_hours"))
        .stdout(contains("deadline front near"));
}

#[test]
fn forecast_sample_is_deterministic() {
    let mut cmd = Command::cargo_bin("tempest").unwrap();
    cmd.args(["forecast", "--sample"])
        .assert()
        .success()
        .stdout(contains("Tempest 3-day anxiety-weather forecast"))
        .stdout(contains("Risk:"))
        .stdout(contains("Pressure:"));
}

#[test]
fn log_command_forecasts_manual_sounding() {
    let mut cmd = Command::cargo_bin("tempest").unwrap();
    cmd.args([
        "log",
        "--day",
        "Today",
        "--sleep",
        "4.5",
        "--caffeine",
        "240",
        "--workload",
        "9",
        "--social",
        "7",
        "--conflict",
        "6",
        "--symptoms",
        "7",
        "--event",
        "8",
        "--days-until-event",
        "0",
    ])
    .assert()
    .success()
    .stdout(contains("Logged weather-balloon sounding"))
    .stdout(contains("Category:"));
}

#[test]
fn climate_sample_reports_hidden_trigger() {
    let mut cmd = Command::cargo_bin("tempest").unwrap();
    cmd.args(["climate", "--sample"])
        .assert()
        .success()
        .stdout(contains("Seasonal climate report"))
        .stdout(contains("Hidden trigger candidate"));
}

#[test]
fn forecast_reads_csv_file() {
    let dir = std::env::temp_dir();
    let path = dir.join(format!("tempest-checkins-{}.csv", std::process::id()));
    fs::write(&path, "day,sleep_hours,caffeine_mg,workload,social_demand,conflict,physical_symptoms,upcoming_event_intensity,days_until_event,notes\nSun,6,120,6,4,2,3,5,2,file sounding\n").unwrap();

    let mut cmd = Command::cargo_bin("tempest").unwrap();
    cmd.args(["forecast", "--file", path.to_str().unwrap()])
        .assert()
        .success()
        .stdout(contains("file sounding"));
    let _ = fs::remove_file(path);
}
