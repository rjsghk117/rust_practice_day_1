// 숫자를 입력받아 정답과 비교하기

use std::io;

fn main() {
    println!("숫자를 입력하세요:");

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let guess: i32 = input.trim().parse().unwrap();
    let answer = 7;
    if guess < answer {
        println!("더 큰 숫자입니다");
    } else if answer < guess {
        println!("더 작은 숫자입니다");
    } else {
        println!("정답입니다");
    }
}
