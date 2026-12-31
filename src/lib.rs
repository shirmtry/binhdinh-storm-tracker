//! Data and calculations used by both the browser and the native tests.
use serde::Deserialize;
use std::collections::BTreeMap;

#[cfg(target_arch = "wasm32")]
mod browser;
pub mod views;

pub const STORAGE_KEY: &str = "htk-storm-checklist-2026";
pub type Checks = BTreeMap<String, bool>;

#[derive(Deserialize)]
pub struct Data {
    pub label: String,
    pub storms: Vec<Storm>,
    pub timeline: Vec<TimeSlot>,
    pub shelters: Vec<Shelter>,
    pub checklist: Vec<Group>,
}

#[derive(Deserialize)]
pub struct Storm {
    pub id: String,
    pub name: String,
    pub color: String,
    pub landfall: String,
    pub track: Vec<Point>,
}

#[derive(Deserialize, Copy, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Past,
    Current,
    Forecast,
}

#[derive(Deserialize)]
pub struct Point {
    pub t: String,
    pub x: u16,
    pub y: u16,
    pub wind: u16,
    pub status: Status,
}

#[derive(Deserialize)]
pub struct TimeSlot {
    pub time: String,
    pub hour: u16,
    pub wind: u16,
    pub level: String,
    pub event: String,
}

#[derive(Deserialize)]
pub struct Shelter {
    pub name: String,
    pub district: String,
    pub address: String,
    pub capacity: u32,
    pub status: String,
    pub phone: String,
}

#[derive(Deserialize)]
pub struct Group {
    pub group: String,
    pub items: Vec<String>,
}

impl Storm {
    pub fn title(&self) -> &str {
        self.name.split(" (").next().unwrap_or_default()
    }

    /// The current point anchors both the solid and dashed paths.
    pub fn polyline(&self, forecast: bool) -> String {
        let omit = if forecast {
            Status::Past
        } else {
            Status::Forecast
        };
        self.track
            .iter()
            .filter(|p| p.status != omit)
            .map(|p| format!("{},{}", p.x, p.y))
            .collect::<Vec<_>>()
            .join(" ")
    }
}

impl Data {
    pub fn load() -> serde_json::Result<Self> {
        serde_json::from_str(include_str!("data/mock.json"))
    }

    /// Preserve the district order of the existing directory.
    pub fn districts(&self) -> Vec<&str> {
        let mut result = vec!["Tất cả"];
        for shelter in &self.shelters {
            if !result.contains(&shelter.district.as_str()) {
                result.push(&shelter.district);
            }
        }
        result
    }

    pub fn in_district(&self, district: &str) -> Vec<&Shelter> {
        self.shelters
            .iter()
            .filter(|s| district == "Tất cả" || s.district == district)
            .collect()
    }

    pub fn progress(&self, checks: &Checks) -> (usize, usize) {
        let keys = self
            .checklist
            .iter()
            .flat_map(|g| g.items.iter().map(|item| g.key(item)));
        keys.fold((0, 0), |(done, total), key| {
            (
                done + usize::from(checks.get(&key) == Some(&true)),
                total + 1,
            )
        })
    }
}

impl Group {
    pub fn key(&self, item: &str) -> String {
        format!("{}::{item}", self.group)
    }
}

pub fn capacity_label(capacity: u32) -> String {
    let mut s = capacity.to_string();
    for pos in (1..s.len()).rev().skip(2).step_by(3) {
        s.insert(pos, '.');
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn track_paths_share_the_current_position() {
        let d = Data::load().unwrap();
        assert_eq!(d.storms.len(), 2);
        for s in &d.storms {
            assert_eq!(s.track.len(), 9);
            let current = s
                .track
                .iter()
                .find(|p| p.status == Status::Current)
                .unwrap();
            let position = format!("{},{}", current.x, current.y);
            assert!(s.polyline(false).ends_with(&position));
            assert!(s.polyline(true).starts_with(&position));
            assert_eq!(
                s.polyline(true).split_whitespace().count()
                    + s.polyline(false).split_whitespace().count(),
                10
            );
        }
    }

    #[test]
    fn timeline_includes_both_endpoints() {
        let data = Data::load().unwrap();
        assert_eq!(
            data.timeline.iter().map(|t| t.hour).collect::<Vec<_>>(),
            (0..=72).step_by(6).collect::<Vec<_>>()
        );
    }

    #[test]
    fn district_filter_preserves_order_and_capacity() {
        let data = Data::load().unwrap();
        assert_eq!(
            data.districts(),
            [
                "Tất cả",
                "Quy Nhơn",
                "Phù Cát",
                "Hoài Nhơn",
                "Tuy Phước",
                "An Nhơn",
                "An Lão",
                "Vĩnh Thạnh"
            ]
        );
        assert_eq!(data.in_district("Tất cả").len(), 20);
        let city = data.in_district("Quy Nhơn");
        assert_eq!(city.len(), 6);
        assert_eq!(
            capacity_label(city.iter().map(|s| s.capacity).sum()),
            "3.800"
        );
        assert_eq!(capacity_label(1_000_054), "1.000.054");
        assert_eq!(capacity_label(999), "999");
        assert!(data.in_district("unknown").is_empty());
    }

    #[test]
    fn existing_storage_keys_are_compatible_and_unknown_entries_do_not_count() {
        let data = Data::load().unwrap();
        let mut checks: Checks = serde_json::from_str(
            r#"{"obsolete":true,"Trước bão 12h::Ngắt cầu dao điện khu vực dễ ngập, khóa bình gas":true}"#,
        )
        .unwrap();
        assert_eq!(data.progress(&checks), (1, 13));
        for group in &data.checklist {
            for item in &group.items {
                checks.insert(group.key(item), true);
            }
        }
        let saved = serde_json::to_string(&checks).unwrap();
        assert_eq!(
            data.progress(&serde_json::from_str(&saved).unwrap()),
            (13, 13)
        );
    }

    #[test]
    fn point_details_use_the_selected_storm_and_reject_invalid_coordinates() {
        let d = Data::load().unwrap();
        for storm in &d.storms {
            for (index, point) in storm.track.iter().enumerate() {
                let info = views::point_info(&d, &storm.id, index)
                    .unwrap()
                    .into_string();
                assert!(info.contains(&storm.name));
                assert!(info.contains(&point.t));
                assert!(info.contains(&format!("Gió {} km/h", point.wind)));
                assert!(info.contains(match point.status {
                    Status::Past => "Vị trí đã qua",
                    Status::Current => "Vị trí hiện tại",
                    Status::Forecast => "Dự báo",
                }));
            }
            assert!(views::point_info(&d, &storm.id, storm.track.len()).is_none());
        }
        assert!(views::point_info(&d, "unknown", 0).is_none());
    }

    #[test]
    fn malformed_track_status_is_rejected() {
        let json = include_str!("data/mock.json").replacen("forecast", "unexpected", 1);
        assert!(serde_json::from_str::<Data>(&json).is_err());
    }

    #[test]
    fn generated_views_escape_dynamic_text_and_attribute_values() {
        let mut d = Data::load().unwrap();
        d.shelters[0].name = "<b>name</b>".into();
        d.checklist[0].items[0] = "\" onclick=\"evil()".into();
        let markup = views::tracker(&d, &Checks::new()).into_string();
        assert!(markup.contains("&lt;b&gt;name&lt;/b&gt;"));
        assert!(!markup.contains("onclick=\"evil()"));
    }
}
