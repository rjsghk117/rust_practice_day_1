// 1부터 5까지 더하기

fn main() {
    let mut sum = 0;

    for i in 1..=5 {
        sum = sum + i;
    }
    println!("합계: {sum}");
}
