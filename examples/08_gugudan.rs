// 구구단을 함수로 만들기

fn main() {
    gugudan(3);
    gugudan(7);
}

fn gugudan(dan: i32) {
    for i in 1..=9 {
        let result = dan * i;
        println!("{dan} x {i} = {result}");
    }
}
