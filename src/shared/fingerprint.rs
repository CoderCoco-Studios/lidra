//! Short stand-ins for a long text or many bytes, by which the tool tells whether two are the same.

/// A short stand-in for a long text: 128-bit FNV-1a.
pub fn fingerprint(text: impl AsRef<[u8]>) -> String {
    let mut hash: u128 = 0x6c62272e07bb014262b821756295c58d;
    for byte in text.as_ref() {
        hash = (hash ^ u128::from(*byte)).wrapping_mul(0x0000000001000000000000000000013b);
    }
    format!("{hash:032x}")
}

/// The SHA-256 of some bytes, by which others name what they publish.
pub fn sha256(bytes: &[u8]) -> String {
    // Its constants are the fractions of the roots of the first primes.
    let primes: Vec<u64> = (2..312u64).filter(|number| (2..*number).take_while(|by| by * by <= *number).all(|by| number % by != 0)).collect();
    let root = |of: u64, power: u32, bits: u32| {
        // The largest number whose power is at most `of`, with this many bits after the point.
        let wanted = u128::from(of) << (bits * power);
        let (mut low, mut high) = (0u128, 1u128 << (bits + 10));
        while high - low > 1 {
            let middle = (low + high) / 2;
            if middle.checked_pow(power).is_some_and(|made| made <= wanted) { low = middle } else { high = middle }
        }
        low as u32
    };
    let steps: Vec<u32> = primes[..64].iter().map(|prime| root(*prime, 3, 32)).collect();
    let mut state: Vec<u32> = primes[..8].iter().map(|prime| root(*prime, 2, 32)).collect();
    let mut whole = bytes.to_vec();
    whole.push(0x80);
    while whole.len() % 64 != 56 {
        whole.push(0);
    }
    whole.extend((bytes.len() as u64 * 8).to_be_bytes());
    for block in whole.chunks_exact(64) {
        let mut words: Vec<u32> = block.chunks_exact(4).map(|four| u32::from_be_bytes([four[0], four[1], four[2], four[3]])).collect();
        for at in 16..64 {
            let (a, b) = (words[at - 15], words[at - 2]);
            let first = a.rotate_right(7) ^ a.rotate_right(18) ^ (a >> 3);
            let second = b.rotate_right(17) ^ b.rotate_right(19) ^ (b >> 10);
            words.push(words[at - 16].wrapping_add(first).wrapping_add(words[at - 7]).wrapping_add(second));
        }
        let mut now = [state[0], state[1], state[2], state[3], state[4], state[5], state[6], state[7]];
        for at in 0..64 {
            let [a, b, c, d, e, f, g, h] = now;
            let mixed = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let first = h.wrapping_add(mixed).wrapping_add((e & f) ^ (!e & g)).wrapping_add(steps[at]).wrapping_add(words[at]);
            let mixed = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let second = mixed.wrapping_add((a & b) ^ (a & c) ^ (b & c));
            now = [first.wrapping_add(second), a, b, c, d.wrapping_add(first), e, f, g];
        }
        for (old, new) in state.iter_mut().zip(now) {
            *old = old.wrapping_add(new);
        }
    }
    state.iter().map(|word| format!("{word:08x}")).collect()
}

#[cfg(test)]
mod tests {
    // Published values: http://www.isthe.com/chongo/tech/comp/fnv/
    #[test]
    fn sha256_matches_published_ones() {
        assert_eq!(super::sha256(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
        assert_eq!(super::sha256(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        assert_eq!(super::sha256(&[b'a'; 1000]), "41edece42d63e8d9bf515a9ba6932e1c20cbc9f5a5d134645adb5db1b9737ea3");
    }

    #[test]
    fn fingerprints_match_published_ones() {
        assert_eq!(super::fingerprint(""), "6c62272e07bb014262b821756295c58d");
        assert_eq!(super::fingerprint("a"), "d228cb696f1a8caf78912b704e4a8964");
    }
}
