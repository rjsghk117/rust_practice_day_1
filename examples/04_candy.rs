// 사탕 나누기: 몫(/)과 나머지(%)

fn main() {
    let candy = 17;
    let people = 5;
    let each = candy / people;
    println!("한 명당 {each}개씩 받을 수 있습니다!");
    let left = candy % people;
    println!("{left}개가 남습니다.");
}
