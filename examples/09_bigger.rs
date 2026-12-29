// 두 수 중 큰 수를 돌려주는 함수

fn main() {
    let result = bigger(4, 9);
    println!("더 큰 수: {result}");
}

fn bigger(a: i32, b: i32) -> i32 {
    if a > b {
        a
    } else {
        b
    }
}
