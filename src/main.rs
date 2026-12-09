use std::collections::HashMap;
use std::fs;
use std::path::Path;

type Row = HashMap<String, String>;

fn parse_csv(input: &str) -> Result<Vec<Row>, String> {
    let mut lines = input.lines().filter(|line| !line.trim().is_empty());
    let headers: Vec<&str> = lines
        .next()
        .ok_or_else(|| "fixture has no header".to_string())?
        .split(',')
        .collect();
    if headers.iter().any(|header| header.trim().is_empty()) {
        return Err("fixture has an empty column name".to_string());
    }

    let mut rows = Vec::new();
    for (line_number, line) in lines.enumerate() {
        let values: Vec<&str> = line.split(',').collect();
        if values.len() != headers.len() {
            return Err(format!(
                "fixture row {} has {} values; expected {}",
                line_number + 2,
                values.len(),
                headers.len()
            ));
        }
        let row = headers
            .iter()
            .zip(values.iter())
            .map(|(header, value)| (header.trim().to_string(), value.trim().to_string()))
            .collect();
        rows.push(row);
    }
    if rows.is_empty() {
        return Err("fixture has no data rows".to_string());
    }
    Ok(rows)
}

fn load_fixture(name: &str) -> Result<Vec<Row>, String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join(name);
    let contents = fs::read_to_string(&path)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    parse_csv(&contents)
}

fn one_row<'a>(name: &str, rows: &'a [Row]) -> Result<&'a Row, String> {
    if rows.len() != 1 {
        return Err(format!("{name} must contain exactly one data row"));
    }
    Ok(&rows[0])
}

fn field<'a>(row: &'a Row, name: &str) -> Result<&'a str, String> {
    row.get(name)
        .map(String::as_str)
        .ok_or_else(|| format!("missing fixture field {name}"))
}

fn integer(row: &Row, name: &str) -> Result<i64, String> {
    field(row, name)?
        .parse::<i64>()
        .map_err(|error| format!("invalid integer in {name}: {error}"))
}

fn local_minutes(datetime: &str) -> Result<i64, String> {
    let (_, time) = datetime
        .split_once('T')
        .ok_or_else(|| format!("expected an ISO timestamp, got {datetime}"))?;
    let hhmm = time
        .get(..5)
        .ok_or_else(|| format!("timestamp has no HH:MM time, got {datetime}"))?;
    let (hour, minute) = hhmm
        .split_once(':')
        .ok_or_else(|| format!("timestamp has no HH:MM time, got {datetime}"))?;
    let hour = hour
        .parse::<i64>()
        .map_err(|error| format!("invalid hour in {datetime}: {error}"))?;
    let minute = minute
        .parse::<i64>()
        .map_err(|error| format!("invalid minute in {datetime}: {error}"))?;
    if hour > 23 || minute > 59 {
        return Err(format!("time out of range in {datetime}"));
    }
    Ok(hour * 60 + minute)
}

fn elapsed_minutes(start: &str, end: &str) -> Result<i64, String> {
    let difference = local_minutes(end)? - local_minutes(start)?;
    Ok(if difference < 0 {
        difference + 24 * 60
    } else {
        difference
    })
}

fn run() -> Result<String, String> {
    let time_cards = load_fixture("time_cards.csv")?;
    let time_card = one_row("time_cards.csv", &time_cards)?;
    let exports = load_fixture("closed_payroll_export.csv")?;
    let export = one_row("closed_payroll_export.csv", &exports)?;
    if field(time_card, "state")? != "clockedOut" {
        return Err("starter time card must be clocked out".to_string());
    }
    if field(export, "state")? != "closed" {
        return Err("starter payroll export must be closed".to_string());
    }

    let elapsed = elapsed_minutes(
        field(time_card, "clockInEvent.dateTime")?,
        field(time_card, "clockOutEvent.dateTime")?,
    )?;
    let break_minutes = elapsed_minutes(
        field(time_card, "breaks.start.dateTime")?,
        field(time_card, "breaks.end.dateTime")?,
    )?;
    if break_minutes > elapsed {
        return Err("break duration exceeds shift duration".to_string());
    }
    let net = elapsed - break_minutes;
    let exported = integer(export, "illustrativeExportedMinutes")?;
    let correction = net - exported;
    let signed_correction = if correction >= 0 {
        format!("+{correction}")
    } else {
        correction.to_string()
    };

    Ok(format!(
        "Graph timeCard {} for {} ({}).\n\
         Elapsed minutes: {}\n\
         Break minutes: {}\n\
         Net worked minutes: {}\n\
         Closed export {} minutes: {}\n\
         Proposed correction: {} minutes.\n\
         Action: HELD; the export is closed and no write was attempted.\n",
        field(time_card, "id")?,
        field(time_card, "userId")?,
        field(time_card, "state")?,
        elapsed,
        break_minutes,
        net,
        field(export, "exportId")?,
        exported,
        signed_correction,
    ))
}

fn main() {
    match run() {
        Ok(output) => print!("{output}"),
        Err(error) => {
            eprintln!("error: {error}");
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checked_in_case_matches_expected_output() {
        assert_eq!(run().unwrap(), include_str!("../expected/output.txt"));
    }
}
