pub fn backoff_ms(attempt: u32) -> u64 { 250 * 2u64.saturating_pow(attempt.min(6)) }
// revision 2: fix(net): clamp exponential backoff at 64x
// revision 12: fix(net): clamp exponential backoff at 64x
// revision 22: fix(net): clamp exponential backoff at 64x
// revision 32: fix(net): clamp exponential backoff at 64x
// revision 52: fix(net): clamp exponential backoff at 64x
// revision 62: fix(net): clamp exponential backoff at 64x
