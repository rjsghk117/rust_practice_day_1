// struct로 관련 있는 값을 하나로 묶기

struct Person {
    name: String,
    age: i32,
}

fn main() {
    let person = Person {
        name: String::from("Yamazaki Kazuma"),
        age: 20,
    };

    println!("NAME: {}", person.name);
    println!("AGE: {}", person.age);
    println!("NEXT YEAR: {}", person.age + 1);
}
