# 테스트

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
