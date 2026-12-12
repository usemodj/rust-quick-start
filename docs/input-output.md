# 입출력과 간단한 프로그램 만들기

지금까지 배운 변수, 타입, 함수, 제어 흐름을 모아 사용자와 대화하는 프로그램을 만든다. 표준 입력에서 한 줄을 읽고, 문자열을 숫자로 파싱하고, 포맷을 지정해 출력하는 방법을 익힌 뒤 마지막으로 "숫자 맞추기 게임"을 만든다. 외부 크레이트 없이 표준 라이브러리만 쓰며, 난수 대신 간단한 선형 합동 생성기(LCG)를 직접 구현한다.

## 표준 입력 읽기

표준 입력은 `std::io::stdin()`으로 얻는다. 한 줄을 읽는 기본 방법은 `read_line`이다.

```rust,ignore
use std::io;

let mut line = String::new();
io::stdin().read_line(&mut line).expect("입력 실패");
```

핵심 포인트는 다음과 같다.

- `read_line(&mut String)`은 읽은 줄을 **문자열 끝에 덧붙인다**. 기존 내용을 지우지 않으므로 반복할 때는 `clear()`를 호출한다.
- 줄바꿈 문자(`\n`, Windows에서는 `\r\n`)가 **그대로 포함**된다. 파싱 전에 `trim()`을 호출한다.
- 반환값은 `io::Result<usize>`이며 읽은 바이트 수를 준다. **0이면 EOF**(입력 끝)다. 파이프나 `Ctrl+Z`(Windows) / `Ctrl+D`(Unix)로 입력이 닫히면 0을 받는다. 이를 처리하지 않으면 반복문이 무한히 돈다.
- `&mut`로 가변 참조를 넘기는 이유는 함수가 문자열을 수정하기 때문이다(11장).

### 여러 줄 읽기

```rust,ignore
for line in io::stdin().lines() {
    let line = line.expect("읽기 실패");
}
```

`lines()`는 줄바꿈을 제거한 `String`을 하나씩 준다. EOF에서 반복이 끝난다.

### 테스트하기 쉬운 구조

`io::stdin()`에 직접 의존하면 테스트가 어렵다. 입력원을 `BufRead` 트레이트로 추상화하면 실제 입력에도, 테스트의 문자열(`&[u8]`)에도 쓸 수 있다.

## 문자열 파싱

```rust,ignore
let n: i32 = "42".parse().unwrap();
let r = "abc".parse::<i32>();      // Err(ParseIntError)
```

- `parse`는 `Result<T, T::Err>`를 반환한다. 실패는 흔한 일이므로 `unwrap()` 대신 `match`나 `if let`, `unwrap_or`로 처리한다.
- 앞뒤 공백이 있으면 실패한다. `" 5".parse::<i32>()`는 오류이므로 `trim()`이 필수다.
- 부호 있는 수의 `+`/`-` 접두사는 허용되지만 소수점이나 천 단위 쉼표는 정수 파싱에서 오류다.
- 공백으로 구분된 여러 수는 `split_whitespace()`로 나눠 하나씩 파싱한다.

| 입력 | `parse::<i32>()` | 이유 |
| --- | --- | --- |
| `"42"` | `Ok(42)` | |
| `" 42"` | `Err` | 공백 |
| `"4 2"` | `Err` | 중간 공백 |
| `"-7"` | `Ok(-7)` | |
| `"3.5"` | `Err` | 정수 아님 |
| `""` | `Err` | 빈 문자열 |

## 포맷 출력

`println!`, `print!`, `format!`, `eprintln!`, `write!`가 같은 포맷 문법을 공유한다.

| 문법 | 의미 | 결과 예 |
| --- | --- | --- |
| `{}` | Display | `5` |
| `{:?}` | Debug | `"a"` |
| `{:#?}` | 보기 좋은 Debug | 여러 줄 |
| `{:5}` | 너비 5 | `    5` (숫자는 오른쪽 정렬) |
| `{:<5}` / `{:^5}` / `{:>5}` | 왼쪽/가운데/오른쪽 정렬 | |
| `{:05}` | 0으로 채움 | `00005` |
| `{:.2}` | 소수점 자릿수 | `3.14` |
| `{:+}` | 부호 표시 | `+5` |
| `{:x}` / `{:b}` | 16진수 / 2진수 | `ff` / `101` |
| `{0} {1} {0}` | 위치 인자 | |
| `{name}` | 이름 있는 인자와 인라인 변수 | |

`format!`은 화면에 출력하는 대신 `String`을 반환한다. 출력 함수는 한글 폭을 글자 수로 세므로 한글을 표로 정렬하면 어긋날 수 있다. 줄이 바로 터미널에 보이게 하려면 `print!` 후 `io::stdout().flush()`를 호출한다. 줄바꿈 없는 프롬프트가 늦게 나오는 것은 stdout이 줄 단위로 버퍼링되기 때문이다.

## 완전한 예제: 숫자 읽어 합계 내기

