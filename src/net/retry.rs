pub fn backoff_ms(attempt: u32) -> u64 { 250 * 2u64.saturating_pow(attempt.min(6)) }
