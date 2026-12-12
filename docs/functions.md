# 함수

함수는 코드를 이름 붙인 단위로 묶어 재사용하게 해 준다. Rust 코드는 `main`이라는 함수에서 시작하며, 대부분의 로직은 작은 함수들로 나뉜다. 이 장에서는 함수의 정의와 호출, 매개변수와 반환값, Rust의 핵심인 문(statement)과 식(expression)의 구분, 그리고 주석과 문서 주석을 다룬다.

## 함수 정의와 호출

```rust,ignore
fn add(a: i32, b: i32) -> i32 {
    a + b
}
```

- `fn` 키워드 뒤에 `snake_case` 이름을 쓴다.
- 함수는 `main` 앞이든 뒤든 **어디에 정의해도** 호출할 수 있다.
- 매개변수는 `이름: 타입` 형태이며 **타입을 반드시 표기**해야 한다. 함수 시그니처는 컴파일러가 추론하지 않고 문서 역할을 한다.
- 여러 매개변수는 쉼표로 구분한다.
- 반환 타입은 `->` 뒤에 쓰며 생략하면 유닛 `()`를 반환한다.
- 호출은 `add(1, 2)`처럼 한다. Rust에는 기본값 매개변수나 이름 있는 인자, 함수 오버로딩이 없다.

## 반환값

### 마지막 식이 반환값

함수 본문 **마지막 식**의 값이 반환값이다. 세미콜론을 붙이지 않는다.

```rust,ignore
fn square(x: i32) -> i32 {
    x * x      // 세미콜론 없음 → 반환
}

fn broken(x: i32) -> i32 {
    x * x;     // 오류: 세미콜론이 붙어 () 가 반환된다
}
```

`broken`의 오류 메시지는 `mismatched types`이며 컴파일러가 "세미콜론을 지우라"고 안내한다. 초보자가 가장 자주 만나는 실수다.

### return 키워드

일찍 빠져나올 때는 `return`을 쓴다. 마지막 줄에서는 생략하는 것이 관용적이다.

```rust,ignore
fn abs(x: i32) -> i32 {
    if x < 0 {
        return -x;
    }
    x
}
```

### 여러 값 반환

튜플로 여러 값을 반환할 수 있다. `fn div_rem(a: i32, b: i32) -> (i32, i32)`는 몫과 나머지를 함께 돌려준다. 실패할 수 있는 함수는 `Option`이나 `Result`를 반환한다.

## 문과 식

Rust는 **식 기반(expression-based)** 언어다.

| 구분 | 설명 | 값 | 예 |
| --- | --- | --- | --- |
| 문(statement) | 동작을 수행하고 값을 반환하지 않음 | `()` | `let x = 5;` |
| 식(expression) | 계산해서 값으로 평가됨 | 있음 | `x + 1`, `{ ... }`, `if`, `match` |

- `let y = (let x = 5);`는 `let`이 문이라 오류다.
- 블록 `{ }`, `if`, `match`, 함수 호출, 매크로 호출은 모두 식이다.
- 식 끝에 `;`을 붙이면 문이 되어 값을 버린다.

```rust,ignore
let y = {
    let x = 3;
    x + 1      // 이 블록의 값은 4
};

let label = if y > 3 { "크다" } else { "작다" };
```

## 매개변수 전달

기본적으로 인자는 값이 **이동(move)** 하거나 복사된다. `i32` 같은 `Copy` 타입은 복사되고 `String` 같은 타입은 소유권이 넘어간다. 소유권을 잃고 싶지 않다면 참조 `&T`를 전달한다. 이 내용은 10~11장에서 자세히 다룬다. 지금은 문자열 인자는 `&str`로 받는 것이 가장 유연하다고만 기억하자.

## 주석과 문서 주석

| 종류 | 문법 | 용도 |
| --- | --- | --- |
| 줄 주석 | `// 설명` | 코드 설명 |
| 블록 주석 | `/* 설명 */` | 여러 줄(중첩 가능, 드물게 사용) |
| 문서 주석 | `/// 설명` | 뒤따르는 항목 문서화 |
| 모듈 문서 주석 | `//! 설명` | 포함하는 모듈/크레이트 문서화 |

문서 주석은 마크다운 문법을 지원하며 `cargo doc`이 HTML 문서로 만든다. `# Examples` 아래 코드 블록은 `cargo test`에서 **문서 테스트**로 실행되므로 예제가 항상 최신 상태로 검증된다. 좋은 주석은 코드가 *무엇*을 하는지가 아니라 *왜* 그렇게 하는지를 설명한다.

