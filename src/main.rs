use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read");
    let n: u32 = input.trim().parse().expect("Invalid input");
    
    // Minimum moves = 2^n - 1
    let min_moves = (1 << n) - 1;
    println!("{}", min_moves);
    
    // Print the moves
    hanoi(n, 1, 3, 2);
}

fn hanoi(n: u32, from: u32, to: u32, helper: u32) {
    if n == 1 {
        println!("{} {}", from, to);
    } else {
        hanoi(n - 1, from, helper, to);
        println!("{} {}", from, to);
        hanoi(n - 1, helper, to, from);
    }
}
