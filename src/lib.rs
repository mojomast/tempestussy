//! Core engine for Tempest: severe-weather meteorology metaphors for anxiety management.
//!
//! The library is intentionally deterministic and side-effect free so the CLI can stay thin.

use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RiskLevel {
    Clear,
    Watch,
    Advisory,
    Warning,
    Emergency,
}

impl fmt::Display for RiskLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            RiskLevel::Clear => "Clear",
            RiskLevel::Watch => "Watch",
            RiskLevel::Advisory => "Advisory",
            RiskLevel::Warning => "Warning",
            RiskLevel::Emergency => "Emergency",
        };
        write!(f, "{text}")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StormCategory {
    Calm,
    Rumble,
    Thunderstorm,
    SevereStorm,
    Supercell,
}

impl fmt::Display for StormCategory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            StormCategory::Calm => "Calm",
            StormCategory::Rumble => "Rumble",
            StormCategory::Thunderstorm => "Thunderstorm",
            StormCategory::SevereStorm => "Severe Storm",
            StormCategory::Supercell => "Supercell",
        };
        write!(f, "{text}")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FrontType {
    None,
    WarmFront,
    ColdFront,
    OccludedFront,
    StationaryFront,
}

impl fmt::Display for FrontType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            FrontType::None => "No front",
            FrontType::WarmFront => "Warm front",
            FrontType::ColdFront => "Cold front",
            FrontType::OccludedFront => "Occluded front",
            FrontType::StationaryFront => "Stationary front",
        };
        write!(f, "{text}")
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CheckIn {
    pub day: String,
    pub sleep_hours: f32,
    pub caffeine_mg: u32,
    pub workload: u8,
    pub social_demand: u8,
    pub conflict: u8,
    pub physical_symptoms: u8,
    pub upcoming_event_intensity: u8,
    pub days_until_event: Option<u8>,
    pub notes: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StormEpisode {
    pub day: String,
    pub intensity: u8,
    pub duration_minutes: u16,
    pub trigger: String,
    pub crash_intensity: u8,
    pub observed: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Forecast {
    pub pressure_index: f32,
    pub instability_index: f32,
    pub dew_point: f32,
    pub wind_shear: f32,
    pub front_type: FrontType,
    pub storm_category: StormCategory,
    pub risk_level: RiskLevel,
    pub storm_probability: u8,
    pub guidance: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ClimateSummary {
    pub check_in_count: usize,
    pub storm_count: usize,
    pub average_intensity: f32,
    pub average_duration_minutes: f32,
    pub storm_day_rate: f32,
    pub dominant_front: FrontType,
    pub hidden_trigger: String,
    pub climate_label: String,
}

/// Built-in weather-balloon soundings for demos and tests.
pub fn sample_checkins() -> Vec<CheckIn> {
    vec![
        CheckIn {
            day: "Mon".into(),
            sleep_hours: 7.5,
            caffeine_mg: 80,
            workload: 3,
            social_demand: 2,
            conflict: 1,
            physical_symptoms: 1,
            upcoming_event_intensity: 2,
            days_until_event: Some(5),
            notes: "steady skies".into(),
        },
        CheckIn {
            day: "Tue".into(),
            sleep_hours: 6.2,
            caffeine_mg: 140,
            workload: 5,
            social_demand: 4,
            conflict: 2,
            physical_symptoms: 3,
            upcoming_event_intensity: 4,
            days_until_event: Some(3),
            notes: "clouds building".into(),
        },
        CheckIn {
            day: "Wed".into(),
            sleep_hours: 5.0,
            caffeine_mg: 220,
            workload: 8,
            social_demand: 7,
            conflict: 6,
            physical_symptoms: 5,
            upcoming_event_intensity: 8,
            days_until_event: Some(1),
            notes: "deadline front near".into(),
        },
        CheckIn {
            day: "Thu".into(),
            sleep_hours: 4.5,
            caffeine_mg: 260,
            workload: 9,
            social_demand: 8,
            conflict: 8,
            physical_symptoms: 7,
            upcoming_event_intensity: 9,
            days_until_event: Some(0),
            notes: "active supercell risk".into(),
        },
    ]
}

pub fn sample_episodes() -> Vec<StormEpisode> {
    vec![
        StormEpisode {
            day: "Tue".into(),
            intensity: 4,
            duration_minutes: 25,
            trigger: "meeting uncertainty".into(),
            crash_intensity: 3,
            observed: true,
        },
        StormEpisode {
            day: "Thu".into(),
            intensity: 8,
            duration_minutes: 55,
            trigger: "deadline confrontation".into(),
            crash_intensity: 7,
            observed: true,
        },
        StormEpisode {
            day: "Sat".into(),
            intensity: 5,
            duration_minutes: 35,
            trigger: "travel planning".into(),
            crash_intensity: 4,
            observed: false,
        },
    ]
}

fn clamp01_to_100(value: f32) -> f32 {
    value.clamp(0.0, 100.0)
}

/// Barometric pressure index: higher means heavier total stress load.
pub fn barometric_pressure_index(c: &CheckIn) -> f32 {
    let sleep_debt = ((8.0 - c.sleep_hours).max(0.0) / 8.0) * 100.0;
    let caffeine = (c.caffeine_mg as f32 / 400.0) * 100.0;
    let workload = c.workload as f32 * 10.0;
    let conflict = c.conflict as f32 * 10.0;
    let symptoms = c.physical_symptoms as f32 * 10.0;
    clamp01_to_100(
        sleep_debt * 0.28 + caffeine * 0.12 + workload * 0.25 + conflict * 0.20 + symptoms * 0.15,
    )
}

/// Wind shear: conflicting demands and social/workload mismatch create turbulence.
pub fn wind_shear_index(c: &CheckIn) -> f32 {
    let demand_gap = (c.workload as i16 - c.social_demand as i16).unsigned_abs() as f32 * 6.0;
    let stacked_demands =
        (c.workload as f32 + c.social_demand as f32 + c.conflict as f32) / 30.0 * 100.0;
    clamp01_to_100(demand_gap * 0.35 + stacked_demands * 0.65)
}

/// Dew point analogy: threshold at which anxiety condenses into visible body symptoms.
pub fn dew_point_index(c: &CheckIn) -> f32 {
    let symptoms = c.physical_symptoms as f32 * 10.0;
    let sleep_debt = ((7.0 - c.sleep_hours).max(0.0) / 7.0) * 100.0;
    let event = c.upcoming_event_intensity as f32 * 10.0;
    clamp01_to_100(symptoms * 0.50 + sleep_debt * 0.20 + event * 0.30)
}

/// Instability: the storm potential created by pressure, dew point, shear, and fronts.
pub fn instability_index(c: &CheckIn) -> f32 {
    let pressure = barometric_pressure_index(c);
    let shear = wind_shear_index(c);
    let dew = dew_point_index(c);
    let front_boost = match c.days_until_event {
        Some(0) => 18.0,
        Some(1) => 14.0,
        Some(2..=3) => 8.0,
        Some(_) => 2.0,
        None => 0.0,
    };
    clamp01_to_100(pressure * 0.38 + shear * 0.24 + dew * 0.28 + front_boost)
}

pub fn classify_front(c: &CheckIn) -> FrontType {
    match c.days_until_event {
        None if c.conflict <= 2 && c.upcoming_event_intensity <= 2 => FrontType::None,
        Some(0) if c.upcoming_event_intensity >= 7 || c.conflict >= 7 => FrontType::ColdFront,
        Some(1..=3) if c.upcoming_event_intensity >= 5 => FrontType::WarmFront,
        Some(0..=2) if c.upcoming_event_intensity >= 6 && c.conflict >= 5 => {
            FrontType::OccludedFront
        }
        _ if c.workload >= 6 || c.social_demand >= 6 => FrontType::StationaryFront,
        _ => FrontType::None,
    }
}

pub fn storm_category(instability: f32) -> StormCategory {
    match instability {
        x if x < 25.0 => StormCategory::Calm,
        x if x < 45.0 => StormCategory::Rumble,
        x if x < 65.0 => StormCategory::Thunderstorm,
        x if x < 82.0 => StormCategory::SevereStorm,
        _ => StormCategory::Supercell,
    }
}

pub fn risk_level(instability: f32) -> RiskLevel {
    match instability {
        x if x < 25.0 => RiskLevel::Clear,
        x if x < 45.0 => RiskLevel::Watch,
        x if x < 65.0 => RiskLevel::Advisory,
        x if x < 82.0 => RiskLevel::Warning,
        _ => RiskLevel::Emergency,
    }
}

pub fn forecast_risk(c: &CheckIn) -> Forecast {
    let pressure = barometric_pressure_index(c);
    let shear = wind_shear_index(c);
    let dew = dew_point_index(c);
    let instability = instability_index(c);
    let front = classify_front(c);
    let category = storm_category(instability);
    let risk = risk_level(instability);
    let probability = (instability * 0.85 + pressure * 0.15)
        .round()
        .clamp(0.0, 99.0) as u8;
    let mut guidance = Vec::new();
    if pressure >= 55.0 {
        guidance.push(
            "Lower the pressure: protect sleep, reduce optional tasks, and eat something steady."
                .into(),
        );
    }
    if shear >= 55.0 {
        guidance.push(
            "Reduce wind shear: name the competing demands and choose one next action.".into(),
        );
    }
    if dew >= 60.0 {
        guidance.push(
            "Dew point is high: start body-first care before symptoms condense further.".into(),
        );
    }
    if matches!(
        category,
        StormCategory::Supercell | StormCategory::SevereStorm
    ) {
        guidance.push("Storm chasing mode: observe sensations like data, not danger; look for the eye of the storm.".into());
    }
    if guidance.is_empty() {
        guidance.push("Skies are workable: keep the daily weather-balloon check-in habit.".into());
    }
    Forecast {
        pressure_index: pressure,
        instability_index: instability,
        dew_point: dew,
        wind_shear: shear,
        front_type: front,
        storm_category: category,
        risk_level: risk,
        storm_probability: probability,
        guidance,
    }
}

pub fn seasonal_climate_summary(checkins: &[CheckIn], episodes: &[StormEpisode]) -> ClimateSummary {
    let storm_count = episodes.len();
    let avg_intensity = if storm_count == 0 {
        0.0
    } else {
        episodes.iter().map(|e| e.intensity as f32).sum::<f32>() / storm_count as f32
    };
    let avg_duration = if storm_count == 0 {
        0.0
    } else {
        episodes
            .iter()
            .map(|e| e.duration_minutes as f32)
            .sum::<f32>()
            / storm_count as f32
    };
    let storm_day_rate = if checkins.is_empty() {
        0.0
    } else {
        storm_count as f32 / checkins.len() as f32
    };

    let mut counts = [0usize; 5];
    for c in checkins {
        let idx = match classify_front(c) {
            FrontType::None => 0,
            FrontType::WarmFront => 1,
            FrontType::ColdFront => 2,
            FrontType::OccludedFront => 3,
            FrontType::StationaryFront => 4,
        };
        counts[idx] += 1;
    }
    let max_idx = counts
        .iter()
        .enumerate()
        .max_by_key(|(_, count)| *count)
        .map(|(i, _)| i)
        .unwrap_or(0);
    let dominant_front = match max_idx {
        1 => FrontType::WarmFront,
        2 => FrontType::ColdFront,
        3 => FrontType::OccludedFront,
        4 => FrontType::StationaryFront,
        _ => FrontType::None,
    };

    let hidden_trigger = infer_hidden_trigger(checkins, episodes);
    let climate_label = if avg_intensity >= 7.0 || storm_day_rate > 0.6 {
        "active severe season"
    } else if avg_intensity >= 4.0 || storm_day_rate > 0.25 {
        "changeable spring pattern"
    } else {
        "quiet high-pressure season"
    }
    .to_string();

    ClimateSummary {
        check_in_count: checkins.len(),
        storm_count,
        average_intensity: avg_intensity,
        average_duration_minutes: avg_duration,
        storm_day_rate,
        dominant_front,
        hidden_trigger,
        climate_label,
    }
}

fn infer_hidden_trigger(checkins: &[CheckIn], episodes: &[StormEpisode]) -> String {
    if episodes
        .iter()
        .any(|e| e.trigger.to_lowercase().contains("deadline"))
        || checkins.iter().any(|c| c.workload >= 8)
    {
        "workload/deadline stacking".into()
    } else if checkins.iter().any(|c| c.conflict >= 7) {
        "conflict cold fronts".into()
    } else if checkins.iter().any(|c| c.sleep_hours < 6.0) {
        "sleep-debt pressure falls".into()
    } else if episodes
        .iter()
        .any(|e| e.trigger.to_lowercase().contains("travel"))
    {
        "anticipatory warm fronts".into()
    } else {
        "no dominant hidden trigger yet; collect more soundings".into()
    }
}

pub fn parse_checkins_json(input: &str) -> Result<Vec<CheckIn>, serde_json::Error> {
    serde_json::from_str(input)
}

/// Parse a simple CSV-ish format with a header:
/// day,sleep_hours,caffeine_mg,workload,social_demand,conflict,physical_symptoms,upcoming_event_intensity,days_until_event,notes
pub fn parse_checkins_csv(input: &str) -> Result<Vec<CheckIn>, String> {
    let mut rows = Vec::new();
    for (line_no, raw) in input.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line_no == 0 && line.to_lowercase().starts_with("day,") {
            continue;
        }
        let parts: Vec<&str> = line.splitn(10, ',').collect();
        if parts.len() < 10 {
            return Err(format!(
                "line {} has {} columns; expected 10",
                line_no + 1,
                parts.len()
            ));
        }
        rows.push(CheckIn {
            day: parts[0].trim().to_string(),
            sleep_hours: parts[1]
                .trim()
                .parse()
                .map_err(|_| format!("line {} invalid sleep_hours", line_no + 1))?,
            caffeine_mg: parts[2]
                .trim()
                .parse()
                .map_err(|_| format!("line {} invalid caffeine_mg", line_no + 1))?,
            workload: parts[3]
                .trim()
                .parse()
                .map_err(|_| format!("line {} invalid workload", line_no + 1))?,
            social_demand: parts[4]
                .trim()
                .parse()
                .map_err(|_| format!("line {} invalid social_demand", line_no + 1))?,
            conflict: parts[5]
                .trim()
                .parse()
                .map_err(|_| format!("line {} invalid conflict", line_no + 1))?,
            physical_symptoms: parts[6]
                .trim()
                .parse()
                .map_err(|_| format!("line {} invalid physical_symptoms", line_no + 1))?,
            upcoming_event_intensity: parts[7]
                .trim()
                .parse()
                .map_err(|_| format!("line {} invalid upcoming_event_intensity", line_no + 1))?,
            days_until_event: if parts[8].trim().is_empty() {
                None
            } else {
                Some(
                    parts[8]
                        .trim()
                        .parse()
                        .map_err(|_| format!("line {} invalid days_until_event", line_no + 1))?,
                )
            },
            notes: parts[9].trim().to_string(),
        });
    }
    Ok(rows)
}

pub fn lifecycle_explanation(topic: &str) -> String {
    match topic.to_lowercase().as_str() {
        "pressure" | "barometric" => "Barometric pressure = total stress load. Sleep debt, workload, conflict, caffeine, and body symptoms push the index upward.".into(),
        "dew" | "dewpoint" | "dew-point" => "Dew point = the threshold where anxiety condenses into visible symptoms. High dew point means intervene through the body early.".into(),
        "front" | "fronts" => "Warm fronts are gradual anticipatory buildup; cold fronts are sudden triggers; occluded fronts combine both.".into(),
        "supercell" | "storm" => "Supercell lifecycle: cumulus buildup, organizing rotation, mature peak, dissipating rain-out, aftermath/downburst. Each phase passes.".into(),
        "eye" => "Eye of the storm = a learnable calm center: slow exhale, orient to the room, label sensations as weather data, and wait for outflow.".into(),
        _ => "Tempest maps anxiety to weather: pressure (stress load), fronts (triggers), wind shear (conflicting demands), dew point (symptom threshold), and storm category (episode risk).".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn low() -> CheckIn {
        sample_checkins()[0].clone()
    }
    fn high() -> CheckIn {
        sample_checkins()[3].clone()
    }

    #[test]
    fn pressure_increases_with_stress() {
        assert!(barometric_pressure_index(&high()) > barometric_pressure_index(&low()));
    }

    #[test]
    fn pressure_is_clamped() {
        let mut c = high();
        c.sleep_hours = 0.0;
        c.caffeine_mg = 2000;
        c.workload = 10;
        c.conflict = 10;
        c.physical_symptoms = 10;
        assert!(barometric_pressure_index(&c) <= 100.0);
    }

    #[test]
    fn wind_shear_detects_conflicting_demands() {
        let h = high();
        assert!(wind_shear_index(&h) > 50.0);
    }

    #[test]
    fn dew_point_uses_body_symptoms() {
        let mut c = low();
        let base = dew_point_index(&c);
        c.physical_symptoms = 9;
        assert!(dew_point_index(&c) > base);
    }

    #[test]
    fn instability_boosts_for_immediate_event() {
        let mut c = low();
        let base = instability_index(&c);
        c.days_until_event = Some(0);
        c.upcoming_event_intensity = 9;
        assert!(instability_index(&c) > base);
    }

    #[test]
    fn classify_warm_front_for_approaching_event() {
        let c = sample_checkins()[2].clone();
        assert_eq!(classify_front(&c), FrontType::WarmFront);
    }

    #[test]
    fn classify_cold_front_for_today_trigger() {
        assert_eq!(classify_front(&high()), FrontType::ColdFront);
    }

    #[test]
    fn storm_categories_have_thresholds() {
        assert_eq!(storm_category(10.0), StormCategory::Calm);
        assert_eq!(storm_category(50.0), StormCategory::Thunderstorm);
        assert_eq!(storm_category(90.0), StormCategory::Supercell);
    }

    #[test]
    fn risk_levels_have_thresholds() {
        assert_eq!(risk_level(10.0), RiskLevel::Clear);
        assert_eq!(risk_level(70.0), RiskLevel::Warning);
        assert_eq!(risk_level(90.0), RiskLevel::Emergency);
    }

    #[test]
    fn forecast_contains_guidance() {
        assert!(!forecast_risk(&high()).guidance.is_empty());
    }

    #[test]
    fn climate_summary_finds_trigger() {
        let s = seasonal_climate_summary(&sample_checkins(), &sample_episodes());
        assert_eq!(s.storm_count, 3);
        assert!(s.hidden_trigger.contains("workload"));
    }

    #[test]
    fn csv_parser_reads_rows() {
        let csv = "day,sleep_hours,caffeine_mg,workload,social_demand,conflict,physical_symptoms,upcoming_event_intensity,days_until_event,notes\nSun,7,100,4,3,1,2,3,2,ok";
        let rows = parse_checkins_csv(csv).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].day, "Sun");
    }

    #[test]
    fn json_parser_reads_sample() {
        let json = serde_json::to_string(&sample_checkins()).unwrap();
        assert_eq!(parse_checkins_json(&json).unwrap().len(), 4);
    }

    #[test]
    fn explanations_are_topic_specific() {
        assert!(lifecycle_explanation("eye").contains("calm center"));
    }
}
