# 오류 처리

Rust는 오류를 예외가 아닌 값으로 다룹니다. 복구 가능한 오류는 `Result<T, E>`, 값이 없을 수 있는 경우는 `Option<T>`, 복구 불가능한 버그는 `panic!`으로 구분합니다. 이 장에서는 `?` 연산자, 사용자 정의 오류 타입, `From`을 이용한 변환, 패닉을 쓸 때와 쓰지 않을 때를 다룹니다.

## 오류의 두 종류

| 구분 | 도구 | 예 |
| --- | --- | --- |
| 복구 가능 | `Result<T, E>` | 파일 없음, 잘못된 입력 파싱 |
| 값 없음 | `Option<T>` | 맵에 키가 없음 |
| 복구 불가능 | `panic!` | 불변식 위반, 배열 범위 밖 접근 |

`Result`는 `Ok(T)`와 `Err(E)` 두 변형을 가진 열거형입니다. 호출자는 반드시 처리해야 하며(`#[must_use]`), 무시하면 컴파일러가 경고합니다.

## Result 다루기

- `match`로 성공과 실패를 모두 처리한다.
- `unwrap`과 `expect("메시지")`는 실패 시 패닉이므로 테스트, 예제, 불변식이 보장된 곳에서만 쓴다.
- `unwrap_or`, `unwrap_or_else`, `unwrap_or_default`로 기본값을 제공한다.
- `map`, `map_err`, `and_then`으로 값이나 오류를 변환·연결한다.
- `ok()`와 `ok_or()`로 `Result`와 `Option`을 오간다.

## ? 연산자

`?`는 `Err`이면 즉시 함수에서 반환하고 `Ok`이면 값을 꺼냅니다. 반환 타입이 `Result`(또는 `Option`)인 함수에서만 쓸 수 있습니다. 오류 타입이 다를 때는 `From` 트레이트 구현을 통해 자동으로 변환됩니다.

```rust,ignore
use std::fs::File;
use std::io::Read;

fn read_file(path: &str) -> Result<String, std::io::Error> {
    let mut s = String::new();
    File::open(path)?.read_to_string(&mut s)?;
    Ok(s)
}
```

`main`도 `fn main() -> Result<(), Box<dyn std::error::Error>>`로 선언하면 `?`를 쓸 수 있고, 오류 시 종료 코드가 0이 아니게 됩니다.

## 사용자 정의 오류 타입

라이브러리에서는 열거형으로 오류를 정의하고 `Display`와 `std::error::Error`를 구현하는 것이 관용적입니다. `From<ParseIntError>`를 구현하면 `?`가 자동으로 변환해 줍니다. 외부 크레이트(`thiserror`, `anyhow`)가 보일러플레이트를 줄여 주지만, 표준 라이브러리만으로도 충분히 작성할 수 있습니다.

## panic을 쓸 때

- 프로토타입, 테스트, 예제 코드
- 도달해서는 안 되는 상태(버그)를 발견했을 때
- 호출자가 계약을 어겼을 때(문서에 `# Panics`로 명시)

외부 입력(파일, 네트워크, 사용자 입력)에 의한 실패에는 패닉 대신 `Result`를 반환하세요.

## 흔한 함정

- 모든 곳에 `unwrap`을 남발하면 운영 중 패닉으로 이어진다.
- `?`를 `Option`을 반환하는 함수 안에서 `Result`에 쓰면 타입이 맞지 않는다. `ok_or`로 변환한다.
- `Box<dyn Error>`는 편리하지만 호출자가 오류 종류를 구분하기 어렵다. 라이브러리는 구체적인 열거형을 쓴다.
- 오류 메시지에서 원인을 잃지 않도록 `source()`를 구현하거나 원본을 감싼다.
- 표준 입력이 EOF일 때 `read_line`은 `Ok(0)`을 반환하므로 별도 처리가 필요하다.

## 완전한 예제

