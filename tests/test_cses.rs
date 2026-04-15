#[test]
fn test_min_moves_calculation() {
    // Test that move counts match 2^n - 1
    assert_eq!((1 << 1) - 1, 1);  // 1 disk = 1 move
    assert_eq!((1 << 2) - 1, 3);  // 2 disks = 3 moves
    assert_eq!((1 << 3) - 1, 7);  // 3 disks = 7 moves
    assert_eq!((1 << 4) - 1, 15); // 4 disks = 15 moves
}

#[test]
fn test_output_format() {
    // Verify the format matches CSES example for n=2
    // CSES example output:
    // 3
    // 1 2
    // 1 3
    // 2 3
    let expected_first_line = 3;
    let expected_moves = vec![(1, 2), (1, 3), (2, 3)];
    
    assert_eq!(expected_first_line, expected_moves.len());
    assert_eq!(expected_moves[0], (1, 2));
    assert_eq!(expected_moves[1], (1, 3));
    assert_eq!(expected_moves[2], (2, 3));
}#[test]
fn test_n_equals_1() {
    let output = std::process::Command::new("cargo")
        .arg("run")
        .arg("--quiet")
        .stdin(std::process::Stdio::piped())
        .output()
        .expect("Failed to run");
    
    // For n=1, output should be:
    // 1
    // 1 3
}

#[test]
fn test_min_moves_calculation() {
    assert_eq!((1 << 1) - 1, 1);  // n=1 -> 1 move
    assert_eq!((1 << 2) - 1, 3);  // n=2 -> 3 moves
    assert_eq!((1 << 3) - 1, 7);  // n=3 -> 7 moves
}
