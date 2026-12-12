# 데이터 타입

Rust는 정적 타입 언어라서 모든 값의 타입이 컴파일 시점에 정해진다. 대부분은 컴파일러가 추론하지만 `parse`처럼 여러 타입이 가능한 경우에는 직접 알려야 한다. 이 장에서는 스칼라 타입(정수, 부동소수점, 불리언, 문자), 복합 타입(튜플, 배열), 타입 추론과 변환, 정수 오버플로를 다룬다.

## 스칼라 타입

스칼라 타입은 하나의 값을 나타낸다. 정수, 부동소수점 수, 불리언, 문자가 있다.

### 정수

| 길이 | 부호 있음 | 부호 없음 |
| --- | --- | --- |
| 8비트 | `i8` | `u8` |
| 16비트 | `i16` | `u16` |
| 32비트 | `i32` | `u32` |
| 64비트 | `i64` | `u64` |
| 128비트 | `i128` | `u128` |
| 아키텍처 | `isize` | `usize` |

- 부호 있는 `iN`의 범위는 -2^(N-1) 이상 2^(N-1)-1 이하, 부호 없는 `uN`은 0 이상 2^N-1 이하다. 예를 들어 `u8`은 0~255다.
- 기본 정수 타입은 `i32`다. 가장 빠르고 일반적으로 충분하다.
- `usize`/`isize`는 포인터 크기(64비트 환경에서 64비트)이며 **배열 인덱스와 길이**에 쓰인다.
- 리터럴은 `98_222`(구분자), `0xff`(16진), `0o77`(8진), `0b1111_0000`(2진), `b'A'`(u8 바이트), `10u8`(타입 접미사)로 쓸 수 있다.

### 부동소수점

`f32`와 `f64`가 있고 기본은 `f64`다. IEEE 754 표준을 따르므로 `0.1 + 0.2 == 0.3`은 거짓이다. 비교할 때는 허용 오차를 두고, 금액 계산에는 정수(원 단위)를 쓰는 것이 안전하다. `f64`는 `Eq`/`Ord`를 구현하지 않으므로 `NaN` 때문에 정렬 시 `total_cmp`나 `partial_cmp`를 써야 한다.

### 불리언

`bool`은 `true`와 `false` 두 값이며 1바이트를 차지한다. 조건식에는 반드시 `bool`이 와야 하며 `if 1 { }`처럼 정수를 조건으로 쓸 수 없다.

### 문자

`char`는 작은따옴표 `'a'`를 쓰며 **유니코드 스칼라 값**이므로 4바이트다. `'한'`, `'😀'` 모두 `char` 하나다. 문자열은 큰따옴표 `"..."`이고 UTF-8이며, 한글 한 글자는 3바이트다. 그래서 `"한글".len()`은 6이고 글자 수는 `"한글".chars().count()`로 센다.

## 복합 타입

### 튜플

여러 타입의 값을 고정된 길이로 묶는다.

```rust,ignore
let tup: (i32, f64, u8) = (500, 6.4, 1);
let (x, y, z) = tup;      // 구조 분해
let first = tup.0;        // 인덱스로 접근
```

값이 없는 빈 튜플 `()`는 **유닛(unit)** 타입이며 값을 반환하지 않는 함수의 반환 타입이다.

### 배열

같은 타입의 값을 고정 길이로 나열한다. 데이터는 **스택**에 놓인다.

```rust,ignore
let a = [1, 2, 3, 4, 5];
let b: [i32; 5] = [1, 2, 3, 4, 5];
let zeros = [0; 5];       // [0, 0, 0, 0, 0]
let second = a[1];
```

- 길이는 타입의 일부이므로 `[i32; 3]`과 `[i32; 4]`는 다른 타입이다.
- 범위를 벗어난 인덱스는 실행 시 **패닉**한다. C처럼 쓰레기 값을 읽지 않는다. 안전하게 접근하려면 `a.get(10)`으로 `Option`을 받는다.
- 길이를 바꿔야 하면 `Vec<T>`(16장)를 쓴다.

## 타입 추론과 변환

### 타입 추론

`let x = 5;`는 `i32`, `let y = 2.0;`는 `f64`로 추론된다. 이후 사용 방식에서 더 구체적인 타입이 정해지기도 한다. 추론이 불가능하면 오류가 난다.

```rust,ignore
let guess = "42".parse().unwrap(); // 오류: 타입을 알 수 없음
let guess: u32 = "42".parse().unwrap(); // OK
let guess = "42".parse::<u32>().unwrap(); // OK (터보피시)
```

### as 변환

`as`는 숫자 타입 사이를 변환하며 암묵적 변환은 없다. 값이 범위를 벗어나면 **잘리거나 포화**한다.

| 표현식 | 결과 | 설명 |
| --- | --- | --- |
| `300i32 as u8` | 44 | 상위 비트가 잘린다 |
| `-1i32 as u32` | 4294967295 | 비트 해석이 바뀐다 |
| `3.9f64 as i32` | 3 | 소수부 버림 |
| `-5.0f64 as u8` | 0 | 범위 밖은 포화 |
| `f64::NAN as i32` | 0 | NaN은 0 |

값 손실이 우려되면 `i32::try_from(x)` 같은 `TryFrom`을 써서 `Result`로 검사한다. 손실이 없는 확장은 `From`/`Into`(`i64::from(5i32)`)를 쓴다.

### parse