표준 입력의 각 줄을 정수로 파싱해 합계를 구한다. 잘못된 줄은 건너뛴다. 입력이 비어 있어도 종료한다.

```rust
use std::io::{self, BufRead};

fn parse_line(line: &str) -> Result<i64, std::num::ParseIntError> {
    line.trim().parse::<i64>()
}

fn sum_lines<R: BufRead>(reader: R) -> (i64, usize) {
    let mut total = 0;
    let mut skipped = 0;
    for line in reader.lines() {
        let Ok(line) = line else { break };
        if line.trim().is_empty() {
            continue;
        }
        match parse_line(&line) {
            Ok(n) => total += n,
            Err(_) => skipped += 1,
        }
    }
    (total, skipped)
}

fn format_report(total: i64, skipped: usize) -> String {
    format!("합계 = {total:>6}, 건너뜀 = {skipped}")
}

fn main() {
    println!("정수를 한 줄에 하나씩 입력하세요 (입력 끝: Ctrl+Z).");
    let stdin = io::stdin();
    let (total, skipped) = sum_lines(stdin.lock());
    println!("{}", format_report(total, skipped));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums_valid_lines() {
        let input = "1\n2\n 3 \n";
        assert_eq!(sum_lines(input.as_bytes()), (6, 0));
    }

    #[test]
    fn skips_invalid_lines() {
        let input = "10\nabc\n\n-4\n1.5\n";
        assert_eq!(sum_lines(input.as_bytes()), (6, 2));
    }

    #[test]
    fn empty_input_is_fine() {
        assert_eq!(sum_lines("".as_bytes()), (0, 0));
    }

    #[test]
    fn report_is_aligned() {
        assert_eq!(format_report(42, 1), "합계 =     42, 건너뜀 = 1");
    }
}
```

`stdin.lock()`은 잠긴 입력 핸들을 반환하며 `BufRead`를 구현한다. 테스트에서는 `&[u8]`가 `BufRead`를 구현하므로 문자열의 `as_bytes()`를 그대로 넘길 수 있다.

## 실습: 숫자 맞추기 게임

컴퓨터가 1~100 사이의 비밀 숫자를 정하고 사용자가 맞힐 때까지 힌트("더 큼", "더 작음")를 준다. 일반적으로 `rand` 크레이트를 쓰지만 여기서는 외부 의존 없이 **선형 합동 생성기(LCG)** 를 구현한다.

### LCG 난수

LCG는 `다음값 = (a * 현재값 + c) mod m`으로 의사 난수열을 만든다. 같은 시드(seed)는 항상 같은 수열을 만들므로 **결정적**이라 테스트하기 좋다. 암호나 보안 용도로는 부적합하며, 게임이나 예제용으로만 쓴다. 곱셈 오버플로는 `wrapping_mul`/`wrapping_add`로 의도적으로 감기게 한다.

### 게임 설계

- `Lcg` 구조체: 시드를 가진 난수 생성기 (`impl`은 13장에서 자세히 배운다. 여기서는 데이터와 함수를 묶는 문법이라고만 이해한다).
- `Guess` 열거형: 입력 판정 결과.
- `check`: 추측과 정답을 비교한다.
- `play`: 입력원과 출력 대상을 일반화해 게임 루프를 구현한다. 입력이 끝나면(EOF) 종료한다.
- `main`: 시간 값으로 시드를 정해 `play`를 호출한다.

