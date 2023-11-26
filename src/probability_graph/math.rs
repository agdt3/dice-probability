pub fn gcd(a: u32, b: u32) -> u32 {
    let mut x = a;
    let mut y = b;
    while y != 0 {
        let z = y;
        y = x % y;
        x = z;
    }
    x
}