use std::time::{SystemTime, UNIX_EPOCH};

pub fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(1_766_592_000)
}

pub fn now_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(1_766_592_000_000)
}

/// Howard Hinnant's civil-from-days algorithm (zero external chrono bloat).
pub fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (y + if m <= 2 { 1 } else { 0 }, m as u32, d as u32)
}

pub fn iso_date_plus_days(days_ahead: i64) -> String {
    let days = (now_secs() as i64) / 86_400 + days_ahead;
    let (y, m, d) = civil_from_days(days);
    format!("{y:04}-{m:02}-{d:02}")
}

pub fn short_date_plus_days(days_ahead: i64) -> String {
    let days = (now_secs() as i64) / 86_400 + days_ahead;
    let (_, m, d) = civil_from_days(days);
    let dow = ((days + 4).rem_euclid(7)) as usize;
    const DOW: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
    const MON: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let mon = MON.get((m.saturating_sub(1)) as usize).unwrap_or(&"Jan");
    format!("{}, {mon} {d}", DOW[dow])
}

pub fn date_from_secs(secs: u64) -> String {
    let (y, m, d) = civil_from_days((secs as i64) / 86_400);
    format!("{m}/{d}/{y}")
}

pub fn time_from_secs(secs: u64) -> String {
    let tod = secs % 86_400;
    let h = tod / 3600;
    let m = (tod % 3600) / 60;
    let s = tod % 60;
    format!("{h:02}:{m:02}:{s:02}")
}

pub fn format_commas(mut n: u64) -> String {
    if n == 0 {
        return "0".to_owned();
    }
    let mut parts = Vec::new();
    while n > 0 {
        parts.push(n % 1000);
        n /= 1000;
    }
    let mut out = String::new();
    for (i, part) in parts.iter().rev().enumerate() {
        if i == 0 {
            out.push_str(&part.to_string());
        } else {
            out.push_str(&format!(",{part:03}"));
        }
    }
    out
}

pub fn format_qc(amount: i64) -> String {
    if amount < 0 {
        format!("-{} QC", format_commas(amount.unsigned_abs()))
    } else {
        format!("{} QC", format_commas(amount as u64))
    }
}

/// Formats numbers using the Indian numbering system (`12,000`, `1,25,000`, `12,50,000`).
pub fn format_inr_commas(n: u64) -> String {
    let s = n.to_string();
    let len = s.len();
    if len <= 3 {
        return s;
    }
    let last3 = &s[len - 3..];
    let rest = &s[..len - 3];
    let mut out = String::with_capacity(len + len / 2);
    let mut first_len = rest.len() % 2;
    if first_len == 0 {
        first_len = 2;
    }
    out.push_str(&rest[..first_len]);
    let mut i = first_len;
    while i < rest.len() {
        out.push(',');
        out.push_str(&rest[i..i + 2]);
        i += 2;
    }
    out.push(',');
    out.push_str(last3);
    out
}

pub fn format_inr(amount: u32) -> String {
    format!("₹{}", format_inr_commas(amount as u64))
}

pub fn format_unit_inr(unit_price: f32, unit: &str) -> String {
    if unit_price >= 100.0 {
        format!("₹{} / {unit}", format_inr_commas(unit_price.round() as u64))
    } else if unit_price >= 1.0 {
        format!("₹{unit_price:.2} / {unit}")
    } else {
        format!("₹{unit_price:.2} / {unit}")
    }
}

pub fn relative_group(ts_secs: u64) -> &'static str {
    let diff = now_secs().saturating_sub(ts_secs);
    if diff < 60 {
        "Just Now"
    } else if diff < 3600 {
        "Last Hour"
    } else if diff < 86_400 {
        "Today"
    } else if diff < 172_800 {
        "Yesterday"
    } else if diff < 604_800 {
        "This Week"
    } else if diff < 2_592_000 {
        "This Month"
    } else {
        "Earlier"
    }
}

pub fn relative_time(ts_secs: u64) -> String {
    let diff = now_secs().saturating_sub(ts_secs);
    if diff < 60 {
        "Just now".to_owned()
    } else if diff < 3600 {
        format!("{}m ago", diff / 60)
    } else if diff < 86_400 {
        format!("{}h ago", diff / 3600)
    } else {
        time_from_secs(ts_secs)
    }
}

pub fn format_card_number(raw: &str) -> String {
    let digits: String = raw.chars().filter(|c| c.is_ascii_digit()).take(16).collect();
    let mut out = String::with_capacity(digits.len() + 3);
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && i % 4 == 0 {
            out.push(' ');
        }
        out.push(ch);
    }
    out
}

pub fn format_card_expiry(raw: &str) -> String {
    let digits: String = raw.chars().filter(|c| c.is_ascii_digit()).take(4).collect();
    if digits.len() > 2 {
        format!("{}/{}", &digits[..2], &digits[2..])
    } else {
        digits
    }
}

/// Validates card fields when Card payment is chosen (fixes missing validation in JS app).
pub fn validate_card(number: &str, name: &str, expiry: &str, cvv: &str) -> Result<(), &'static str> {
    let digits: String = number.chars().filter(|c| c.is_ascii_digit()).collect();
    if digits.len() < 13 || digits.len() > 16 {
        return Err("Enter a valid 13-16 digit card number");
    }
    if name.trim().len() < 2 {
        return Err("Enter the cardholder name");
    }
    let exp_digits: String = expiry.chars().filter(|c| c.is_ascii_digit()).collect();
    if exp_digits.len() != 4 {
        return Err("Enter expiry as MM/YY");
    }
    let month: u32 = exp_digits[..2].parse().unwrap_or(0);
    if !(1..=12).contains(&month) {
        return Err("Card expiry month must be 01-12");
    }
    let cvv_digits: String = cvv.chars().filter(|c| c.is_ascii_digit()).collect();
    if cvv_digits.len() < 3 {
        return Err("Enter a valid 3-digit CVV");
    }
    Ok(())
}

/// Simple deterministic FNV-1a 64-bit hash (for cache filenames & stable serial numbers).
pub fn fnv1a_64(input: &str) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for b in input.as_bytes() {
        hash ^= *b as u64;
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash
}
