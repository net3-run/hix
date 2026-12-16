//! Renewal boundaries that need a deterministic clock.

use super::{needs_renew, renew_day_cnt};

#[test]
fn renewal_interval_rounds_up_to_days() {
  assert_eq!(renew_day_cnt(0), 0);
  assert_eq!(renew_day_cnt(1), 1);
  assert_eq!(renew_day_cnt(86_400), 1);
  assert_eq!(renew_day_cnt(86_401), 2);
}

#[test]
fn renewal_handles_age_and_clock_skew() {
  assert!(!needs_renew(91, 100, 10));
  assert!(needs_renew(90, 100, 10));
  assert!(!needs_renew(110, 100, 10));
  assert!(needs_renew(111, 100, 10));
}
