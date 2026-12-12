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

| 메서드 | 설명 |
| --- | --- |
| `map(f)` / `map_err(f)` | 성공 값 / 오류 값을 변환 |
| `and_then(f)` | 성공이면 `Result`를 돌려주는 `f`를 이어서 실행 (`flatten`처럼 연결) |
| `or_else(f)` | 실패이면 복구를 시도 |
| `unwrap_or(v)`, `unwrap_or_else(f)`, `unwrap_or_default()` | 실패 시 기본값 |
| `ok()`, `err()` | `Result`를 `Option`으로 (반대편 값은 버린다) |
| `ok_or(e)`, `ok_or_else(f)` | `Option`을 `Result`로 |
| `is_ok_and(f)`, `is_some_and(f)` | 값이 조건을 만족하는지 한 번에 확인 |
| `as_ref()`, `as_deref()` | 소유권을 옮기지 않고 참조로 다룬다 |
| `transpose()` | `Option<Result<T, E>>`와 `Result<Option<T>, E>`를 맞바꾼다 |
| `expect_err(msg)`, `unwrap_err()` | 오류 값을 꺼낸다 (테스트에서 유용) |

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

### ?를 쓸 수 있는 곳

`?`는 "반환 타입이 `?`의 조기 반환을 받아 줄 수 있는" 곳이면 어디서나 쓸 수 있다. 값 자체가 아니라 **둘러싼 함수(또는 클로저)의 반환 타입**이 기준이다.

| 위치 | 필요한 반환 타입 |
| --- | --- |
| 일반 함수·메서드 | `Result<T, E>` 또는 `Option<T>` |
| `main` | `Result<(), E>` (`E: Debug`). `-> ExitCode`로 선언하면 `?`를 쓸 수 없다 |
| 클로저 | 클로저 자신이 `Result`/`Option`을 반환해야 하며, 바깥 함수가 아니라 클로저를 빠져나온다 |
| 테스트 함수 | `#[test] fn ...() -> Result<(), E>`이면 `Err` 시 테스트 실패 |
| `async fn`, `async` 블록 | `Result`/`Option`을 반환하면 가능 |
| `ControlFlow`를 반환하는 함수 | `ControlFlow::Break(x)?`로 조기 종료 |

다음 경우에는 쓸 수 없다.

- 반환 타입이 `()`인 함수(예: `fn main()`)
- 한 함수에서 `Option`과 `Result`를 섞을 때 (`ok_or`/`ok()`로 맞춘다)
- `const`, `static` 초기화식
- 오류 타입에서 `From` 변환이 정의되지 않은 경우 (`map_err`로 직접 변환한다)

`?` 하나가 하는 일은 대략 다음과 같다: `Ok(v)`/`Some(v)`이면 `v`를 꺼내고, `Err(e)`이면 `return Err(From::from(e))`, `None`이면 `return None`.

## 사용자 정의 오류 타입

라이브러리에서는 열거형으로 오류를 정의하고 `Display`와 `std::error::Error`를 구현하는 것이 관용적입니다. `From<ParseIntError>`를 구현하면 `?`가 자동으로 변환해 줍니다. 외부 크레이트(`thiserror`, `anyhow`)가 보일러플레이트를 줄여 주지만, 표준 라이브러리만으로도 충분히 작성할 수 있습니다.

### Result 모으기와 main의 종료 코드

- `Iterator<Item = Result<T, E>>`를 `collect::<Result<Vec<T>, E>>()`로 모으면 **첫 오류에서 멈추고** 그 오류를 돌려준다. `Option`도 같다.
- 오류를 버리지 않고 나누려면 `partition(Result::is_ok)`를 쓴다.
- `fn main() -> ExitCode`로 선언하면 `ExitCode::SUCCESS`, `ExitCode::from(2)`처럼 종료 코드를 직접 정할 수 있다.
- `Result`를 반환하는 `main`이 `Err`를 돌려주면 `Debug` 형식으로 오류를 출력하고 종료 코드 1로 끝난다.

### 오류 원인 연결(source)과 Box<dyn Error>

`Error::source()`는 이 오류의 원인이 된 하위 오류를 돌려준다. 이를 따라가면 "무엇을 하다가, 왜 실패했는지"를 한 줄로 보여 줄 수 있다. `Box<dyn Error>`로 받은 오류는 `downcast_ref::<T>()`로 구체 타입을 다시 확인할 수 있고, `"메시지".into()`로 문자열에서 바로 만들 수 있다.

