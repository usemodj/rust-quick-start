# 테스트 작성하기

Rust는 언어와 도구에 **테스트 기능이 내장**되어 있습니다. `#[test]` 속성을 붙인 함수가 테스트가 되며, `cargo test`(또는 `rustc --test`)가 이를 모아 병렬로 실행하고 결과를 보고합니다. 이 장에서는 단위 테스트, 통합 테스트, 문서 테스트의 차이와 `assert!` 계열 매크로, `#[should_panic]`, `Result`를 반환하는 테스트, 그리고 테스트 구성과 실행 방법을 설명합니다.

## 테스트의 종류

| 종류 | 위치 | 대상 | 비공개 항목 접근 |
| --- | --- | --- | --- |
| 단위 테스트 | 같은 파일의 `#[cfg(test)] mod tests` | 작은 단위(함수, 모듈) | 가능 |
| 통합 테스트 | 크레이트 루트의 `tests/` 디렉터리 | 공개 API 전체 | 불가능(외부 사용자와 동일) |
| 문서 테스트 | `///` 문서 주석의 코드 블록 | 문서 예제가 실제로 동작하는지 | 불가능 |

`#[cfg(test)]`는 테스트 빌드에서만 해당 모듈을 컴파일하게 하므로 일반 빌드 결과물에 테스트 코드가 들어가지 않습니다.

## 단위 테스트와 assert 매크로

테스트 함수는 **패닉이 발생하지 않으면 성공**, 패닉이 발생하면 실패입니다. 값을 검증하는 매크로는 다음과 같습니다.

| 매크로 | 용도 |
| --- | --- |
| `assert!(cond)` | 조건이 참인지 |
| `assert_eq!(left, right)` | 같은지(`PartialEq` + `Debug` 필요), 실패 시 양쪽 값 출력 |
| `assert_ne!(left, right)` | 다른지 |
| `assert!(cond, "메시지 {}", x)` | 실패 시 사용자 메시지 추가 |
| `debug_assert!` | 디버그 빌드에서만 검사 |

`assert_eq!(실제값, 기대값)` 순서를 일관되게 유지하면 실패 메시지를 읽기 쉽습니다. 부동소수점은 `==` 대신 오차 범위로 비교하세요(`(a - b).abs() < 1e-9`).

## should_panic

특정 상황에서 **패닉이 발생해야 한다**는 것을 검증하려면 `#[should_panic]`을 씁니다. 엉뚱한 이유의 패닉에 통과하지 않도록 `expected`로 메시지 일부를 지정하는 것이 좋습니다.

```rust,ignore
#[test]
#[should_panic(expected = "0으로 나눌 수 없습니다")]
fn divide_by_zero_panics() {
    divide(1, 0);
}
```

## Result를 반환하는 테스트

테스트 함수가 `Result<(), E>`를 반환하면 `?` 연산자를 쓸 수 있고, `Err`를 반환하면 실패입니다. 오류가 전파되는 코드를 `unwrap` 없이 테스트하기 편합니다. 이 방식에서는 `#[should_panic]`을 쓸 수 없으며, `Err`가 나오는지 확인하려면 `assert!(f().is_err())`를 씁니다.

## 테스트 구성과 실행 방법

`cargo test`는 테스트를 기본적으로 **여러 스레드에서 병렬 실행**하고 통과한 테스트의 출력은 숨깁니다.

| 명령 | 설명 |
| --- | --- |
| `cargo test` | 모든 테스트 |
| `cargo test add` | 이름에 `add`가 들어간 테스트만 |
| `cargo test -- --test-threads=1` | 순차 실행(공유 자원이 있을 때) |
| `cargo test -- --nocapture` | 통과한 테스트의 `println!`도 출력 |
| `cargo test -- --ignored` | `#[ignore]` 테스트만 실행 |
| `cargo test --test integration_test` | 특정 통합 테스트 파일만 |
| `cargo test --doc` | 문서 테스트만 |

오래 걸리는 테스트에는 `#[ignore]`를 붙여 기본 실행에서 제외할 수 있습니다. `rustc --test 파일.rs`로 만든 실행 파일에 같은 옵션(`--nocapture`, 필터 이름 등)을 직접 줄 수도 있습니다.

## 테스트 출력 표시하기

테스트에서 `println!`을 쓰면 어떻게 될까요? 기본 동작은 다음과 같습니다.

