// 복습: 짝수만 골라서 모두 더하기

fn main() {
    let mut sum = 0;

    for i in 1..=10 {
        if i % 2 == 0 {
            sum += i;
        }
    }
    println!("짝수의 합: {sum}");
}
