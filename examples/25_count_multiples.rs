// 복습: 3의 배수가 몇 개인지 세기

fn main() {
    let mut sum = 0;

    for i in 1..=20 {
        if i % 3 == 0 {
            sum += 1;
        }
    }
    println!("3의 배수: {sum}개");
}
