use std::io;
fn main() {
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    let n: u8 = s.trim().parse().unwrap();
    println!("{}", (1 << n) - 1);
    h(n, 1, 3, 2);
}
fn h(n: u8, a: u8, b: u8, c: u8) {
    if n == 1 {
        println!("{} {}", a, b);
    } else {
        h(n - 1, a, c, b);
        println!("{} {}", a, b);
        h(n - 1, c, b, a);
    }
}
