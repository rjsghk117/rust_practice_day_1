// 소유권: 값을 주지 않고 &로 빌려주기

fn main() {
    let a = String::from("Rust Book");
    let b = &a;

    println!("a: {a}");
    println!("b: {b}");
}
