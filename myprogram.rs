use std::io;

fn main() {
    // Read input
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let n: u8 = input.trim().parse().unwrap();
    
    // Print minimum number of moves (2^n - 1)
    println!("{}", (1 << n) - 1);
    
    // Solve and print moves
    hanoi(n, 1, 3, 2);
}

fn hanoi(n: u8, from: u8, to: u8, aux: u8) {
    if n == 1 {
        println!("{} {}", from, to);
    } else {
        hanoi(n - 1, from, aux, to);
        println!("{} {}", from, to);
        hanoi(n - 1, aux, to, from);
    }
}