- **통과한 테스트**: 출력이 캡처되어 **화면에 나오지 않습니다**.
- **실패한 테스트**: 캡처된 출력이 실패 메시지 아래(`---- 테스트이름 stdout ----`)에 함께 표시됩니다. 실패 원인을 추적할 때 `println!`로 중간값을 찍어 두면 유용합니다.

통과한 테스트의 출력도 보려면 `--nocapture`를 줍니다. `cargo test`와 `--` 사이의 인자는 cargo가, `--` 뒤의 인자는 **테스트 실행 파일**이 해석한다는 점에 주의하세요.

```powershell
cargo test -- --nocapture
cargo test add_negative -- --nocapture
```

| 상황 | 방법 |
| --- | --- |
| 통과한 테스트의 `println!`도 보고 싶다 | `-- --nocapture` |
| 테스트 출력이 스레드별로 뒤섞인다 | `-- --nocapture --test-threads=1` |
| 통과 여부와 상관없이 값을 확인하고 싶다 | `-- --show-output` (통과한 테스트의 출력을 결과 뒤에 모아 표시) |
| 실패 시 호출 위치를 추적하고 싶다 | `RUST_BACKTRACE=1` 환경 변수 |

`--nocapture`를 쓰면 병렬 실행되는 테스트의 출력이 섞일 수 있으므로 `--test-threads=1`과 함께 쓰는 경우가 많습니다. 출력 확인용 `println!`은 디버깅이 끝나면 지우거나, 검증이 필요한 값은 `assert_eq!`로 바꾸세요.

## 이름으로 일부 테스트만 실행하기

테스트가 많아지면 전부 실행하는 데 시간이 걸립니다. 테스트 **이름(경로)** 으로 골라서 실행할 수 있습니다. 테스트 이름은 `모듈::함수` 형태(예: `tests::add_negative`)이고, 필터는 이 이름에 **부분 문자열이 포함되는지**로 판단합니다.

| 명령 | 실행되는 테스트 |
| --- | --- |
| `cargo test one_hundred` | 이름에 `one_hundred`가 들어간 테스트(여기서는 하나) |
| `cargo test add` | 이름에 `add`가 들어간 테스트 전부(여러 개) |
| `cargo test tests::` | `tests` 모듈 아래 전부(모듈 단위 선택) |
| `cargo test -- --exact tests::one_hundred` | 전체 경로가 **정확히** 같은 것만 |
| `cargo test -- --skip failing` | 이름에 `failing`이 들어간 것은 **제외** |
| `cargo test -- --list` | 실행하지 않고 테스트 이름만 나열 |
| `cargo test -- --ignored` | `#[ignore]` 테스트만 |
| `cargo test -- --include-ignored` | `#[ignore]` 포함 전부 |

주의할 점은 다음과 같습니다.

- `cargo test`에는 **필터를 하나만** 줄 수 있습니다. 여러 이름을 고르려면 공통 부분 문자열을 쓰거나, 제외할 것을 `--skip`으로 여러 번 지정합니다.
- 필터에 모듈 이름을 쓰면 그 모듈의 테스트를 한꺼번에 고를 수 있으므로, 테스트 이름에 일관된 접두사(`add_...`, `parse_...`)를 붙여 두면 편합니다.
- 통합 테스트는 파일 단위로 고를 수 있습니다: `cargo test --test integration_test`.
- `#[ignore]` 테스트는 필터에 이름이 맞아도 기본 실행에서는 건너뜁니다. 이름으로 골라 `#[ignore]`까지 실행하려면 `--include-ignored`를 함께 줍니다.

## 통합 테스트

프로젝트 루트에 `tests/` 폴더를 만들고 그 안의 파일 하나하나를 **별도의 크레이트**로 컴파일합니다. 라이브러리 크레이트의 공개 API만 사용합니다. `src/main.rs`만 있는 바이너리 크레이트는 통합 테스트에서 가져올 수 없으므로, 로직을 `src/lib.rs`로 분리하는 구조가 일반적입니다.

```text
my_project/
├── Cargo.toml
├── src/
│   └── lib.rs
└── tests/
    ├── integration_test.rs
    └── common/
        └── mod.rs        # 공용 도우미(테스트 파일로 취급되지 않음)
```

```rust,ignore
// tests/integration_test.rs
use my_project::add;

mod common;

#[test]
fn it_adds_two() {
    common::setup();
    assert_eq!(add(2, 2), 4);
}
```

## 문서 테스트

