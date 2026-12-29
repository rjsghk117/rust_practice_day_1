// Result와 match로 잘못된 입력 처리하기

use std::io;

fn main() {
    println!("나이를 입력하세요:");

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();

    let result = input.trim().parse::<i32>();

    match result {
        Ok(age) => println!("내년에는 {}살입니다", age + 1),
        Err(_) => println!("숫자를 입력하세요"),
    }
}
