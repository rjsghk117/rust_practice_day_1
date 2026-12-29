# Rust 기초 연습 

Rust 기초를 단계별로 연습한 기록입니다.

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
| 14 | [14_guess_game.rs](examples/14_guess_game.rs) | `rand` 크레이트로 숫자 맞히기 게임 완성하기 |
| 15 | [15_borrow.rs](examples/15_borrow.rs) | 소유권과 `&`로 빌려주기 |
| 16 | [16_borrow_fn.rs](examples/16_borrow_fn.rs) | 함수에 `&`로 빌려주기 |
| 17 | [17_borrow_mut.rs](examples/17_borrow_mut.rs) | `&mut`로 빌려서 고치기 |
| 18 | [18_struct.rs](examples/18_struct.rs) | `struct`로 값 묶기 |
| 19 | [19_method.rs](examples/19_method.rs) | `impl`로 메서드 만들기 |
| 20 | [20_enum_match.rs](examples/20_enum_match.rs) | `enum`과 `match`로 경우 나누기 |
| 21 | [21_result.rs](examples/21_result.rs) | `Result`로 실패 처리하기 |
| 22 | [22_even.rs](examples/22_even.rs) | 복습: `for`와 `if`로 짝수 찾기 |
| 23 | [23_odd_even.rs](examples/23_odd_even.rs) | 복습: `if`와 `else`로 홀짝 구분하기 |
| 24 | [24_even_sum.rs](examples/24_even_sum.rs) | 복습: 짝수만 골라서 더하기 |
| 25 | [25_count_multiples.rs](examples/25_count_multiples.rs) | 복습: 조건에 맞는 숫자의 개수 세기 |

## 실행 방법

[Rust](https://www.rust-lang.org/tools/install)를 설치한 뒤, 이 폴더에서 원하는 연습의 파일 이름을 `.rs` 없이 적습니다.

```bash
cargo run --example 08_gugudan
```

`src/main.rs`는 지금 연습 중인 코드이며 `cargo run`으로 실행합니다.