```rust
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug, PartialEq)]
enum ConfigError {
    Empty,
    BadNumber(String),
    OutOfRange(i32),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ConfigError::Empty => write!(f, "입력이 비어 있습니다"),
            ConfigError::BadNumber(s) => write!(f, "숫자가 아닙니다: {s}"),
            ConfigError::OutOfRange(n) => write!(f, "범위를 벗어났습니다: {n}"),
        }
    }
}

impl std::error::Error for ConfigError {}

impl From<ParseIntError> for ConfigError {
    fn from(e: ParseIntError) -> Self {
        ConfigError::BadNumber(e.to_string())
    }
}

fn parse_port(s: &str) -> Result<u16, ConfigError> {
    let s = s.trim();
    if s.is_empty() {
        return Err(ConfigError::Empty);
    }
    let n: i32 = s.parse()?;
    if !(1..=65535).contains(&n) {
        return Err(ConfigError::OutOfRange(n));
    }
    Ok(n as u16)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("{:?}", parse_port("8080"));
    for input in ["", "abc", "70000"] {
        match parse_port(input) {
            Ok(p) => println!("포트 {p}"),
            Err(e) => println!("오류: {e}"),
        }
    }
    let p = parse_port("443")?;
    println!("최종 포트 = {p}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_port() {
        assert_eq!(parse_port(" 8080 "), Ok(8080));
    }

    #[test]
    fn empty_input() {
        assert_eq!(parse_port("  "), Err(ConfigError::Empty));
    }

    #[test]
    fn bad_number_converted_by_from() {
        assert!(matches!(parse_port("x1"), Err(ConfigError::BadNumber(_))));
    }

    #[test]
    fn out_of_range() {
        assert_eq!(parse_port("0"), Err(ConfigError::OutOfRange(0)));
        assert_eq!(parse_port("65536"), Err(ConfigError::OutOfRange(65536)));
    }
}
```

## Option과 ? 연결 예제

표준 입력은 EOF를 `Ok(0)`으로 알려 주므로 막히지 않게 처리하는 방법도 함께 보여 줍니다.

```rust
use std::io::{self, BufRead};

fn first_even(v: &[i32]) -> Option<i32> {
    let x = v.iter().find(|n| **n % 2 == 0)?;
    Some(*x * 10)
}

fn sum_lines(input: impl BufRead) -> Result<i64, String> {
    let mut total = 0i64;
    for line in input.lines() {
        let line = line.map_err(|e| e.to_string())?;
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let n: i64 = line.parse().map_err(|_| format!("잘못된 줄: {line}"))?;
        total += n;
    }
    Ok(total)
}

fn main() {
    println!("{:?}", first_even(&[1, 3, 4]));
    match sum_lines(io::stdin().lock()) {
        Ok(t) => println!("합계 = {t}"),
        Err(e) => println!("오류: {e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_even_found_and_missing() {
        assert_eq!(first_even(&[1, 3, 4]), Some(40));
        assert_eq!(first_even(&[1, 3]), None);
    }

    #[test]
    fn sums_valid_lines() {
        assert_eq!(sum_lines("1\n2\n\n3\n".as_bytes()), Ok(6));
    }

    #[test]
    fn reports_bad_line() {
        assert_eq!(sum_lines("1\nx\n".as_bytes()), Err("잘못된 줄: x".to_string()));
    }

    #[test]
    fn empty_input_is_zero() {
        assert_eq!(sum_lines("".as_bytes()), Ok(0));
    }
}
```

## PowerShell에서 테스트

```powershell
rustc --edition=2024 error-handling.rs
.\error-handling.exe
rustc --edition=2024 --test error-handling.rs
.\error-handling.exe
```

## 참고 자료

- [The Rust Book - Error Handling](https://doc.rust-lang.org/book/ch09-00-error-handling.html)
- [Rust By Example - Error handling](https://doc.rust-lang.org/rust-by-example/error.html)
- [std::result::Result](https://doc.rust-lang.org/std/result/enum.Result.html)
- [std::error::Error](https://doc.rust-lang.org/std/error/trait.Error.html)