### thiserror와 anyhow

| 크레이트 | 용도 |
| --- | --- |
| `thiserror` | 라이브러리용. `#[derive(Error)]`와 `#[error("...")]`, `#[from]`으로 `Display`·`From`·`source`를 자동 생성 |
| `anyhow` | 애플리케이션용. `anyhow::Result<T>`와 `.context("...")`로 오류에 설명을 덧붙이며, 구체 타입은 신경 쓰지 않는다 |

규칙: 호출자가 오류 종류별로 분기해야 하면 열거형(`thiserror`), 그냥 보고하고 끝낼 거라면 `anyhow`를 쓴다. 이 문서의 예제는 표준 라이브러리만으로 같은 원리를 보여 준다.

## unwrap과 expect

`unwrap()`은 `Ok`/`Some`이면 값을 꺼내고, `Err`/`None`이면 **패닉**한다. `expect("메시지")`는 같은 동작에 패닉 메시지를 직접 지정한다.

| 호출 | 실패 시 패닉 메시지 |
| --- | --- |
| `Result::unwrap()` | ``called `Result::unwrap()` on an `Err` value: ...`` (오류 값 `Debug` 출력 포함) |
| `Option::unwrap()` | ``called `Option::unwrap()` on a `None` value`` (원인을 알 수 없다) |
| `expect("msg")` | `msg: 오류 값` (`Option`은 `msg`만) |

### 언제 쓰는가

- 테스트, 예제, 프로토타입 코드
- 앞에서 이미 검증해서 **실패할 수 없는 것이 확실할 때**. 이때는 `unwrap`보다 `expect`로 이유를 남긴다. 예: `"127.0.0.1".parse::<IpAddr>().expect("하드코딩된 IP는 항상 유효하다")`
- 실패하면 곧 프로그램의 버그인 불변식(`expect("초기화 후에는 항상 Some")`)

### 쓰지 말아야 할 때

파일, 네트워크, 사용자 입력처럼 **외부 요인으로 실패할 수 있는 값**에는 쓰지 않는다. `match`, `?`, `unwrap_or*`로 처리한다. 운영 코드에서 `unwrap`이 보이면 "정말 실패할 수 없는가?"를 먼저 확인하고, 그렇다면 `expect`로 근거를 적는다.

| 상황 | 대안 |
| --- | --- |
| 기본값으로 대체 | `unwrap_or(v)`, `unwrap_or_else(f)`, `unwrap_or_default()` |
| 호출자에게 전달 | `?` |
| 오류 종류별 처리 | `match`, `if let`, `let ... else` |
| 오류 값을 꺼내야 할 때 | `unwrap_err()`, `expect_err("msg")` (테스트에서 주로 사용) |

`unwrap_or(expensive())`는 항상 인자를 계산하므로 비용이 크면 `unwrap_or_else(|| expensive())`를 쓴다. 팀 규칙으로 막고 싶다면 clippy의 `unwrap_used`, `expect_used` 린트를 켤 수 있다.

### unwrap_err와 expect_err

`unwrap`의 반대 동작이다.

- `Result`가 `Err(e)`이면 내부의 오류 값 `e`를 꺼내 돌려준다.
- 결과가 `Ok(...)`로 **성공해 버리면 패닉**한다. 즉 "실패해야 정상"이라고 단언하면서 오류 객체를 뽑아낼 때 쓴다.
- `expect_err("msg")`는 같은 동작에 패닉 메시지를 직접 지정한다.
- `Ok`일 때의 패닉 메시지: ``called `Result::unwrap_err()` on an `Ok` value: 8080``
- `Result`에만 있다. `Option`에는 없다.

주로 테스트에서 오류 종류나 메시지를 검증할 때 쓴다. 오류 타입이 `Debug`를 구현하지 않아도 `unwrap_err`는 쓸 수 있지만, 성공 값 `T`는 `Debug`여야 한다(패닉 메시지에 출력하기 때문).

```rust,ignore
let e = parse_port("abc").unwrap_err();           // Err이므로 오류 값을 얻는다
assert_eq!(e.to_string(), "invalid digit found in string");
// parse_port("8080").unwrap_err();               // Ok이므로 패닉
```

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
- `collect::<Result<Vec<_>, _>>()`는 첫 오류에서 멈춘다. 모든 오류를 모으려면 `partition`을 쓴다.
- `?`로 오류를 전달하면서 어느 단계에서 실패했는지 잃기 쉽다. 줄 번호·파일 이름 같은 문맥을 오류에 담는다.
- `unwrap_or(expensive())`는 실패 여부와 상관없이 인자를 계산한다. 비용이 크면 `unwrap_or_else`를 쓴다.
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