문자열을 숫자로 바꿀 때는 `str::parse`를 쓰며 실패할 수 있으므로 `Result`를 반환한다. 앞뒤 공백이나 줄바꿈이 있으면 실패하므로 `trim()`을 먼저 호출한다.

## 정수 오버플로

`u8`에 255를 더하면 어떻게 될까. 빌드 모드에 따라 다르다.

- **디버그 빌드**: 패닉한다(`attempt to add with overflow`).
- **릴리스 빌드**: 2의 보수 방식으로 감긴다(wrapping). 프로그램이 조용히 틀린 값을 낸다.

의도를 코드로 명시하는 메서드를 쓰자.

| 메서드 | 동작 | 예 (`250u8`에 10을 더함) |
| --- | --- | --- |
| `wrapping_add` | 감김 | `4` |
| `checked_add` | 오버플로 시 `None` | `None` |
| `saturating_add` | 최댓값에서 멈춤 | `255` |
| `overflowing_add` | 값과 오버플로 여부 튜플 | `(4, true)` |

## 완전한 예제

각 타입과 변환을 사용하는 프로그램이다.

```rust
fn describe(value: u8) -> &'static str {
    match value {
        0 => "영",
        1..=9 => "한 자리",
        10..=99 => "두 자리",
        _ => "세 자리",
    }
}

fn safe_add(a: u8, b: u8) -> Option<u8> {
    a.checked_add(b)
}

fn to_celsius(fahrenheit: f64) -> f64 {
    (fahrenheit - 32.0) * 5.0 / 9.0
}

fn parse_number(text: &str) -> Result<i32, std::num::ParseIntError> {
    text.trim().parse::<i32>()
}

fn min_max(values: [i32; 5]) -> (i32, i32) {
    let mut min = values[0];
    let mut max = values[0];
    for v in values {
        if v < min {
            min = v;
        }
        if v > max {
            max = v;
        }
    }
    (min, max)
}

fn main() {
    println!("{} / {}", i32::MAX, u8::MAX);
    println!("250 + 10 = {:?}", safe_add(250, 10));
    println!("saturating = {}", 250u8.saturating_add(10));
    println!("wrapping = {}", 250u8.wrapping_add(10));
    println!("100°F = {:.1}°C", to_celsius(100.0));
    println!("300 as u8 = {}", 300i32 as u8);
    println!("'한' 은 {}바이트, \"한글\" 글자 수 {}", '한'.len_utf8(), "한글".chars().count());

    let (min, max) = min_max([4, -2, 9, 0, 7]);
    println!("min={min}, max={max}");
    println!("{}", describe(42));
    println!("{:?}", parse_number(" 17 "));
    println!("{:?}", parse_number("abc").is_err());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checked_add_detects_overflow() {
        assert_eq!(safe_add(250, 5), Some(255));
        assert_eq!(safe_add(250, 10), None);
    }

    #[test]
    fn casts_truncate() {
        assert_eq!(300i32 as u8, 44);
        assert_eq!(3.9f64 as i32, 3);
        assert_eq!(-1i32 as u32, u32::MAX);
    }

    #[test]
    fn temperature_conversion() {
        assert!((to_celsius(212.0) - 100.0).abs() < 1e-9);
    }

    #[test]
    fn parse_handles_whitespace_and_errors() {
        assert_eq!(parse_number(" 17\n"), Ok(17));
        assert!(parse_number("1.5").is_err());
    }

    #[test]
    fn tuple_and_array() {
        assert_eq!(min_max([4, -2, 9, 0, 7]), (-2, 9));
        assert_eq!("한글".len(), 6);
    }

    #[test]
    fn describe_ranges() {
        assert_eq!(describe(0), "영");
        assert_eq!(describe(7), "한 자리");
        assert_eq!(describe(42), "두 자리");
        assert_eq!(describe(200), "세 자리");
    }
}
```

## 컴파일 오류 예

타입을 암묵적으로 섞을 수 없다.

```rust,ignore
let a: i32 = 5;
let b: i64 = 10;
let c = a + b;      // 오류: i32 와 i64 는 더할 수 없다
let d = a as i64 + b; // OK
```

## 타입 선택 요령

- 특별한 이유가 없으면 정수는 `i32`, 실수는 `f64`.
- 인덱스와 길이는 `usize`.
- 바이트 데이터는 `u8`.
- 음수가 불가능한 값(나이, 개수)을 `u32`로 두되, 뺄셈에서 0 아래로 내려가면 오버플로 패닉이 나므로 주의한다.

## PowerShell에서 테스트

```powershell
$dir = Join-Path $env:TEMP "rust-types"
New-Item -ItemType Directory -Force $dir | Out-Null
Set-Location $dir
# main.rs 에 예제를 저장한 뒤
rustc --edition=2024 main.rs
.\main.exe
rustc --edition=2024 --test main.rs
.\main.exe
```

## 참고 자료

- [The Book: 데이터 타입](https://doc.rust-lang.org/book/ch03-02-data-types.html)
- [Rust by Example: 기본 타입](https://doc.rust-lang.org/rust-by-example/primitives.html)
- [Rust by Example: 타입 변환](https://doc.rust-lang.org/rust-by-example/conversion.html)
- [std::primitive 문서](https://doc.rust-lang.org/std/primitive/index.html)
- [Rust Reference: 숫자 타입](https://doc.rust-lang.org/reference/types/numeric.html)