## 완전한 예제

문서 주석, 여러 값 반환, 조기 반환, 식으로서의 `if`를 모두 쓴다.

```rust
/// 두 수를 더한다.
fn add(a: i32, b: i32) -> i32 {
    a + b
}

/// 몫과 나머지를 함께 돌려준다. 0으로 나누면 `None`.
fn div_rem(a: i32, b: i32) -> Option<(i32, i32)> {
    if b == 0 {
        return None;
    }
    Some((a / b, a % b))
}

/// 점수에 따라 등급을 매긴다. 마지막 `match` 식이 반환값이다.
fn grade(score: u32) -> char {
    match score {
        90..=100 => 'A',
        80..=89 => 'B',
        70..=79 => 'C',
        _ => 'F',
    }
}

fn greet(name: &str, excited: bool) -> String {
    let mark = if excited { "!" } else { "." };
    format!("안녕하세요, {name}{mark}")
}

fn factorial(n: u64) -> u64 {
    if n <= 1 { 1 } else { n * factorial(n - 1) }
}

fn main() {
    println!("1 + 2 = {}", add(1, 2));
    match div_rem(17, 5) {
        Some((q, r)) => println!("17 / 5 = {q} 나머지 {r}"),
        None => println!("0으로 나눌 수 없습니다"),
    }
    println!("{:?}", div_rem(1, 0));
    println!("등급: {}", grade(85));
    println!("{}", greet("Rust", true));
    println!("5! = {}", factorial(5));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds() {
        assert_eq!(add(-1, 1), 0);
    }

    #[test]
    fn division_with_remainder() {
        assert_eq!(div_rem(17, 5), Some((3, 2)));
        assert_eq!(div_rem(1, 0), None);
    }

    #[test]
    fn grades() {
        assert_eq!(grade(95), 'A');
        assert_eq!(grade(85), 'B');
        assert_eq!(grade(10), 'F');
    }

    #[test]
    fn greeting_changes_with_flag() {
        assert_eq!(greet("A", true), "안녕하세요, A!");
        assert_eq!(greet("A", false), "안녕하세요, A.");
    }

    #[test]
    fn recursion() {
        assert_eq!(factorial(0), 1);
        assert_eq!(factorial(5), 120);
    }
}
```

## 함수 안의 함수와 고차 함수 맛보기

함수 안에 함수를 정의할 수 있고, 함수는 값처럼 전달할 수 있다. 함수 포인터 타입은 `fn(i32) -> i32`다.

```rust
fn apply_twice(f: fn(i32) -> i32, x: i32) -> i32 {
    f(f(x))
}

fn double(x: i32) -> i32 {
    x * 2
}

fn main() {
    fn increment(x: i32) -> i32 {
        x + 1
    }
    println!("{}", apply_twice(double, 3));
    println!("{}", apply_twice(increment, 3));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn applies_function_twice() {
        assert_eq!(apply_twice(double, 3), 12);
        assert_eq!(apply_twice(|x| x - 1, 3), 1);
    }
}
```

클로저(`|x| x - 1`)는 22장에서 자세히 배운다.

## 자주 하는 실수

- 반환값 줄에 세미콜론을 붙인다.
- 매개변수 타입을 빼먹는다.
- 재귀 함수에 종료 조건이 없어 스택 오버플로가 난다.
- 함수에 너무 많은 일을 시킨다. 한 함수는 한 가지 일을 하도록 작게 나눈다.

## PowerShell에서 테스트

```powershell
$dir = Join-Path $env:TEMP "rust-functions"
New-Item -ItemType Directory -Force $dir | Out-Null
Set-Location $dir
# main.rs 에 예제를 저장한 뒤
rustc --edition=2024 main.rs
.\main.exe
rustc --edition=2024 --test main.rs
.\main.exe
```

## 참고 자료

- [The Book: 함수](https://doc.rust-lang.org/book/ch03-03-how-functions-work.html)
- [The Book: 주석](https://doc.rust-lang.org/book/ch03-04-comments.html)
- [Rust by Example: 함수](https://doc.rust-lang.org/rust-by-example/fn.html)
- [rustdoc 책: 문서 작성법](https://doc.rust-lang.org/rustdoc/how-to-write-documentation.html)