`///` 주석 안의 ```` ``` ```` 코드 블록은 `cargo test`가 **컴파일하고 실행**합니다. 문서의 예제가 낡지 않게 해 주며, 라이브러리 크레이트에서 동작합니다.

```rust,ignore
/// 두 수를 더합니다.
///
/// # Examples
///
/// ```
/// let result = my_project::add(2, 3);
/// assert_eq!(result, 5);
/// ```
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}
```

- 컴파일만 하고 실행하지 않으려면 ```` ```no_run ````
- 테스트에서 제외하려면 ```` ```ignore ````
- 컴파일 오류를 기대하려면 ```` ```compile_fail ````
- 줄 앞에 `# `를 붙이면 문서에는 숨기고 컴파일에는 포함

## 테스트 작성 순서

테스트는 보통 **준비(Arrange) → 실행(Act) → 검증(Assert)** 세 단계로 씁니다. 새 기능은 실패하는 테스트를 먼저 쓰고 통과시키는 **TDD 흐름**(빨강 → 초록 → 정리)으로 진행할 수도 있습니다.

1. **빨강**: 기대 동작을 테스트로 쓰고 실패하는 것을 확인한다(`cargo test`).
2. **초록**: 테스트가 통과하는 최소한의 코드를 작성한다.
3. **정리**: 테스트를 유지한 채 중복을 제거하고 구조를 다듬는다.

### 무엇을 검증할까

| 검증 대상 | 쓰는 방법 |
| --- | --- |
| 반환값 | `assert_eq!(f(2), 4)` |
| 참/거짓 | `assert!(is_even(2))` |
| 열거형 모양만 확인 | `assert!(matches!(r, Err(MyError::Empty)))` |
| `Option` | `assert_eq!(f(), Some(1))`, `assert!(f().is_none())` |
| `Result` | `assert_eq!(f(), Ok(1))`, `assert!(f().is_err())` |
| 오류 값 | `assert_eq!(f().unwrap_err(), MyError::Empty)` |
| 패닉 | `#[should_panic(expected = "...")]` |
| 부동소수점 | `assert!((a - b).abs() < 1e-9)` |

### 여러 입력을 한 번에 (표 기반 테스트)

같은 검증을 여러 입력에 반복할 때는 `(입력, 기대값)` 배열을 순회합니다. 실패 시 어떤 입력이었는지 알 수 있도록 메시지를 붙이세요.

```rust,ignore
#[test]
fn is_leap_year_cases() {
    let cases = [(2000, true), (1900, false), (2024, true), (2023, false)];
    for (year, expected) in cases {
        assert_eq!(is_leap_year(year), expected, "year = {year}");
    }
}
```

### 공통 준비 코드(헬퍼)

테스트 모듈 안의 일반 함수는 `#[test]` 없이 헬퍼로 쓸 수 있습니다. 매번 같은 값을 만드는 준비 코드는 헬퍼로 빼서 테스트 본문이 **검증하려는 동작**만 보이게 합니다. 통합 테스트에서 공용 헬퍼는 `tests/common/mod.rs`에 두면 별도 테스트 파일로 취급되지 않습니다.

## 좋은 테스트를 쓰는 요령

- 하나의 테스트는 **하나의 동작**을 검증하고, 이름으로 의도를 드러낸다(`rejects_negative_amount`).
- 정상 경로뿐 아니라 **경계값**(0, 빈 입력, 최대값)과 **오류 경로**를 포함한다.
- 테스트끼리 순서나 공유 상태에 의존하지 않는다(병렬 실행되므로).
- 비공개 함수 테스트는 단위 테스트로 가능하지만, 가능하면 공개 동작을 통해 검증한다.
- 파일, 네트워크처럼 외부에 의존하는 코드는 트레이트로 추상화해 가짜 구현으로 교체한다.

## 흔한 실수

- `assert_eq!`에 `Debug`/`PartialEq`가 없는 타입을 쓴다. `#[derive(Debug, PartialEq)]`를 추가하세요.
- `#[should_panic]`에 `expected`를 생략해 다른 원인의 패닉도 통과시킨다.
- 환경 변수나 같은 파일을 쓰는 테스트가 병렬 실행 때문에 간헐적으로 실패한다.
- `Result` 반환 테스트에 `#[should_panic]`을 함께 쓴다.
- `#[cfg(test)]`를 빼먹어 테스트 코드와 의존성이 일반 빌드에 포함된다.

## 완전한 예제

단위 테스트, `assert` 계열 매크로, `#[should_panic]`, `Result` 반환 테스트, `#[ignore]`를 모두 보여 줍니다.

