// 복습: for와 if로 짝수만 출력하기

fn main() {
    for i in 1..=10 {
        if i % 2 == 0 {
            println!("{i}");
        }
    }
}
