// impl로 구조체에 메서드 만들기

struct Person {
    name: String,
    age: i32,
}

impl Person {
    fn introduce(&self) {
        println!("I am {} and I am {} years old.", self.name, self.age);
    }

    fn birthday(&mut self) {
        self.age += 1;
    }
}

fn main() {
    let mut person = Person {
        name: String::from("Yamazaki Kazuma"),
        age: 20,
    };

    person.introduce();
    person.birthday();
    person.introduce();
}