## 원인 연결과 Result 모으기 예제

줄 번호를 담은 오류에 `source()`로 원인을 연결하고, `Box<dyn Error>`로 받아 `downcast_ref`로 구체 타입을 확인한다. 반복자의 `Result`를 `collect`로 모으는 방법도 함께 본다.

```rust
use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug)]
enum AppError {
    Parse { line: usize, source: ParseIntError },
    Negative(i64),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            AppError::Parse { line, .. } => write!(f, "{line}번째 줄을 해석할 수 없습니다"),
            AppError::Negative(n) => write!(f, "음수는 허용되지 않습니다: {n}"),
        }
    }
}

impl Error for AppError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            AppError::Parse { source, .. } => Some(source),
            AppError::Negative(_) => None,
        }
    }
}

fn parse_all(text: &str) -> Result<Vec<i64>, AppError> {
    text.lines()
        .enumerate()
        .map(|(i, l)| {
            let n: i64 = l
                .trim()
                .parse()
                .map_err(|source| AppError::Parse { line: i + 1, source })?;
            if n < 0 {
                return Err(AppError::Negative(n));
            }
            Ok(n)
        })
        .collect()
}

/// 오류와 그 원인들을 "a <- b" 형태로 이어 붙인다.
fn report(e: &dyn Error) -> String {
    let mut msg = e.to_string();
    let mut cur = e.source();
    while let Some(s) = cur {
        msg += &format!(" <- {s}");
        cur = s.source();
    }
    msg
}

fn run(text: &str) -> Result<i64, Box<dyn Error>> {
    let nums = parse_all(text)?;
    if nums.is_empty() {
        return Err("입력이 비어 있습니다".into());
    }
    Ok(nums.iter().sum())
}

fn main() {
    println!("{:?}", run("1\n2\n3").ok());

    for input in ["1\nx\n3", "5\n-2", ""] {
        if let Err(e) = run(input) {
            println!("{}", report(e.as_ref()));
            if let Some(app) = e.downcast_ref::<AppError>() {
                println!("  AppError: {app:?}");
            }
        }
    }

    let words = ["1", "2", "x", "4"];
    let all: Result<Vec<i32>, _> = words.iter().map(|w| w.parse::<i32>()).collect();
    println!("{:?}", all.is_err());
    let (oks, errs): (Vec<_>, Vec<_>) =
        words.iter().map(|w| w.parse::<i32>()).partition(Result::is_ok);
    println!("{} 성공, {} 실패", oks.len(), errs.len());
    let opts: Option<Vec<i32>> = ["1", "2"].iter().map(|w| w.parse().ok()).collect();
    println!("{opts:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_error_keeps_source() {
        let e = parse_all("1\nx").unwrap_err();
        assert!(matches!(e, AppError::Parse { line: 2, .. }));
        assert!(e.source().is_some());
        assert!(report(&e).contains("<-"));
    }

    #[test]
    fn negative_has_no_source() {
        let e = parse_all("-1").unwrap_err();
        assert!(e.source().is_none());
    }

    #[test]
    fn box_dyn_downcast() {
        let e = run("-5").unwrap_err();
        assert!(matches!(e.downcast_ref::<AppError>(), Some(AppError::Negative(-5))));
        assert_eq!(run("").unwrap_err().to_string(), "입력이 비어 있습니다");
    }

    #[test]
    fn collect_stops_at_first_error() {
        let r: Result<Vec<i32>, _> = ["1", "x", "y"].iter().map(|w| w.parse::<i32>()).collect();
        assert!(r.is_err());
        assert_eq!(run("1\n2").unwrap(), 3);
    }
}
```

```text
Some(6)
2번째 줄을 해석할 수 없습니다 <- invalid digit found in string
  AppError: Parse { line: 2, source: ParseIntError { kind: InvalidDigit } }
음수는 허용되지 않습니다: -2
  AppError: Negative(-2)
입력이 비어 있습니다
true
3 성공, 1 실패
Some([1, 2])
```

## ?를 쓸 수 있는 곳 예제

