/// Solves the Tower of Hanoi problem using the classical recursive approach,
/// writing moves directly to a raw byte buffer.
///
/// Given `n` disks, writes the output representation of the moves (e.g. "1 3\n")
/// sequentially into the pre-allocated slice `raw_buffer` starting at position 0.
/// Returns the total number of bytes written.
///
/// # Complexity
/// - Time Complexity: O(2^n)
/// - Space Complexity: O(n) (call stack size)
pub fn recursive_hanoi_sys(n: u32, raw_buffer: &mut [u8]) -> usize {
    let mut byte_cursor: usize = 0;
    if n > 0 {
        recursive_helper_sys(n, 1, 2, 3, raw_buffer, &mut byte_cursor);
    }
    byte_cursor
}

fn recursive_helper_sys(
    n: u32,
    source: u8,
    auxiliary: u8,
    destination: u8,
    raw_buffer: &mut [u8],
    byte_cursor: &mut usize,
) {
    if n == 0 {
        return;
    }
    recursive_helper_sys(n - 1, source, destination, auxiliary, raw_buffer, byte_cursor);

    let offset_idx = *byte_cursor;
    raw_buffer[offset_idx] = source + b'0';
    raw_buffer[offset_idx + 1] = b' ';
    raw_buffer[offset_idx + 2] = destination + b'0';
    raw_buffer[offset_idx + 3] = b'\n';
    *byte_cursor = offset_idx + 4;

    recursive_helper_sys(n - 1, auxiliary, source, destination, raw_buffer, byte_cursor);
}

/// Solves the Tower of Hanoi problem using a simulative bitwise-iterative approach,
/// avoiding all division/modulo operations and writing moves directly to a raw byte buffer.
///
/// Given `n` disks, writes the output representation of the moves (e.g. "1 3\n")
/// sequentially into the pre-allocated slice `raw_buffer` starting at position 0.
/// Returns the total number of bytes written.
///
/// # Complexity
/// - Time Complexity: O(2^n)
/// - Space Complexity: O(1) (excluding stack/registers)
pub fn iterative_hanoi_sys(n: u32, raw_buffer: &mut [u8]) -> usize {
    if n == 0 {
        return 0;
    }

    let total_moves = (1usize << n) - 1;
    let mut byte_cursor: usize = 0;

    // Track the disk stacks on pegs 1, 2, and 3 using u32 bitmasks.
    // peg_state[p] bit i is 1 if disk i is present on peg p (0-indexed).
    let mut peg_state: [u32; 3] = [(1 << n) - 1, 0, 0];

    // Lookup table for peg pairs to check in our 3-step cycle.
    // If n is even: Peg 1 & 2, Peg 1 & 3, Peg 2 & 3.
    // If n is odd: Peg 1 & 3, Peg 1 & 2, Peg 2 & 3.
    let val_lookup = if n % 2 == 0 {
        [(0, 1), (0, 2), (1, 2)]
    } else {
        [(0, 2), (0, 1), (1, 2)]
    };

    let mut cycle_idx: usize = 0;

    for _ in 0..total_moves {
        let (p1, p2) = val_lookup[cycle_idx];

        // Retrieve the smallest disk indices (top of the stacks) using TZCNT / BSF.
        // Rust's trailing_zeros() compiles directly to these CPU instructions.
        // If a peg is empty, trailing_zeros() returns 32, which is larger than any disk index.
        let top_1 = peg_state[p1].trailing_zeros();
        let top_2 = peg_state[p2].trailing_zeros();

        if top_1 < top_2 {
            // Move disk from p1 to p2
            peg_state[p1] &= !(1 << top_1);
            peg_state[p2] |= 1 << top_1;

            raw_buffer[byte_cursor] = (p1 + 1) as u8 + b'0';
            raw_buffer[byte_cursor + 1] = b' ';
            raw_buffer[byte_cursor + 2] = (p2 + 1) as u8 + b'0';
            raw_buffer[byte_cursor + 3] = b'\n';
        } else {
            // Move disk from p2 to p1
            peg_state[p2] &= !(1 << top_2);
            peg_state[p1] |= 1 << top_2;

            raw_buffer[byte_cursor] = (p2 + 1) as u8 + b'0';
            raw_buffer[byte_cursor + 1] = b' ';
            raw_buffer[byte_cursor + 2] = (p1 + 1) as u8 + b'0';
            raw_buffer[byte_cursor + 3] = b'\n';
        }
        byte_cursor += 4;

        cycle_idx += 1;
        if cycle_idx == 3 {
            cycle_idx = 0;
        }
    }

    byte_cursor
}
