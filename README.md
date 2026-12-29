# Rust 기초 연습 🦀

프로그래밍을 처음 배우면서 Rust 기초를 단계별로 연습한 기록입니다.

## 연습 목록

| 단계 | 파일 | 배운 내용 |
|:---:|---|---|
| 01 | [01_hello.rs](examples/01_hello.rs) | `println!`으로 출력하기 |
| 02 | [02_variables.rs](examples/02_variables.rs) | `let`으로 변수 만들기 |
| 03 | [03_mut.rs](examples/03_mut.rs) | `mut`로 값 바꾸기 |
| 04 | [04_candy.rs](examples/04_candy.rs) | 몫(`/`)과 나머지(`%`) |
| 05 | [05_grade.rs](examples/05_grade.rs) | `if` / `else if` / `else` |
| 06 | [06_for.rs](examples/06_for.rs) | `for` 반복문과 범위 |
| 07 | [07_sum.rs](examples/07_sum.rs) | 반복하면서 값 더하기 |
| 08 | [08_gugudan.rs](examples/08_gugudan.rs) | 함수 만들고 부르기 |
| 09 | [09_bigger.rs](examples/09_bigger.rs) | 값을 돌려주는 함수 |
| 10 | [10_countdown.rs](examples/10_countdown.rs) | `while` 반복문 |
| 11 | [11_savings.rs](examples/11_savings.rs) | `while`과 `+=`로 값 늘리기 |
| 12 | [12_guess_once.rs](examples/12_guess_once.rs) | 숫자 입력받고 비교하기 |
| 13 | [13_guess_loop.rs](examples/13_guess_loop.rs) | `loop`와 `break`로 맞힐 때까지 반복하기 |

## 실행 방법

[Rust](https://www.rust-lang.org/tools/install)를 설치한 뒤, 이 폴더에서 원하는 연습의 파일 이름을 `.rs` 없이 적습니다.

```bash
cargo run --example 08_gugudan
```

`src/main.rs`는 지금 연습 중인 코드이며 `cargo run`으로 실행합니다.
