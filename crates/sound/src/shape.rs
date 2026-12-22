//! Whole-mix shaping that comes after decoding and before the output: a mono downmix and a
//! left/right balance. Both are process-wide switches read by the paced queue as each chunk is
//! appended, so a change is heard within the audio already queued ahead (a fraction of a second).
//! Added in the Kasana custom build.

use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};

static MONO: AtomicBool = AtomicBool::new(false);
/// -100 is all left, 0 is centre, 100 is all right.
static BALANCE: AtomicI32 = AtomicI32::new(0);

/// The balance range, in steps of one percent.
pub const BALANCE_RANGE: std::ops::RangeInclusive<i32> = -100..=100;

/// Plays both channels as their average on each side.
pub fn set_mono(on: bool) {
    MONO.store(on, Ordering::Relaxed);
}

/// Moves the stereo image: negative towards the left, positive towards the right.
pub fn set_balance(balance: i32) {
    BALANCE.store(
        balance.clamp(*BALANCE_RANGE.start(), *BALANCE_RANGE.end()),
        Ordering::Relaxed,
    );
}

/// Applies the mono downmix and the balance to interleaved `samples` in place. Costs nothing
/// when both are off, and only stereo or wider sources are touched.
pub(crate) fn apply(samples: &mut [f32], channels: usize) {
    let mono = MONO.load(Ordering::Relaxed);
    let balance = BALANCE.load(Ordering::Relaxed);
    if channels < 2 || (!mono && balance == 0) {
        return;
    }
    let (left, right) = gains(balance);
    for frame in samples.chunks_exact_mut(channels) {
        if mono {
            let mixed = (frame[0] + frame[1]) * 0.5;
            frame[0] = mixed;
            frame[1] = mixed;
        }
        frame[0] *= left;
        frame[1] *= right;
    }
}

/// The gain of each side for `balance`: the far side fades out, the near side stays at unity.
fn gains(balance: i32) -> (f32, f32) {
    let amount = balance as f32 / 100.0;
    match balance {
        0 => (1.0, 1.0),
        1.. => (1.0 - amount, 1.0),
        _ => (1.0, 1.0 + amount),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn centre_keeps_unity() {
        assert_eq!(gains(0), (1.0, 1.0));
    }

    #[test]
    fn balance_fades_the_far_side() {
        assert_eq!(gains(100), (0.0, 1.0));
        assert_eq!(gains(-50), (1.0, 0.5));
    }
}