일반 함수, `Option`, 메서드, 클로저, `Box<dyn Error>`, `ControlFlow`, 테스트 함수, `main`에서 `?`를 쓰는 예를 한 파일에 모았다.

```rust
use std::collections::HashMap;
use std::error::Error;
use std::num::ParseIntError;
use std::ops::ControlFlow;

// 1. Result를 반환하는 함수
fn double(s: &str) -> Result<i32, ParseIntError> {
    Ok(s.parse::<i32>()? * 2)
}

// 2. Option을 반환하는 함수
fn first_char_upper(s: &str) -> Option<char> {
    let c = s.chars().next()?;
    c.to_uppercase().next()
}

// 3. 메서드 안에서도 가능
struct Inventory {
    stock: HashMap<String, u32>,
}

impl Inventory {
    fn total_price(&self, item: &str, price: u32) -> Option<u32> {
        let n = self.stock.get(item)?;
        n.checked_mul(price)
    }
}

// 4. 클로저: ?는 클로저를 빠져나온다. 클로저가 Result를 반환해야 한다
fn sum_all(items: &[&str]) -> Result<i32, ParseIntError> {
    let parse = |s: &str| -> Result<i32, ParseIntError> { Ok(s.parse::<i32>()? + 1) };
    let mut total = 0;
    for s in items {
        total += parse(s)?;
    }
    Ok(total)
}

// 5. 서로 다른 오류를 Box<dyn Error>로 모으기
fn mixed(s: &str) -> Result<u8, Box<dyn Error>> {
    let n: i32 = s.parse()?; // ParseIntError
    let b = u8::try_from(n)?; // TryFromIntError
    if b == 0 {
        Err("0은 허용되지 않습니다")?; // &str도 Box<dyn Error>로 변환된다
    }
    Ok(b)
}

// 6. ControlFlow
fn find_negative(v: &[i32]) -> ControlFlow<i32> {
    for &x in v {
        if x < 0 {
            ControlFlow::Break(x)?;
        }
    }
    ControlFlow::Continue(())
}

// 7. Option을 Result로 바꾼 뒤 ?
fn lookup(m: &HashMap<&str, i32>, k: &str) -> Result<i32, String> {
    let v = m.get(k).ok_or_else(|| format!("키 없음: {k}"))?;
    Ok(*v)
}

// 8. main에서 ?
fn main() -> Result<(), Box<dyn Error>> {
    println!("{:?} {:?}", double("21"), double("x").is_err());
    println!("{:?}", first_char_upper("rust"));
    let inv = Inventory { stock: HashMap::from([("pen".to_string(), 3)]) };
    println!("{:?} {:?}", inv.total_price("pen", 100), inv.total_price("cup", 1));
    println!("{:?}", sum_all(&["1", "2"]));
    println!("{:?}", mixed("300").is_err());
    println!("{:?}", find_negative(&[1, -4, 2]));
    let m = HashMap::from([("a", 1)]);
    println!("{:?} {:?}", lookup(&m, "a"), lookup(&m, "z"));
    let n = mixed("42")?;
    println!("main에서 ? 사용: {n}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    // 테스트 함수도 Result를 반환하면 ?를 쓸 수 있다 (Err이면 테스트 실패)
    #[test]
    fn test_can_use_question_mark() -> Result<(), ParseIntError> {
        assert_eq!(double("4")?, 8);
        Ok(())
    }

    #[test]
    fn option_early_return() {
        assert_eq!(first_char_upper(""), None);
        assert_eq!(first_char_upper("éa"), Some('É'));
    }

    #[test]
    fn mixed_errors() {
        assert!(mixed("abc").is_err());
        assert!(mixed("-1").is_err());
        assert!(mixed("0").is_err());
        assert_eq!(mixed("7").unwrap(), 7);
    }

    #[test]
    fn control_flow() {
        assert_eq!(find_negative(&[1, -4]), ControlFlow::Break(-4));
        assert_eq!(find_negative(&[1]), ControlFlow::Continue(()));
        assert!(sum_all(&["1", "x"]).is_err());
    }
}
```

```text
Ok(42) true
Some('R')
Some(300) None
Ok(5)
true
Break(-4)
Ok(1) Err("키 없음: z")
main에서 ? 사용: 42
```

## unwrap과 expect 예제

`unwrap`/`expect`가 패닉하는 경우를 `#[should_panic]`으로 확인하고, 안전한 대안과 비교한다.