```rust
use std::cmp::Ordering;
use std::io::{self, BufRead, Write};
use std::time::{SystemTime, UNIX_EPOCH};

struct Lcg {
    state: u64,
}

impl Lcg {
    fn new(seed: u64) -> Self {
        Lcg { state: seed }
    }

    fn next_u64(&mut self) -> u64 {
        self.state = self
            .state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.state >> 33
    }

    fn range(&mut self, low: u32, high: u32) -> u32 {
        low + (self.next_u64() % u64::from(high - low + 1)) as u32
    }
}

#[derive(Debug, PartialEq)]
enum Guess {
    TooSmall,
    TooBig,
    Correct,
    Invalid,
}

fn check(input: &str, secret: u32) -> Guess {
    let Ok(guess) = input.trim().parse::<u32>() else {
        return Guess::Invalid;
    };
    match guess.cmp(&secret) {
        Ordering::Less => Guess::TooSmall,
        Ordering::Greater => Guess::TooBig,
        Ordering::Equal => Guess::Correct,
    }
}

/// 맞히면 시도 횟수를, 입력이 끝나면 None 을 돌려준다.
fn play<R: BufRead, W: Write>(mut input: R, out: &mut W, secret: u32) -> io::Result<Option<u32>> {
    let mut tries = 0;
    let mut line = String::new();
    loop {
        write!(out, "숫자를 입력하세요 (1-100): ")?;
        out.flush()?;
        line.clear();
        if input.read_line(&mut line)? == 0 {
            writeln!(out, "\n입력이 끝났습니다. 정답은 {secret}였습니다.")?;
            return Ok(None);
        }
        match check(&line, secret) {
            Guess::Invalid => writeln!(out, "숫자만 입력해 주세요.")?,
            Guess::TooSmall => {
                tries += 1;
                writeln!(out, "더 큰 수입니다.")?;
            }
            Guess::TooBig => {
                tries += 1;
                writeln!(out, "더 작은 수입니다.")?;
            }
            Guess::Correct => {
                tries += 1;
                writeln!(out, "정답! {tries}번 만에 맞혔습니다.")?;
                return Ok(Some(tries));
            }
        }
    }
}

fn main() -> io::Result<()> {
    let seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(12345);
    let mut rng = Lcg::new(seed);
    let secret = rng.range(1, 100);

    println!("숫자 맞추기 게임을 시작합니다!");
    let stdin = io::stdin();
    let mut stdout = io::stdout();
    play(stdin.lock(), &mut stdout, secret)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lcg_is_deterministic() {
        let mut a = Lcg::new(7);
        let mut b = Lcg::new(7);
        for _ in 0..5 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
    }

    #[test]
    fn lcg_range_is_bounded() {
        let mut rng = Lcg::new(2024);
        for _ in 0..1000 {
            let n = rng.range(1, 100);
            assert!((1..=100).contains(&n));
        }
    }

    #[test]
    fn checks_guesses() {
        assert_eq!(check("10", 50), Guess::TooSmall);
        assert_eq!(check(" 90\n", 50), Guess::TooBig);
        assert_eq!(check("50", 50), Guess::Correct);
        assert_eq!(check("abc", 50), Guess::Invalid);
        assert_eq!(check("-3", 50), Guess::Invalid);
    }

    #[test]
    fn plays_to_victory() {
        let input = "abc\n10\n90\n50\n";
        let mut out = Vec::new();
        let result = play(input.as_bytes(), &mut out, 50).unwrap();
        assert_eq!(result, Some(3));
        let text = String::from_utf8(out).unwrap();
        assert!(text.contains("더 큰 수입니다."));
        assert!(text.contains("더 작은 수입니다."));
        assert!(text.contains("3번 만에"));
    }

    #[test]
    fn stops_at_end_of_input() {
        let mut out = Vec::new();
        let result = play("5\n".as_bytes(), &mut out, 50).unwrap();
        assert_eq!(result, None);
    }
}
```

### 코드 읽기

- `Lcg::next_u64`는 64비트 상태를 갱신하고 품질이 낮은 하위 비트를 버리기 위해 `>> 33`한 상위 비트를 사용한다. 두 상수는 널리 쓰이는 LCG 계수다.
- `range`는 `% 크기`로 범위에 맞춘다. 약간의 편향이 있지만 게임에는 충분하다.
- `check`의 `let ... else`는 파싱 실패 시 바로 반환하는 관용구다. `u32`로 파싱하므로 음수는 `Invalid`가 된다.
- `play`는 제네릭 `R: BufRead`, `W: Write`를 받으므로 실제 터미널과 테스트 버퍼(`Vec<u8>`)를 모두 쓸 수 있다.
- 잘못된 입력(`Invalid`)은 시도 횟수에 세지 않는다.
- `main`은 `io::Result<()>`를 반환해 `?`로 오류를 전파한다.

## 확장 과제

- 최대 시도 횟수를 제한한다.
- 범위(1~100)를 상수로 빼고 난이도에 따라 바꾼다.
- 게임이 끝나면 "다시 하시겠습니까?"를 묻는다.
- 12장 이후 배우는 슬라이스와 컬렉션으로 추측 기록을 저장해 출력한다.

## 자주 하는 실수

- `trim()`을 빼먹어 입력 숫자가 파싱되지 않는다.
- `read_line`이 문자열에 덧붙인다는 점을 잊어 `clear()`를 하지 않는다.
- EOF(0바이트)를 처리하지 않아 무한 루프가 된다.
- `print!` 뒤 `flush()`를 하지 않아 프롬프트가 안 보인다.
- 사용자 입력에 `unwrap()`을 써서 잘못된 입력에 프로그램이 패닉한다.

## PowerShell에서 테스트

```powershell
$dir = Join-Path $env:TEMP "rust-io"
New-Item -ItemType Directory -Force $dir | Out-Null
Set-Location $dir
# main.rs 에 게임 예제를 저장한 뒤
rustc --edition=2024 main.rs
.\main.exe
rustc --edition=2024 --test main.rs
.\main.exe
# 입력을 파이프로 전달해 보기
"50`n25`n75`n" | .\main.exe
```

## 참고 자료

- [The Book: 숫자 맞추기 게임](https://doc.rust-lang.org/book/ch02-00-guessing-game-tutorial.html)
- [The Book: 입출력 프로젝트](https://doc.rust-lang.org/book/ch12-00-an-io-project.html)
- [Rust by Example: 표준 입출력](https://doc.rust-lang.org/rust-by-example/std_misc/file/read_lines.html)
- [std::io 모듈](https://doc.rust-lang.org/std/io/index.html)
- [std::fmt 포맷 문법](https://doc.rust-lang.org/std/fmt/)
