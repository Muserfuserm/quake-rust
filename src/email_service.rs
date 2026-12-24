use crate::formatters::now_millis;

/// Generates a 6-digit OTP code deterministically seeded from current time.
pub fn generate_otp() -> String {
    let mix = now_millis().wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    let code = 100_000 + ((mix >> 16) % 900_000);
    format!("{code:06}")
}
