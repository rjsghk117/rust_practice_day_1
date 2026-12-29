// 복습: if와 else로 홀수와 짝수 구분하기

fn main() {
    for i in 1..=5 {
        if i % 2 == 0 {
            println!("{i}은 짝수");
        } else {
            println!("{i}은 홀수");
        }
    }
}
