// while로 저금통 채우기: 목표 금액까지 며칠 걸릴까?

fn main() {
    let mut money = 0;
    let mut day = 0;

    while money < 10000 {
        day += 1;
        money += 3000;
        println!("{day}일째: {money}원");
    }
    println!("목표 달성!");
}
