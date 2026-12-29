// &mut로 빌려서 함수 안에서 값 고치기

fn main() {
    let mut name = String::from("RUST");
    println!("Before: {name}");

    add_nim(&mut name);

    println!("After: {name}");
}

fn add_nim(text: &mut String) {
    text.push_str("様");
}