```rust
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug, PartialEq)]
enum CalcError {
    DivideByZero,
    Parse(String),
}

impl fmt::Display for CalcError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            CalcError::DivideByZero => write!(f, "0으로 나눌 수 없습니다"),
            CalcError::Parse(s) => write!(f, "숫자가 아닙니다: {}", s),
        }
    }
}

impl From<ParseIntError> for CalcError {
    fn from(e: ParseIntError) -> Self {
        CalcError::Parse(e.to_string())
    }
}

fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn divide(a: i32, b: i32) -> i32 {
    if b == 0 {
        panic!("0으로 나눌 수 없습니다");
    }
    a / b
}

fn checked_divide(a: i32, b: i32) -> Result<i32, CalcError> {
    if b == 0 { Err(CalcError::DivideByZero) } else { Ok(a / b) }
}

fn parse_and_divide(a: &str, b: &str) -> Result<i32, CalcError> {
    let a: i32 = a.trim().parse()?;
    let b: i32 = b.trim().parse()?;
    checked_divide(a, b)
}

fn main() {
    println!("{}", add(2, 3));
    println!("{}", divide(10, 2));
    println!("{:?}", parse_and_divide("10", "3"));
    match parse_and_divide("1", "0") {
        Ok(v) => println!("{}", v),
        Err(e) => println!("오류: {}", e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_works() {
        assert_eq!(add(2, 3), 5);
        assert_ne!(add(2, 3), 6);
        assert!(add(-1, 1) == 0, "합이 0이어야 합니다: {}", add(-1, 1));
    }

    #[test]
    #[should_panic(expected = "0으로 나눌 수 없습니다")]
    fn divide_by_zero_panics() {
        divide(1, 0);
    }

    #[test]
    fn divide_normal() {
        assert_eq!(divide(7, 2), 3);
    }

    // Result를 반환하면 ? 연산자를 사용할 수 있다
    #[test]
    fn parse_and_divide_ok() -> Result<(), CalcError> {
        let v = parse_and_divide(" 20 ", "4")?;
        assert_eq!(v, 5);
        Ok(())
    }

    #[test]
    fn errors_are_reported() {
        assert_eq!(parse_and_divide("1", "0"), Err(CalcError::DivideByZero));
        assert!(matches!(parse_and_divide("x", "1"), Err(CalcError::Parse(_))));
        assert_eq!(CalcError::DivideByZero.to_string(), "0으로 나눌 수 없습니다");
    }

    #[test]
    #[ignore = "예시: 기본 실행에서 제외됩니다"]
    fn slow_test() {
        let s: u64 = (1..=1_000_000u64).sum();
        assert_eq!(s, 500_000_500_000);
    }
}
```

## 테스트하기 쉬운 코드 구조

로직은 순수 함수로 분리하고, 입출력은 얇은 껍데기로 두면 테스트가 쉬워집니다. 아래는 입력 소스를 `BufRead`로 일반화해 표준 입력 대신 메모리 데이터로 테스트하는 예입니다. 표준 입력이 비어 있어도 정상 종료됩니다.

```rust
use std::io::{self, BufRead};

fn sum_lines<R: BufRead>(reader: R) -> Result<i64, String> {
    let mut total = 0;
    for (i, line) in reader.lines().enumerate() {
        let line = line.map_err(|e| e.to_string())?;
        let t = line.trim();
        if t.is_empty() {
            continue;
        }
        let n: i64 = t.parse().map_err(|_| format!("{}번째 줄이 숫자가 아닙니다: {}", i + 1, t))?;
        total += n;
    }
    Ok(total)
}

fn main() {
    let stdin = io::stdin();
    match sum_lines(stdin.lock()) {
        Ok(total) => println!("합계: {}", total),
        Err(e) => println!("오류: {}", e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn sums_numbers_and_skips_blank_lines() {
        let input = Cursor::new("1\n2\n\n 3 \n");
        assert_eq!(sum_lines(input), Ok(6));
    }

    #[test]
    fn empty_input_is_zero() {
        assert_eq!(sum_lines(Cursor::new("")), Ok(0));
    }

    #[test]
    fn reports_bad_line() {
        let err = sum_lines(Cursor::new("1\nabc\n")).unwrap_err();
        assert!(err.contains("2번째"), "실제 메시지: {}", err);
    }
}
```

## 테스트 작성 순서 예제

