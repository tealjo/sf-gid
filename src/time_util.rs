use git2::Time;

pub fn format_time(git_time: Time) -> String {
    let offset_seconds = (git_time.offset_minutes() * 60) as i64;
    let local_timestamp = git_time.seconds() + offset_seconds;

    let total_days = (local_timestamp / 86400) as i32;

    // Shift epoch from Jan 1, 1970 to march 1, 0000 to simplify leap year calcualtion
    let days_shifted = total_days + 719468;

    // Compute the 400-year era cycle
    let era = (if days_shifted >= 0 {
        days_shifted
    } else {
        days_shifted - 146096
    }) / 146097;
    let day_of_era = days_shifted - (era * 146097);

    let year_of_era =
        (day_of_era - (day_of_era / 1460) + (day_of_era / 36524) - (day_of_era / 146096)) / 365;
    let mut year = year_of_era + (era * 400);

    // day of year relative to march
    let day_of_year = day_of_era - ((365 * year_of_era) + (year_of_era / 4) - (year_of_era / 100));

    let month_shifted = ((5 * day_of_year) + 2) / 153;
    let day = day_of_year - (((153 * month_shifted) + 2) / 5) + 1;

    // Shift back to the standard Gregorian calendar order
    let mut month = month_shifted + 3;
    if month > 12 {
        month -= 12;
        year += 1;
    }

    let time = get_utc_time(&local_timestamp);

    format!("{day:02}-{month:02}-{year:04} {time}")
}

fn get_utc_time(timestamp: &i64) -> String {
    let seconds = timestamp % 60;
    let total_minutes = timestamp / 60;
    let minutes = total_minutes % 60;
    let total_hours = total_minutes / 60;
    let hours = total_hours % 24;

    format!("{hours:02}:{minutes:02}:{seconds:02}")
}
