use chrono::{DateTime, Utc};

pub fn age_in_hours(created_at: &str, now: DateTime<Utc>) -> Option<u64> {
    let created = DateTime::parse_from_rfc3339(created_at).ok()?;
    let minutes = now.signed_duration_since(created).num_minutes().max(0);
    Some(((minutes + 59) / 60) as u64)
}

pub fn map_age_hours(created_at: &str) -> Option<u64> {
    age_in_hours(created_at, Utc::now())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(text: &str) -> DateTime<Utc> {
        DateTime::parse_from_rfc3339(text).unwrap().to_utc()
    }

    #[test]
    fn a_map_recorded_just_now_is_zero_hours_old() {
        let now = at("2026-12-01T10:00:00Z");
        assert_eq!(age_in_hours("2026-12-01T10:00:00.000Z", now), Some(0));
    }

    #[test]
    fn a_map_exactly_a_day_old_is_24_hours_old() {
        let now = at("2026-12-02T10:00:00Z");
        assert_eq!(age_in_hours("2026-12-01T10:00:00.000Z", now), Some(24));
    }

    #[test]
    fn any_part_of_an_hour_rounds_up() {
        let now = at("2026-12-02T10:01:00Z");
        assert_eq!(age_in_hours("2026-12-01T10:00:00.000Z", now), Some(25));
    }

    #[test]
    fn a_map_from_the_future_is_zero_hours_old() {
        let now = at("2026-12-01T09:00:00Z");
        assert_eq!(age_in_hours("2026-12-01T10:00:00.000Z", now), Some(0));
    }

    #[test]
    fn an_unreadable_time_has_no_age() {
        assert_eq!(age_in_hours("", at("2026-12-01T10:00:00Z")), None);
    }
}