준비·실행·검증, 표 기반 테스트, 헬퍼, `matches!`, `#[ignore]`를 한 파일에서 보여 줍니다. `Display` 구현·클로저는 뒤 장(20장, 22장)에서 자세히 다루므로 지금은 테스트 구조에 집중해서 읽으세요.

```rust
use std::fmt;

#[derive(Debug, PartialEq)]
enum CartError {
    EmptyName,
    ZeroQuantity,
    NotFound(String),
}

impl fmt::Display for CartError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            CartError::EmptyName => write!(f, "이름이 비었습니다"),
            CartError::ZeroQuantity => write!(f, "수량은 1 이상이어야 합니다"),
            CartError::NotFound(n) => write!(f, "{n} 항목이 없습니다"),
        }
    }
}

#[derive(Debug, Default)]
struct Cart {
    items: Vec<(String, u32, u32)>, // (이름, 단가, 수량)
}

impl Cart {
    fn add(&mut self, name: &str, price: u32, qty: u32) -> Result<(), CartError> {
        if name.trim().is_empty() {
            return Err(CartError::EmptyName);
        }
        if qty == 0 {
            return Err(CartError::ZeroQuantity);
        }
        self.items.push((name.to_string(), price, qty));
        Ok(())
    }

    fn remove(&mut self, name: &str) -> Result<(), CartError> {
        let pos = self
            .items
            .iter()
            .position(|(n, _, _)| n == name)
            .ok_or_else(|| CartError::NotFound(name.to_string()))?;
        self.items.remove(pos);
        Ok(())
    }

    fn total(&self) -> u32 {
        self.items.iter().map(|(_, p, q)| p * q).sum()
    }
}

fn is_leap_year(year: u32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

fn main() {
    let mut cart = Cart::default();
    cart.add("사과", 500, 3).unwrap();
    cart.add("배", 1200, 1).unwrap();
    println!("합계: {}", cart.total());
    match cart.remove("귤") {
        Ok(()) => println!("삭제됨"),
        Err(e) => println!("오류: {e}"),
    }
    println!("2024는 윤년? {}", is_leap_year(2024));
}

#[cfg(test)]
mod tests {
    use super::*;

    // 헬퍼: 준비 코드를 한곳에 모은다
    fn cart_with_two_items() -> Cart {
        let mut cart = Cart::default();
        cart.add("사과", 500, 3).unwrap();
        cart.add("배", 1200, 1).unwrap();
        cart
    }

    #[test]
    fn total_sums_price_times_quantity() {
        // 준비
        let cart = cart_with_two_items();
        // 실행
        let total = cart.total();
        // 검증
        assert_eq!(total, 2700);
    }

    #[test]
    fn empty_cart_total_is_zero() {
        assert_eq!(Cart::default().total(), 0);
    }

    #[test]
    fn add_rejects_invalid_input() {
        let mut cart = Cart::default();
        assert_eq!(cart.add("  ", 100, 1), Err(CartError::EmptyName));
        assert!(matches!(cart.add("사과", 100, 0), Err(CartError::ZeroQuantity)));
        assert!(cart.items.is_empty(), "실패한 추가는 상태를 바꾸면 안 됩니다");
    }

    #[test]
    fn remove_missing_item_reports_name() {
        let mut cart = cart_with_two_items();
        let err = cart.remove("귤").unwrap_err();
        assert_eq!(err, CartError::NotFound("귤".to_string()));
        assert_eq!(err.to_string(), "귤 항목이 없습니다");
    }

    #[test]
    fn remove_updates_total() -> Result<(), CartError> {
        let mut cart = cart_with_two_items();
        cart.remove("사과")?;
        assert_eq!(cart.total(), 1200);
        Ok(())
    }

    #[test]
    fn is_leap_year_cases() {
        let cases = [(2000, true), (1900, false), (2024, true), (2023, false)];
        for (year, expected) in cases {
            assert_eq!(is_leap_year(year), expected, "year = {year}");
        }
    }

    #[test]
    #[should_panic(expected = "index out of bounds")]
    fn indexing_empty_cart_panics() {
        let cart = Cart::default();
        let _ = cart.items[0].1;
    }

    #[test]
    #[ignore = "느린 테스트라고 가정"]
    fn slow_test() {
        assert_eq!(1 + 1, 2);
    }
}
```

실행 결과(`cargo test`)는 다음과 같은 형태입니다. `--ignored`를 주면 `slow_test`만 실행됩니다.

