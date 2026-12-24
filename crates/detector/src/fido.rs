use std::time::{Duration, Instant};

// Only accept a single unnumbered FIDO application collection.
pub fn descriptor(mut bytes: &[u8]) -> bool {
    let mut page = 0;
    let mut usage = 0;
    let mut open = false;

    while let Some((&tag, rest)) = bytes.split_first() {
        let size = [0, 1, 2, 4][usize::from(tag & 3)];

        let Some((data, tail)) = rest.split_at_checked(size) else {
            return false;
        };

        bytes = tail;

        let mut value = [0; 4];

        value[..size].copy_from_slice(data);

        let value = u32::from_le_bytes(value);

        match tag & 0xfc {
            0x04 => page = value,
            0x08 => usage = value,
            0xa0 if !open && (page, usage, value) == (0xf1d0, 1, 1) => open = true,
            0xc0 => return open && size == 0 && bytes.is_empty(),
            0x84 | 0xa0 | 0xfc => return false,
            _ => {}
        }
    }

    false
}

#[derive(Clone, Copy)]
pub struct Wait {
    channel: [u8; 4],
    pub deadline: Instant,
    pub ending: bool,
}

// A repeated keepalive extends the same request. A finishing request can
// keep its window for 200 ms, but cannot authorize any further action.
pub fn update(state: &mut Option<Wait>, report: &[u8], now: Instant) -> bool {
    let [a, b, c, d, command, hi, lo, data @ ..] = report else {
        return false;
    };

    let channel = [*a, *b, *c, *d];
    let length = u16::from_be_bytes([*hi, *lo]);

    let waiting = match (*command, length, data) {
        (0xbb, 1, [status, ..]) => *status == 2,
        (0x83, 2.., [x, y, ..]) => length == 2 && [*x, *y] == [0x69, 0x85],
        (0xbb | 0x83 | 0..=0x7f, _, _) => return false,
        _ => false,
    };

    let same = state.is_some_and(|wait| !wait.ending && wait.channel == channel && now < wait.deadline);

    if !waiting && !same {
        return false;
    }

    let delay_ms = if waiting { 2000 } else { 200 };

    *state = Some(Wait {
        channel,
        deadline: now + Duration::from_millis(delay_ms),
        ending: !waiting,
    });

    !waiting || !same
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_unnumbered_fido_interfaces() {
        let valid = [6, 0xd0, 0xf1, 9, 1, 0xa1, 1, 0xc0];

        assert!(descriptor(&valid));

        for end in 0..valid.len() {
            assert!(!descriptor(&valid[..end]));
        }

        assert!(!descriptor(&[5, 1, 9, 6, 0xa1, 1, 0xc0]));
        assert!(!descriptor(&[6, 0xd0, 0xf1, 9, 1, 0xa1, 1, 0x85, 1, 0xc0]));
    }

    #[test]
    fn keepalive_expiration_and_channel_reuse() {
        let mut state = None;

        let start = Instant::now();
        let report = [1, 2, 3, 4, 0xbb, 0, 1, 2];

        assert!(update(&mut state, &report, start));

        let later = start + Duration::from_secs(1);

        assert!(!update(&mut state, &report, later));
        assert!(!update(&mut state, &[0, 2, 3, 4, 0x90, 0, 0], later));

        let expiry = start + Duration::from_secs(3);

        assert_eq!(state.unwrap().deadline, expiry);
        assert!(update(&mut state, &report, expiry));
        assert!(update(&mut state, &[1, 2, 3, 4, 0x90, 0, 0], expiry));
        assert!(state.unwrap().ending);
        assert!(update(&mut state, &report, expiry));
    }

    #[test]
    fn legacy_presence_and_malformed_reports() {
        let mut state = None;

        let now = Instant::now();
        let request = [0, 0, 0, 1, 0x83, 0, 2, 0x69, 0x85];

        for end in 0..request.len() {
            assert!(!update(&mut state, &request[..end], now));
        }

        assert!(update(&mut state, &request, now));
        assert!(!update(&mut state, &[0, 0, 0, 1, 0xbb, 0, 2, 2], now));
        assert!(!update(&mut state, &[0, 0, 0, 1, 0, 0, 0], now));
        assert!(update(&mut state, &[0, 0, 0, 1, 0x83, 0, 2, 0x90, 0], now));
        assert_eq!(state.unwrap().deadline, now + Duration::from_millis(200));
    }
}
