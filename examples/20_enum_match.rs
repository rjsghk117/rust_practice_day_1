// enum과 match로 가위바위보에서 이기는 방법 알려주기

enum Hand {
    Rock,
    Paper,
    Scissors,
}

fn main() {
    let hand = Hand::Scissors;

    match hand {
        Hand::Rock => println!("보를 내면 이긴다"),
        Hand::Paper => println!("가위를 내면 이긴다"),
        Hand::Scissors => println!("바위를 내면 이긴다"),
    }
}