```text
running 8 tests
test tests::slow_test ... ignored, 느린 테스트라고 가정
test tests::add_rejects_invalid_input ... ok
test tests::empty_cart_total_is_zero ... ok
test tests::indexing_empty_cart_panics - should panic ... ok
test tests::is_leap_year_cases ... ok
test tests::remove_missing_item_reports_name ... ok
test tests::remove_updates_total ... ok
test tests::total_sums_price_times_quantity ... ok

test result: ok. 7 passed; 0 failed; 1 ignored
```

## 출력 표시와 이름 필터 예제

아래 코드를 새 cargo 프로젝트의 `src/main.rs`에 붙여 넣고 `cargo test`로 실행하세요. 필터와 옵션은 `cargo test 이름 -- 옵션` 형태로 줍니다. 필터 옵션별 결과를 보기 위해 일부러 실패하는 테스트를 하나 더 두었다고 가정합니다(아래 설명 참고).

```rust
fn add(a: i32, b: i32) -> i32 {
    println!("add({a}, {b}) 호출");
    a + b
}

fn main() {
    println!("{}", add(1, 2));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_two_and_two() {
        assert_eq!(add(2, 2), 4);
    }

    #[test]
    fn add_three_and_two() {
        assert_eq!(add(3, 2), 5);
    }

    #[test]
    fn add_negative() {
        let r = add(-1, -2);
        println!("결과 = {r}");
        assert_eq!(r, -3);
    }

    #[test]
    fn one_hundred() {
        assert_eq!(add(100, 0), 100);
    }

    #[test]
    #[ignore]
    fn expensive() {
        assert_eq!(add(1, 1), 2);
    }
}
```

위 코드에서 `failing_shows_output`(`add(1, 1)`이 3이라고 단언하는 테스트)을 추가하면 실패한 테스트의 출력이 함께 표시됩니다.

```text
---- tests::failing_shows_output stdout ----
실패하는 테스트의 출력
add(1, 1) 호출

thread 'tests::failing_shows_output' panicked at src/main.rs:39:9:
assertion `left == right` failed: 일부러 실패
  left: 2
 right: 3
```

필터 옵션별 실행 결과입니다(통과 요약만 발췌).

```text
> cargo test add             # 이름에 add 포함: 3개 통과, 나머지 제외
test tests::add_negative ... ok
test tests::add_three_and_two ... ok
test tests::add_two_and_two ... ok

> cargo test add_t           # 더 좁은 부분 문자열: 2개
test tests::add_three_and_two ... ok
test tests::add_two_and_two ... ok

> cargo test add_negative -- --nocapture   # 통과해도 println! 출력 표시
add(-1, -2) 호출
결과 = -3
test tests::add_negative ... ok

> cargo test -- --skip failing --skip add  # 이름에 failing/add 포함된 것 제외
test tests::expensive ... ignored
test tests::one_hundred ... ok

> cargo test -- --include-ignored one_hundred expensive
test tests::expensive ... ok
test tests::one_hundred ... ok
```

cargo 없이 `rustc --edition 2024 --test 파일.rs`로 만든 실행 파일에서는 `--` 없이 같은 옵션을 직접 줄 수 있습니다(예: `.\파일.exe --nocapture add_negative`). 이 방식은 필터를 여러 개 받지만, `cargo test`는 `--` 앞에 필터를 하나만 받습니다.

## PowerShell에서 테스트

```powershell
rustc --edition=2024 testing.rs
.\testing.exe

rustc --edition=2024 --test testing.rs
.\testing.exe
.\testing.exe --nocapture
.\testing.exe add
.\testing.exe --ignored
.\testing.exe --test-threads=1
```

Cargo 프로젝트라면 다음과 같이 실행합니다.

```powershell
cargo test
cargo test divide
cargo test -- --nocapture
cargo test --doc
```

## 참고 자료

- [The Rust Book - 테스트 작성하기](https://doc.rust-lang.org/book/ch11-01-writing-tests.html)
- [The Rust Book - 테스트 실행 제어하기](https://doc.rust-lang.org/book/ch11-02-running-tests.html)
- [The Rust Book - 테스트 조직화](https://doc.rust-lang.org/book/ch11-03-test-organization.html)
- [Rust By Example - Testing](https://doc.rust-lang.org/rust-by-example/testing.html)
- [rustdoc book - 문서 테스트](https://doc.rust-lang.org/rustdoc/write-documentation/documentation-tests.html)
- [std::assert_eq!](https://doc.rust-lang.org/std/macro.assert_eq.html)
