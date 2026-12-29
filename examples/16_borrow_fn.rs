// 함수에 소유권을 넘기지 않고 빌려주기

fn main() {
    let book = String::from("Rust Book");

    read(&book);
    read(&book);
}

fn read(title: &String) {
    println!("{title}을 읽습니다");
}
