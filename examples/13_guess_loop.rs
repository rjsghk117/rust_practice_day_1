// 맞힐 때까지 반복하는 숫자 맞히기 게임: loop와 break

use std::io;

fn main() {
    let answer = 7;

    loop {
        println!("숫자를 입력하세요:");

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let guess: i32 = input.trim().parse().unwrap();
        if guess < answer {
            println!("더 큰 숫자입니다");
        } else if answer < guess {
            println!("더 작은 숫자입니다");
        } else {
            println!("정답입니다");
            break;
        }
    }
}
