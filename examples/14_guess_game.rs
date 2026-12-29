// 숫자 맞히기 게임 완성: 무작위 정답과 시도 횟수

use std::io;

fn main() {
    let answer = rand::random_range(1..=100);
    let mut count = 0;
    loop {
        println!("숫자를 입력하세요:");

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let guess: i32 = input.trim().parse().unwrap();
        count += 1;
        if guess < answer {
            println!("더 큰 숫자입니다");
        } else if answer < guess {
            println!("더 작은 숫자입니다");
        } else {
            println!("정답입니다");
            println!("{count}번 만에 맞혔습니다!");
            break;
        }
    }
}
