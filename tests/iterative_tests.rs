use tower_of_hanoi::{iterative_hanoi_sys, recursive_hanoi_sys};

fn parse_moves_buffer(buf: &[u8], bytes_written: usize) -> Vec<(u8, u8)> {
    let mut moves = Vec::new();
    let mut cursor = 0;
    while cursor < bytes_written {
        let src = buf[cursor] - b'0';
        let dst = buf[cursor + 2] - b'0';
        moves.push((src, dst));
        cursor += 4;
    }
    moves
}

#[test]
fn test_iterative_zero_disks() {
    let mut buf = [0u8; 100];
    let bytes_written = iterative_hanoi_sys(0, &mut buf);
    assert_eq!(bytes_written, 0);
}

#[test]
fn test_iterative_one_disk() {
    let mut buf = [0u8; 4];
    let bytes_written = iterative_hanoi_sys(1, &mut buf);
    assert_eq!(bytes_written, 4);
    let moves = parse_moves_buffer(&buf, bytes_written);
    assert_eq!(moves.len(), 1);
    assert_eq!(moves[0], (1, 3));
}

#[test]
fn test_iterative_two_disks() {
    let mut buf = [0u8; 12];
    let bytes_written = iterative_hanoi_sys(2, &mut buf);
    assert_eq!(bytes_written, 12);
    let moves = parse_moves_buffer(&buf, bytes_written);
    assert_eq!(moves.len(), 3);
    assert_eq!(moves[0], (1, 2));
    assert_eq!(moves[1], (1, 3));
    assert_eq!(moves[2], (2, 3));
}

#[test]
fn test_iterative_five_disks() {
    let total_moves = (1 << 5) - 1;
    let mut buf = vec![0u8; total_moves * 4];
    let bytes_written = iterative_hanoi_sys(5, &mut buf);
    assert_eq!(bytes_written, total_moves * 4);
    let moves = parse_moves_buffer(&buf, bytes_written);
    assert_eq!(moves.len(), 31);
    assert_eq!(moves[0], (1, 3));
    assert_eq!(moves[moves.len() - 1], (1, 3));
}

#[test]
fn test_iterative_six_disks() {
    let total_moves = (1 << 6) - 1;
    let mut buf = vec![0u8; total_moves * 4];
    let bytes_written = iterative_hanoi_sys(6, &mut buf);
    assert_eq!(bytes_written, total_moves * 4);
    let moves = parse_moves_buffer(&buf, bytes_written);
    assert_eq!(moves.len(), 63);
    assert_eq!(moves[0], (1, 2));
    assert_eq!(moves[moves.len() - 1], (2, 3));
}

#[test]
fn test_algorithms_equivalence() {
    for n in 0..=10 {
        let total_moves = if n > 0 { (1 << n) - 1 } else { 0 };
        let mut buf_rec = vec![0u8; total_moves * 4];
        let mut buf_iter = vec![0u8; total_moves * 4];

        let bytes_rec = recursive_hanoi_sys(n, &mut buf_rec);
        let bytes_iter = iterative_hanoi_sys(n, &mut buf_iter);

        assert_eq!(bytes_rec, bytes_iter);
        assert_eq!(buf_rec, buf_iter, "Recursive and iterative Hanoi output buffers differ for n = {}", n);
    }
}
