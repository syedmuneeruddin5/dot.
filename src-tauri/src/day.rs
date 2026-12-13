use chrono::{Duration, Local, NaiveDate, NaiveDateTime};

/// The date a wall clock belongs to: subtract the start hour, take the date.
/// No offsets, so DST gaps and overlaps cannot change the answer.
pub fn logical_day(now: NaiveDateTime, start_hour: i64) -> NaiveDate {
    (now - Duration::hours(start_hour)).date()
}

pub fn today(start_hour: i64) -> NaiveDate {
    logical_day(Local::now().naive_local(), start_hour)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(text: &str) -> NaiveDateTime {
        NaiveDateTime::parse_from_str(text, "%Y-%m-%d %H:%M").expect("the test timestamp is valid")
    }

    fn day(text: &str) -> NaiveDate {
        NaiveDate::parse_from_str(text, "%Y-%m-%d").expect("the test date is valid")
    }

    #[test]
    fn an_hour_before_the_start_hour_is_the_previous_day() {
        assert_eq!(logical_day(at("2026-12-13 03:59"), 4), day("2026-12-12"));
    }

    #[test]
    fn the_start_hour_itself_is_the_new_day() {
        assert_eq!(logical_day(at("2026-12-13 04:00"), 4), day("2026-12-13"));
    }

    #[test]
    fn late_evening_stays_on_the_same_day() {
        assert_eq!(logical_day(at("2026-12-13 23:59"), 4), day("2026-12-13"));
    }

    #[test]
    fn just_after_midnight_is_the_previous_day() {
        assert_eq!(logical_day(at("2026-12-13 00:00"), 4), day("2026-12-12"));
    }

    #[test]
    fn a_month_end_crosses_into_the_previous_month() {
        assert_eq!(logical_day(at("2026-01-31 02:00"), 4), day("2026-01-30"));
    }

    #[test]
    fn a_year_end_crosses_into_the_previous_year() {
        assert_eq!(logical_day(at("2026-01-01 03:00"), 4), day("2025-12-31"));
    }

    #[test]
    fn a_spring_forward_wall_clock_gap_is_plain_arithmetic() {
        // 02:30 does not exist on this date in many zones; the wall clock still counts.
        assert_eq!(logical_day(at("2026-03-29 02:30"), 4), day("2026-03-28"));
    }

    #[test]
    fn an_autumn_overlap_is_plain_arithmetic() {
        assert_eq!(logical_day(at("2026-10-25 02:30"), 4), day("2026-10-24"));
    }

    #[test]
    fn a_start_hour_of_zero_keeps_the_calendar_date() {
        assert_eq!(logical_day(at("2026-12-13 00:00"), 0), day("2026-12-13"));
        assert_eq!(logical_day(at("2026-12-13 23:59"), 0), day("2026-12-13"));
    }

    #[test]
    fn a_start_hour_of_twenty_three_moves_most_of_the_day_back() {
        assert_eq!(logical_day(at("2026-12-13 23:30"), 23), day("2026-12-13"));
        assert_eq!(logical_day(at("2026-12-13 22:59"), 23), day("2026-12-12"));
    }

    #[test]
    fn raising_the_start_hour_mid_day_produces_the_previous_day() {
        assert_eq!(logical_day(at("2026-12-13 10:00"), 4), day("2026-12-13"));
        assert_eq!(logical_day(at("2026-12-13 10:00"), 12), day("2026-12-12"));
    }

    #[test]
    fn today_uses_the_machine_clock() {
        let start_hour = 4;
        let expected = logical_day(Local::now().naive_local(), start_hour);
        assert_eq!(today(start_hour), expected);
    }
}
