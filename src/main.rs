use std::io::{self, Read, Write};

/// Solves the Tower of Hanoi problem using a simulative bitwise-iterative approach,
/// avoiding all division/modulo operations and writing moves directly to a raw byte buffer.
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

fn main() -> io::Result<()> {
    // 1. Fast systems-level raw byte parsing of stdin
    let mut stdin_buffer = [0u8; 16];
    let mut stdin = io::stdin();
    let bytes_read = stdin.read(&mut stdin_buffer)?;
    
    let mut byte_cursor = 0;
    // Skip leading whitespace or newlines
    while byte_cursor < bytes_read && stdin_buffer[byte_cursor].is_ascii_whitespace() {
        byte_cursor += 1;
    }

    if byte_cursor >= bytes_read {
        eprintln!("Error: Stdin is empty.");
        std::process::exit(1);
    }

    let mut n: u32 = 0;
    while byte_cursor < bytes_read && stdin_buffer[byte_cursor].is_ascii_digit() {
        n = n * 10 + (stdin_buffer[byte_cursor] - b'0') as u32;
        byte_cursor += 1;
    }

    if n > 17 {
        eprintln!("Error: Input size N = {} exceeds CSES limit (17).", n);
        std::process::exit(1);
    }

    // 2. Pre-allocate buffer for moves.
    // Each move is represented as "X Y\n" which is exactly 4 bytes.
    let total_moves = if n > 0 { (1usize << n) - 1 } else { 0 };
    let mut raw_buffer = vec![0u8; total_moves * 4];

    // 3. Solve using the ultra-fast iterative bitwise simulation
    let bytes_written = iterative_hanoi_sys(n, &mut raw_buffer);

    // 4. Lock stdout for fast output stream write
    let stdout = io::stdout();
    let mut stdout_handle = stdout.lock();

    // Format the number of moves directly into a temporary stack buffer
    let mut num_buf = [0u8; 16];
    let mut temp = total_moves;
    let num_len = if temp == 0 {
        num_buf[0] = b'0';
        1
    } else {
        let mut digits = [0u8; 10];
        let mut d_idx = 0;
        while temp > 0 {
            digits[d_idx] = (temp % 10) as u8 + b'0';
            temp /= 10;
            d_idx += 1;
        }
        for i in 0..d_idx {
            num_buf[i] = digits[d_idx - 1 - i];
        }
        d_idx
    };
    num_buf[num_len] = b'\n';
    
    // Write total moves followed by raw moves buffer
    stdout_handle.write_all(&num_buf[..num_len + 1])?;
    stdout_handle.write_all(&raw_buffer[..bytes_written])?;

    Ok(())
}