```rust
use std::collections::HashMap;
use std::net::IpAddr;

fn parse_port(s: &str) -> Result<u16, std::num::ParseIntError> {
    s.trim().parse()
}

fn first_word(s: &str) -> &str {
    // split_whitespace가 빈 문자열에서는 None이므로 기본값으로 대체
    s.split_whitespace().next().unwrap_or("")
}

fn main() {
    // 1. unwrap: 실패하면 패닉 (메시지가 불친절)
    let a: i32 = "42".parse().unwrap();

    // 2. expect: 왜 성공해야 하는지 이유를 적는다
    let ip: IpAddr = "127.0.0.1".parse().expect("하드코딩된 IP는 항상 유효하다");

    // 3. 안전한 대안들
    let b = "x".parse::<i32>().unwrap_or(0);
    let c = "x".parse::<i32>().unwrap_or_else(|e| {
        println!("파싱 실패: {e}");
        -1
    });
    let d: i32 = "x".parse().unwrap_or_default();

    // 4. Option
    let m: HashMap<&str, i32> = HashMap::from([("a", 1)]);
    let e = m.get("a").copied().expect("키 a는 위에서 넣었다");
    let f = m.get("z").copied().unwrap_or(-1);

    println!("{a} {ip} {b} {c} {d} {e} {f}");
    println!("{:?} {:?}", parse_port(" 80 "), first_word("  hi there"));

    // 5. unwrap_err / expect_err: Err일 때만 오류 값을 꺼낸다 (Ok이면 패닉)
    let err = "x".parse::<i32>().unwrap_err();
    println!("{err}");
    let err = parse_port("99999").expect_err("범위를 넘으면 실패해야 한다");
    println!("{err}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unwrap_is_fine_in_tests() {
        assert_eq!(parse_port("8080").unwrap(), 8080);
    }

    #[test]
    #[should_panic(expected = "called `Result::unwrap()` on an `Err` value")]
    fn unwrap_on_err_panics() {
        parse_port("abc").unwrap();
    }

    #[test]
    #[should_panic(expected = "포트가 필요하다")]
    fn expect_shows_custom_message() {
        parse_port("abc").expect("포트가 필요하다");
    }

    #[test]
    #[should_panic(expected = "called `Option::unwrap()` on a `None` value")]
    fn unwrap_on_none_panics() {
        let v: Vec<i32> = vec![];
        v.first().unwrap();
    }

    #[test]
    fn safe_alternatives_do_not_panic() {
        assert_eq!(parse_port("x").unwrap_or(80), 80);
        assert_eq!(parse_port("x").unwrap_or_default(), 0);
        assert_eq!(first_word(""), "");
        assert!(parse_port("x").unwrap_err().to_string().contains("invalid"));
    }

    #[test]
    fn unwrap_err_returns_error_value() {
        let e = parse_port("abc").unwrap_err();
        assert_eq!(e.to_string(), "invalid digit found in string");
    }

    #[test]
    #[should_panic(expected = "called `Result::unwrap_err()` on an `Ok` value: 8080")]
    fn unwrap_err_on_ok_panics() {
        parse_port("8080").unwrap_err();
    }

    #[test]
    #[should_panic(expected = "성공하면 안 된다")]
    fn expect_err_on_ok_panics() {
        parse_port("80").expect_err("성공하면 안 된다");
    }
}
```

```text
파싱 실패: invalid digit found in string
42 127.0.0.1 0 -1 0 1 -1
Ok(80) "hi"
invalid digit found in string
number too large to fit in target type
```

## ExitCode와 ok_or 예제

`Option`을 `ok_or`로 `Result`로 바꾸고, `main`이 `ExitCode`로 종료 코드를 정하는 최소 예제이다.

```rust
use std::process::ExitCode;

fn check(args: &[&str]) -> Result<u32, String> {
    let n = args.first().ok_or("인자가 없습니다")?;
    n.parse::<u32>().map_err(|e| format!("{n}: {e}"))
}

fn main() -> ExitCode {
    match check(&["42"]) {
        Ok(n) => {
            println!("값 = {n}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("오류: {e}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ok_or_converts_option() {
        assert_eq!(check(&[]), Err("인자가 없습니다".to_string()));
        assert!(check(&["x"]).unwrap_err().starts_with("x:"));
        assert_eq!(check(&["7"]), Ok(7));
    }
}
```

```text
값 = 42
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
